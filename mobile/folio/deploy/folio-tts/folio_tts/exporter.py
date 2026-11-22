"""Client for the engine's ``folio-audio export EPUB [SPINE]`` contract.

The EPUB parser lives in the Rust engine so the Python pack service has no
second EPUB implementation and cannot drift from the reader's block hashes.
This module only validates the JSON and never uploads or copies EPUB bytes.
"""

from __future__ import annotations

import json
import subprocess
import threading
from dataclasses import dataclass
from pathlib import Path
from typing import Any

from .config import Config, ExporterConfig
from .fsutil import sha256_file
from .ids import valid_sha256


class ExportError(RuntimeError):
    pass


def _require(value: Any, kind: type | tuple[type, ...], where: str) -> Any:
    if not isinstance(value, kind) or (isinstance(value, bool) and kind is not bool):
        raise ExportError(f"{where} has the wrong type")
    return value


def _integer(value: Any, where: str, *, minimum: int, maximum: int) -> int:
    if not isinstance(value, int) or isinstance(value, bool):
        raise ExportError(f"{where} must be an integer")
    if value < minimum or value > maximum:
        raise ExportError(f"{where} must be between {minimum} and {maximum}")
    return value


@dataclass(frozen=True)
class Sentence:
    block: int
    start: int
    end: int
    text: str
    after_ms: int

    @property
    def byte_length(self) -> int:
        return len(self.text.encode("utf-8"))


@dataclass(frozen=True)
class ExportChapter:
    spine: int
    label: str
    block_hashes: tuple[str, ...]
    sentences: tuple[Sentence, ...]


@dataclass(frozen=True)
class BookExport:
    book_sha256: str
    title: str
    language: str
    parser: str
    chapter_count: int
    chapters: tuple[ExportChapter, ...]
    raw: dict[str, Any]

    def chapter(self, spine: int) -> ExportChapter:
        for chapter in self.chapters:
            if chapter.spine == spine:
                return chapter
        raise ExportError(f"spine {spine} is not in this export")


def _validate_sentence(raw: Any, chapter: ExportChapter, where: str) -> Sentence:
    if not isinstance(raw, dict):
        raise ExportError(f"{where} must be an object")
    block = _integer(raw.get("block"), f"{where}.block", minimum=0, maximum=10_000_000)
    if block >= len(chapter.block_hashes):
        raise ExportError(f"{where}.block is outside block_hashes")
    start = _integer(raw.get("start"), f"{where}.start", minimum=0, maximum=1 << 40)
    end = _integer(raw.get("end"), f"{where}.end", minimum=0, maximum=1 << 40)
    if end < start:
        raise ExportError(f"{where} has end before start")
    text = _require(raw.get("text"), str, f"{where}.text")
    after_ms = _integer(raw.get("after_ms"), f"{where}.after_ms", minimum=0, maximum=600_000)
    encoded = text.encode("utf-8")
    if len(encoded) != end - start:
        raise ExportError(
            f"{where}.text is {len(encoded)} UTF-8 bytes but [start,end) spans {end - start}; "
            "folio-audio must return the exact byte slice"
        )
    return Sentence(block=block, start=start, end=end, text=text, after_ms=after_ms)


