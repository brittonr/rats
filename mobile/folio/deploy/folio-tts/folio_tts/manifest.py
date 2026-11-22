"""Folio audio manifest version 1, matching ``folio-engine::audio``.

The Rust reader is authoritative for playback. This module writes the same
schema and rejects local mistakes before they can be published.
"""

from __future__ import annotations

import json
from dataclasses import dataclass, field
from pathlib import Path
from typing import Any

from .ids import valid_audio_name, valid_sha256, valid_voice_id


class ManifestError(ValueError):
    pass


def _integer(value: Any, where: str, *, minimum: int = 0, maximum: int = 1 << 63) -> int:
    if not isinstance(value, int) or isinstance(value, bool):
        raise ManifestError(f"{where} must be an integer")
    if value < minimum or value > maximum:
        raise ManifestError(f"{where} is out of range")
    return value


def _number(value: Any, where: str) -> float:
    if not isinstance(value, (int, float)) or isinstance(value, bool):
        raise ManifestError(f"{where} must be a number")
    number = float(value)
    if number != number or number in (float("inf"), float("-inf")):
        raise ManifestError(f"{where} must be finite")
    return number


def _string(value: Any, where: str, *, allow_empty: bool = False) -> str:
    if not isinstance(value, str):
        raise ManifestError(f"{where} must be a string")
    if not allow_empty and not value:
        raise ManifestError(f"{where} must not be empty")
    return value


@dataclass(frozen=True)
class Part:
    audio: str
    t0: int
    duration_ms: int
    size: int
    sha256: str

    def to_dict(self) -> dict[str, Any]:
        return {
            "audio": self.audio,
            "t0": self.t0,
            "duration_ms": self.duration_ms,
            "size": self.size,
            "sha256": self.sha256,
        }


@dataclass(frozen=True)
class ChapterEntry:
    spine: int
    duration_ms: int
    complete: bool
    parts: tuple[Part, ...]
    block_hashes: tuple[str, ...]
    segments: tuple[tuple[int, int, int, int, int], ...]
    words: tuple[tuple[int, int, int, int, int], ...] = ()
    coverage: float | None = None
    confidence: float | None = None

    def to_dict(self) -> dict[str, Any]:
        value: dict[str, Any] = {
            "spine": self.spine,
            "duration_ms": self.duration_ms,
            "complete": self.complete,
            "parts": [part.to_dict() for part in self.parts],
            "block_hashes": list(self.block_hashes),
            "segments": [list(cue) for cue in self.segments],
        }
        if self.words:
            value["words"] = [list(cue) for cue in self.words]
        if self.coverage is not None:
            value["coverage"] = self.coverage
        if self.confidence is not None:
            value["confidence"] = self.confidence
        return value


@dataclass(frozen=True)
class Voice:
    id: str
    model: str
    voice: str
    lang: str
    speed: float
    licence: str = ""
    attribution: str = ""
    kind: str = "tts"
    narrator: str = ""

    def to_dict(self) -> dict[str, Any]:
        value: dict[str, Any] = {
            "id": self.id,
            "model": self.model,
            "voice": self.voice,
            "lang": self.lang,
            "speed": self.speed,
            "licence": self.licence,
            "attribution": self.attribution,
            "kind": self.kind,
        }
        if self.narrator:
            value["narrator"] = self.narrator
        return value


@dataclass
class Manifest:
    version: int
    book_sha256: str
    parser: str
    voice: Voice
    chapters: list[ChapterEntry] = field(default_factory=list)

    def to_dict(self) -> dict[str, Any]:
        return {
            "version": self.version,
            "book_sha256": self.book_sha256,
            "parser": self.parser,
            "voice": self.voice.to_dict(),
            "chapters": [chapter.to_dict() for chapter in self.chapters],
        }

    def to_json(self) -> str:
        return json.dumps(self.to_dict(), ensure_ascii=False, indent=2) + "\n"

    def chapter(self, spine: int) -> ChapterEntry | None:
        for chapter in self.chapters:
            if chapter.spine == spine:
                return chapter
        return None

    def with_chapter(self, chapter: ChapterEntry) -> "Manifest":
        chapters = [existing for existing in self.chapters if existing.spine != chapter.spine]
        chapters.append(chapter)
        chapters.sort(key=lambda item: item.spine)
        return Manifest(
            version=self.version,
            book_sha256=self.book_sha256,
            parser=self.parser,
            voice=self.voice,
            chapters=chapters,
        )


