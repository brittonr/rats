"""Normalized token-level word error and optional ASR verification.

TTS quality checks must compare what was actually spoken with the edition
text. Both sides are normalised with the same Unicode-aware tokenizer used
for narration alignment, so case, compatibility forms, combining marks and
curly apostrophes do not create false mismatches. Insertions and deletions are
counted exactly like substitutions: this is Levenshtein distance over token
sequences, not a length-only comparison.
"""

from __future__ import annotations

import importlib
import tempfile
import unicodedata
from dataclasses import dataclass
from pathlib import Path
from typing import Any, Callable, Sequence

from .asr import (
    AsrError,
    AsrWord,
    parse_words,
    transcribe_pcm_with_faster_whisper,
)
from .config import AsrConfig
from .pcm import Pcm
from .tokens import TOKEN_RE, normalize_token


class QualityError(RuntimeError):
    pass


def normalized_tokens(text: str) -> tuple[str, ...]:
    """Return normalized word tokens in order.

    The whole string is NFKC-normalised before tokenisation so full-width
    punctuation and compatibility characters split the same way as their
    canonical forms. ``normalize_token`` then casefolds each token.
    """
    if not isinstance(text, str):
        raise TypeError("text must be a string")
    tokens: list[str] = []
    for match in TOKEN_RE.finditer(unicodedata.normalize("NFKC", text)):
        norm = normalize_token(match.group(0))
        if norm:
            tokens.append(norm)
    return tuple(tokens)


@dataclass(frozen=True)
class EditOp:
    """One token-level edit operation in reading order."""

    kind: str  # "match", "substitute", "insert", "delete"
    reference_index: int | None
    hypothesis_index: int | None


def _edit_matrix(reference: Sequence[str], hypothesis: Sequence[str]) -> list[list[int]]:
    rows = len(reference) + 1
    columns = len(hypothesis) + 1
    matrix = [[0] * columns for _ in range(rows)]
    for column in range(1, columns):
        matrix[0][column] = column
    for row in range(1, rows):
        matrix[row][0] = row
        previous = matrix[row - 1]
        current = matrix[row]
        reference_token = reference[row - 1]
        for column in range(1, columns):
            substitution = previous[column - 1] + (reference_token != hypothesis[column - 1])
            deletion = previous[column] + 1
            insertion = current[column - 1] + 1
            current[column] = min(substitution, deletion, insertion)
    return matrix


def edit_ops(reference: Sequence[str], hypothesis: Sequence[str]) -> tuple[EditOp, ...]:
    """Minimum token edit script.

    Ties prefer an exact match, then a substitution, then a deletion. The
    ordering is deterministic so timing and quality regressions do not depend
    on dictionary iteration or insertion order.
    """
    matrix = _edit_matrix(reference, hypothesis)
    row = len(reference)
    column = len(hypothesis)
    reverse: list[EditOp] = []
    while row > 0 or column > 0:
        if row > 0 and column > 0 and reference[row - 1] == hypothesis[column - 1]:
            if matrix[row][column] == matrix[row - 1][column - 1]:
                reverse.append(EditOp("match", row - 1, column - 1))
                row -= 1
                column -= 1
                continue
        if row > 0 and column > 0:
            substitution = matrix[row - 1][column - 1] + (
                reference[row - 1] != hypothesis[column - 1]
            )
            if matrix[row][column] == substitution:
                reverse.append(EditOp("substitute", row - 1, column - 1))
                row -= 1
                column -= 1
                continue
        if row > 0 and matrix[row][column] == matrix[row - 1][column] + 1:
            reverse.append(EditOp("delete", row - 1, None))
            row -= 1
            continue
        if column > 0:
            reverse.append(EditOp("insert", None, column - 1))
            column -= 1
            continue
        raise QualityError("edit matrix backtrace made no progress")
    reverse.reverse()
    return tuple(reverse)


def error_counts_from_tokens(
    reference: Sequence[str], hypothesis: Sequence[str]
) -> tuple[int, int]:
    """Return ``(errors, reference_count)`` with O(min(n, m)) memory.

    Levenshtein distance is symmetric for insert/delete/substitute costs, so
    the shorter sequence is used for the columns. This is exact, not a
    heuristic diff, and therefore remains suitable for chapter-level WER.
    """
    reference_count = len(reference)
    if len(hypothesis) > len(reference):
        reference, hypothesis = hypothesis, reference
    previous = list(range(len(hypothesis) + 1))
    for row, reference_token in enumerate(reference, start=1):
        current = [row] + [0] * len(hypothesis)
        for column, hypothesis_token in enumerate(hypothesis, start=1):
            current[column] = min(
                previous[column] + 1,
                current[column - 1] + 1,
                previous[column - 1] + (reference_token != hypothesis_token),
            )
        previous = current
    return previous[-1], reference_count


def word_error_counts(reference: str, hypothesis: str) -> tuple[int, int]:
    """Normalized token-level WER numerator and reference token count.

    The caller computes ``errors / reference_count`` when the count is
    nonzero. Insertions, deletions and substitutions each contribute one
    error.
    """
    return error_counts_from_tokens(
        normalized_tokens(reference), normalized_tokens(hypothesis)
    )


