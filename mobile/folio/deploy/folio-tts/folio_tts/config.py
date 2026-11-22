"""Configuration for the Folio audio pack service and batch commands.

Everything is JSON so an operator can review a deployment without importing
the package. Defaults keep the service on loopback, with Kokoro voices listed
but no model imported until a chapter is actually requested.
"""

from __future__ import annotations

import ipaddress
import json
import math
import os
import re
import shlex
from dataclasses import dataclass, field
from pathlib import Path
from typing import Any

from .ids import valid_voice_id


class ConfigError(ValueError):
    pass


DEFAULT_CONFIG_PATH = Path(os.environ.get("FOLIO_TTS_CONFIG", "~/.config/folio-tts/config.json"))


def _default_output() -> str:
    data_home = os.environ.get("XDG_DATA_HOME") or "~/.local/share"
    return str(Path(data_home).expanduser() / "folio-tts" / "audio")


DEFAULT_VOICES: dict[str, dict[str, Any]] = {
    "heart": {
        "label": "Heart · US English",
        "backend": "kokoro",
        "model": "Kokoro-82M",
        "voice": "af_heart",
        "lang": "en-US",
        "backend_config": {"kokoro_lang": "a"},
        "speed": 1.0,
        "licence": "Apache-2.0",
        "attribution": "Kokoro-82M by hexgrad",
        "kind": "tts",
    },
    "bella": {
        "label": "Bella · US English",
        "backend": "kokoro",
        "model": "Kokoro-82M",
        "voice": "af_bella",
        "lang": "en-US",
        "backend_config": {"kokoro_lang": "a"},
        "speed": 1.0,
        "licence": "Apache-2.0",
        "attribution": "Kokoro-82M by hexgrad",
        "kind": "tts",
    },
    "michael": {
        "label": "Michael · US English",
        "backend": "kokoro",
        "model": "Kokoro-82M",
        "voice": "am_michael",
        "lang": "en-US",
        "backend_config": {"kokoro_lang": "a"},
        "speed": 1.0,
        "licence": "Apache-2.0",
        "attribution": "Kokoro-82M by hexgrad",
        "kind": "tts",
    },
    "emma": {
        "label": "Emma · British English",
        "backend": "kokoro",
        "model": "Kokoro-82M",
        "voice": "bf_emma",
        "lang": "en-GB",
        "backend_config": {"kokoro_lang": "b"},
        "speed": 1.0,
        "licence": "Apache-2.0",
        "attribution": "Kokoro-82M by hexgrad",
        "kind": "tts",
    },
}


def _positive_float(value: object, where: str) -> float:
    if not isinstance(value, (int, float)) or isinstance(value, bool):
        raise ConfigError(f"{where} must be a number")
    result = float(value)
    if not math.isfinite(result) or result <= 0:
        raise ConfigError(f"{where} must be finite and positive")
    return result


def _integer(value: object, where: str, *, minimum: int, maximum: int) -> int:
    if not isinstance(value, int) or isinstance(value, bool):
        raise ConfigError(f"{where} must be an integer")
    if value < minimum or value > maximum:
        raise ConfigError(f"{where} must be between {minimum} and {maximum}")
    return value


def _string(value: object, where: str, *, allow_empty: bool = False) -> str:
    if not isinstance(value, str) or (not allow_empty and not value.strip()):
        raise ConfigError(f"{where} must be a non-empty string")
    return value


def _boolean(value: object, where: str) -> bool:
    if not isinstance(value, bool):
        raise ConfigError(f"{where} must be a boolean")
    return value


def _choice(value: object, where: str, choices: set[str]) -> str:
    text = _string(value, where)
    if text not in choices:
        allowed = ", ".join(sorted(choices))
        raise ConfigError(f"{where} must be one of: {allowed}")
    return text


def _command(value: object, where: str) -> tuple[str, ...]:
    if isinstance(value, str):
        parts = shlex.split(value)
    elif isinstance(value, list) and all(isinstance(item, str) for item in value):
        parts = list(value)
    else:
        raise ConfigError(f"{where} must be a string or an array of strings")
    if not parts:
        raise ConfigError(f"{where} must not be empty")
    return tuple(parts)


