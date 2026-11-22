"""Deterministic fixtures: no model, ffmpeg, EPUB parser, or network."""

from __future__ import annotations

import hashlib
import json
import os
import struct
import tempfile
from pathlib import Path

from folio_tts.asr import parse_words
from folio_tts.audio import EncodedTemp
from folio_tts.config import (
    Config,
    EncoderConfig,
    ExporterConfig,
    LibraryConfig,
    NarrationConfig,
    QueueConfig,
    ServerConfig,
    VoiceConfig,
)
from folio_tts.exporter import BookExport, validate_export
from folio_tts.fsutil import sha256_file
from folio_tts.pcm import Pcm
from folio_tts.tokens import TOKEN_RE


def write_epub(directory: Path, name: str = "book.epub", data: bytes = b"PK\x03\x04folio-test-epub") -> Path:
    directory.mkdir(parents=True, exist_ok=True)
    path = directory / name
    path.write_bytes(data)
    return path


def make_config(
    tmp: Path,
    *,
    target_part_ms: int = 1000,
    roots: tuple[Path, ...] = (),
    max_pending: int = 6,
    retry_cooldown_ms: int = 0,
    voice_id: str = "reader",
    kind: str = "tts",
    window_tokens: int = 2000,
    min_sentence_coverage: float = 0.5,
) -> Config:
    voice = VoiceConfig(
        id=voice_id,
        label="Test Reader",
        backend="callable",
        model="TestModel",
        voice="test-voice",
        lang="en",
        speed=1.0,
        licence="CC0-1.0",
        attribution="Test fixture",
        kind=kind,
    )
    return Config(
        path=None,
        library=LibraryConfig(roots=roots),
        output=tmp / "out",
        exporter=ExporterConfig(command=("false",)),
        encoder=EncoderConfig(
            ffmpeg="ffmpeg",
            bitrate="32k",
            bitrate_bps=32000,
            sample_rate=24000,
            channels=1,
            target_part_ms=target_part_ms,
        ),
        server=ServerConfig(bind="127.0.0.1", port=0, max_body_bytes=1024),
        queue=QueueConfig(
            max_pending_per_voice=max_pending,
            workers=1,
            retry_cooldown_ms=retry_cooldown_ms,
        ),
        narration=NarrationConfig(
            min_sentence_coverage=min_sentence_coverage,
            anchor_ngram_min=4,
            anchor_ngram_max=8,
            window_tokens=window_tokens,
            max_anchors=256,
            rare_token_max=3,
            lead_ms=0,
            min_confidence=0.0,
        ),
        voices={voice.id: voice},
    )


def make_export(
    epub: Path,
    chapters: list[list[tuple[str, int]]],
    *,
    title: str = "Fixture Book",
    language: str = "en",
    parser: str = "folio-test/parser-1",
) -> BookExport:
    """One block per chapter; ``(sentence text, after_ms)`` per sentence."""
    chapter_dicts = []
    for spine, sentences in enumerate(chapters):
        block_text = " ".join(text for text, _after in sentences)
        block_hash = hashlib.sha256(block_text.encode("utf-8")).hexdigest()
        offset = 0
        sentence_dicts = []
        for text, after_ms in sentences:
            encoded = text.encode("utf-8")
            sentence_dicts.append(
                {
                    "block": 0,
                    "start": offset,
                    "end": offset + len(encoded),
                    "text": text,
                    "after_ms": after_ms,
                }
            )
            offset += len(encoded) + 1
        chapter_dicts.append(
            {
                "spine": spine,
                "label": f"Chapter {spine + 1}",
                "block_hashes": [block_hash],
                "sentences": sentence_dicts,
            }
        )
    raw = {
        "book_sha256": sha256_file(epub),
        "title": title,
        "language": language,
        "parser": parser,
        "chapter_count": len(chapters),
        "chapters": chapter_dicts,
    }
    return validate_export(raw, book_sha256=sha256_file(epub))


