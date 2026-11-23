"""Mono 16-bit PCM helpers. No third-party imports are required here."""

from __future__ import annotations

import io
import math
import sys
import wave
from array import array
from dataclasses import dataclass


def frames_to_ms(frames: int, sample_rate: int) -> int:
    if sample_rate <= 0:
        raise ValueError("sample_rate must be positive")
    return (frames * 1000 + sample_rate // 2) // sample_rate


def ms_to_frames(duration_ms: int, sample_rate: int) -> int:
    if duration_ms < 0:
        raise ValueError("duration_ms must be non-negative")
    if sample_rate <= 0:
        raise ValueError("sample_rate must be positive")
    return (duration_ms * sample_rate + 500) // 1000


def _little_endian_int16(samples: array) -> bytes:
    if sys.byteorder != "little":
        samples = array("h", samples)
        samples.byteswap()
    return samples.tobytes()


@dataclass(frozen=True)
class Pcm:
    """Mono signed 16-bit little-endian samples."""

    sample_rate: int
    data: bytes

    def __post_init__(self) -> None:
        if self.sample_rate <= 0:
            raise ValueError("sample_rate must be positive")
        if len(self.data) % 2:
            raise ValueError("PCM data must contain complete 16-bit frames")

    @property
    def frames(self) -> int:
        return len(self.data) // 2

    @property
    def duration_ms(self) -> int:
        return frames_to_ms(self.frames, self.sample_rate)

    def wav_bytes(self) -> bytes:
        buffer = io.BytesIO()
        with wave.open(buffer, "wb") as handle:
            handle.setnchannels(1)
            handle.setsampwidth(2)
            handle.setframerate(self.sample_rate)
            handle.writeframes(self.data)
        return buffer.getvalue()

    @classmethod
    def silence(cls, sample_rate: int, duration_ms: int) -> "Pcm":
        frames = ms_to_frames(duration_ms, sample_rate)
        return cls(sample_rate, b"\x00\x00" * frames)

    @classmethod
    def from_float_samples(cls, samples: object, sample_rate: int) -> "Pcm":
        """Convert finite floats in ``[-1, 1]`` to int16 PCM.

        NumPy arrays use a vectorised path when NumPy is importable (Kokoro's
        own dependency). Plain iterables fall back to a stdlib loop.
        """
        if hasattr(samples, "detach"):  # torch.Tensor
            samples = samples.detach().cpu().numpy()
        try:
            import numpy  # type: ignore[import-not-found]

            values = numpy.asarray(samples, dtype=numpy.float32).reshape(-1)
            values = numpy.clip(values, -1.0, 1.0)
            pcm = (values * 32767.0).astype("<i2")
            return cls(sample_rate, pcm.tobytes())
        except ImportError:
            pass
        out = array("h")
        for value in samples:  # type: ignore[union-attr]
            number = float(value)
            if not math.isfinite(number):
                number = 0.0
            number = max(-1.0, min(1.0, number))
            out.append(int(round(number * 32767.0)))
        return cls(sample_rate, _little_endian_int16(out))


def concatenate(parts: list[Pcm]) -> Pcm:
    if not parts:
        raise ValueError("cannot concatenate zero PCM chunks")
    rate = parts[0].sample_rate
    if any(part.sample_rate != rate for part in parts):
        raise ValueError("cannot concatenate PCM at different sample rates")
    return Pcm(rate, b"".join(part.data for part in parts))
