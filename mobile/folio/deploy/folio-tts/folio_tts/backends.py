"""Speech backends.

Kokoro is the default backend and Chatterbox Turbo is the built-in premium
backend. Both are imported lazily, only when a chapter is actually
synthesized. No model file ships with this service and importing this module
does not import torch, numpy, kokoro, or chatterbox.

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

The service converts the response to mono 16-bit PCM and derives sentence cue
times from the returned sample count. A backend may also expose real word or
sentence timings through ``synthesize_group``; grouped synthesis otherwise
requires measured ASR/timing. A backend that cannot run must raise an
exception; failures are recorded and never published as audio.
"""

from __future__ import annotations

import base64
import importlib
import math
import threading
import wave
from dataclasses import dataclass
from pathlib import Path
from typing import Any, Protocol

from .config import VoiceConfig
from .pcm import Pcm, frames_to_ms
from .timing import TimedWord


class BackendError(RuntimeError):
    pass


class Backend(Protocol):
    def synthesize(self, text: str, voice: VoiceConfig) -> Pcm: ...


@dataclass(frozen=True)
class BackendUtterance:
    """One model call's audio plus any timing the model actually exposed."""

    pcm: Pcm
    sentence_times_ms: tuple[tuple[int, int], ...] | None = None
    words: tuple[TimedWord, ...] = ()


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

    def _run(self, text: str, voice: VoiceConfig) -> BackendUtterance:
        pipeline = self._pipeline()
        try:
            with self._call_lock:
                chunks = list(pipeline(text, voice=voice.voice, speed=voice.speed))
        except Exception as error:  # noqa: BLE001 - model/runtime failure is reported
            raise BackendError(f"Kokoro synthesis failed: {error}") from error
        audio: list[Pcm] = []
        words: list[TimedWord] = []
        frame_offset = 0
        for chunk in chunks:
            tokens = None
            if isinstance(chunk, tuple) and len(chunk) >= 3:
                samples = chunk[2]
            elif hasattr(chunk, "audio"):
                samples = chunk.audio
                tokens = getattr(chunk, "tokens", None)
            else:
                samples = chunk
            pcm = Pcm.from_float_samples(samples, self.sample_rate)
            if pcm.frames:
                if tokens:
                    offset_ms = frames_to_ms(frame_offset, self.sample_rate)
                    for token in tokens:
                        token_text = getattr(token, "text", "")
                        start = getattr(token, "start_ts", None)
                        end = getattr(token, "end_ts", None)
                        if (
                            isinstance(token_text, str)
                            and token_text.strip()
                            and isinstance(start, (int, float))
                            and not isinstance(start, bool)
                            and isinstance(end, (int, float))
                            and not isinstance(end, bool)
                        ):
                            start_ms = offset_ms + int(round(float(start) * 1000.0))
                            end_ms = offset_ms + int(round(float(end) * 1000.0))
                            if 0 <= start_ms < end_ms:
                                words.append(
                                    TimedWord(
                                        text=token_text.strip(),
                                        start_ms=start_ms,
                                        end_ms=end_ms,
                                    )
                                )
                audio.append(pcm)
                frame_offset += pcm.frames
        if not audio:
            raise BackendError("Kokoro returned no audio")
        rate = audio[0].sample_rate
        pcm = audio[0] if len(audio) == 1 else Pcm(rate, b"".join(chunk.data for chunk in audio))
        return BackendUtterance(pcm=pcm, words=tuple(words))

    def synthesize(self, text: str, voice: VoiceConfig) -> Pcm:
        return self._run(text, voice).pcm

    def synthesize_group(
        self, texts: tuple[str, ...], voice: VoiceConfig
    ) -> BackendUtterance:
        joined = " ".join(text.strip() for text in texts if text.strip())
        return self._run(joined, voice)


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


_CHATTERBOX_NUMERIC_KNOBS = {
    "repetition_penalty",
    "min_p",
    "top_p",
    "top_k",
    "temperature",
    "exaggeration",
    "cfg_weight",
}


def _chatterbox_device(voice: VoiceConfig) -> str:
    configured = voice.backend_config.get("device", "auto")
    if not isinstance(configured, str) or not configured.strip():
        raise BackendError(f"voice {voice.id!r} backend_config.device must be a string")
    if configured != "auto":
        return configured
    try:
        import torch  # type: ignore[import-not-found]
    except ImportError as error:
        raise BackendError(
            "Chatterbox Turbo needs PyTorch; install chatterbox-tts and its dependencies"
        ) from error
    if torch.cuda.is_available():
        return "cuda"
    if (
        hasattr(torch.backends, "mps")
        and torch.backends.mps.is_available()
    ):
        return "mps"
    return "cpu"


