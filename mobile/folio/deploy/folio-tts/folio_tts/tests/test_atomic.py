from __future__ import annotations

import shutil
import tempfile
import unittest
from pathlib import Path

from folio_tts.audio import AudioError
from folio_tts.store import AudioStore
from folio_tts.synth import SynthesisEngine

from .helpers import FakeBackend, FakeEncoder, FixedExports, make_config, make_export, write_epub


class AtomicPublicationTests(unittest.TestCase):
    def setUp(self) -> None:
        self.tmp = Path(tempfile.mkdtemp(prefix="folio-atomic-"))
        self.addCleanup(shutil.rmtree, self.tmp, True)
        self.epub = write_epub(self.tmp / "books")
        self.export = make_export(
            self.epub,
            [
                [("alpha", 0), ("bravo", 0)],
                [("charlie", 0), ("delta", 0), ("echo", 0)],
            ],
        )
        self.config = make_config(self.tmp, target_part_ms=1000)
        self.store = AudioStore(self.config.output)
        self.voice = self.config.voices["reader"]
        self.backend = FakeBackend(durations_ms={"alpha": 600, "bravo": 600, "charlie": 600, "delta": 600, "echo": 600})

    def _engine(self, encoder: FakeEncoder, generation: str = "aaaaaaaaaaaa") -> SynthesisEngine:
        return SynthesisEngine(
            self.config,
            self.store,
            FixedExports(self.export),
            encoder=encoder,
            backend_factory=lambda voice: self.backend,
            generation_factory=lambda: generation,
        )

    def test_first_part_remains_playable_when_later_encoding_fails(self) -> None:
        first = self._engine(FakeEncoder())
        entry = first.synthesize_chapter(self.export, self.voice, 0)
        parts_before = {part.audio: (part.sha256, part.size) for part in entry.parts}
        failing = self._engine(FakeEncoder(fail_on_call=2), generation="bbbbbbbbbbbb")
        with self.assertRaises(RuntimeError):
            failing.synthesize_chapter(self.export, self.voice, 1)
        manifest = self.store.load_manifest(self.export.book_sha256, "reader")
        assert manifest is not None
        self.assertEqual(manifest.chapters[0], entry)
        self.assertEqual([chapter.spine for chapter in manifest.chapters], [0, 1])
        prefix = manifest.chapters[1]
        self.assertFalse(prefix.complete)
        self.assertEqual(len(prefix.parts), 1)
        self.assertEqual(len(prefix.segments), 2)
        self.assertEqual(self.store.part_path(self.export.book_sha256, "reader", prefix.parts[0].audio)
                         .stat().st_size, prefix.parts[0].size)
        for audio, (digest, size) in parts_before.items():
            path = self.store.voice_dir(self.export.book_sha256, "reader") / audio
            self.assertEqual(path.stat().st_size, size)
            self.assertEqual(manifest.chapters[0].parts[0].sha256, digest)

    def test_corrupt_encoder_hash_is_never_published(self) -> None:
        engine = self._engine(FakeEncoder(corrupt_first=True))
        with self.assertRaises(AudioError):
            engine.synthesize_chapter(self.export, self.voice, 0)
        self.assertIsNone(self.store.load_manifest(self.export.book_sha256, "reader"))
        manifest_path = self.store.manifest_path(self.export.book_sha256, "reader")
        self.assertFalse(manifest_path.exists())
        voice_dir = self.store.voice_dir(self.export.book_sha256, "reader")
        self.assertEqual(list(voice_dir.glob("c*.opus")), [])

    def test_completed_part_is_only_referenced_after_manifest_replace(self) -> None:
        engine = self._engine(FakeEncoder())
        entry = engine.synthesize_chapter(self.export, self.voice, 0)
        manifest = self.store.load_manifest(self.export.book_sha256, "reader")
        assert manifest is not None
        names = {part.audio for chapter in manifest.chapters for part in chapter.parts}
        self.assertEqual(names, {part.audio for part in entry.parts})
        for part in entry.parts:
            path = self.store.voice_dir(self.export.book_sha256, "reader") / part.audio
            self.assertTrue(path.is_file())

    def test_retry_after_failure_completes_the_chapter(self) -> None:
        failing = self._engine(FakeEncoder(fail_on_call=2), generation="bbbbbbbbbbbb")
        with self.assertRaises(RuntimeError):
            failing.synthesize_chapter(self.export, self.voice, 1)
        prefix = self.store.load_manifest(self.export.book_sha256, "reader")
        assert prefix is not None
        self.assertFalse(prefix.chapters[0].complete)
        working = self._engine(FakeEncoder(), generation="cccccccccccc")
        entry = working.synthesize_chapter(self.export, self.voice, 1)
        self.assertTrue(entry.complete)
        manifest = self.store.load_manifest(self.export.book_sha256, "reader")
        assert manifest is not None
        self.assertEqual([chapter.spine for chapter in manifest.chapters], [1])
        self.assertEqual({part.audio for part in entry.parts}, {part.audio for part in manifest.chapters[0].parts})


if __name__ == "__main__":
    unittest.main()
