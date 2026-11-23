"""On-disk pack layout and small metadata sidecars.

``<out>/<sha>/<voice>/manifest.json`` is the only published index. Sidecars
such as ``book.json`` and ``last-error.json`` are service-internal; the app
never requests them.
"""

from __future__ import annotations

import json
import os
import time
from dataclasses import dataclass
from pathlib import Path
from typing import Any

from .fsutil import atomic_write_json, read_json
from .ids import valid_sha256, valid_voice_id
from .manifest import Manifest, load_manifest_file, validate_manifest


class StoreError(RuntimeError):
    pass


@dataclass(frozen=True)
class BookMeta:
    sha256: str
    title: str
    language: str
    parser: str
    chapter_count: int

    def to_dict(self) -> dict[str, Any]:
        return {
            "sha256": self.sha256,
            "title": self.title,
            "language": self.language,
            "parser": self.parser,
            "chapter_count": self.chapter_count,
        }


@dataclass(frozen=True)
class VoiceMeta:
    id: str
    label: str
    kind: str
    model: str = ""
    voice: str = ""
    lang: str = ""
    speed: float = 1.0
    licence: str = ""
    attribution: str = ""
    narrator: str = ""

    def to_dict(self) -> dict[str, Any]:
        value: dict[str, Any] = {
            "id": self.id,
            "label": self.label,
            "kind": self.kind,
            "model": self.model,
            "voice": self.voice,
            "lang": self.lang,
            "speed": self.speed,
            "licence": self.licence,
            "attribution": self.attribution,
        }
        if self.narrator:
            value["narrator"] = self.narrator
        return value


@dataclass(frozen=True)
class LastError:
    chapter: int
    message: str
    at_s: float

    def to_dict(self) -> dict[str, Any]:
        return {"chapter": self.chapter, "message": self.message, "at_s": self.at_s}


