from __future__ import annotations

import copy
import shutil
import tempfile
import unittest
from pathlib import Path

from folio_tts.ids import valid_audio_name
from folio_tts.manifest import ManifestError, manifest_from_dict
from folio_tts.store import AudioStore
from folio_tts.synth import SynthesisEngine

from .helpers import FakeBackend, FakeEncoder, FixedExports, make_config, make_export, write_epub


class ManifestValidationTests(unittest.TestCase):
    def setUp(self) -> None:
        self.tmp = Path(tempfile.mkdtemp(prefix="folio-manifest-"))
        self.addCleanup(shutil.rmtree, self.tmp, True)
        self.epub = write_epub(self.tmp / "books")
        self.export = make_export(
            self.epub,
            [
                [("alpha", 0), ("bravo", 0), ("charlie", 0)],
                [("delta", 0), ("echo", 0)],
            ],
        )
        self.config = make_config(self.tmp, target_part_ms=1000)
        self.store = AudioStore(self.config.output)
        engine = SynthesisEngine(
            self.config,
            self.store,
            FixedExports(self.export),
            encoder=FakeEncoder(),
            backend_factory=lambda voice: FakeBackend(
                durations_ms={"alpha": 600, "bravo": 600, "charlie": 600, "delta": 600, "echo": 600}
            ),
            generation_factory=lambda: "aaaaaaaaaaaa",
        )
        engine.synthesize_chapter(self.export, self.config.voices["reader"], 0)
        engine.synthesize_chapter(self.export, self.config.voices["reader"], 1)
        manifest = self.store.load_manifest(self.export.book_sha256, "reader")
        assert manifest is not None
        self.raw = manifest.to_dict()

    def _assert_invalid(self, raw) -> None:
        with self.assertRaises(ManifestError):
            manifest_from_dict(raw)

    def test_sentence_must_fit_one_part(self) -> None:
        raw = copy.deepcopy(self.raw)
        chapter = raw["chapters"][0]
        self.assertEqual(len(chapter["parts"]), 2)
        chapter["segments"][1][4] = chapter["parts"][0]["duration_ms"] + 50
        self._assert_invalid(raw)

    def test_empty_ranges_and_zero_duration_cues_are_rejected(self) -> None:
        raw = copy.deepcopy(self.raw)
        raw["chapters"][0]["segments"][0][1] = raw["chapters"][0]["segments"][0][2]
        self._assert_invalid(raw)
        raw = copy.deepcopy(self.raw)
        raw["chapters"][0]["segments"][0][4] = raw["chapters"][0]["segments"][0][3]
        self._assert_invalid(raw)

    def test_part_names_are_flat_and_globally_unique(self) -> None:
        self.assertTrue(valid_audio_name("voice-0001.opus"))
        self.assertFalse(valid_audio_name("../voice.opus"))
        self.assertFalse(valid_audio_name("voice."))
        raw = copy.deepcopy(self.raw)
        raw["chapters"][1]["parts"][0]["audio"] = raw["chapters"][0]["parts"][0]["audio"]
        self._assert_invalid(raw)
        raw = copy.deepcopy(self.raw)
        raw["chapters"][0]["parts"][0]["audio"] = "../escape.opus"
        self._assert_invalid(raw)

    def test_parts_must_cover_positive_duration(self) -> None:
        raw = copy.deepcopy(self.raw)
        raw["chapters"][0]["parts"] = []
        self._assert_invalid(raw)
        raw = copy.deepcopy(self.raw)
        raw["chapters"][0]["parts"][0]["t0"] = 1
        self._assert_invalid(raw)

    def test_words_must_be_inside_a_sentence(self) -> None:
        raw = copy.deepcopy(self.raw)
        raw["chapters"][0]["words"] = [[0, 0, 500, 0, 10]]
        self._assert_invalid(raw)

    def test_voice_and_digest_constraints(self) -> None:
        raw = copy.deepcopy(self.raw)
        raw["voice"]["speed"] = 0
        self._assert_invalid(raw)
        raw = copy.deepcopy(self.raw)
        raw["chapters"][0]["parts"][0]["sha256"] = "ABC"
        self._assert_invalid(raw)
        raw = copy.deepcopy(self.raw)
        raw["chapters"][0]["block_hashes"][0] = "not-a-hash"
        self._assert_invalid(raw)


if __name__ == "__main__":
    unittest.main()