def _validate_cue_list(cues: Any, where: str, *, block_count: int, duration_ms: int) -> tuple[tuple[int, int, int, int, int], ...]:
    if cues is None:
        return ()
    if not isinstance(cues, list):
        raise ManifestError(f"{where} must be an array")
    parsed: list[tuple[int, int, int, int, int]] = []
    previous_text: tuple[int, int] | None = None
    previous_time = 0
    for index, raw in enumerate(cues):
        if not isinstance(raw, (list, tuple)) or len(raw) != 5:
            raise ManifestError(f"{where}[{index}] must be a five-element array")
        block = _integer(raw[0], f"{where}[{index}][0]", maximum=block_count - 1 if block_count else 0)
        start = _integer(raw[1], f"{where}[{index}][1]")
        end = _integer(raw[2], f"{where}[{index}][2]")
        t0 = _integer(raw[3], f"{where}[{index}][3]")
        t1 = _integer(raw[4], f"{where}[{index}][4]")
        if block_count == 0:
            raise ManifestError(f"{where} references a block but block_hashes is empty")
        if end <= start:
            raise ManifestError(f"{where}[{index}] has an empty text range")
        if t1 <= t0 or t1 > duration_ms:
            raise ManifestError(f"{where}[{index}] is outside the chapter timeline")
        if previous_text is not None:
            if (block, start) < previous_text:
                raise ManifestError(f"{where} must be ordered by (block, start)")
            if block == previous_text[0] and start < previous_text[1]:
                raise ManifestError(f"{where} overlaps text in the same block")
        if t0 < previous_time:
            raise ManifestError(f"{where} must be in non-decreasing time order")
        previous_text = (block, end)
        previous_time = t1
        parsed.append((block, start, end, t0, t1))
    return tuple(parsed)


def _validate_parts(parts: Any, where: str, duration_ms: int) -> tuple[Part, ...]:
    if not isinstance(parts, list):
        raise ManifestError(f"{where} must be an array")
    parsed: list[Part] = []
    names: set[str] = set()
    previous_end: int | None = None
    for index, raw in enumerate(parts):
        if isinstance(raw, Part):
            audio = _string(raw.audio, f"{where}[{index}].audio")
            t0 = _integer(raw.t0, f"{where}[{index}].t0")
            part_duration = _integer(raw.duration_ms, f"{where}[{index}].duration_ms", minimum=1)
            size = _integer(raw.size, f"{where}[{index}].size", minimum=1)
            digest = _string(raw.sha256, f"{where}[{index}].sha256")
        else:
            if not isinstance(raw, dict):
                raise ManifestError(f"{where}[{index}] must be an object")
            audio = _string(raw.get("audio"), f"{where}[{index}].audio")
            t0 = _integer(raw.get("t0"), f"{where}[{index}].t0")
            part_duration = _integer(raw.get("duration_ms"), f"{where}[{index}].duration_ms", minimum=1)
            size = _integer(raw.get("size"), f"{where}[{index}].size", minimum=1)
            digest = _string(raw.get("sha256"), f"{where}[{index}].sha256")
        if not valid_audio_name(audio):
            raise ManifestError(f"{where}[{index}].audio must be a safe flat file name")
        if audio in names:
            raise ManifestError(f"duplicate part audio file {audio}")
        names.add(audio)
        if not valid_sha256(digest):
            raise ManifestError(f"{where}[{index}].sha256 must be a lowercase SHA-256 digest")
        if t0 + part_duration > duration_ms:
            raise ManifestError(f"{where}[{index}] ends after the chapter duration")
        if previous_end is None:
            if t0 != 0:
                raise ManifestError(f"{where}[0].t0 must be 0")
        elif t0 < previous_end:
            raise ManifestError(f"{where} parts overlap or are out of order")
        previous_end = t0 + part_duration
        parsed.append(Part(audio=audio, t0=t0, duration_ms=part_duration, size=size, sha256=digest))
    if parsed and previous_end != duration_ms:
        raise ManifestError(f"{where} must cover the chapter duration exactly")
    if duration_ms > 0 and not parsed:
        raise ManifestError(f"{where} must contain a part when the chapter has audio")
    return tuple(parsed)