class AudioStore:
    def __init__(self, root: Path):
        self.root = Path(root).expanduser().resolve(strict=False)

    def book_dir(self, sha: str) -> Path:
        if not valid_sha256(sha):
            raise StoreError("invalid book sha")
        return self.root / sha

    def voice_dir(self, sha: str, voice: str) -> Path:
        if not valid_voice_id(voice):
            raise StoreError("invalid voice id")
        return self.book_dir(sha) / voice

    def manifest_path(self, sha: str, voice: str) -> Path:
        return self.voice_dir(sha, voice) / "manifest.json"

    def has_manifest(self, sha: str, voice: str) -> bool:
        return self.manifest_path(sha, voice).is_file()

    def load_manifest(self, sha: str, voice: str) -> Manifest | None:
        path = self.manifest_path(sha, voice)
        if not path.is_file():
            return None
        return load_manifest_file(path, expected_sha=sha, expected_voice=voice)

    def save_manifest(self, manifest: Manifest) -> None:
        validate_manifest(
            manifest,
            expected_sha=manifest.book_sha256,
            expected_voice=manifest.voice.id,
        )
        path = self.manifest_path(manifest.book_sha256, manifest.voice.id)
        path.parent.mkdir(parents=True, exist_ok=True)
        atomic_write_json(path, manifest.to_dict())

    def list_voice_ids(self, sha: str) -> list[str]:
        directory = self.book_dir(sha)
        if not directory.is_dir():
            return []
        found: list[str] = []
        try:
            entries = sorted(os.scandir(directory), key=lambda entry: entry.name)
        except OSError as error:
            raise StoreError(f"cannot list voices: {error}") from error
        for entry in entries:
            if not entry.is_dir(follow_symlinks=False) or not valid_voice_id(entry.name):
                continue
            child = Path(entry.path)
            if (child / "manifest.json").is_file() or (child / "voice.json").is_file():
                found.append(entry.name)
        return found

    def load_book_meta(self, sha: str) -> BookMeta | None:
        path = self.book_dir(sha) / "book.json"
        if not path.is_file():
            return None
        try:
            raw = read_json(path)
        except (OSError, json.JSONDecodeError) as error:
            raise StoreError(f"cannot read book metadata: {error}") from error
        if not isinstance(raw, dict):
            raise StoreError("book metadata is not an object")
        if raw.get("sha256") != sha:
            raise StoreError("book metadata belongs to a different EPUB")
        chapter_count = raw.get("chapter_count")
        if not isinstance(chapter_count, int) or isinstance(chapter_count, bool) or chapter_count < 0:
            raise StoreError("book metadata chapter_count is invalid")
        return BookMeta(
            sha256=sha,
            title=str(raw.get("title", "")),
            language=str(raw.get("language", "")),
            parser=str(raw.get("parser", "")),
            chapter_count=chapter_count,
        )

    def save_book_meta(self, meta: BookMeta) -> None:
        if not valid_sha256(meta.sha256):
            raise StoreError("invalid book metadata sha")
        atomic_write_json(self.book_dir(meta.sha256) / "book.json", meta.to_dict())

    def load_voice_meta(self, sha: str, voice: str) -> VoiceMeta | None:
        path = self.voice_dir(sha, voice) / "voice.json"
        if not path.is_file():
            return None
        try:
            raw = read_json(path)
        except (OSError, json.JSONDecodeError) as error:
            raise StoreError(f"cannot read voice metadata: {error}") from error
        if not isinstance(raw, dict) or raw.get("id") != voice:
            raise StoreError("voice metadata belongs to a different voice")
        speed = raw.get("speed", 1.0)
        if not isinstance(speed, (int, float)) or isinstance(speed, bool):
            speed = 1.0
        return VoiceMeta(
            id=voice,
            label=str(raw.get("label", voice)),
            kind=str(raw.get("kind", "tts")),
            model=str(raw.get("model", "")),
            voice=str(raw.get("voice", "")),
            lang=str(raw.get("lang", "")),
            speed=float(speed),
            licence=str(raw.get("licence", "")),
            attribution=str(raw.get("attribution", "")),
            narrator=str(raw.get("narrator", "")),
        )

    def write_voice_meta(self, sha: str, meta: VoiceMeta) -> None:
        if not valid_voice_id(meta.id):
            raise StoreError("invalid voice metadata id")
        atomic_write_json(self.voice_dir(sha, meta.id) / "voice.json", meta.to_dict())

    def load_last_error(self, sha: str, voice: str) -> LastError | None:
        path = self.voice_dir(sha, voice) / "last-error.json"
        if not path.is_file():
            return None
        try:
            raw = read_json(path)
        except (OSError, json.JSONDecodeError):
            return None
        if not isinstance(raw, dict):
            return None
        chapter = raw.get("chapter")
        message = raw.get("message")
        at_s = raw.get("at_s")
        if not isinstance(chapter, int) or not isinstance(message, str) or not isinstance(at_s, (int, float)):
            return None
        return LastError(chapter=chapter, message=message, at_s=float(at_s))

    def write_last_error(self, sha: str, voice: str, chapter: int, message: str) -> LastError:
        error = LastError(chapter=chapter, message=message[:500], at_s=time.time())
        atomic_write_json(self.voice_dir(sha, voice) / "last-error.json", error.to_dict())
        return error

    def clear_last_error(self, sha: str, voice: str) -> None:
        try:
            (self.voice_dir(sha, voice) / "last-error.json").unlink()
        except FileNotFoundError:
            pass

    def load_narration_state(self, sha: str, voice: str) -> dict[str, Any] | None:
        path = self.voice_dir(sha, voice) / "narration.json"
        if not path.is_file():
            return None
        try:
            raw = read_json(path)
        except (OSError, json.JSONDecodeError):
            return None
        return raw if isinstance(raw, dict) else None

    def save_narration_state(self, sha: str, voice: str, state: dict[str, Any]) -> None:
        atomic_write_json(self.voice_dir(sha, voice) / "narration.json", state)

    def manifest_files(self, sha: str, voice: str) -> set[str]:
        manifest = self.load_manifest(sha, voice)
        if manifest is None:
            return set()
        return {part.audio for chapter in manifest.chapters for part in chapter.parts}

    def part_path(self, sha: str, voice: str, audio: str) -> Path:
        manifest = self.load_manifest(sha, voice)
        if manifest is None:
            raise StoreError("no manifest for this voice")
        known = {part.audio for chapter in manifest.chapters for part in chapter.parts}
        if audio not in known:
            raise StoreError("part is not listed in the manifest")
        return self.voice_dir(sha, voice) / audio
