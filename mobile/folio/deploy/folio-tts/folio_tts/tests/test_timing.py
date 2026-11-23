from __future__ import annotations

import shutil
import tempfile
import unittest
from pathlib import Path

from folio_tts.manifest import load_manifest_file
from folio_tts.fsutil import sha256_file
from folio_tts.store import AudioStore
from folio_tts.synth import SynthesisEngine

from .helpers import FakeBackend, FakeEncoder, FixedExports, make_config, make_export, write_epub


class TimingTests(unittest.TestCase):
    def setUp(self) -> None:
        self.tmp = Path(tempfile.mkdtemp(prefix="folio-timing-"))
        self.addCleanup(shutil.rmtree, self.tmp, True)

    def _setup(self, chapters, *, target_part_ms=1000, durations=None):
        epub = write_epub(self.tmp / "books")
        export = make_export(epub, chapters)
        config = make_config(self.tmp, target_part_ms=target_part_ms)
        store = AudioStore(config.output)
        backend = FakeBackend(durations_ms=durations)
        encoder = FakeEncoder()
        generations = iter(["aaaaaaaaaaaa", "bbbbbbbbbbbb", "cccccccccccc"])
        engine = SynthesisEngine(
            config,
            store,
            FixedExports(export),
            encoder=encoder,
            backend_factory=lambda voice: backend,
            generation_factory=lambda: next(generations),
        )
        return config, store, export, engine, encoder, backend

    def test_pauses_and_sentence_times_come_from_samples(self) -> None:
        config, store, export, engine, _encoder, _backend = self._setup(
            [[("alpha", 250), ("bravo", 0)]],
            target_part_ms=5000,
            durations={"alpha": 500, "bravo": 500},
        )
        entry = engine.synthesize_chapter(export, config.voices["reader"], 0)
        self.assertEqual(entry.duration_ms, 1250)
        self.assertEqual(
            list(entry.segments),
            [
                (0, 0, 5, 0, 500),
                (0, 6, 11, 750, 1250),
            ],
        )
        self.assertEqual(len(entry.parts), 1)
        part = entry.parts[0]
        self.assertEqual((part.t0, part.duration_ms), (0, 1250))
        manifest = store.load_manifest(export.book_sha256, "reader")
        assert manifest is not None
        self.assertEqual(manifest.chapters[0].duration_ms, 1250)
        published = store.voice_dir(export.book_sha256, "reader") / part.audio
        self.assertEqual(sha256_file(published), part.sha256)
        self.assertEqual(published.stat().st_size, part.size)

    def test_parts_are_cut_between_sentences_and_never_mid_cue(self) -> None:
        config, store, export, engine, encoder, _backend = self._setup(
            [[("alpha", 0), ("bravo", 0), ("charlie", 0)]],
            target_part_ms=1000,
            durations={"alpha": 600, "bravo": 600, "charlie": 600},
        )
        entry = engine.synthesize_chapter(export, config.voices["reader"], 0)
        self.assertEqual(entry.duration_ms, 1800)
        self.assertEqual([(part.t0, part.duration_ms) for part in entry.parts], [(0, 1200), (1200, 600)])
        self.assertEqual(encoder.calls, 2)
        for part in entry.parts:
            self.assertGreater(part.duration_ms, 0)
            self.assertEqual((entry.parts[0].t0), 0)
        first = [cue for cue in entry.segments if cue[3] < entry.parts[0].duration_ms]
        second = [cue for cue in entry.segments if cue[3] >= entry.parts[0].duration_ms]
        self.assertEqual([cue[3:5] for cue in first], [(0, 600), (600, 1200)])
        self.assertEqual([cue[3:5] for cue in second], [(1200, 1800)])
        for part in entry.parts:
            for cue in entry.segments:
                if part.t0 <= cue[3] < part.t0 + part.duration_ms:
                    self.assertLessEqual(cue[4], part.t0 + part.duration_ms)

    def test_idempotent_then_force_uses_a_new_generation(self) -> None:
        config, store, export, engine, encoder, _backend = self._setup(
            [[("alpha", 0), ("bravo", 0)]],
            target_part_ms=5000,
            durations={"alpha": 500, "bravo": 500},
        )
        voice = config.voices["reader"]
        first = engine.synthesize_chapter(export, voice, 0)
        manifest_path = store.manifest_path(export.book_sha256, "reader")
        before = manifest_path.read_bytes()
        calls = encoder.calls
        second = engine.synthesize_chapter(export, voice, 0)
        self.assertEqual(first, second)
        self.assertEqual(encoder.calls, calls)
        self.assertEqual(manifest_path.read_bytes(), before)
        forced = engine.synthesize_chapter(export, voice, 0, force=True)
        self.assertNotEqual(first.parts[0].audio, forced.parts[0].audio)
        self.assertTrue((store.voice_dir(export.book_sha256, "reader") / first.parts[0].audio).is_file())
        manifest = store.load_manifest(export.book_sha256, "reader")
        assert manifest is not None
        self.assertEqual(manifest.chapter(0).parts[0].audio, forced.parts[0].audio)

    def test_manifest_round_trip_matches_engine_validation(self) -> None:
        config, store, export, engine, _encoder, _backend = self._setup(
            [[("alpha", 100), ("bravo", 0)]],
            target_part_ms=5000,
            durations={"alpha": 300, "bravo": 300},
        )
        engine.synthesize_chapter(export, config.voices["reader"], 0)
        path = store.manifest_path(export.book_sha256, "reader")
        manifest = load_manifest_file(path, expected_sha=export.book_sha256, expected_voice="reader")
        self.assertEqual(manifest.voice.kind, "tts")
        self.assertEqual(manifest.voice.licence, "CC0-1.0")
        self.assertEqual(manifest.chapters[0].segments[0][3:5], (0, 300))
        self.assertEqual(manifest.chapters[0].segments[1][3:5], (400, 700))


if __name__ == "__main__":
    unittest.main()
