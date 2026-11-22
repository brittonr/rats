"""Voice catalogue status for ``GET /folio/audio/<sha>/voices``."""

from __future__ import annotations

from typing import Any, Callable

from .config import Config, VoiceConfig
from .manifest import Manifest, ManifestError
from .store import AudioStore, BookMeta, StoreError, VoiceMeta


def _manifest_fields(manifest: Manifest | None, meta: VoiceMeta | None, config: VoiceConfig | None) -> dict[str, Any]:
    if manifest is not None:
        voice = manifest.voice
        return {
            "model": voice.model,
            "voice": voice.voice,
            "lang": voice.lang,
            "speed": voice.speed,
            "licence": voice.licence,
            "attribution": voice.attribution,
            "kind": voice.kind,
            "narrator": voice.narrator,
        }
    if meta is not None:
        return {
            "model": meta.model,
            "voice": meta.voice,
            "lang": meta.lang,
            "speed": meta.speed,
            "licence": meta.licence,
            "attribution": meta.attribution,
            "kind": meta.kind,
            "narrator": meta.narrator,
        }
    if config is not None:
        return {
            "model": config.model,
            "voice": config.voice,
            "lang": config.lang,
            "speed": config.speed,
            "licence": config.licence,
            "attribution": config.attribution,
            "kind": config.kind,
            "narrator": config.narrator,
        }
    return {}


def _label(voice_id: str, fields: dict[str, Any], config: VoiceConfig | None, meta: VoiceMeta | None) -> str:
    if config is not None:
        return config.label
    if meta is not None and meta.label:
        return meta.label
    model = fields.get("model") or ""
    voice = fields.get("voice") or ""
    if model and voice:
        return f"{model} · {voice}"
    return voice_id


def _status(
    manifest: Manifest | None,
    *,
    book_meta: BookMeta | None,
    active: str | None,
    last_error,
    store: AudioStore,
    sha: str,
    voice_id: str,
) -> str:
    if manifest is not None:
        if manifest.voice.kind == "narration":
            state = store.load_narration_state(sha, voice_id)
            if (state is not None and state.get("complete") is True and not state.get("omitted_chapters")
                    and all(chapter.complete for chapter in manifest.chapters)):
                return "ready"
            return "partial"
        complete = [chapter for chapter in manifest.chapters if chapter.complete]
        if book_meta is not None:
            if (
                len(complete) >= book_meta.chapter_count
                and len(complete) == len(manifest.chapters)
                and all(chapter.spine < book_meta.chapter_count for chapter in complete)
            ):
                return "ready"
        return "partial"
    if active is not None:
        return "queued"
    if last_error is not None:
        return "failed"
    return "available"


def _entry(
    sha: str,
    voice_id: str,
    *,
    config: Config,
    store: AudioStore,
    book_meta: BookMeta | None,
    active: Callable[[str, str], str | None],
) -> dict[str, Any]:
    config_voice = config.voice(voice_id)
    try:
        manifest = store.load_manifest(sha, voice_id)
    except (ManifestError, StoreError) as error:
        return {
            "id": voice_id,
            "label": config_voice.label if config_voice else voice_id,
            "status": "failed",
            "error": str(error)[:200],
        }
    try:
        meta = store.load_voice_meta(sha, voice_id)
    except StoreError:
        meta = None
    fields = _manifest_fields(manifest, meta, config_voice)
    status = _status(
        manifest,
        book_meta=book_meta,
        active=active(sha, voice_id),
        last_error=store.load_last_error(sha, voice_id),
        store=store,
        sha=sha,
        voice_id=voice_id,
    )
    entry: dict[str, Any] = {
        "id": voice_id,
        "label": _label(voice_id, fields, config_voice, meta),
        "status": status,
    }
    for key in ("kind", "narrator", "licence", "attribution", "model", "lang", "speed"):
        value = fields.get(key)
        if value not in (None, ""):
            entry[key] = value
    last_error = store.load_last_error(sha, voice_id)
    if last_error is not None and status != "ready":
        entry["error"] = last_error.message
        entry["failed_chapter"] = last_error.chapter
    return entry


def voice_catalogue(
    sha: str,
    *,
    config: Config,
    store: AudioStore,
    active: Callable[[str, str], str | None],
) -> list[dict[str, Any]]:
    try:
        book_meta = store.load_book_meta(sha)
    except StoreError:
        book_meta = None
    ordered = [voice_id for voice_id, voice in config.voices.items() if voice.lazy or voice.kind == "narration"]
    for voice_id in store.list_voice_ids(sha):
        if voice_id not in ordered:
            ordered.append(voice_id)
    return [
        _entry(
            sha,
            voice_id,
            config=config,
            store=store,
            book_meta=book_meta,
            active=active,
        )
        for voice_id in ordered
        if voice_id != "system"
    ]
