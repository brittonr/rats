"""Standard-library HTTP service for Folio audio packs.

Only the endpoints in the Folio listen plan exist. In particular there is no
EPUB/audio upload, no directory listing, and no path taken from a request is
used before it is matched against a server-side allow-list and a manifest.
"""

from __future__ import annotations

import json
import re
import traceback
from dataclasses import dataclass
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
from typing import Callable
from urllib.parse import unquote, urlsplit

from . import __version__
from .catalog import voice_catalogue
from .config import Config
from .exporter import ExportManager
from .ids import valid_audio_name, valid_sha256, valid_voice_id
from .library import BookNotFound, BookLibrary, LibraryError
from .manifest import Manifest, ManifestError
from .queue import EnqueueResult, SynthesisQueue
from .store import AudioStore, StoreError
from .synth import SynthesisEngine


class RangeError(ValueError):
    pass


def parse_range(value: str | None, size: int) -> tuple[int, int] | None:
    """Parse one RFC 7233 bytes range; return inclusive offsets or None."""
    if value is None:
        return None
    if not value.startswith("bytes="):
        raise RangeError("unsupported range unit")
    specification = value[6:].strip()
    if not specification or "," in specification:
        raise RangeError("exactly one byte range is supported")
    if "-" not in specification:
        raise RangeError("malformed byte range")
    start_text, end_text = specification.split("-", 1)
    if not start_text:
        if not end_text.isdigit():
            raise RangeError("malformed suffix range")
        suffix = int(end_text)
        if suffix <= 0 or size <= 0:
            raise RangeError("unsatisfiable suffix range")
        start = max(0, size - suffix)
        end = size - 1
    else:
        if not start_text.isdigit():
            raise RangeError("malformed range start")
        start = int(start_text)
        if start >= size:
            raise RangeError("range starts past the end")
        if end_text:
            if not end_text.isdigit():
                raise RangeError("malformed range end")
            end = int(end_text)
            if end < start:
                raise RangeError("range end is before its start")
            end = min(end, size - 1)
        else:
            end = size - 1
    return start, end


@dataclass(frozen=True)
class AudioService:
    config: Config
    store: AudioStore
    library: BookLibrary
    exports: ExportManager
    engine: SynthesisEngine
    queue: SynthesisQueue

    def close(self) -> None:
        self.queue.close()


def build_service(
    config: Config,
    *,
    store: AudioStore | None = None,
    library: BookLibrary | None = None,
    exports: ExportManager | None = None,
    engine: SynthesisEngine | None = None,
    queue: SynthesisQueue | None = None,
) -> AudioService:
    store = store or AudioStore(config.output)
    library = library or BookLibrary(config.library)
    exports = exports or ExportManager(config)
    engine = engine or SynthesisEngine(config, store, exports)
    queue = queue or SynthesisQueue(config, store, library, exports, engine)
    return AudioService(
        config=config,
        store=store,
        library=library,
        exports=exports,
        engine=engine,
        queue=queue,
    )


def _safe_segments(path: str) -> list[str] | None:
    try:
        raw = urlsplit(path).path
    except ValueError:
        return None
    pieces = [piece for piece in raw.split("/") if piece]
    decoded: list[str] = []
    for piece in pieces:
        value = unquote(piece)
        if (
            not value
            or value in {".", ".."}
            or "/" in value
            or "\\" in value
            or "\x00" in value
        ):
            return None
        decoded.append(value)
    return decoded