def validate_manifest(
    manifest: Manifest,
    *,
    expected_sha: str | None = None,
    expected_voice: str | None = None,
    expected_parser: str | None = None,
) -> None:
    if manifest.version != 1:
        raise ManifestError("manifest.version must be 1")
    if not valid_sha256(manifest.book_sha256):
        raise ManifestError("manifest.book_sha256 must be a lowercase SHA-256 digest")
    if expected_sha is not None and manifest.book_sha256 != expected_sha:
        raise ManifestError("manifest belongs to a different EPUB")
    if not manifest.parser:
        raise ManifestError("manifest.parser must not be empty")
    if expected_parser is not None and manifest.parser != expected_parser:
        raise ManifestError("manifest parser does not match the book export")
    if not valid_voice_id(manifest.voice.id):
        raise ManifestError("manifest.voice.id must be a safe voice slug")
    if expected_voice is not None and manifest.voice.id != expected_voice:
        raise ManifestError("manifest voice id does not match its directory")
    if not manifest.voice.model or not manifest.voice.voice or not manifest.voice.lang:
        raise ManifestError("manifest voice model, voice, and lang must not be empty")
    if _number(manifest.voice.speed, "voice.speed") <= 0:
        raise ManifestError("voice.speed must be positive")
    if manifest.voice.kind and not isinstance(manifest.voice.kind, str):
        raise ManifestError("voice.kind must be a string")

    spines: set[int] = set()
    part_names: set[str] = set()
    for chapter_index, chapter in enumerate(manifest.chapters):
        where = f"chapters[{chapter_index}]"
        spine = _integer(chapter.spine, f"{where}.spine", maximum=100_000)
        if spine in spines:
            raise ManifestError(f"duplicate chapter spine {spine}")
        spines.add(spine)
        duration_ms = _integer(chapter.duration_ms, f"{where}.duration_ms")
        if not isinstance(chapter.complete, bool):
            raise ManifestError(f"{where}.complete must be a boolean")
        hashes: list[str] = []
        for hash_index, digest in enumerate(chapter.block_hashes):
            if not valid_sha256(digest):
                raise ManifestError(f"{where}.block_hashes[{hash_index}] must be a SHA-256 digest")
            hashes.append(digest)
        parts = _validate_parts(list(chapter.parts), f"{where}.parts", duration_ms)
        for part in parts:
            if part.audio in part_names:
                raise ManifestError(f"duplicate part audio file across chapters: {part.audio}")
            part_names.add(part.audio)
        segments = _validate_cue_list(
            list(chapter.segments),
            f"{where}.segments",
            block_count=len(hashes),
            duration_ms=duration_ms,
        )
        words = _validate_cue_list(
            list(chapter.words),
            f"{where}.words",
            block_count=len(hashes),
            duration_ms=duration_ms,
        )
        if words:
            for word in words:
                if not any(
                    segment[0] == word[0]
                    and segment[1] <= word[1]
                    and word[2] <= segment[2]
                    and segment[3] <= word[3]
                    and word[4] <= segment[4]
                    for segment in segments
                ):
                    raise ManifestError(f"{where}.words contains a cue outside every sentence")
        if chapter.coverage is not None:
            coverage = _number(chapter.coverage, f"{where}.coverage")
            if not 0 <= coverage <= 1:
                raise ManifestError(f"{where}.coverage must be between 0 and 1")
        if chapter.confidence is not None:
            confidence = _number(chapter.confidence, f"{where}.confidence")
            if not 0 <= confidence <= 1:
                raise ManifestError(f"{where}.confidence must be between 0 and 1")
        _validate_sentence_part_boundaries(segments, parts, where)


def _validate_sentence_part_boundaries(
    segments: tuple[tuple[int, int, int, int, int], ...],
    parts: tuple[Part, ...],
    where: str,
) -> None:
    """The client resumes at a cue end while downloading one part at a time."""
    if not segments or not parts:
        return
    for cue in segments:
        start = cue[3]
        end = cue[4]
        part = next(
            (candidate for candidate in parts if candidate.t0 <= start < candidate.t0 + candidate.duration_ms),
            None,
        )
        if part is None:
            raise ManifestError(f"{where} has a sentence starting in a part gap at {start}ms")
        if end > part.t0 + part.duration_ms:
            raise ManifestError(f"{where} has a sentence spanning a part boundary at {start}ms")


