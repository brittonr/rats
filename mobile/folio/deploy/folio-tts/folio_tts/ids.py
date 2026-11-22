"""Identifier rules shared by disk layout, HTTP routing, and manifests.

These rules mirror the Folio engine's public ``audio::valid_id`` contract: a
voice id and every audio part name are safe, flat ASCII file-name components.
The service never accepts an id or name that could escape a pack directory.
"""

from __future__ import annotations

import re

SHA256_RE = re.compile(r"^[0-9a-f]{64}$")

# Kokoro voice names such as ``af_heart`` are carried in the manifest's
# ``voice.voice`` field, not in the pack id. Pack ids deliberately use a
# conservative slug so both the Python service and the Rust reader agree.
VOICE_RE = re.compile(r"^[A-Za-z0-9][A-Za-z0-9_-]{0,63}$")
AUDIO_RE = re.compile(r"^[A-Za-z0-9][A-Za-z0-9._-]{0,127}$")


def valid_sha256(value: object) -> bool:
    return isinstance(value, str) and SHA256_RE.fullmatch(value) is not None


def valid_voice_id(value: object) -> bool:
    return isinstance(value, str) and VOICE_RE.fullmatch(value) is not None


def valid_audio_name(value: object) -> bool:
    return (
        isinstance(value, str)
        and AUDIO_RE.fullmatch(value) is not None
        and value not in {".", ".."}
        and not value.endswith(".")
        and "\x00" not in value
    )


def part_name(spine: int, index: int, generation: str) -> str:
    """Flat part name; generation keeps an old manifest's parts untouched."""
    if not re.fullmatch(r"[0-9a-f]{6,32}", generation):
        raise ValueError("part generation must be lowercase hex")
    return f"c{spine:06d}-p{index:03d}-{generation}.opus"