class _Handler(BaseHTTPRequestHandler):
    protocol_version = "HTTP/1.1"
    server_version = f"folio-tts/{__version__}"
    service: AudioService

    def log_message(self, format: str, *args: object) -> None:
        # Keep operational logs to failures; request lines are not needed.
        if args and str(args[0]).startswith(("4", "5")):
            super().log_message(format, *args)

    def _send_json(
        self,
        status: int,
        payload: dict[str, object],
        *,
        headers: dict[str, str] | None = None,
        head: bool = False,
    ) -> None:
        body = (json.dumps(payload, ensure_ascii=False, separators=(",", ":")) + "\n").encode("utf-8")
        self.send_response(status)
        self.send_header("Content-Type", "application/json; charset=utf-8")
        self.send_header("Content-Length", str(len(body)))
        self.send_header("Cache-Control", "no-store")
        self.send_header("X-Content-Type-Options", "nosniff")
        for key, value in (headers or {}).items():
            self.send_header(key, value)
        self.end_headers()
        if not head:
            try:
                self.wfile.write(body)
            except (BrokenPipeError, ConnectionResetError):
                pass

    def _error(self, status: int, code: str, message: str, *, head: bool = False) -> None:
        self._send_json(status, {"error": code, "message": message}, head=head)

    def _resolve_book(self, sha: str) -> Path | None:
        if not valid_sha256(sha):
            self._error(404, "unknown_book", "unknown book")
            return None
        try:
            return self.service.library.resolve(sha)
        except BookNotFound:
            self._error(404, "unknown_book", "unknown book")
        except LibraryError:
            self._error(500, "library_error", "the book library is unavailable")
        return None

    def do_GET(self) -> None:  # noqa: N802 - stdlib dispatch name
        self._dispatch(head=False)

    def do_HEAD(self) -> None:  # noqa: N802 - stdlib dispatch name
        self._dispatch(head=True)

    def do_POST(self) -> None:  # noqa: N802 - stdlib dispatch name
        self._dispatch_post()

    def do_PUT(self) -> None:  # noqa: N802 - stdlib dispatch name
        self.close_connection = True
        self._error(405, "method_not_allowed", "uploads are not accepted", head=False)

    def do_PATCH(self) -> None:  # noqa: N802 - stdlib dispatch name
        self.close_connection = True
        self._error(405, "method_not_allowed", "uploads are not accepted", head=False)

    def do_DELETE(self) -> None:  # noqa: N802 - stdlib dispatch name
        self.close_connection = True
        self._error(405, "method_not_allowed", "deletes are not accepted", head=False)

    def _dispatch(self, *, head: bool) -> None:
        try:
            segments = _safe_segments(self.path)
            if segments is None:
                self._error(404, "not_found", "not found", head=head)
                return
            if segments == ["folio", "audio"]:
                self._send_json(
                    200,
                    {"ok": True, "service": "folio-tts", "version": 1},
                    head=head,
                )
                return
            if len(segments) == 4 and segments[:2] == ["folio", "audio"] and segments[3] == "voices":
                self._voices(segments[2], head=head)
                return
            if len(segments) == 5 and segments[:2] == ["folio", "audio"] and segments[4] == "manifest.json":
                self._manifest(segments[2], segments[3], head=head)
                return
            if len(segments) == 5 and segments[:2] == ["folio", "audio"]:
                self._part(segments[2], segments[3], segments[4], head=head)
                return
            self._error(404, "not_found", "not found", head=head)
        except (BrokenPipeError, ConnectionResetError):
            return
        except Exception:  # noqa: BLE001 - never leak a traceback to the app
            traceback.print_exc()
            try:
                self._error(500, "internal_error", "internal error", head=head)
            except (BrokenPipeError, ConnectionResetError):
                pass

    def _voices(self, sha: str, *, head: bool) -> None:
        if self._resolve_book(sha) is None:
            return
        try:
            voices = voice_catalogue(
                sha,
                config=self.service.config,
                store=self.service.store,
                active=self.service.queue.active_state,
            )
        except StoreError as error:
            self._error(500, "store_error", str(error)[:200], head=head)
            return
        self._send_json(200, {"voices": voices}, head=head)

    def _manifest(self, sha: str, voice: str, *, head: bool) -> None:
        if self._resolve_book(sha) is None:
            return
        if not valid_voice_id(voice):
            self._error(404, "unknown_voice", "unknown voice", head=head)
            return
        try:
            path = self.service.store.manifest_path(sha, voice)
        except StoreError:
            self._error(404, "unknown_voice", "unknown voice", head=head)
            return
        if not path.is_file():
            self._error(404, "manifest_unavailable", "no manifest yet", head=head)
            return
        try:
            self.service.store.load_manifest(sha, voice)
            body = path.read_bytes()
        except (ManifestError, StoreError) as error:
            self._error(500, "invalid_manifest", str(error)[:200], head=head)
            return
        except OSError:
            self._error(500, "store_error", "cannot read manifest", head=head)
            return
        self.send_response(200)
        self.send_header("Content-Type", "application/json; charset=utf-8")
        self.send_header("Content-Length", str(len(body)))
        self.send_header("Cache-Control", "no-cache")
        self.send_header("X-Content-Type-Options", "nosniff")
        self.end_headers()
        if not head:
            try:
                self.wfile.write(body)
            except (BrokenPipeError, ConnectionResetError):
                pass

    def _part(self, sha: str, voice: str, audio: str, *, head: bool) -> None:
        if self._resolve_book(sha) is None:
            return
        if not valid_voice_id(voice):
            self._error(404, "unknown_voice", "unknown voice", head=head)
            return
        if not valid_audio_name(audio):
            self._error(404, "not_found", "not found", head=head)
            return
        try:
            manifest = self.service.store.load_manifest(sha, voice)
        except (ManifestError, StoreError) as error:
            self._error(500, "invalid_manifest", str(error)[:200], head=head)
            return
        if manifest is None:
            self._error(404, "manifest_unavailable", "no manifest yet", head=head)
            return
        part = _part_by_name(manifest, audio)
        if part is None:
            self._error(404, "not_found", "not found", head=head)
            return
        path = self.service.store.voice_dir(sha, voice) / audio
        if not path.is_file():
            self._error(500, "missing_part", "the manifest references a missing part", head=head)
            return
        try:
            size = path.stat().st_size
        except OSError:
            self._error(500, "store_error", "cannot stat the audio part", head=head)
            return
        if size != part.size:
            self._error(500, "part_size_mismatch", "the audio part is incomplete", head=head)
            return
        range_header = self.headers.get("Range")
        try:
            requested = parse_range(range_header, size)
        except RangeError:
            self.send_response(416)
            self.send_header("Content-Range", f"bytes */{size}")
            self.send_header("Content-Length", "0")
            self.end_headers()
            return
        start, end = requested if requested is not None else (0, size - 1)
        length = end - start + 1
        status = 206 if requested is not None else 200
        self.send_response(status)
        self.send_header("Content-Type", "audio/ogg")
        self.send_header("Accept-Ranges", "bytes")
        self.send_header("Content-Length", str(length))
        self.send_header("X-Content-Type-Options", "nosniff")
        if requested is not None:
            self.send_header("Content-Range", f"bytes {start}-{end}/{size}")
        self.end_headers()
        if head:
            return
        try:
            with path.open("rb") as handle:
                handle.seek(start)
                remaining = length
                while remaining:
                    chunk = handle.read(min(64 * 1024, remaining))
                    if not chunk:
                        break
                    self.wfile.write(chunk)
                    remaining -= len(chunk)
        except (BrokenPipeError, ConnectionResetError):
            return

    def _dispatch_post(self) -> None:
        try:
            segments = _safe_segments(self.path)
            if segments is None:
                self._error(404, "not_found", "not found")
                return
            if len(segments) == 6 and segments[:2] == ["folio", "audio"] and segments[4] == "chapter":
                self._enqueue(segments[2], segments[3], segments[5])
                return
            self.close_connection = True
            self._error(404, "not_found", "not found")
        except (BrokenPipeError, ConnectionResetError):
            return
        except Exception:  # noqa: BLE001
            traceback.print_exc()
            try:
                self._error(500, "internal_error", "internal error")
            except (BrokenPipeError, ConnectionResetError):
                pass

    def _read_body(self) -> bool:
        if self.headers.get("Transfer-Encoding"):
            self.close_connection = True
            self._error(411, "length_required", "chunked request bodies are not accepted")
            return False
        length_header = self.headers.get("Content-Length", "0")
        if not length_header.isdigit():
            self._error(400, "bad_request", "invalid Content-Length")
            return False
        length = int(length_header)
        maximum = self.service.config.server.max_body_bytes
        if length > maximum:
            self.close_connection = True
            self._error(413, "body_too_large", "request body is too large")
            return False
        if length:
            remaining = length
            while remaining:
                chunk = self.rfile.read(min(4096, remaining))
                if not chunk:
                    self._error(400, "bad_request", "request body ended early")
                    return False
                remaining -= len(chunk)
        return True

    def _enqueue(self, sha: str, voice: str, chapter_text: str) -> None:
        if not self._read_body():
            return
        if not re.fullmatch(r"[0-9]{1,9}", chapter_text):
            self._error(404, "unknown_chapter", "unknown chapter")
            return
        chapter = int(chapter_text)
        if not valid_sha256(sha):
            self._error(404, "unknown_book", "unknown book")
            return
        if not valid_voice_id(voice):
            self._error(404, "unknown_voice", "unknown voice")
            return
        try:
            self.service.library.resolve(sha)
        except BookNotFound:
            self._error(404, "unknown_book", "unknown book")
            return
        except LibraryError:
            self._error(500, "library_error", "the book library is unavailable")
            return
        result: EnqueueResult = self.service.queue.enqueue(sha, voice, chapter)
        self._send_json(result.status_code, result.body, headers=result.headers)


def _part_by_name(manifest: Manifest, audio: str):
    for chapter in manifest.chapters:
        for part in chapter.parts:
            if part.audio == audio:
                return part
    return None


def create_http_server(
    service: AudioService,
    *,
    bind: str,
    port: int,
    handler: Callable[..., BaseHTTPRequestHandler] | None = None,
) -> ThreadingHTTPServer:
    handler_class = handler or _Handler

    class BoundHandler(handler_class):  # type: ignore[misc,valid-type]
        pass

    BoundHandler.service = service
    server = ThreadingHTTPServer((bind, port), BoundHandler)
    server.daemon_threads = True
    return server