def manifest_from_dict(raw: Any) -> Manifest:
    if not isinstance(raw, dict):
        raise ManifestError("manifest must be a JSON object")
    voice_raw = raw.get("voice")
    if not isinstance(voice_raw, dict):
        raise ManifestError("manifest.voice must be an object")
    voice = Voice(
        id=_string(voice_raw.get("id"), "voice.id"),
        model=_string(voice_raw.get("model"), "voice.model"),
        voice=_string(voice_raw.get("voice"), "voice.voice"),
        lang=_string(voice_raw.get("lang"), "voice.lang"),
        speed=_number(voice_raw.get("speed", 1.0), "voice.speed"),
        licence=_string(voice_raw.get("licence", ""), "voice.licence", allow_empty=True),
        attribution=_string(voice_raw.get("attribution", ""), "voice.attribution", allow_empty=True),
        kind=_string(voice_raw.get("kind", "tts"), "voice.kind", allow_empty=True),
        narrator=_string(voice_raw.get("narrator", ""), "voice.narrator", allow_empty=True),
    )
    chapters_raw = raw.get("chapters", [])
    if not isinstance(chapters_raw, list):
        raise ManifestError("manifest.chapters must be an array")
    chapters: list[ChapterEntry] = []
    for index, chapter_raw in enumerate(chapters_raw):
        if not isinstance(chapter_raw, dict):
            raise ManifestError(f"chapters[{index}] must be an object")
        parts_raw = chapter_raw.get("parts", [])
        if not isinstance(parts_raw, list):
            raise ManifestError(f"chapters[{index}].parts must be an array")
        parts: list[Part] = []
        for part_index, part_raw in enumerate(parts_raw):
            if not isinstance(part_raw, dict):
                raise ManifestError(f"chapters[{index}].parts[{part_index}] must be an object")
            parts.append(
                Part(
                    audio=_string(part_raw.get("audio"), f"chapters[{index}].parts[{part_index}].audio"),
                    t0=_integer(part_raw.get("t0"), f"chapters[{index}].parts[{part_index}].t0"),
                    duration_ms=_integer(
                        part_raw.get("duration_ms"), f"chapters[{index}].parts[{part_index}].duration_ms"
                    ),
                    size=_integer(part_raw.get("size"), f"chapters[{index}].parts[{part_index}].size"),
                    sha256=_string(part_raw.get("sha256"), f"chapters[{index}].parts[{part_index}].sha256"),
                )
            )
        hashes = chapter_raw.get("block_hashes", [])
        if not isinstance(hashes, list) or not all(isinstance(item, str) for item in hashes):
            raise ManifestError(f"chapters[{index}].block_hashes must be an array of strings")
        segments = _parse_cues(chapter_raw.get("segments", []), f"chapters[{index}].segments")
        words = _parse_cues(chapter_raw.get("words", []), f"chapters[{index}].words")
        complete = chapter_raw.get("complete")
        if not isinstance(complete, bool):
            raise ManifestError(f"chapters[{index}].complete must be a boolean")
        coverage = chapter_raw.get("coverage")
        confidence = chapter_raw.get("confidence")
        if coverage is not None and (
            not isinstance(coverage, (int, float)) or isinstance(coverage, bool)
        ):
            raise ManifestError(f"chapters[{index}].coverage must be a number")
        if confidence is not None and (
            not isinstance(confidence, (int, float)) or isinstance(confidence, bool)
        ):
            raise ManifestError(f"chapters[{index}].confidence must be a number")
        chapters.append(
            ChapterEntry(
                spine=_integer(chapter_raw.get("spine"), f"chapters[{index}].spine"),
                duration_ms=_integer(chapter_raw.get("duration_ms"), f"chapters[{index}].duration_ms"),
                complete=complete,
                parts=tuple(parts),
                block_hashes=tuple(hashes),
                segments=segments,
                words=words,
                coverage=float(coverage) if coverage is not None else None,
                confidence=float(confidence) if confidence is not None else None,
            )
        )
    manifest = Manifest(
        version=_integer(raw.get("version"), "manifest.version"),
        book_sha256=_string(raw.get("book_sha256"), "book_sha256"),
        parser=_string(raw.get("parser"), "parser"),
        voice=voice,
        chapters=chapters,
    )
    validate_manifest(manifest)
    return manifest


def _parse_cues(raw: Any, where: str) -> tuple[tuple[int, int, int, int, int], ...]:
    if not isinstance(raw, list):
        raise ManifestError(f"{where} must be an array")
    cues: list[tuple[int, int, int, int, int]] = []
    for index, cue in enumerate(raw):
        if not isinstance(cue, list) or len(cue) != 5:
            raise ManifestError(f"{where}[{index}] must be a five-element array")
        values: list[int] = []
        for value in cue:
            if not isinstance(value, int) or isinstance(value, bool):
                raise ManifestError(f"{where}[{index}] must contain integers")
            values.append(value)
        cues.append((values[0], values[1], values[2], values[3], values[4]))
    return tuple(cues)


def load_manifest_file(path: Path, *, expected_sha: str, expected_voice: str) -> Manifest:
    try:
        with Path(path).open("r", encoding="utf-8") as handle:
            raw = json.load(handle)
    except (OSError, json.JSONDecodeError) as error:
        raise ManifestError(f"cannot read manifest: {error}") from error
    manifest = manifest_from_dict(raw)
    validate_manifest(manifest, expected_sha=expected_sha, expected_voice=expected_voice)
    return manifest