def _resolve_path(value: object, base: Path, where: str) -> Path:
    text = _string(value, where)
    path = Path(os.path.expandvars(text)).expanduser()
    if not path.is_absolute():
        path = base / path
    return path.resolve(strict=False)


@dataclass(frozen=True)
class LibraryConfig:
    roots: tuple[Path, ...] = ()
    allowlist: Path | None = None


@dataclass(frozen=True)
class ExporterConfig:
    command: tuple[str, ...] = ("folio-audio",)
    timeout_s: int = 120
    max_stdout_bytes: int = 128 * 1024 * 1024


@dataclass(frozen=True)
class EncoderConfig:
    ffmpeg: str = "ffmpeg"
    bitrate: str = "32k"
    bitrate_bps: int = 32000
    sample_rate: int = 24000
    channels: int = 1
    target_part_ms: int = 300_000


@dataclass(frozen=True)
class ServerConfig:
    bind: str = "127.0.0.1"
    port: int = 8765
    tailnet_bind: str = ""
    max_body_bytes: int = 4096


@dataclass(frozen=True)
class QueueConfig:
    max_pending_per_voice: int = 6
    workers: int = 1
    retry_cooldown_ms: int = 30_000


@dataclass(frozen=True)
class NarrationConfig:
    min_sentence_coverage: float = 0.5
    anchor_ngram_min: int = 4
    anchor_ngram_max: int = 8
    window_tokens: int = 20_000
    max_anchors: int = 4096
    rare_token_max: int = 3
    lead_ms: int = 0
    min_confidence: float = 0.0


@dataclass(frozen=True)
class ExpressiveConfig:
    """Opt-in paragraph grouping for autoregressive/expressive TTS."""

    enabled: bool = False
    max_chars: int = 800
    max_sentences: int = 12


@dataclass(frozen=True)
class AsrConfig:
    """Optional real ASR or operator hook for quality and timing."""

    mode: str = "off"
    model: str = "small"
    language: str = ""
    device: str = "auto"
    compute_type: str = "auto"
    callable: str = ""


@dataclass(frozen=True)
class QualityConfig:
    enabled: bool = False
    min_accuracy: float = 0.9
    retries: int = 1


@dataclass(frozen=True)
class TimingConfig:
    mode: str = "off"
    callable: str = ""


@dataclass(frozen=True)
class VoiceConfig:
    id: str
    label: str
    backend: str
    model: str
    voice: str
    lang: str
    speed: float
    licence: str
    attribution: str
    kind: str = "tts"
    narrator: str = ""
    backend_config: dict[str, Any] = field(default_factory=dict)
    expressive: ExpressiveConfig | None = None
    quality: QualityConfig | None = None
    asr: AsrConfig | None = None
    timing: TimingConfig | None = None
    lazy: bool = True

    def manifest_fields(self) -> dict[str, Any]:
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


@dataclass(frozen=True)
class Config:
    path: Path | None
    library: LibraryConfig
    output: Path
    exporter: ExporterConfig
    encoder: EncoderConfig
    server: ServerConfig
    queue: QueueConfig
    narration: NarrationConfig
    voices: dict[str, VoiceConfig]
    expressive: ExpressiveConfig = field(default_factory=ExpressiveConfig)
    asr: AsrConfig = field(default_factory=AsrConfig)
    quality: QualityConfig = field(default_factory=QualityConfig)
    timing: TimingConfig = field(default_factory=TimingConfig)

    def voice(self, voice_id: str) -> VoiceConfig | None:
        return self.voices.get(voice_id)


