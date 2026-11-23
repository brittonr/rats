"""Timestamped ASR input and optional faster-whisper extraction."""

from __future__ import annotations

import json
import math
import subprocess
import tempfile
import threading
from pathlib import Path
from typing import Any

from .pcm import Pcm
from .tokens import AsrWord


class AsrError(RuntimeError):
    pass


_MODEL_GUARD = threading.Lock()
_MODEL_CACHE: dict[tuple[str, str, str], tuple[Any, threading.Lock]] = {}


def _decode_audio_16k(ffmpeg: str, audio: Path) -> Any | None:
    """Decode to mono float32 16 kHz NumPy, bypassing PyAV.

    faster-whisper's file path goes through PyAV. Some recent faster-whisper
    releases call an ``av.open`` keyword that older PyAV rejects. A short
    synthesis unit is already local PCM, so the service's configured ffmpeg
    can decode it to the array form faster-whisper accepts. ``None`` means the
    array path is unavailable (no NumPy); the caller may use the file path.
    """
    try:
        import numpy  # type: ignore[import-not-found]
    except ImportError:
        return None
    command = [
        ffmpeg,
        "-hide_banner",
        "-loglevel",
        "error",
        "-nostdin",
        "-i",
        str(audio),
        "-vn",
        "-ac",
        "1",
        "-ar",
        "16000",
        "-f",
        "f32le",
        "-acodec",
        "pcm_f32le",
        "pipe:1",
    ]
    try:
        completed = subprocess.run(
            command,
            stdin=subprocess.DEVNULL,
            stdout=subprocess.PIPE,
            stderr=subprocess.PIPE,
            timeout=120,
            check=False,
        )
    except FileNotFoundError:
        return None
    except subprocess.TimeoutExpired as error:
        raise AsrError("ffmpeg timed out decoding synthesized audio for ASR") from error
    if completed.returncode != 0:
        detail = completed.stderr.decode("utf-8", "replace").strip()[-2000:]
        raise AsrError(f"ffmpeg could not decode synthesized audio for ASR: {detail or 'no stderr'}")
    if not completed.stdout or len(completed.stdout) % 4:
        raise AsrError("ffmpeg returned no complete float32 ASR samples")
    return numpy.frombuffer(completed.stdout, dtype="<f4").copy()


def _whisper_model(model_size: str, device: str, compute_type: str) -> tuple[Any, threading.Lock]:
    """Lazy optional import, cached per model/device/compute tuple."""
    key = (model_size, device, compute_type)
    with _MODEL_GUARD:
        cached = _MODEL_CACHE.get(key)
        if cached is not None:
            return cached
        try:
            from faster_whisper import WhisperModel  # type: ignore[import-not-found]
        except ImportError as error:
            raise AsrError("faster-whisper is not installed in this environment") from error
        try:
            model = WhisperModel(model_size, device=device, compute_type=compute_type)
        except Exception as error:  # noqa: BLE001 - optional model/runtime surface
            raise AsrError(f"cannot load faster-whisper model: {error}") from error
        cached = (model, threading.Lock())
        _MODEL_CACHE[key] = cached
        return cached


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


def _transcribe(
    audio: Any,
    model_size: str,
    *,
    language: str | None = None,
    device: str = "auto",
    compute_type: str = "auto",
) -> list[AsrWord]:
    model, lock = _whisper_model(model_size, device, compute_type)
    raw: list[dict[str, Any]] = []
    try:
        with lock:
            segments, _info = model.transcribe(
                audio,
                language=language,
                word_timestamps=True,
                vad_filter=True,
            )
            for segment in segments:
                words = getattr(segment, "words", None) or []
                for word in words:
                    text = getattr(word, "word", "")
                    start = getattr(word, "start", None)
                    end = getattr(word, "end", None)
                    if (
                        isinstance(text, str)
                        and isinstance(start, (int, float))
                        and isinstance(end, (int, float))
                    ):
                        raw.append(
                            {"text": text, "start": float(start), "end": float(end)}
                        )
    except Exception as error:  # noqa: BLE001 - optional model/runtime surface
        detail = str(error)
        if "metadata_errors" in detail or "PyAV" in detail or "av.open" in detail:
            detail += (
                " (this is a faster-whisper/PyAV version mismatch; install a "
                "compatible av, for example av==16.1.0, or keep NumPy + ffmpeg "
                "available so unit ASR uses the float32 decode path)"
            )
        raise AsrError(f"faster-whisper failed: {detail}") from error
    if not raw:
        raise AsrError("faster-whisper returned no word timestamps")
    return parse_words({"words": raw})


def transcribe_with_faster_whisper(
    audio: Path,
    model_size: str,
    *,
    language: str | None = None,
    device: str = "auto",
    compute_type: str = "auto",
) -> list[AsrWord]:
    """Lazy optional extraction. The operator opts in; the repo ships no model."""
    return _transcribe(
        str(audio),
        model_size,
        language=language,
        device=device,
        compute_type=compute_type,
    )


def transcribe_pcm_with_faster_whisper(
    pcm: Pcm,
    model_size: str,
    *,
    language: str | None = None,
    device: str = "auto",
    compute_type: str = "auto",
    ffmpeg: str = "ffmpeg",
) -> list[AsrWord]:
    """Transcribe already-synthesized PCM.

    Short unit audio is decoded by ffmpeg to mono float32 16 kHz NumPy and
    passed to faster-whisper's array input, avoiding its PyAV file decoder.
    If NumPy is unavailable, the temporary WAV file path is used as a
    fallback; genuine ASR failures still raise.
    """
    with tempfile.TemporaryDirectory(prefix="folio-tts-whisper-") as directory:
        audio = Path(directory) / "audio.wav"
        audio.write_bytes(pcm.wav_bytes())
        samples = _decode_audio_16k(ffmpeg, audio)
        target: Any = samples if samples is not None else str(audio)
        return _transcribe(
            target,
            model_size,
            language=language,
            device=device,
            compute_type=compute_type,
        )