def word_error_rate(reference: str, hypothesis: str) -> float | None:
    errors, count = word_error_counts(reference, hypothesis)
    return None if count == 0 else errors / count


def acceptable_errors(errors: int, reference_count: int, min_accuracy: float) -> bool:
    """Whether a unit meets the configured normalized token accuracy."""
    if not 0 <= min_accuracy <= 1:
        raise QualityError("min_accuracy must be between 0 and 1")
    if reference_count == 0:
        return errors == 0
    return errors / reference_count <= (1.0 - min_accuracy) + 1e-9


def asr_language(value: str) -> str | None:
    """Convert a voice locale to the short language code ASR engines expect."""
    text = (value or "").replace("_", "-").strip()
    if not text:
        return None
    return text.split("-", 1)[0].lower() or None


def load_callable(spec: str, where: str) -> Callable[[dict[str, Any]], Any]:
    if not isinstance(spec, str) or ":" not in spec:
        raise QualityError(f"{where} must be 'package.module:function'")
    module_name, _, attribute = spec.partition(":")
    if not module_name or not attribute:
        raise QualityError(f"{where} must be 'package.module:function'")
    try:
        module = importlib.import_module(module_name)
    except Exception as error:  # noqa: BLE001 - operator plugin import
        raise QualityError(f"cannot import {where} module {module_name}: {error}") from error
    function = getattr(module, attribute, None)
    if not callable(function):
        raise QualityError(f"{where} {spec} is not callable")
    return function


@dataclass(frozen=True)
class AsrResult:
    text: str
    words: tuple[AsrWord, ...] = ()


def _result_from_response(raw: Any, where: str) -> AsrResult:
    if isinstance(raw, str):
        return AsrResult(text=raw)
    if isinstance(raw, list):
        try:
            words = tuple(parse_words(raw))
        except AsrError as error:
            raise QualityError(f"{where} words are invalid: {error}") from error
        return AsrResult(text=" ".join(word.text for word in words), words=words)
    if not isinstance(raw, dict):
        raise QualityError(
            f"{where} must return a transcript string, ASR word JSON, or an object"
        )
    text = raw.get("text")
    if text is not None and not isinstance(text, str):
        raise QualityError(f"{where} response text must be a string")
    words: tuple[AsrWord, ...] = ()
    if isinstance(raw.get("words"), list) or isinstance(raw.get("segments"), list):
        try:
            words = tuple(parse_words(raw))
        except AsrError as error:
            raise QualityError(f"{where} words are invalid: {error}") from error
    if text is None:
        if not words:
            raise QualityError(f"{where} response has neither text nor words")
        text = " ".join(word.text for word in words)
    return AsrResult(text=text, words=words)


def run_asr(
    config: AsrConfig,
    pcm: Pcm,
    *,
    reference_text: str,
    language: str,
    voice: dict[str, Any] | None = None,
    ffmpeg: str = "ffmpeg",
) -> AsrResult:
    """Run the configured ASR engine against synthesized PCM.

    ``faster_whisper`` uses the optional package and its normal local/Hugging
    Face cache. ``callable`` is an operator hook and receives the request
    documented in the README; it must not be treated as sandboxed.
    """
    if config.mode == "off":
        raise QualityError("ASR is not configured")
    if config.mode == "faster_whisper":
        try:
            words = transcribe_pcm_with_faster_whisper(
                pcm,
                config.model,
                language=language or None,
                device=config.device,
                compute_type=config.compute_type,
                ffmpeg=ffmpeg,
            )
        except AsrError as error:
            raise QualityError(str(error)) from error
        return AsrResult(
            text=" ".join(word.text for word in words),
            words=tuple(words),
        )
    if config.mode == "callable":
        with tempfile.TemporaryDirectory(prefix="folio-tts-asr-") as directory:
            audio_path = Path(directory) / "audio.wav"
            audio_path.write_bytes(pcm.wav_bytes())
            function = load_callable(config.callable, "asr.callable")
            request = {
                "audio_path": str(audio_path),
                "text": reference_text,
                "language": language,
                "sample_rate": pcm.sample_rate,
                "voice": voice or {},
            }
            try:
                raw = function(request)
            except Exception as error:  # noqa: BLE001 - operator hook surface
                raise QualityError(f"asr.callable failed: {error}") from error
            return _result_from_response(raw, "asr.callable")
    raise QualityError(f"unknown asr.mode {config.mode!r}")


@dataclass(frozen=True)
class Verification:
    errors: int
    reference_count: int
    hypothesis: str
    words: tuple[AsrWord, ...] = ()

    @property
    def word_error_rate(self) -> float | None:
        return None if self.reference_count == 0 else self.errors / self.reference_count

    def accepted(self, min_accuracy: float) -> bool:
        return acceptable_errors(self.errors, self.reference_count, min_accuracy)


def verify_text(
    reference: str,
    result: AsrResult,
) -> Verification:
    errors, count = word_error_counts(reference, result.text)
    verification = Verification(
        errors=errors,
        reference_count=count,
        hypothesis=result.text,
        words=result.words,
    )
    return verification
