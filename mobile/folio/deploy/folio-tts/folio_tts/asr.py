"""Timestamped ASR input and optional faster-whisper extraction."""

from __future__ import annotations

import json
import math
from pathlib import Path
from typing import Any

from .tokens import AsrWord


class AsrError(RuntimeError):
    pass


def _word_text(raw: dict[str, Any], where: str) -> str:
    value = raw.get("text", raw.get("word"))
    if not isinstance(value, str) or not value.strip():
        raise AsrError(f"{where} has no word text")
    return value


def _word_times(raw: dict[str, Any], where: str) -> tuple[int, int]:
    if "start_ms" in raw or "end_ms" in raw:
        start = raw.get("start_ms")
        end = raw.get("end_ms")
        if not isinstance(start, (int, float)) or isinstance(start, bool):
            raise AsrError(f"{where}.start_ms must be a number")
        if not isinstance(end, (int, float)) or isinstance(end, bool):
            raise AsrError(f"{where}.end_ms must be a number")
        start_ms = int(round(float(start)))
        end_ms = int(round(float(end)))
    else:
        start = raw.get("start", raw.get("start_s"))
        end = raw.get("end", raw.get("end_s"))
        if not isinstance(start, (int, float)) or isinstance(start, bool):
            raise AsrError(f"{where} needs start_ms/end_ms or start/end seconds")
        if not isinstance(end, (int, float)) or isinstance(end, bool):
            raise AsrError(f"{where} needs start_ms/end_ms or start/end seconds")
        start_ms = int(round(float(start) * 1000.0))
        end_ms = int(round(float(end) * 1000.0))
    if not math.isfinite(start_ms) or not math.isfinite(end_ms):
        raise AsrError(f"{where} has a non-finite timestamp")
    if start_ms < 0 or end_ms < start_ms:
        raise AsrError(f"{where} has invalid timestamps")
    return start_ms, end_ms


def parse_words(raw: Any) -> list[AsrWord]:
    """Accept a word list or faster-whisper-style segment containers."""
    if isinstance(raw, list):
        items = raw
    elif isinstance(raw, dict):
        if isinstance(raw.get("words"), list):
            items = raw["words"]
        elif isinstance(raw.get("segments"), list):
            items = []
            for segment in raw["segments"]:
                if not isinstance(segment, dict):
                    raise AsrError("segments entries must be objects")
                if isinstance(segment.get("words"), list):
                    items.extend(segment["words"])
                elif "text" in segment:
                    items.append(segment)
                else:
                    raise AsrError("segment has neither words nor text")
        else:
            raise AsrError("ASR JSON needs a words or segments array")
    else:
        raise AsrError("ASR JSON must be an object or array")
    words: list[AsrWord] = []
    for index, item in enumerate(items):
        if not isinstance(item, dict):
            raise AsrError(f"ASR word {index} must be an object")
        text = _word_text(item, f"ASR word {index}")
        start_ms, end_ms = _word_times(item, f"ASR word {index}")
        words.append(AsrWord(text=text, start_ms=start_ms, end_ms=end_ms))
    words.sort(key=lambda word: (word.start_ms, word.end_ms))
    return words


def load_words(path: Path) -> list[AsrWord]:
    try:
        raw = json.loads(Path(path).read_text(encoding="utf-8"))
    except (OSError, json.JSONDecodeError) as error:
        raise AsrError(f"cannot read ASR JSON: {error}") from error
    return parse_words(raw)


def transcribe_with_faster_whisper(
    audio: Path,
    model_size: str,
    *,
    language: str | None = None,
    device: str = "auto",
    compute_type: str = "auto",
) -> list[AsrWord]:
    """Lazy optional extraction. The operator opts in; the repo ships no model."""
    try:
        from faster_whisper import WhisperModel  # type: ignore[import-not-found]
    except ImportError as error:
        raise AsrError("faster-whisper is not installed in this environment") from error
    try:
        model = WhisperModel(model_size, device=device, compute_type=compute_type)
        segments, _info = model.transcribe(
            str(audio),
            language=language,
            word_timestamps=True,
            vad_filter=True,
        )
        raw: list[dict[str, Any]] = []
        for segment in segments:
            words = getattr(segment, "words", None) or []
            for word in words:
                text = getattr(word, "word", "")
                start = getattr(word, "start", None)
                end = getattr(word, "end", None)
                if isinstance(text, str) and isinstance(start, (int, float)) and isinstance(end, (int, float)):
                    raw.append({"text": text, "start": float(start), "end": float(end)})
    except Exception as error:  # noqa: BLE001 - optional model/runtime surface
        raise AsrError(f"faster-whisper failed: {error}") from error
    if not raw:
        raise AsrError("faster-whisper returned no word timestamps")
    return parse_words({"words": raw})
