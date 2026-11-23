from __future__ import annotations

import http.client
import json
import shutil
import tempfile
import threading
import unittest
from pathlib import Path

from folio_tts.config import LibraryConfig
from folio_tts.library import BookLibrary
from folio_tts.queue import EnqueueResult
from folio_tts.server import AudioService, create_http_server
from folio_tts.store import AudioStore
from folio_tts.synth import SynthesisEngine

from .helpers import (
    FakeBackend,
    FakeEncoder,
    FixedExports,
    StubQueue,
    make_config,
    make_export,
    write_epub,
)


class ServerTests(unittest.TestCase):
    def setUp(self) -> None:
        self.tmp = Path(tempfile.mkdtemp(prefix="folio-server-"))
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
        self.sha = self.export.book_sha256
        self.config = make_config(
            self.tmp,
            target_part_ms=1000,
            roots=(self.books,),
        )
        self.store = AudioStore(self.config.output)
        self.voice = self.config.voices["reader"]
        self.backend = FakeBackend(durations_ms={"alpha": 600, "bravo": 600, "charlie": 600, "delta": 600})
        engine = SynthesisEngine(
            self.config,
            self.store,
            FixedExports(self.export),
            encoder=FakeEncoder(),
            backend_factory=lambda voice: self.backend,
            generation_factory=lambda: "aaaaaaaaaaaa",
        )
        engine.synthesize_chapter(self.export, self.voice, 0)
        engine.synthesize_chapter(self.export, self.voice, 1)
        self.manifest = self.store.load_manifest(self.sha, "reader")
        assert self.manifest is not None
        self.manifest_bytes = self.store.manifest_path(self.sha, "reader").read_bytes()
        self.part = self.manifest.chapters[0].parts[0]
        self.part_bytes = (self.store.voice_dir(self.sha, "reader") / self.part.audio).read_bytes()
        self.queue = StubQueue()
        self.service = AudioService(
            config=self.config,
            store=self.store,
            library=BookLibrary(LibraryConfig(roots=(self.books,))),
            exports=FixedExports(self.export),
            engine=engine,
            queue=self.queue,
        )
        self.server = create_http_server(self.service, bind="127.0.0.1", port=0)
        self.thread = threading.Thread(target=self.server.serve_forever, daemon=True)
        self.thread.start()
        self.port = self.server.server_address[1]
        self.addCleanup(self._stop)

    def _stop(self) -> None:
        self.server.shutdown()
        self.server.server_close()
        self.thread.join(timeout=2)

    def request(self, method: str, path: str, *, headers=None, body=None):
        connection = http.client.HTTPConnection("127.0.0.1", self.port, timeout=5)
        try:
            connection.request(method, path, body=body, headers=headers or {})
            response = connection.getresponse()
            data = response.read()
            return response.status, dict(response.getheaders()), data
        finally:
            connection.close()

    def test_probe_and_voices(self) -> None:
        status, headers, body = self.request("GET", "/folio/audio")
        self.assertEqual(status, 200)
        self.assertEqual(json.loads(body)["service"], "folio-tts")
        status, _headers, body = self.request("GET", f"/folio/audio/{self.sha}/voices")
        self.assertEqual(status, 200)
        voices = json.loads(body)["voices"]
        self.assertEqual(voices[0]["id"], "reader")
        self.assertEqual(voices[0]["status"], "ready")
        self.assertEqual(voices[0]["licence"], "CC0-1.0")
        self.assertEqual(voices[0]["attribution"], "Test fixture")
        self.assertEqual(voices[0]["kind"], "tts")

    def test_manifest_and_head(self) -> None:
        path = f"/folio/audio/{self.sha}/reader/manifest.json"
        status, headers, body = self.request("GET", path)
        self.assertEqual(status, 200)
        self.assertEqual(headers["Content-Type"], "application/json; charset=utf-8")
        self.assertEqual(body, self.manifest_bytes)
        status, headers, body = self.request("HEAD", path)
        self.assertEqual(status, 200)
        self.assertEqual(int(headers["Content-Length"]), len(self.manifest_bytes))
        self.assertEqual(body, b"")

    def test_part_full_and_range_requests(self) -> None:
        path = f"/folio/audio/{self.sha}/reader/{self.part.audio}"
        status, headers, body = self.request("GET", path)
        self.assertEqual(status, 200)
        self.assertEqual(body, self.part_bytes)
        self.assertEqual(headers["Content-Type"], "audio/ogg")
        self.assertEqual(headers["Accept-Ranges"], "bytes")
        status, headers, body = self.request("GET", path, headers={"Range": "bytes=0-3"})
        self.assertEqual(status, 206)
        self.assertEqual(body, self.part_bytes[:4])
        self.assertEqual(headers["Content-Range"], f"bytes 0-3/{len(self.part_bytes)}")
        self.assertEqual(headers["Content-Length"], "4")
        status, headers, body = self.request("GET", path, headers={"Range": "bytes=-4"})
        self.assertEqual(status, 206)
        self.assertEqual(body, self.part_bytes[-4:])
        status, headers, body = self.request("GET", path, headers={"Range": "bytes=2-"})
        self.assertEqual(status, 206)
        self.assertEqual(body, self.part_bytes[2:])
        status, headers, body = self.request("HEAD", path, headers={"Range": "bytes=1-2"})
        self.assertEqual(status, 206)
        self.assertEqual(body, b"")
        self.assertEqual(headers["Content-Range"], f"bytes 1-2/{len(self.part_bytes)}")

    def test_unsatisfiable_and_multi_ranges(self) -> None:
        path = f"/folio/audio/{self.sha}/reader/{self.part.audio}"
        for header in ("bytes=999999-", "bytes=0-1,3-4", "bytes=abc", "items=0-1"):
            status, headers, body = self.request("GET", path, headers={"Range": header})
            self.assertEqual(status, 416, header)
            self.assertEqual(headers["Content-Range"], f"bytes */{len(self.part_bytes)}")

    def test_traversal_unknown_book_and_unlisted_part(self) -> None:
        status, _headers, body = self.request(
            "GET", f"/folio/audio/{self.sha}/reader/%2e%2e/manifest.json"
        )
        self.assertEqual(status, 404)
        self.assertEqual(json.loads(body)["error"], "not_found")
        status, _headers, body = self.request("GET", "/folio/audio/" + "0" * 64 + "/voices")
        self.assertEqual(status, 404)
        self.assertEqual(json.loads(body)["error"], "unknown_book")
        status, _headers, body = self.request(
            "GET", f"/folio/audio/{self.sha}/reader/not-in-manifest.opus"
        )
        self.assertEqual(status, 404)
        status, _headers, _body = self.request("PUT", f"/folio/audio/{self.sha}/reader/x.opus", body=b"x")
        self.assertEqual(status, 405)

    def test_enqueue_statuses_are_distinct(self) -> None:
        path = f"/folio/audio/{self.sha}/reader/chapter/1"
        status, _headers, body = self.request("POST", path, body=b"")
        self.assertEqual(status, 202)
        self.assertEqual(json.loads(body)["status"], "queued")
        self.queue.responses[(self.sha, "reader", 1)] = EnqueueResult(200, {"status": "ready"})
        status, _headers, body = self.request("POST", path, body=b"")
        self.assertEqual(status, 200)
        self.assertEqual(json.loads(body)["status"], "ready")
        self.queue.responses[(self.sha, "reader", 1)] = EnqueueResult(
            502,
            {"error": "synthesis_failed", "message": "previous failure"},
            {"Retry-After": "5"},
        )
        status, headers, body = self.request("POST", path, body=b"")
        self.assertEqual(status, 502)
        self.assertEqual(headers["Retry-After"], "5")
        self.queue.responses[(self.sha, "reader", 1)] = EnqueueResult(
            429, {"error": "queue_full"}
        )
        status, _headers, _body = self.request("POST", path, body=b"")
        self.assertEqual(status, 429)
        status, _headers, body = self.request(
            "POST", "/folio/audio/" + "0" * 64 + "/reader/chapter/1", body=b""
        )
        self.assertEqual(status, 404)
        self.assertEqual(json.loads(body)["error"], "unknown_book")
        self.queue.responses[(self.sha, "missing", 1)] = EnqueueResult(
            404, {"error": "unknown_voice", "message": "unknown voice"}
        )
        status, _headers, body = self.request(
            "POST", f"/folio/audio/{self.sha}/missing/chapter/1", body=b""
        )
        self.assertEqual(status, 404)
        self.assertEqual(json.loads(body)["error"], "unknown_voice")
        status, _headers, body = self.request(
            "POST", path, headers={"Content-Length": "2048"}, body=b"x" * 2048
        )
        self.assertEqual(status, 413)


if __name__ == "__main__":
    unittest.main()
