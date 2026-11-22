from __future__ import annotations

import unittest

from folio_tts.exporter import Sentence
from folio_tts.timing import (
    TimedWord,
    TimingError,
    align_words,
    cues_for_spans,
    parse_timing_result,
)
from folio_tts.tokens import tokens_in_sentence


def _sentence(block: int, text: str, start: int) -> Sentence:
    return Sentence(
        block=block,
        start=start,
        end=start + len(text.encode("utf-8")),
        text=text,
        after_ms=0,
    )


class TimingAlignmentTests(unittest.TestCase):
    def test_word_alignment_preserves_multilingual_byte_ranges(self) -> None:
        sentence = _sentence(0, "Café 東京.", 7)
        tokens = tokens_in_sentence(sentence)
        self.assertEqual([token.norm for token in tokens], ["cafe", "東京"])
        self.assertEqual((tokens[0].byte_start, tokens[0].byte_end), (7, 12))
        words = (
            TimedWord("Café", 0, 400),
            TimedWord("東京", 400, 900),
        )
        alignment = align_words((len(tokens),), tokens, words, 1000)
        self.assertEqual(alignment.sentence_spans, ((0, 1000),))
        self.assertEqual(
            [(cue.token_index, cue.start_ms, cue.end_ms) for cue in alignment.cues],
            [(0, 0, 400), (1, 400, 900)],
        )

    def test_composed_and_decomposed_forms_align(self) -> None:
        sentence = _sentence(0, "Cafe\u0301 noir", 0)
        tokens = tokens_in_sentence(sentence)
        alignment = align_words(
            (len(tokens),), tokens, (TimedWord("Café", 0, 300), TimedWord("noir", 300, 600)), 600
        )
        self.assertEqual(len(alignment.cues), 2)

    def _two_sentences(self):
        first = _sentence(0, "Hello world.", 0)
        second = _sentence(0, "Good night.", 13)
        tokens = tokens_in_sentence(first) + tokens_in_sentence(second)
        return (first, second), (2, 2), tokens

    def test_insertion_derives_sentence_spans_but_not_word_cues(self) -> None:
        _sentences, counts, tokens = self._two_sentences()
        alignment = align_words(
            counts,
            tokens,
            (
                TimedWord("Hello", 0, 200),
                TimedWord("uh", 200, 300),
                TimedWord("world", 300, 500),
                TimedWord("Good", 800, 1000),
                TimedWord("night", 1000, 1300),
            ),
            1400,
        )
        self.assertEqual(alignment.sentence_spans, ((0, 650), (650, 1400)))
        self.assertEqual(alignment.cues, ())

    def test_deletion_derives_sentence_spans_but_not_word_cues(self) -> None:
        _sentences, counts, tokens = self._two_sentences()
        alignment = align_words(
            counts,
            tokens,
            (
                TimedWord("Hello", 0, 200),
                TimedWord("Good", 800, 1000),
                TimedWord("night", 1000, 1300),
            ),
            1400,
        )
        self.assertEqual(alignment.sentence_spans, ((0, 500), (500, 1400)))
        self.assertEqual(alignment.cues, ())

    def test_sentence_without_words_is_rejected(self) -> None:
        _sentences, counts, tokens = self._two_sentences()
        with self.assertRaises(TimingError):
            align_words(
                counts,
                tokens,
                (TimedWord("Hello", 0, 200), TimedWord("world", 200, 500)),
                1400,
            )

    def test_no_words_never_invents_timing(self) -> None:
        _sentences, counts, tokens = self._two_sentences()
        with self.assertRaises(TimingError):
            align_words(counts, tokens, (), 1400)

    def test_word_cues_require_complete_exact_map_and_fitting_times(self) -> None:
        first = _sentence(0, "Hello world.", 0)
        second = _sentence(0, "Good night.", 13)
        tokens = tokens_in_sentence(first) + tokens_in_sentence(second)
        spans = ((0, 650), (650, 1400))
        complete = (
            TimedWord("Hello", 0, 200),
            TimedWord("world", 300, 500),
            TimedWord("Good", 800, 1000),
            TimedWord("night", 1000, 1300),
        )
        self.assertEqual(len(cues_for_spans((2, 2), tokens, complete, spans, 1400)), 4)
        partial = complete[:2]
        self.assertEqual(cues_for_spans((2, 2), tokens, partial, spans, 1400), ())
        overlapping = (
            TimedWord("Hello", 0, 200),
            TimedWord("world", 150, 500),
            TimedWord("Good", 800, 1000),
            TimedWord("night", 1000, 1300),
        )
        self.assertEqual(
            cues_for_spans((2, 2), tokens, overlapping, spans, 1400), ()
        )

    def test_timing_hook_shapes_and_validation(self) -> None:
        result = parse_timing_result(
            {
                "sentences": [{"start_ms": 0, "end_ms": 300}, [300, 900]],
                "words": [
                    {"text": "Hello", "start_ms": 0, "end_ms": 200},
                    {"text": "world", "start_ms": 200, "end_ms": 300},
                ],
            },
            sentence_count=2,
            duration_ms=900,
        )
        self.assertEqual(result.sentences, ((0, 300), (300, 900)))
        self.assertEqual(len(result.words), 2)
        with self.assertRaises(TimingError):
            parse_timing_result(
                {"sentences": [[0, 300]]}, sentence_count=2, duration_ms=900
            )
        with self.assertRaises(TimingError):
            parse_timing_result(
                {"sentences": [[0, 600], [300, 900]]},
                sentence_count=2,
                duration_ms=900,
            )
        with self.assertRaises(TimingError):
            parse_timing_result(
                {"sentences": [[0, 300], [300, 901]]},
                sentence_count=2,
                duration_ms=900,
            )


if __name__ == "__main__":
    unittest.main()
