"""Bounded lazy per-book synthesis queue used by the HTTP service."""

from __future__ import annotations

import queue
import sys
import threading
import time
from dataclasses import dataclass

from .config import Config
from .exporter import ExportError, ExportManager
from .library import BookLibrary, BookNotFound, LibraryError
from .manifest import ManifestError
from .store import AudioStore, StoreError
from .synth import SynthesisEngine, SynthesisError


@dataclass(frozen=True)
class EnqueueResult:
    status_code: int
    body: dict[str, object]
    headers: dict[str, str] | None = None


@dataclass
class Job:
    sha: str
    voice: str
    chapter: int
    state: str = "queued"
    error: str = ""


class SynthesisQueue:
    def __init__(
        self,
        config: Config,
        store: AudioStore,
        library: BookLibrary,
        exports: ExportManager,
        engine: SynthesisEngine,
        *,
        clock=time.time,
    ):
        self.config = config
        self.store = store
        self.library = library
        self.exports = exports
        self.engine = engine
        self._clock = clock
        self._lock = threading.Lock()
        self._jobs: dict[tuple[str, str, int], Job] = {}
        self._pending_per_voice: dict[tuple[str, str], int] = {}
        self._work: queue.Queue[Job | None] = queue.Queue()
        self._threads: list[threading.Thread] = []
        self._started = False
        self._stopped = False

    def start(self) -> None:
        with self._lock:
            if self._started:
                return
            self._started = True
            for index in range(self.config.queue.workers):
                thread = threading.Thread(
                    target=self._worker,
                    name=f"folio-tts-worker-{index}",
                    daemon=True,
                )
                thread.start()
                self._threads.append(thread)

    def close(self) -> None:
        with self._lock:
            if self._stopped:
                return
            self._stopped = True
            for _ in self._threads:
                self._work.put(None)
        for thread in self._threads:
            thread.join(timeout=2.0)
        self._threads.clear()

    def active_state(self, sha: str, voice: str) -> str | None:
        with self._lock:
            states = {
                job.state
                for (job_sha, job_voice, _chapter), job in self._jobs.items()
                if job_sha == sha and job_voice == voice
            }
        if "running" in states:
            return "running"
        if "queued" in states:
            return "queued"
        return None

    def _fail(self, sha: str, voice: str, chapter: int, message: str) -> None:
        try:
            self.store.write_last_error(sha, voice, chapter, message)
        except Exception:  # noqa: BLE001 - status is best effort
            pass

    def enqueue(self, sha: str, voice: str, chapter: int) -> EnqueueResult:
        config_voice = self.config.voice(voice)
        try:
            meta = self.store.load_voice_meta(sha, voice)
        except StoreError as error:
            return EnqueueResult(500, {"error": "store_error", "message": str(error)[:200]})
        if config_voice is None and meta is None:
            return EnqueueResult(404, {"error": "unknown_voice", "message": "unknown voice"})
        kind = config_voice.kind if config_voice is not None else (meta.kind if meta else "tts")
        if kind == "narration":
            return EnqueueResult(
                409,
                {"error": "narration_voice", "message": "narration voices are imported, not queued"},
            )
        if config_voice is None:
            return EnqueueResult(
                409,
                {"error": "voice_not_configured", "message": "voice has no synthesis backend"},
            )
        try:
            book_path = self.library.resolve(sha)
        except BookNotFound:
            return EnqueueResult(404, {"error": "unknown_book", "message": "unknown book"})
        except LibraryError as error:
            return EnqueueResult(500, {"error": "library_error", "message": str(error)[:200]})
        try:
            manifest = self.store.load_manifest(sha, voice)
        except (ManifestError, StoreError) as error:
            return EnqueueResult(500, {"error": "invalid_manifest", "message": str(error)[:200]})
        if manifest is not None:
            if manifest.voice.kind == "narration":
                return EnqueueResult(
                    409,
                    {"error": "narration_voice", "message": "narration voices are imported, not queued"},
                )
            complete = manifest.chapter(chapter)
            if complete is not None and complete.complete:
                return EnqueueResult(200, {"status": "ready", "chapter": chapter})
        if not config_voice.lazy:
            return EnqueueResult(
                409, {"error": "batch_only", "message": "generate this voice offline with folio-tts synth"},
            )
        try:
            book_meta = self.store.load_book_meta(sha)
        except StoreError as error:
            return EnqueueResult(500, {"error": "store_error", "message": str(error)[:200]})
        try:
            export = self.exports.get(book_path)
        except ExportError as error:
            self._fail(sha, voice, chapter, str(error))
            return EnqueueResult(
                502,
                {"error": "book_unavailable", "message": "the book exporter failed", "detail": str(error)[:200]},
            )
        try:
            export.chapter(chapter)
        except ExportError:
            return EnqueueResult(404, {"error": "unknown_chapter", "message": "unknown chapter"})
        if book_meta is None:
            try:
                self.engine.ensure_book_meta(export)
            except (StoreError, OSError) as error:
                return EnqueueResult(500, {"error": "store_error", "message": str(error)[:200]})
        key = (sha, voice, chapter)
        with self._lock:
            existing = self._jobs.get(key)
            if existing is not None:
                return EnqueueResult(
                    202,
                    {"status": existing.state, "chapter": chapter, "duplicate": True},
                )
            last_error = self.store.load_last_error(sha, voice)
            if (
                last_error is not None
                and last_error.chapter == chapter
                and self.config.queue.retry_cooldown_ms > 0
                and (self._clock() - last_error.at_s) * 1000 < self.config.queue.retry_cooldown_ms
            ):
                return EnqueueResult(
                    502,
                    {
                        "error": "synthesis_failed",
                        "message": last_error.message,
                        "chapter": chapter,
                    },
                    {"Retry-After": "5"},
                )
            count = self._pending_per_voice.get((sha, voice), 0)
            if count >= self.config.queue.max_pending_per_voice:
                return EnqueueResult(
                    429,
                    {"error": "queue_full", "message": "too many chapters are queued for this voice"},
                    {"Retry-After": "2"},
                )
            job = Job(sha=sha, voice=voice, chapter=chapter)
            self._jobs[key] = job
            self._pending_per_voice[(sha, voice)] = count + 1
        if last_error is not None and last_error.chapter == chapter:
            try:
                self.store.clear_last_error(sha, voice)
            except OSError:
                pass
        self._work.put(job)
        return EnqueueResult(202, {"status": "queued", "chapter": chapter})

    def _worker(self) -> None:
        while True:
            job = self._work.get()
            if job is None:
                self._work.task_done()
                return
            try:
                self._run(job)
            finally:
                self._work.task_done()

    def _run(self, job: Job) -> None:
        key = (job.sha, job.voice, job.chapter)
        with self._lock:
            current = self._jobs.get(key)
            if current is None or current.state != "queued":
                return
            current.state = "running"
        try:
            book_path = self.library.resolve(job.sha)
            export = self.exports.get(book_path)
            voice = self.config.voice(job.voice)
            if voice is None:
                raise SynthesisError("voice no longer has a configured backend")
            self.engine.synthesize_chapter(export, voice, job.chapter)
        except (BookNotFound, ExportError, SynthesisError, ManifestError, StoreError, OSError) as error:
            message = str(error) or error.__class__.__name__
            self._fail(job.sha, job.voice, job.chapter, message)
            print(f"folio-tts: synthesis failed for {job.sha[:12]}/{job.voice}/{job.chapter}: {message}", file=sys.stderr)
        except Exception as error:  # noqa: BLE001 - keep the worker alive
            message = f"{error.__class__.__name__}: {error}"
            self._fail(job.sha, job.voice, job.chapter, message)
            print(f"folio-tts: synthesis crashed for {job.sha[:12]}/{job.voice}/{job.chapter}: {message}", file=sys.stderr)
        finally:
            with self._lock:
                self._jobs.pop(key, None)
                remaining = self._pending_per_voice.get((job.sha, job.voice), 1) - 1
                if remaining > 0:
                    self._pending_per_voice[(job.sha, job.voice)] = remaining
                else:
                    self._pending_per_voice.pop((job.sha, job.voice), None)

    def wait_idle(self, timeout: float = 10.0) -> bool:
        deadline = time.monotonic() + timeout
        while time.monotonic() < deadline:
            with self._lock:
                if not self._jobs:
                    return True
            time.sleep(0.01)
        return False
