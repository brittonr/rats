from __future__ import annotations

import shutil
import tempfile
import unittest
from dataclasses import replace
from pathlib import Path

from folio_tts.catalog import voice_catalogue
from folio_tts.config import LibraryConfig
from folio_tts.library import BookLibrary
from folio_tts.queue import SynthesisQueue
from folio_tts.store import AudioStore
from folio_tts.synth import SynthesisEngine

from .helpers import FakeBackend, FakeEncoder, FixedExports, make_config, make_export, write_epub


class QueueTests(unittest.TestCase):
    def setUp(self) -> None:
        self.tmp = Path(tempfile.mkdtemp(prefix="folio-queue-"))
        self.addCleanup(shutil.rmtree, self.tmp, True)
        self.books = self.tmp / "books"
        self.epub = write_epub(self.books)
        self.export = make_export(
            self.epub,
            [
                [("alpha", 0), ("bravo", 0)],
                [("charlie", 0), ("delta", 0)],
            ],
        )
        self.config = make_config(
            self.tmp,
            target_part_ms=1000,
            roots=(self.books,),
            max_pending=1,
            retry_cooldown_ms=60_000,
        )
        self.store = AudioStore(self.config.output)
        self.library = BookLibrary(LibraryConfig(roots=(self.books,)))
        self.exports = FixedExports(self.export)

    def _queue(self, backend: FakeBackend, generation: str = "aaaaaaaaaaaa") -> SynthesisQueue:
        engine = SynthesisEngine(
            self.config,
            self.store,
            self.exports,
            encoder=FakeEncoder(),
            backend_factory=lambda voice: backend,
            generation_factory=lambda: generation,
        )
        queue = SynthesisQueue(self.config, self.store, self.library, self.exports, engine)
        self.addCleanup(queue.close)
        queue.start()
        return queue

    def test_missing_book_voice_and_chapter(self) -> None:
        queue = self._queue(FakeBackend())
        result = queue.enqueue("0" * 64, "reader", 0)
        self.assertEqual(result.status_code, 404)
        self.assertEqual(result.body["error"], "unknown_book")
        result = queue.enqueue(self.export.book_sha256, "no-such-voice", 0)
        self.assertEqual(result.status_code, 404)
        self.assertEqual(result.body["error"], "unknown_voice")
        result = queue.enqueue(self.export.book_sha256, "reader", 99)
        self.assertEqual(result.status_code, 404)
        self.assertEqual(result.body["error"], "unknown_chapter")

    def test_bounded_queue_and_idempotent_completion(self) -> None:
        backend = FakeBackend(sleep_s=0.15)
        queue = self._queue(backend)
        first = queue.enqueue(self.export.book_sha256, "reader", 0)
        self.assertEqual(first.status_code, 202)
        second = queue.enqueue(self.export.book_sha256, "reader", 1)
        self.assertEqual(second.status_code, 429)
        self.assertEqual(second.body["error"], "queue_full")
        self.assertTrue(queue.wait_idle(timeout=5))
        manifest = self.store.load_manifest(self.export.book_sha256, "reader")
        assert manifest is not None
        self.assertEqual([chapter.spine for chapter in manifest.chapters], [0])
        again = queue.enqueue(self.export.book_sha256, "reader", 0)
        self.assertEqual(again.status_code, 200)
        self.assertEqual(again.body["status"], "ready")
        third = queue.enqueue(self.export.book_sha256, "reader", 1)
        self.assertEqual(third.status_code, 202)
        self.assertTrue(queue.wait_idle(timeout=5))
        manifest = self.store.load_manifest(self.export.book_sha256, "reader")
        assert manifest is not None
        self.assertEqual([chapter.spine for chapter in manifest.chapters], [0, 1])

    def test_duplicate_in_flight_is_accepted_idempotently(self) -> None:
        queue = self._queue(FakeBackend(sleep_s=0.2))
        first = queue.enqueue(self.export.book_sha256, "reader", 0)
        duplicate = queue.enqueue(self.export.book_sha256, "reader", 0)
        self.assertEqual(first.status_code, 202)
        self.assertEqual(duplicate.status_code, 202)
        self.assertTrue(duplicate.body["duplicate"])
        self.assertTrue(queue.wait_idle(timeout=5))

    def test_failure_is_reported_separately_from_missing_book(self) -> None:
        backend = FakeBackend(
            durations_ms={"alpha": 600, "bravo": 600, "charlie": 600, "delta": 600},
            fail_text="delta",
        )
        queue = self._queue(backend)
        first = queue.enqueue(self.export.book_sha256, "reader", 0)
        self.assertEqual(first.status_code, 202)
        self.assertTrue(queue.wait_idle(timeout=5))
        failing = queue.enqueue(self.export.book_sha256, "reader", 1)
        self.assertEqual(failing.status_code, 202)
        self.assertTrue(queue.wait_idle(timeout=5))
        retry = queue.enqueue(self.export.book_sha256, "reader", 1)
        self.assertEqual(retry.status_code, 502)
        self.assertEqual(retry.body["error"], "synthesis_failed")
        manifest = self.store.load_manifest(self.export.book_sha256, "reader")
        assert manifest is not None
        self.assertEqual([chapter.spine for chapter in manifest.chapters], [0])

    def test_batch_only_voice_is_discoverable_only_after_publication(self) -> None:
        voice = replace(self.config.voices["reader"], lazy=False)
        self.config = replace(self.config, voices={voice.id: voice})
        queue = self._queue(FakeBackend())
        sha = self.export.book_sha256

        def catalogue():
            return voice_catalogue(sha, config=self.config, store=self.store, active=queue.active_state)

        denied = queue.enqueue(sha, voice.id, 0)
        self.assertEqual((denied.status_code, denied.body["error"]), (409, "batch_only"))
        self.assertEqual(catalogue(), [])
        queue.engine.synthesize_chapter(self.export, voice, 0)
        self.assertEqual(queue.enqueue(sha, voice.id, 0).status_code, 200)
        self.assertEqual(catalogue()[0]["status"], "partial")
        self.assertEqual(queue.enqueue(sha, voice.id, 1).status_code, 409)

    def test_narration_voice_is_not_queued(self) -> None:
        from folio_tts.store import VoiceMeta

        self.store.write_voice_meta(
            self.export.book_sha256,
            VoiceMeta(id="narrated", label="Narrated", kind="narration"),
        )
        queue = self._queue(FakeBackend())
        result = queue.enqueue(self.export.book_sha256, "narrated", 0)
        self.assertEqual(result.status_code, 409)
        self.assertEqual(result.body["error"], "narration_voice")


if __name__ == "__main__":
    unittest.main()