def _parse_voice(voice_id: str, raw: object) -> VoiceConfig:
    if not valid_voice_id(voice_id) or voice_id == "system":
        raise ConfigError(f"voice id {voice_id!r} is not a safe ASCII slug")
    if not isinstance(raw, dict):
        raise ConfigError(f"voices.{voice_id} must be an object")
    backend = _string(raw.get("backend", "kokoro"), f"voices.{voice_id}.backend")
    if backend not in {"kokoro", "callable", "chatterbox"}:
        raise ConfigError(
            f"voices.{voice_id}.backend must be 'kokoro', 'callable', or 'chatterbox'"
        )
    lang = _string(raw.get("lang", "en"), f"voices.{voice_id}.lang")
    if backend == "chatterbox" and not re.fullmatch(r"en(?:[-_].*)?", lang, re.IGNORECASE):
        raise ConfigError(
            f"voices.{voice_id}: Chatterbox Turbo is English-only; use an en-* lang"
        )
    kind = _string(raw.get("kind", "tts"), f"voices.{voice_id}.kind")
    if not re.fullmatch(r"[a-z][a-z0-9_-]{0,31}", kind):
        raise ConfigError(f"voices.{voice_id}.kind is not a slug")
    speed = _positive_float(raw.get("speed", 1.0), f"voices.{voice_id}.speed")
    if speed > 4.0:
        raise ConfigError(f"voices.{voice_id}.speed is unreasonably large")
    backend_config = raw.get("backend_config", {})
    if not isinstance(backend_config, dict):
        raise ConfigError(f"voices.{voice_id}.backend_config must be an object")
    expressive = (
        _parse_expressive(raw["expressive"], f"voices.{voice_id}.expressive")
        if "expressive" in raw
        else None
    )
    quality = (
        _parse_quality(raw["quality"], f"voices.{voice_id}.quality")
        if "quality" in raw
        else None
    )
    asr = (
        _parse_asr(raw["asr"], f"voices.{voice_id}.asr")
        if "asr" in raw
        else None
    )
    timing = (
        _parse_timing(raw["timing"], f"voices.{voice_id}.timing")
        if "timing" in raw
        else None
    )
    lazy = _boolean(raw.get("lazy", True), f"voices.{voice_id}.lazy")
    return VoiceConfig(
        id=voice_id,
        label=_string(raw.get("label", voice_id), f"voices.{voice_id}.label"),
        backend=backend,
        model=_string(raw.get("model", "unknown"), f"voices.{voice_id}.model"),
        voice=_string(raw.get("voice", voice_id), f"voices.{voice_id}.voice"),
        lang=lang,
        speed=speed,
        licence=_string(raw.get("licence", ""), f"voices.{voice_id}.licence", allow_empty=True),
        attribution=_string(raw.get("attribution", ""), f"voices.{voice_id}.attribution", allow_empty=True),
        kind=kind,
        narrator=_string(raw.get("narrator", ""), f"voices.{voice_id}.narrator", allow_empty=True),
        backend_config=dict(backend_config),
        expressive=expressive,
        quality=quality,
        asr=asr,
        timing=timing,
        lazy=lazy,
    )


def _parse_bitrate(value: object) -> tuple[str, int]:
    if isinstance(value, int) and not isinstance(value, bool):
        bps = value
        text = f"{value // 1000}k"
    elif isinstance(value, str):
        match = re.fullmatch(r"\s*(\d+)\s*([kK])?\s*", value)
        if not match:
            raise ConfigError("encoder.bitrate must look like '32k' or a bit rate")
        bps = int(match.group(1)) * (1000 if match.group(2) else 1)
        text = f"{max(1, bps // 1000)}k"
    else:
        raise ConfigError("encoder.bitrate must be a string or integer")
    if bps < 24000 or bps > 32000:
        raise ConfigError("encoder.bitrate must be between 24k and 32k (mono Opus requirement)")
    return text, bps


def _parse_expressive(raw: object, where: str = "expressive") -> ExpressiveConfig:
    if not isinstance(raw, dict):
        raise ConfigError(f"{where} must be an object")
    return ExpressiveConfig(
        enabled=_boolean(raw.get("enabled", False), f"{where}.enabled"),
        max_chars=_integer(
            raw.get("max_chars", 800),
            f"{where}.max_chars",
            minimum=32,
            maximum=4000,
        ),
        max_sentences=_integer(
            raw.get("max_sentences", 12),
            f"{where}.max_sentences",
            minimum=1,
            maximum=32,
        ),
    )