def _chatterbox_generation(voice: VoiceConfig) -> dict[str, Any]:
    kwargs: dict[str, Any] = {}
    for key in _CHATTERBOX_NUMERIC_KNOBS:
        if key not in voice.backend_config:
            continue
        value = voice.backend_config[key]
        if isinstance(value, bool) or not isinstance(value, (int, float)):
            raise BackendError(f"voice {voice.id!r} backend_config.{key} must be numeric")
        number = float(value)
        if not math.isfinite(number):
            raise BackendError(f"voice {voice.id!r} backend_config.{key} must be finite")
        if key == "top_k":
            if not number.is_integer() or number < 1:
                raise BackendError(
                    f"voice {voice.id!r} backend_config.top_k must be a positive integer"
                )
            kwargs[key] = int(number)
        else:
            kwargs[key] = number
    if "norm_loudness" in voice.backend_config:
        value = voice.backend_config["norm_loudness"]
        if not isinstance(value, bool):
            raise BackendError(
                f"voice {voice.id!r} backend_config.norm_loudness must be a boolean"
            )
        kwargs["norm_loudness"] = value
    prompt = voice.backend_config.get("audio_prompt_path")
    if prompt not in (None, ""):
        if not isinstance(prompt, (str, Path)):
            raise BackendError(
                f"voice {voice.id!r} backend_config.audio_prompt_path must be a path"
            )
        kwargs["audio_prompt_path"] = str(prompt)
    return kwargs


def _chatterbox_model_path(voice: VoiceConfig) -> Path | None:
    raw = voice.backend_config.get("model_path")
    if raw in (None, ""):
        return None
    if not isinstance(raw, (str, Path)):
        raise BackendError(
            f"voice {voice.id!r} backend_config.model_path must be a local directory"
        )
    path = Path(raw).expanduser()
    if not path.is_dir():
        raise BackendError(
            f"voice {voice.id!r} backend_config.model_path is not a local directory: {path}"
        )
    return path


_CHATTERBOX_LOCAL_FILES = (
    "ve.safetensors",
    "t3_turbo_v1.safetensors",
    "s3gen_meanflow.safetensors",
    "tokenizer_config.json",
    "vocab.json",
    "merges.txt",
)


def _validate_chatterbox_model_dir(path: Path, *, has_audio_prompt: bool) -> None:
    missing = [name for name in _CHATTERBOX_LOCAL_FILES if not (path / name).is_file()]
    if not has_audio_prompt and not (path / "conds.pt").is_file():
        missing.append("conds.pt")
    if missing:
        raise BackendError(
            "local Chatterbox Turbo directory is incomplete; missing "
            + ", ".join(missing)
            + " (or set backend_config.audio_prompt_path and omit conds.pt)"
        )


class ChatterboxBackend:
    """Lazy official Chatterbox Turbo adapter.

    ``ChatterboxTurboTTS.from_pretrained`` downloads/loads the official model
    weights through its own Hugging Face cache the first time a chapter is
    synthesized. The checkpoint ships a built-in conditionals preset, so the
    default has a usable voice without cloning. Setting
    ``backend_config.audio_prompt_path`` opts into a different reference clip.
    Setting ``backend_config.model_path`` to a complete local checkpoint
    directory uses ``from_local`` instead and never downloads weights.
    """

    sample_rate = 24000

    def __init__(self, voice: VoiceConfig):
        self._voice = voice
        self._model_lock = threading.Lock()
        self._call_lock = threading.Lock()
        self._model: Any = None
        self._model_rate = 24000

    def _load(self) -> Any:
        with self._model_lock:
            if self._model is not None:
                return self._model
            try:
                from chatterbox.tts_turbo import (  # type: ignore[import-not-found]
                    ChatterboxTurboTTS,
                )
            except ImportError as error:
                raise BackendError(
                    "Chatterbox Turbo is not installed; install the optional "
                    "chatterbox-tts package in the service environment"
                ) from error
            device = _chatterbox_device(self._voice)
            model_path = _chatterbox_model_path(self._voice)
            if model_path is not None:
                _validate_chatterbox_model_dir(
                    model_path,
                    has_audio_prompt=self._voice.backend_config.get("audio_prompt_path")
                    not in (None, ""),
                )
            try:
                if model_path is None:
                    model = ChatterboxTurboTTS.from_pretrained(device=device)
                else:
                    model = ChatterboxTurboTTS.from_local(model_path, device)
            except Exception as error:  # noqa: BLE001 - model/runtime import
                raise BackendError(f"cannot load Chatterbox Turbo: {error}") from error
            rate = getattr(model, "sr", None)
            if (
                not isinstance(rate, int)
                or isinstance(rate, bool)
                or not 8000 <= rate <= 192000
            ):
                raise BackendError("Chatterbox Turbo reported an invalid sample rate")
            self._model = model
            self._model_rate = rate
            return model

    def synthesize(self, text: str, voice: VoiceConfig) -> Pcm:
        model = self._load()
        kwargs = _chatterbox_generation(voice)
        try:
            with self._call_lock:
                wav = model.generate(text, **kwargs)
        except Exception as error:  # noqa: BLE001 - model/runtime failure is reported
            raise BackendError(f"Chatterbox Turbo synthesis failed: {error}") from error
        pcm = Pcm.from_float_samples(wav, self._model_rate)
        if not pcm.frames:
            raise BackendError("Chatterbox Turbo returned no audio")
        return pcm


def create_backend(voice: VoiceConfig) -> Backend:
    if voice.backend == "kokoro":
        return KokoroBackend(voice)
    if voice.backend == "callable":
        return CallableBackend(voice)
    if voice.backend == "chatterbox":
        return ChatterboxBackend(voice)
    raise BackendError(f"unknown backend {voice.backend!r}")
