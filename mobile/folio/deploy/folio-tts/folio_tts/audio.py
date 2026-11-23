"""ffmpeg Opus encoding and hash-checked atomic part publication."""

from __future__ import annotations

import os
import subprocess
import tempfile
from contextlib import contextmanager
from dataclasses import dataclass
from pathlib import Path
from typing import BinaryIO, Iterator, Protocol

from .config import EncoderConfig
from .fsutil import sha256_file
from .pcm import Pcm


class AudioError(RuntimeError):
    pass


@dataclass(frozen=True)
class EncodedTemp:
    path: Path
    size: int
    sha256: str
    duration_ms: int


class Encoder(Protocol):
    def encode_temp(self, pcm: Pcm, directory: Path) -> EncodedTemp: ...


class Cutter(Protocol):
    def cut_temp(self, source: Path, start_ms: int, end_ms: int, directory: Path) -> EncodedTemp: ...


def _fsync_file(path: Path) -> None:
    with path.open("rb") as handle:
        os.fsync(handle.fileno())


def _fsync_dir(directory: Path) -> None:
    try:
        fd = os.open(directory, os.O_RDONLY | getattr(os, "O_DIRECTORY", 0))
    except OSError:
        return
    try:
        os.fsync(fd)
    finally:
        os.close(fd)


def publish_temp(temp: EncodedTemp, final: Path, *, max_size: int = 64 * 1024 * 1024) -> None:
    """Re-hash a complete temp file, then atomically rename it into place."""
    temp_path = Path(temp.path)
    if not temp_path.is_file():
        raise AudioError(f"encoded part disappeared: {temp_path}")
    stat = temp_path.stat()
    if stat.st_size != temp.size or stat.st_size <= 0:
        raise AudioError("encoded part size changed before publication")
    if stat.st_size > max_size:
        raise AudioError("encoded part is unreasonably large")
    actual = sha256_file(temp_path)
    if actual != temp.sha256:
        try:
            temp_path.unlink()
        except FileNotFoundError:
            pass
        raise AudioError("encoded part failed its SHA-256 check")
    _fsync_file(temp_path)
    final.parent.mkdir(parents=True, exist_ok=True)
    os.replace(temp_path, final)
    _fsync_dir(final.parent)


def discard_temp(temp: EncodedTemp) -> None:
    try:
        temp.path.unlink()
    except FileNotFoundError:
        pass


def run_ffmpeg(command: list[str], timeout_s: int, *, action: str, output: BinaryIO | None = None) -> None:
    try:
        completed = subprocess.run(
            command,
            stdin=subprocess.DEVNULL,
            stdout=output if output is not None else subprocess.DEVNULL,
            stderr=subprocess.PIPE,
            timeout=timeout_s,
            check=False,
        )
    except FileNotFoundError as error:
        raise AudioError(f"ffmpeg not found: {command[0]}") from error
    except subprocess.TimeoutExpired as error:
        raise AudioError(f"ffmpeg timed out while {action}") from error
    if completed.returncode != 0:
        detail = completed.stderr.decode("utf-8", "replace").strip()[-2000:]
        raise AudioError(f"ffmpeg failed while {action}: {detail or 'no stderr'}")


@contextmanager
def local_recording(path: Path, config: EncoderConfig) -> Iterator[Path]:
    """Yield a local file, or normalize and join one ordered MP3 directory."""
    path = path.expanduser().resolve()
    if path.is_file():
        yield path
        return
    if not path.is_dir():
        raise AudioError(f"recording is not a local file or MP3 directory: {path}")
    tracks = sorted(track for track in path.iterdir() if track.suffix.lower() == ".mp3" and track.is_file())
    if not tracks:
        raise AudioError(f"recording directory contains no MP3 tracks: {path}")

    with tempfile.TemporaryDirectory(prefix="folio-recording-") as temporary:
        raw = Path(temporary) / "joined.pcm"
        joined = Path(temporary) / "joined.flac"
        base = [config.ffmpeg, "-nostdin", "-v", "error", "-xerror"]
        with raw.open("wb") as output:
            for track in tracks:
                before = output.tell()
                run_ffmpeg(
                    [*base, "-f", "mp3", "-i", str(track), "-map", "0:a:0", "-ac", "1",
                     "-ar", str(config.sample_rate), "-f", "s16le", "pipe:1"],
                    900, action=f"decoding {track.name}", output=output,
                )
                if output.tell() == before:
                    raise AudioError(f"recording track contains no decoded audio: {track.name}")
        run_ffmpeg(
            [*base, "-f", "s16le", "-ar", str(config.sample_rate), "-ac", "1", "-i", str(raw),
             "-c:a", "flac", str(joined)], 3600, action="joining MP3 tracks",
        )
        raw.unlink()
        yield joined


