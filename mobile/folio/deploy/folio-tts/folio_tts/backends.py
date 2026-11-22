"""Speech backends.

Kokoro is the built-in backend and is imported lazily, only when a chapter is
actually synthesized. No model file ships with this service and importing this
module does not import torch, numpy, or kokoro.

Alternate/premium engines can be configured as a callable
``package.module:function``. The callable receives one dictionary::

    {
      "text": "The sentence to speak.",
      "voice": { ...manifest voice fields..., "label": "..."},
      "language": "en-US",
      "sample_rate": 24000,
      "speed": 1.0
    }

and returns one of:

* ``{"sample_rate": 24000, "samples": <float sequence in [-1, 1]>}``
* ``{"sample_rate": 24000, "pcm16_base64": "<base64 little-endian mono>"}``
* ``{"sample_rate": 24000, "wav_path": "/local/path.wav"}`` (mono 16-bit)
* a :class:`Pcm` instance
* ``(sample_rate, samples)``

The service converts the response to mono 16-bit PCM and derives every cue
time from the returned sample count. A backend that cannot run must raise an
exception; failures are recorded and never published as audio.
"""

from __future__ import annotations

import base64
import importlib
import threading
import wave
from pathlib import Path
from typing import Any, Protocol

from .config import VoiceConfig
from .pcm import Pcm


class BackendError(RuntimeError):
    pass


class Backend(Protocol):
    def synthesize(self, text: str, voice: VoiceConfig) -> Pcm: ...


def _pipeline_lang(voice: VoiceConfig) -> str:
    explicit = voice.backend_config.get("kokoro_lang")
    if isinstance(explicit, str) and explicit:
        return explicit
    lang = voice.lang.lower()
    if lang in {"a", "b", "e", "f", "h", "i", "j", "p", "z"}:
        return lang
    if lang.startswith("en-gb") or lang == "en-gb":
        return "b"
    if lang.startswith("en"):
        return "a"
    # Kokoro uses one-letter language packs; let the operator be explicit.
    raise BackendError(
        f"voice {voice.id!r} needs backend_config.kokoro_lang for language {voice.lang!r}"
    )


class KokoroBackend:
    """Lazy ``kokoro.KPipeline`` adapter; 24 kHz mono float PCM from Kokoro."""

    sample_rate = 24000

    def __init__(self, voice: VoiceConfig):
        self._voice = voice
        self._pipeline_lock = threading.Lock()
        self._call_lock = threading.Lock()
        self._pipelines: dict[str, Any] = {}

    def _pipeline(self) -> Any:
        lang = _pipeline_lang(self._voice)
        with self._pipeline_lock:
            pipeline = self._pipelines.get(lang)
            if pipeline is not None:
                return pipeline
            try:
                from kokoro import KPipeline  # type: ignore[import-not-found]
            except ImportError as error:
                raise BackendError(
                    "Kokoro is not installed; install the optional kokoro package "
                    "in the service environment (weights are fetched outside this repo)"
                ) from error
            kwargs: dict[str, Any] = {"lang_code": lang}
            repo_id = self._voice.backend_config.get("repo_id")
            if isinstance(repo_id, str) and repo_id:
                kwargs["repo_id"] = repo_id
            device = self._voice.backend_config.get("device")
            if isinstance(device, str) and device:
                kwargs["device"] = device
            try:
                pipeline = KPipeline(**kwargs)
            except Exception as error:  # noqa: BLE001 - operator backend surface
                raise BackendError(f"cannot construct Kokoro KPipeline: {error}") from error
            self._pipelines[lang] = pipeline
            return pipeline

    def synthesize(self, text: str, voice: VoiceConfig) -> Pcm:
        pipeline = self._pipeline()
        try:
            with self._call_lock:
                chunks = list(pipeline(text, voice=voice.voice, speed=voice.speed))
        except Exception as error:  # noqa: BLE001 - model/runtime failure is reported
            raise BackendError(f"Kokoro synthesis failed: {error}") from error
        audio: list[Pcm] = []
        for chunk in chunks:
            if isinstance(chunk, tuple) and len(chunk) >= 3:
                samples = chunk[2]
            elif hasattr(chunk, "audio"):
                samples = chunk.audio
            else:
                samples = chunk
            pcm = Pcm.from_float_samples(samples, self.sample_rate)
            if pcm.frames:
                audio.append(pcm)
        if not audio:
            raise BackendError("Kokoro returned no audio")
        if len(audio) == 1:
            return audio[0]
        rate = audio[0].sample_rate
        return Pcm(rate, b"".join(chunk.data for chunk in audio))