def _parse_asr(raw: object, where: str = "asr") -> AsrConfig:
    if not isinstance(raw, dict):
        raise ConfigError(f"{where} must be an object")
    mode = _choice(
        raw.get("mode", "off"),
        f"{where}.mode",
        {"off", "faster_whisper", "callable"},
    )
    callable_spec = _string(
        raw.get("callable", ""), f"{where}.callable", allow_empty=True
    )
    if mode == "callable" and not callable_spec:
        raise ConfigError(f"{where}.callable is required when {where}.mode is 'callable'")
    return AsrConfig(
        mode=mode,
        model=_string(raw.get("model", "small"), f"{where}.model"),
        language=_string(raw.get("language", ""), f"{where}.language", allow_empty=True),
        device=_string(raw.get("device", "auto"), f"{where}.device"),
        compute_type=_string(
            raw.get("compute_type", "auto"), f"{where}.compute_type"
        ),
        callable=callable_spec,
    )


def _parse_quality(raw: object, where: str = "quality") -> QualityConfig:
    if not isinstance(raw, dict):
        raise ConfigError(f"{where} must be an object")
    min_accuracy = raw.get("min_accuracy", 0.9)
    if not isinstance(min_accuracy, (int, float)) or isinstance(min_accuracy, bool):
        raise ConfigError(f"{where}.min_accuracy must be a number")
    if not 0 <= float(min_accuracy) <= 1:
        raise ConfigError(f"{where}.min_accuracy must be between 0 and 1")
    return QualityConfig(
        enabled=_boolean(raw.get("enabled", False), f"{where}.enabled"),
        min_accuracy=float(min_accuracy),
        retries=_integer(raw.get("retries", 1), f"{where}.retries", minimum=0, maximum=5),
    )


def _parse_timing(raw: object, where: str = "timing") -> TimingConfig:
    if not isinstance(raw, dict):
        raise ConfigError(f"{where} must be an object")
    mode = _choice(raw.get("mode", "off"), f"{where}.mode", {"off", "callable"})
    callable_spec = _string(
        raw.get("callable", ""), f"{where}.callable", allow_empty=True
    )
    if mode == "callable" and not callable_spec:
        raise ConfigError(f"{where}.callable is required when {where}.mode is 'callable'")
    return TimingConfig(mode=mode, callable=callable_spec)


