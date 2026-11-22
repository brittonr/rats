from __future__ import annotations

import unittest

from folio_tts.quality import (
    acceptable_errors,
    edit_ops,
    error_counts_from_tokens,
    normalized_tokens,
    word_error_counts,
    word_error_rate,
)


class QualityTests(unittest.TestCase):
    def test_normalized_exact_match(self) -> None:
        self.assertEqual(
            word_error_counts("The lantern was bright.", "the lantern was bright"),
            (0, 4),
        )
        self.assertEqual(word_error_rate("Café", "cafe\u0301"), 0.0)

    def test_substitution_counts_once(self) -> None:
        self.assertEqual(word_error_counts("The lantern", "The lamp"), (1, 2))

    def test_insertions_and_deletions_count(self) -> None:
        self.assertEqual(word_error_counts("The lantern", "The old lantern"), (1, 2))
        self.assertEqual(word_error_counts("The old lantern", "The lantern"), (1, 3))
        self.assertEqual(word_error_counts("", "hello"), (1, 0))
        self.assertEqual(word_error_counts("hello", ""), (1, 1))

    def test_multilingual_normalization_matches_bytes(self) -> None:
        self.assertEqual(
            normalized_tokens("Café naïve — 東京"),
            ("cafe", "naive", "東京"),
        )
        self.assertEqual(
            word_error_counts("Café naïve — 東京", "cafe\u0301 nai\u0308ve - 東京"),
            (0, 3),
        )

    def test_curly_apostrophes_are_words(self) -> None:
        self.assertEqual(word_error_counts("don’t stop", "don't stop"), (0, 2))

    def test_reference_count_survives_length_swap(self) -> None:
        self.assertEqual(error_counts_from_tokens(["a", "b"], ["a", "b", "c"]), (1, 2))
        self.assertEqual(error_counts_from_tokens(["a", "b", "c"], ["a"]), (2, 3))

    def test_edit_ops_tie_breaking_is_deterministic(self) -> None:
        ops = edit_ops(["a", "b"], ["a", "x", "b"])
        self.assertEqual([op.kind for op in ops], ["match", "insert", "match"])
        self.assertEqual(
            [op.kind for op in edit_ops(["a", "b"], ["a"])], ["match", "delete"]
        )

    def test_accuracy_threshold_is_strict_at_one(self) -> None:
        self.assertTrue(acceptable_errors(0, 3, 1.0))
        self.assertFalse(acceptable_errors(1, 10, 1.0))
        self.assertTrue(acceptable_errors(1, 10, 0.9))
        self.assertFalse(acceptable_errors(2, 10, 0.9))
        self.assertTrue(acceptable_errors(0, 0, 1.0))
        self.assertFalse(acceptable_errors(1, 0, 1.0))


if __name__ == "__main__":
    unittest.main()