class FakeBackend:
    def __init__(
        self,
        *,
        sample_rate: int = 1000,
        default_ms_per_char: int = 120,
        durations_ms: dict[str, int] | None = None,
        fail_text: str | None = None,
        sleep_s: float = 0.0,
    ):
        self.sample_rate = sample_rate
        self.default_ms_per_char = default_ms_per_char
        self.durations_ms = durations_ms or {}
        self.fail_text = fail_text
        self.sleep_s = sleep_s
        self.calls: list[str] = []

    def synthesize(self, text: str, voice: VoiceConfig) -> Pcm:
        if self.sleep_s:
            import time

            time.sleep(self.sleep_s)
        self.calls.append(text)
        if self.fail_text is not None and text == self.fail_text:
            raise RuntimeError("fixture backend failure")
        duration = self.durations_ms.get(text, max(1, len(text) * self.default_ms_per_char))
        frames = max(1, duration * self.sample_rate // 1000)
        return Pcm(self.sample_rate, b"\x00\x00" * frames)


class FakeEncoder:
    def __init__(self, *, fail_on_call: int | None = None, corrupt_first: bool = False):
        self.fail_on_call = fail_on_call
        self.corrupt_first = corrupt_first
        self.calls = 0
        self.durations: list[int] = []

    def encode_temp(self, pcm: Pcm, directory: Path) -> EncodedTemp:
        self.calls += 1
        if self.fail_on_call is not None and self.calls >= self.fail_on_call:
            raise RuntimeError("fixture encoder failure")
        payload = b"OggS" + hashlib.sha256(pcm.data).digest() + struct.pack("<I", pcm.frames)
        fd, name = tempfile.mkstemp(prefix=".fixture-", suffix=".opus", dir=directory)
        with os.fdopen(fd, "wb") as handle:
            handle.write(payload)
        digest = hashlib.sha256(payload).hexdigest()
        if self.corrupt_first and self.calls == 1:
            digest = "0" * 64
        self.durations.append(pcm.duration_ms)
        return EncodedTemp(Path(name), len(payload), digest, pcm.duration_ms)


class FakeCutter:
    def __init__(self, *, fail_on_call: int | None = None):
        self.fail_on_call = fail_on_call
        self.calls: list[tuple[int, int]] = []

    def cut_temp(self, source: Path, start_ms: int, end_ms: int, directory: Path) -> EncodedTemp:
        self.calls.append((start_ms, end_ms))
        if self.fail_on_call is not None and len(self.calls) >= self.fail_on_call:
            raise RuntimeError("fixture cutter failure")
        payload = (
            b"OggS"
            + hashlib.sha256(f"{start_ms}:{end_ms}".encode()).digest()
            + struct.pack("<II", start_ms, end_ms)
        )
        fd, name = tempfile.mkstemp(prefix=".fixture-cut-", suffix=".opus", dir=directory)
        with os.fdopen(fd, "wb") as handle:
            handle.write(payload)
        return EncodedTemp(Path(name), len(payload), hashlib.sha256(payload).hexdigest(), end_ms - start_ms)


class FixedExports:
    def __init__(self, export: BookExport):
        self.export = export
        self.calls = 0

    def get(self, path: Path, *, spine: int | None = None) -> BookExport:
        self.calls += 1
        return self.export

    def get_path(self, path: Path) -> BookExport:
        return self.get(path)


class StubLibrary:
    def __init__(self, sha: str, path: Path):
        self.sha = sha
        self.path = path

    def resolve(self, sha: str) -> Path:
        from folio_tts.library import BookNotFound

        if sha != self.sha:
            raise BookNotFound("unknown book")
        return self.path


class StubQueue:
    def __init__(self):
        self.states: dict[tuple[str, str], str] = {}
        self.responses: dict[tuple[str, str, int], object] = {}
        self.closed = False

    def active_state(self, sha: str, voice: str) -> str | None:
        return self.states.get((sha, voice))

    def enqueue(self, sha: str, voice: str, chapter: int):
        from folio_tts.queue import EnqueueResult

        response = self.responses.get((sha, voice, chapter))
        if response is not None:
            return response
        return EnqueueResult(202, {"status": "queued", "chapter": chapter})

    def close(self) -> None:
        self.closed = True


def asr_words(
    texts: list[str],
    *,
    start_ms: int = 0,
    word_ms: int = 120,
    gap_ms: int = 40,
) -> list:
    words = []
    cursor = start_ms
    for text in texts:
        for match in TOKEN_RE.finditer(text):
            words.append({"text": match.group(0), "start_ms": cursor, "end_ms": cursor + word_ms})
            cursor += word_ms
        cursor += gap_ms
    return parse_words(words)


def dump_json(path: Path, value: object) -> Path:
    path.write_text(json.dumps(value), encoding="utf-8")
    return path