def alignment_clip(config: EncoderConfig, source: Path, target: Path, t0: int, t1: int) -> None:
    run_ffmpeg(
        [config.ffmpeg, "-nostdin", "-v", "error", "-y", "-ss", f"{t0 / 1000:.3f}", "-i", str(source),
         "-t", f"{(t1 - t0) / 1000:.3f}", "-map", "0:a:0", "-ac", "1", "-ar", "16000",
         "-c:a", "pcm_s16le", str(target)], 120, action="cutting a forced-alignment window",
    )


class FfmpegEncoder:
    """Encode mono 24 kHz PCM to a mono Ogg Opus part."""

    def __init__(self, config: EncoderConfig, *, timeout_s: int = 300):
        self._config = config
        self._timeout_s = timeout_s

    def encode_temp(self, pcm: Pcm, directory: Path) -> EncodedTemp:
        directory.mkdir(parents=True, exist_ok=True)
        wav_fd, wav_name = tempfile.mkstemp(prefix=".folio-wav-", suffix=".wav", dir=directory)
        out_fd, out_name = tempfile.mkstemp(prefix=".folio-opus-", suffix=".opus", dir=directory)
        os.close(out_fd)
        wav_path = Path(wav_name)
        out_path = Path(out_name)
        try:
            with os.fdopen(wav_fd, "wb") as handle:
                handle.write(pcm.wav_bytes())
                handle.flush()
                os.fsync(handle.fileno())
            command = [
                self._config.ffmpeg,
                "-hide_banner",
                "-loglevel",
                "error",
                "-nostdin",
                "-y",
                "-f",
                "wav",
                "-i",
                str(wav_path),
                "-vn",
                "-ac",
                str(self._config.channels),
                "-ar",
                str(self._config.sample_rate),
                "-c:a",
                "libopus",
                "-b:a",
                self._config.bitrate,
                "-vbr",
                "on",
                "-application",
                "audio",
                "-map_metadata",
                "-1",
                "-f",
                "ogg",
                str(out_path),
            ]
            run_ffmpeg(command, self._timeout_s, action="encoding Opus")
            if not out_path.is_file() or out_path.stat().st_size <= 0:
                raise AudioError("ffmpeg produced no audio")
            return EncodedTemp(
                path=out_path,
                size=out_path.stat().st_size,
                sha256=sha256_file(out_path),
                duration_ms=pcm.duration_ms,
            )
        except BaseException:
            try:
                out_path.unlink()
            except FileNotFoundError:
                pass
            raise
        finally:
            try:
                wav_path.unlink()
            except FileNotFoundError:
                pass


class FfmpegCutter:
    """Cut and encode a span from an operator-supplied local recording."""

    def __init__(self, config: EncoderConfig, *, timeout_s: int = 900):
        self._config = config
        self._timeout_s = timeout_s

    def cut_temp(self, source: Path, start_ms: int, end_ms: int, directory: Path) -> EncodedTemp:
        if start_ms < 0 or end_ms <= start_ms:
            raise AudioError("invalid narration span")
        directory.mkdir(parents=True, exist_ok=True)
        out_fd, out_name = tempfile.mkstemp(prefix=".folio-cut-", suffix=".opus", dir=directory)
        os.close(out_fd)
        out_path = Path(out_name)
        try:
            command = [
                self._config.ffmpeg,
                "-hide_banner",
                "-loglevel",
                "error",
                "-nostdin",
                "-y",
                "-i",
                str(source),
                "-ss",
                f"{start_ms / 1000:.3f}",
                "-t",
                f"{(end_ms - start_ms) / 1000:.3f}",
                "-vn",
                "-map",
                "0:a:0",
                "-ac",
                str(self._config.channels),
                "-ar",
                str(self._config.sample_rate),
                "-c:a",
                "libopus",
                "-b:a",
                self._config.bitrate,
                "-vbr",
                "on",
                "-application",
                "audio",
                "-map_metadata",
                "-1",
                "-f",
                "ogg",
                str(out_path),
            ]
            run_ffmpeg(command, self._timeout_s, action="cutting narration")
            if not out_path.is_file() or out_path.stat().st_size <= 0:
                raise AudioError("ffmpeg produced no narration audio")
            return EncodedTemp(
                path=out_path,
                size=out_path.stat().st_size,
                sha256=sha256_file(out_path),
                duration_ms=end_ms - start_ms,
            )
        except BaseException:
            try:
                out_path.unlink()
            except FileNotFoundError:
                pass
            raise