def _wav_to_pcm(path: Path) -> Pcm:
    try:
        with wave.open(str(path), "rb") as handle:
            channels = handle.getnchannels()
            width = handle.getsampwidth()
            rate = handle.getframerate()
            frames = handle.getnframes()
            data = handle.readframes(frames)
    except (OSError, wave.Error) as error:
        raise BackendError(f"callable returned an unreadable WAV: {error}") from error
    if channels != 1 or width != 2:
        raise BackendError("callable WAV must be mono 16-bit PCM")
    if not data:
        raise BackendError("callable returned an empty WAV")
    return Pcm(rate, data)


def _callable_response_to_pcm(result: Any, fallback_rate: int) -> Pcm:
    if isinstance(result, Pcm):
        return result
    if isinstance(result, tuple) and len(result) == 2 and isinstance(result[0], int):
        return Pcm.from_float_samples(result[1], result[0])
    if not isinstance(result, dict):
        raise BackendError("callable must return a Pcm, (rate, samples), or an object")
    rate_raw = result.get("sample_rate", fallback_rate)
    if not isinstance(rate_raw, int) or isinstance(rate_raw, bool) or not 8000 <= rate_raw <= 192000:
        raise BackendError("callable sample_rate is invalid")
    if "pcm16_base64" in result:
        try:
            data = base64.b64decode(result["pcm16_base64"], validate=True)
        except (TypeError, ValueError) as error:
            raise BackendError(f"callable pcm16_base64 is invalid: {error}") from error
        if len(data) % 2:
            raise BackendError("callable PCM data is not complete 16-bit frames")
        if not data:
            raise BackendError("callable returned no audio")
        return Pcm(rate_raw, data)
    if "samples" in result:
        pcm = Pcm.from_float_samples(result["samples"], rate_raw)
        if not pcm.frames:
            raise BackendError("callable returned no audio")
        return pcm
    if "wav_path" in result:
        path = result["wav_path"]
        if not isinstance(path, (str, Path)):
            raise BackendError("callable wav_path is invalid")
        pcm = _wav_to_pcm(Path(path))
        if pcm.sample_rate != rate_raw:
            raise BackendError("callable WAV sample rate does not match sample_rate")
        return pcm
    raise BackendError("callable response has no samples")


class CallableBackend:
    """Adapter for an operator-provided alternate or premium TTS callable."""

    def __init__(self, voice: VoiceConfig):
        spec = voice.backend_config.get("callable")
        if not isinstance(spec, str) or ":" not in spec:
            raise BackendError(
                f"voice {voice.id!r} with backend 'callable' needs "
                "backend_config.callable = 'package.module:function'"
            )
        module_name, _, attribute = spec.partition(":")
        try:
            module = importlib.import_module(module_name)
        except ImportError as error:
            raise BackendError(f"cannot import callable backend {module_name}: {error}") from error
        function = getattr(module, attribute, None)
        if not callable(function):
            raise BackendError(f"callable backend {spec} is not callable")
        self._function = function
        self._voice = voice

    def synthesize(self, text: str, voice: VoiceConfig) -> Pcm:
        request = {
            "text": text,
            "voice": {**voice.manifest_fields(), "label": voice.label},
            "language": voice.lang,
            "sample_rate": 24000,
            "speed": voice.speed,
        }
        try:
            result = self._function(request)
        except Exception as error:  # noqa: BLE001 - operator backend surface
            raise BackendError(f"callable backend failed: {error}") from error
        return _callable_response_to_pcm(result, 24000)


def create_backend(voice: VoiceConfig) -> Backend:
    if voice.backend == "kokoro":
        return KokoroBackend(voice)
    if voice.backend == "callable":
        return CallableBackend(voice)
    raise BackendError(f"unknown backend {voice.backend!r}")