def validate_export(raw: Any, *, book_sha256: str | None = None) -> BookExport:
    if not isinstance(raw, dict):
        raise ExportError("export must be a JSON object")
    sha = _require(raw.get("book_sha256"), str, "book_sha256")
    if not valid_sha256(sha):
        raise ExportError("book_sha256 must be 64 lowercase hex characters")
    if book_sha256 is not None and sha != book_sha256:
        raise ExportError(f"export is for book {sha}, expected {book_sha256}")
    title = _require(raw.get("title"), str, "title")
    language = _require(raw.get("language"), str, "language")
    parser = _require(raw.get("parser"), str, "parser").strip()
    if not parser:
        raise ExportError("parser must not be empty")
    chapter_count = _integer(raw.get("chapter_count"), "chapter_count", minimum=0, maximum=100_000)
    chapters_raw = raw.get("chapters")
    if not isinstance(chapters_raw, list):
        raise ExportError("chapters must be an array")
    if len(chapters_raw) > chapter_count:
        raise ExportError("chapters contains more entries than chapter_count")
    chapters: list[ExportChapter] = []
    seen: set[int] = set()
    for chapter_index, chapter_raw in enumerate(chapters_raw):
        where = f"chapters[{chapter_index}]"
        if not isinstance(chapter_raw, dict):
            raise ExportError(f"{where} must be an object")
        spine = _integer(chapter_raw.get("spine"), f"{where}.spine", minimum=0, maximum=100_000)
        if spine in seen:
            raise ExportError(f"duplicate spine {spine}")
        seen.add(spine)
        label = _require(chapter_raw.get("label"), str, f"{where}.label")
        hashes_raw = chapter_raw.get("block_hashes")
        if not isinstance(hashes_raw, list):
            raise ExportError(f"{where}.block_hashes must be an array")
        hashes: list[str] = []
        for hash_index, block_hash in enumerate(hashes_raw):
            if not valid_sha256(block_hash):
                raise ExportError(f"{where}.block_hashes[{hash_index}] is not a SHA-256 digest")
            hashes.append(block_hash)
        sentences_raw = chapter_raw.get("sentences")
        if not isinstance(sentences_raw, list):
            raise ExportError(f"{where}.sentences must be an array")
        partial = ExportChapter(spine=spine, label=label, block_hashes=tuple(hashes), sentences=())
        sentences = tuple(
            _validate_sentence(sentence, partial, f"{where}.sentences[{i}]")
            for i, sentence in enumerate(sentences_raw)
        )
        for previous, current in zip(sentences, sentences[1:]):
            if (current.block, current.start) < (previous.block, previous.start):
                raise ExportError(f"{where}.sentences must be ordered by (block, start)")
        chapters.append(ExportChapter(spine, label, tuple(hashes), sentences))
    if any(a.spine >= b.spine for a, b in zip(chapters, chapters[1:])):
        raise ExportError("chapters must be ordered by spine")
    return BookExport(
        book_sha256=sha,
        title=title,
        language=language,
        parser=parser,
        chapter_count=chapter_count,
        chapters=tuple(chapters),
        raw=raw,
    )


def run_export(
    epub: Path,
    *,
    spine: int | None = None,
    config: ExporterConfig | None = None,
    verify_sha: bool = True,
) -> BookExport:
    epub = Path(epub).expanduser()
    if not epub.is_file():
        raise ExportError(f"EPUB is not a readable file: {epub}")
    exporter = config or ExporterConfig()
    actual_sha = sha256_file(epub) if verify_sha else None
    command = [*exporter.command, "export", str(epub)]
    if spine is not None:
        if spine < 0:
            raise ExportError("spine must be non-negative")
        command.append(str(spine))
    try:
        completed = subprocess.run(
            command,
            stdin=subprocess.DEVNULL,
            stdout=subprocess.PIPE,
            stderr=subprocess.PIPE,
            timeout=exporter.timeout_s,
            check=False,
        )
    except FileNotFoundError as error:
        raise ExportError(f"exporter command not found: {exporter.command[0]}") from error
    except subprocess.TimeoutExpired as error:
        raise ExportError(f"exporter timed out after {exporter.timeout_s}s") from error
    if len(completed.stdout) > exporter.max_stdout_bytes:
        raise ExportError("exporter stdout exceeded the configured limit")
    if completed.returncode != 0:
        detail = completed.stderr.decode("utf-8", "replace").strip()[-2000:]
        raise ExportError(f"exporter failed with exit {completed.returncode}: {detail or 'no stderr'}")
    try:
        raw = json.loads(completed.stdout)
    except (UnicodeDecodeError, json.JSONDecodeError) as error:
        raise ExportError(f"exporter did not return UTF-8 JSON: {error}") from error
    return validate_export(raw, book_sha256=actual_sha)


class ExportManager:
    """Thread-safe, process-local cache of validated exporter output."""

    def __init__(self, config: Config):
        self._config = config
        self._lock = threading.Lock()
        self._cache: dict[tuple[str, int, int, int | None], BookExport] = {}

    def get(self, epub: Path, *, spine: int | None = None) -> BookExport:
        resolved = Path(epub).expanduser().resolve(strict=True)
        stat = resolved.stat()
        key = (str(resolved), stat.st_mtime_ns, stat.st_size, spine)
        with self._lock:
            cached = self._cache.get(key)
        if cached is not None:
            return cached
        export = run_export(resolved, spine=spine, config=self._config.exporter)
        with self._lock:
            self._cache[key] = export
        return export

    def get_path(self, path: Path) -> BookExport:
        return self.get(path)


def export_to_dict(export: BookExport) -> dict[str, Any]:
    return export.raw