def load_config(path: Path | str | None = None) -> Config:
    explicit = path is not None or "FOLIO_TTS_CONFIG" in os.environ
    config_path = Path(path or DEFAULT_CONFIG_PATH).expanduser()
    if config_path.exists():
        try:
            raw = json.loads(config_path.read_text(encoding="utf-8"))
        except (OSError, json.JSONDecodeError) as error:
            raise ConfigError(f"cannot read {config_path}: {error}") from error
        if not isinstance(raw, dict):
            raise ConfigError(f"{config_path} must contain a JSON object")
        base_dir = config_path.parent
    else:
        if explicit:
            raise ConfigError(f"configuration file does not exist: {config_path}")
        raw = {}
        base_dir = Path.cwd()

    library = raw.get("library", {})
    if not isinstance(library, dict):
        raise ConfigError("library must be an object")
    roots_raw = library.get("roots", [])
    if not isinstance(roots_raw, list):
        raise ConfigError("library.roots must be an array")
    roots = tuple(_resolve_path(item, base_dir, "library.roots[]") for item in roots_raw)
    allowlist_raw = library.get("allowlist")
    allowlist = (
        _resolve_path(allowlist_raw, base_dir, "library.allowlist")
        if allowlist_raw not in (None, "")
        else None
    )

    output = _resolve_path(raw.get("output", _default_output()), base_dir, "output")

    exporter_raw = raw.get("exporter", {})
    if not isinstance(exporter_raw, dict):
        raise ConfigError("exporter must be an object")
    exporter = ExporterConfig(
        command=_command(exporter_raw.get("command", ["folio-audio"]), "exporter.command"),
        timeout_s=_integer(exporter_raw.get("timeout_s", 120), "exporter.timeout_s", minimum=1, maximum=3600),
        max_stdout_bytes=_integer(
            exporter_raw.get("max_stdout_bytes", 128 * 1024 * 1024),
            "exporter.max_stdout_bytes",
            minimum=1024,
            maximum=1024 * 1024 * 1024,
        ),
    )

    encoder_raw = raw.get("encoder", {})
    if not isinstance(encoder_raw, dict):
        raise ConfigError("encoder must be an object")
    bitrate, bitrate_bps = _parse_bitrate(encoder_raw.get("bitrate", "32k"))
    sample_rate = _integer(encoder_raw.get("sample_rate", 24000), "encoder.sample_rate", minimum=8000, maximum=48000)
    if sample_rate != 24000:
        raise ConfigError("encoder.sample_rate must be 24000 (Folio audio pack contract)")
    channels = _integer(encoder_raw.get("channels", 1), "encoder.channels", minimum=1, maximum=2)
    if channels != 1:
        raise ConfigError("encoder.channels must be 1 (mono Opus requirement)")
    encoder = EncoderConfig(
        ffmpeg=_string(encoder_raw.get("ffmpeg", "ffmpeg"), "encoder.ffmpeg"),
        bitrate=bitrate,
        bitrate_bps=bitrate_bps,
        sample_rate=sample_rate,
        channels=channels,
        target_part_ms=_integer(
            encoder_raw.get("target_part_ms", 300_000),
            "encoder.target_part_ms",
            minimum=1000,
            maximum=3_600_000,
        ),
    )

    server_raw = raw.get("server", {})
    if not isinstance(server_raw, dict):
        raise ConfigError("server must be an object")
    server = ServerConfig(
        bind=_string(server_raw.get("bind", "127.0.0.1"), "server.bind"),
        port=_integer(server_raw.get("port", 8765), "server.port", minimum=1, maximum=65535),
        tailnet_bind=_string(server_raw.get("tailnet_bind", ""), "server.tailnet_bind", allow_empty=True),
        max_body_bytes=_integer(
            server_raw.get("max_body_bytes", 4096),
            "server.max_body_bytes",
            minimum=0,
            maximum=1024 * 1024,
        ),
    )

    queue_raw = raw.get("queue", {})
    if not isinstance(queue_raw, dict):
        raise ConfigError("queue must be an object")
    queue = QueueConfig(
        max_pending_per_voice=_integer(
            queue_raw.get("max_pending_per_voice", 6),
            "queue.max_pending_per_voice",
            minimum=1,
            maximum=64,
        ),
        workers=_integer(queue_raw.get("workers", 1), "queue.workers", minimum=1, maximum=8),
        retry_cooldown_ms=_integer(
            queue_raw.get("retry_cooldown_ms", 30_000),
            "queue.retry_cooldown_ms",
            minimum=0,
            maximum=24 * 60 * 60 * 1000,
        ),
    )

    narration_raw = raw.get("narration", {})
    if not isinstance(narration_raw, dict):
        raise ConfigError("narration must be an object")
    min_coverage = narration_raw.get("min_sentence_coverage", 0.5)
    if not isinstance(min_coverage, (int, float)) or isinstance(min_coverage, bool):
        raise ConfigError("narration.min_sentence_coverage must be a number")
    if not 0 <= float(min_coverage) <= 1:
        raise ConfigError("narration.min_sentence_coverage must be between 0 and 1")
    min_confidence = narration_raw.get("min_confidence", 0.0)
    if not isinstance(min_confidence, (int, float)) or isinstance(min_confidence, bool):
        raise ConfigError("narration.min_confidence must be a number")
    if not 0 <= float(min_confidence) <= 1:
        raise ConfigError("narration.min_confidence must be between 0 and 1")
    narration = NarrationConfig(
        min_sentence_coverage=float(min_coverage),
        anchor_ngram_min=_integer(
            narration_raw.get("anchor_ngram_min", 4),
            "narration.anchor_ngram_min",
            minimum=2,
            maximum=12,
        ),
        anchor_ngram_max=_integer(
            narration_raw.get("anchor_ngram_max", 8),
            "narration.anchor_ngram_max",
            minimum=2,
            maximum=16,
        ),
        window_tokens=_integer(
            narration_raw.get("window_tokens", 20_000),
            "narration.window_tokens",
            minimum=1000,
            maximum=200_000,
        ),
        max_anchors=_integer(
            narration_raw.get("max_anchors", 4096),
            "narration.max_anchors",
            minimum=32,
            maximum=100_000,
        ),
        rare_token_max=_integer(
            narration_raw.get("rare_token_max", 3),
            "narration.rare_token_max",
            minimum=1,
            maximum=50,
        ),
        lead_ms=_integer(narration_raw.get("lead_ms", 0), "narration.lead_ms", minimum=0, maximum=10_000),
        min_confidence=float(min_confidence),
    )
    if narration.anchor_ngram_max < narration.anchor_ngram_min:
        raise ConfigError("narration.anchor_ngram_max must be >= anchor_ngram_min")

    expressive = _parse_expressive(raw.get("expressive", {}))
    asr = _parse_asr(raw.get("asr", {}))
    quality = _parse_quality(raw.get("quality", {}))
    timing = _parse_timing(raw.get("timing", {}))
    if quality.enabled and asr.mode == "off":
        raise ConfigError(
            "quality.enabled requires asr.mode 'faster_whisper' or 'callable'"
        )

    voices_raw = raw.get("voices", DEFAULT_VOICES)
    if voices_raw is None:
        voices_raw = {}
    if not isinstance(voices_raw, dict):
        raise ConfigError("voices must be an object keyed by voice id")
    voices = {voice_id: _parse_voice(voice_id, value) for voice_id, value in voices_raw.items()}
    for voice_id, voice in voices.items():
        effective_quality = voice.quality or quality
        effective_asr = voice.asr or asr
        if effective_quality.enabled and effective_asr.mode == "off":
            raise ConfigError(
                f"voices.{voice_id}: quality.enabled requires an effective ASR mode"
            )

    # Environment overrides are intentionally narrow and explicit.
    if os.environ.get("FOLIO_TTS_OUTPUT"):
        output = Path(os.environ["FOLIO_TTS_OUTPUT"]).expanduser().resolve(strict=False)
    if os.environ.get("FOLIO_TTS_BOOKS"):
        roots = tuple(
            Path(item).expanduser().resolve(strict=False)
            for item in os.environ["FOLIO_TTS_BOOKS"].split(os.pathsep)
            if item
        )
    if os.environ.get("FOLIO_TTS_ALLOWLIST"):
        allowlist = Path(os.environ["FOLIO_TTS_ALLOWLIST"]).expanduser().resolve(strict=False)
    if os.environ.get("FOLIO_TTS_EXPORTER"):
        exporter = ExporterConfig(
            command=_command(os.environ["FOLIO_TTS_EXPORTER"], "FOLIO_TTS_EXPORTER"),
            timeout_s=exporter.timeout_s,
            max_stdout_bytes=exporter.max_stdout_bytes,
        )
    if os.environ.get("FOLIO_TTS_FFMPEG"):
        encoder = EncoderConfig(
            ffmpeg=os.environ["FOLIO_TTS_FFMPEG"],
            bitrate=encoder.bitrate,
            bitrate_bps=encoder.bitrate_bps,
            sample_rate=encoder.sample_rate,
            channels=encoder.channels,
            target_part_ms=encoder.target_part_ms,
        )
    if os.environ.get("FOLIO_TTS_BIND"):
        server = ServerConfig(
            bind=os.environ["FOLIO_TTS_BIND"],
            port=server.port,
            tailnet_bind=server.tailnet_bind,
            max_body_bytes=server.max_body_bytes,
        )
    if os.environ.get("FOLIO_TTS_PORT"):
        server = ServerConfig(
            bind=server.bind,
            port=_integer(int(os.environ["FOLIO_TTS_PORT"]), "FOLIO_TTS_PORT", minimum=1, maximum=65535),
            tailnet_bind=server.tailnet_bind,
            max_body_bytes=server.max_body_bytes,
        )

    return Config(
        path=config_path if config_path.exists() else None,
        library=LibraryConfig(roots=roots, allowlist=allowlist),
        output=output,
        exporter=exporter,
        encoder=encoder,
        server=server,
        queue=queue,
        narration=narration,
        voices=voices,
        expressive=expressive,
        asr=asr,
        quality=quality,
        timing=timing,
    )


def is_loopback(host: str) -> bool:
    if host == "localhost":
        return True
    try:
        return ipaddress.ip_address(host).is_loopback
    except ValueError:
        return False
