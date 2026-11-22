"""Bounded sentence/word timing for grouped synthesis.

Grouping consecutive sentences into one model call is only useful when the
resulting audio can be split back onto the edition's sentence and word byte
ranges. This module accepts two honest sources of timing:

* model-supplied sentence spans, or word timestamps from the backend;
* timestamps measured on the actual synthesized audio by faster-whisper or an
  operator/CTC callable.

It never interpolates timings from character counts. If the selected source
cannot place every sentence, grouped synthesis fails closed instead of
publishing a plausible-looking timeline.
"""

from __future__ import annotations

import math
import tempfile
from dataclasses import dataclass
from pathlib import Path
from typing import Any, Sequence

from .asr import parse_words
from .pcm import Pcm
from .quality import edit_ops, load_callable, normalized_tokens
from .tokens import TokenSpan


class TimingError(RuntimeError):
    pass


ROUNDING_TOLERANCE_MS = 2


@dataclass(frozen=True)
class TimedWord:
    text: str
    start_ms: int
    end_ms: int


@dataclass(frozen=True)
class TimingResult:
    sentences: tuple[tuple[int, int], ...] | None = None
    words: tuple[TimedWord, ...] = ()


@dataclass(frozen=True)
class WordCue:
    sentence_index: int
    token_index: int
    start_ms: int
    end_ms: int


@dataclass(frozen=True)
class Alignment:
    sentence_spans: tuple[tuple[int, int], ...]
    cues: tuple[WordCue, ...]


def _milliseconds(value: Any, where: str) -> int:
    if isinstance(value, bool) or not isinstance(value, (int, float)):
        raise TimingError(f"{where} must be milliseconds")
    number = float(value)
    if not math.isfinite(number):
        raise TimingError(f"{where} must be finite")
    return int(round(number))


def _span(raw: Any, where: str) -> tuple[int, int]:
    if isinstance(raw, dict):
        if "start_ms" in raw or "end_ms" in raw:
            start = _milliseconds(raw.get("start_ms"), f"{where}.start_ms")
            end = _milliseconds(raw.get("end_ms"), f"{where}.end_ms")
        elif "t0" in raw or "t1" in raw:
            start = _milliseconds(raw.get("t0"), f"{where}.t0")
            end = _milliseconds(raw.get("t1"), f"{where}.t1")
        else:
            raise TimingError(f"{where} needs start_ms/end_ms")
        return start, end
    if isinstance(raw, (list, tuple)) and len(raw) == 2:
        return _milliseconds(raw[0], f"{where}[0]"), _milliseconds(raw[1], f"{where}[1]")
    raise TimingError(f"{where} must be an object or a two-element array")


def validate_sentence_spans(
    spans: Sequence[tuple[int, int]], sentence_count: int, duration_ms: int
) -> tuple[tuple[int, int], ...]:
    """Validate model/operator sentence spans against the actual unit audio."""
    if sentence_count <= 0:
        raise TimingError("a synthesis unit must contain at least one sentence")
    if duration_ms <= 0:
        raise TimingError("a unit with timing must have audio")
    if len(spans) != sentence_count:
        raise TimingError(
            f"timing has {len(spans)} sentence spans for {sentence_count} sentences"
        )
    parsed: list[tuple[int, int]] = []
    previous_end = 0
    for index, (start, end) in enumerate(spans):
        if start < 0 or end <= start or end > duration_ms:
            raise TimingError(
                f"sentence span {index} [{start}, {end}) is outside 0..{duration_ms}"
            )
        if start < previous_end:
            raise TimingError(f"sentence span {index} overlaps the previous sentence")
        parsed.append((start, end))
        previous_end = end
    return tuple(parsed)


def parse_timing_result(
    raw: Any, *, sentence_count: int, duration_ms: int
) -> TimingResult:
    """Parse an operator timing hook response.

    Accepted forms::

        {"sentences": [{"start_ms": 0, "end_ms": 420}, ...]}
        {"sentences": [[0, 420], ...]}
        {"words": [{"text": "The", "start_ms": 0, "end_ms": 120}, ...]}
        [{"text": "The", "start_ms": 0, "end_ms": 120}, ...]

    A word list is aligned to the edition tokens by the caller. A sentence
    list must match the number of sentences in the unit and cover its audio
    without overlaps.
    """
    sentences_raw: Any = None
    words_raw: Any = None
    if isinstance(raw, dict):
        sentences_raw = raw.get("sentences")
        if sentences_raw is None:
            sentences_raw = raw.get("sentence_times")
        words_raw = raw.get("words")
        if sentences_raw is None and words_raw is None:
            raise TimingError("timing response needs sentences or words")
    elif isinstance(raw, list):
        looks_like_words = any(
            isinstance(item, dict) and ("text" in item or "word" in item)
            for item in raw
        )
        if looks_like_words:
            words_raw = raw
        elif (
            len(raw) == sentence_count
            and all(isinstance(item, (list, tuple)) and len(item) == 2 for item in raw)
        ):
            sentences_raw = raw
        else:
            words_raw = raw
    else:
        raise TimingError("timing response must be an object or array")

    sentences: tuple[tuple[int, int], ...] | None = None
    if sentences_raw is not None:
        if not isinstance(sentences_raw, list):
            raise TimingError("timing.sentences must be an array")
        spans: list[tuple[int, int]] = []
        for index, item in enumerate(sentences_raw):
            if isinstance(item, dict) and "index" in item:
                declared = item.get("index")
                if declared != index:
                    raise TimingError("timing sentence indexes must be in reading order")
            spans.append(_span(item, f"timing.sentences[{index}]"))
        sentences = validate_sentence_spans(spans, sentence_count, duration_ms)

    words: tuple[TimedWord, ...] = ()
    if words_raw is not None:
        try:
            parsed_words = parse_words({"words": words_raw})
        except Exception as error:  # noqa: BLE001 - reuse ASR validation
            raise TimingError(f"timing words are invalid: {error}") from error
        words = tuple(
            TimedWord(text=word.text, start_ms=word.start_ms, end_ms=word.end_ms)
            for word in parsed_words
        )
    return TimingResult(sentences=sentences, words=words)


def _bounded_word(word: TimedWord, duration_ms: int) -> tuple[int, int] | None:
    start = word.start_ms
    end = word.end_ms
    if -ROUNDING_TOLERANCE_MS <= start < 0:
        start = 0
    if duration_ms <= end <= duration_ms + ROUNDING_TOLERANCE_MS:
        end = duration_ms
    if start < 0 or end <= start or end > duration_ms:
        return None
    return start, end


def _hypothesis_tokens(
    words: Sequence[TimedWord],
) -> tuple[list[str], list[TimedWord], bool]:
    tokens: list[str] = []
    token_words: list[TimedWord] = []
    ambiguous = False
    for word in words:
        norms = normalized_tokens(word.text)
        if not norms:
            continue
        if len(norms) > 1:
            ambiguous = True
        for norm in norms:
            tokens.append(norm)
            token_words.append(word)
    return tokens, token_words, ambiguous


def _sentence_lookup(
    sentence_token_counts: Sequence[int],
) -> tuple[list[int], list[int]]:
    sentence_for_token: list[int] = []
    local_for_token: list[int] = []
    for sentence_index, count in enumerate(sentence_token_counts):
        if count < 0:
            raise TimingError("sentence token counts must not be negative")
        for local_index in range(count):
            sentence_for_token.append(sentence_index)
            local_for_token.append(local_index)
    return sentence_for_token, local_for_token


def cues_for_spans(
    sentence_token_counts: Sequence[int],
    reference_tokens: Sequence[TokenSpan],
    words: Sequence[TimedWord],
    spans: Sequence[tuple[int, int]],
    duration_ms: int,
) -> tuple[WordCue, ...]:
    """Exact word cues, or none.

    Word cues are optional. They are emitted only when every edition token is
    matched one-to-one and the measured times fit inside the sentence spans.
    Partial or overlapping word maps are omitted rather than published as a
    misleading timeline.
    """
    if not words or not reference_tokens:
        return ()
    if len(spans) != len(sentence_token_counts):
        return ()
    hyp_tokens, token_words, ambiguous = _hypothesis_tokens(words)
    if ambiguous:
        return ()
    ops = edit_ops([token.norm for token in reference_tokens], hyp_tokens)
    if any(op.kind != "match" for op in ops):
        return ()
    sentence_for_token, local_for_token = _sentence_lookup(sentence_token_counts)
    if len(ops) != len(reference_tokens) or len(reference_tokens) != len(sentence_for_token):
        return ()
    cues: list[WordCue] = []
    previous_end = 0
    for op in ops:
        assert op.reference_index is not None and op.hypothesis_index is not None
        word = token_words[op.hypothesis_index]
        bounded = _bounded_word(word, duration_ms)
        if bounded is None:
            return ()
        start, end = bounded
        sentence_index = sentence_for_token[op.reference_index]
        span_start, span_end = spans[sentence_index]
        if start < span_start or end > span_end:
            return ()
        if start < previous_end:
            return ()
        cues.append(
            WordCue(
                sentence_index=sentence_index,
                token_index=local_for_token[op.reference_index],
                start_ms=start,
                end_ms=end,
            )
        )
        previous_end = end
    return tuple(cues)


def align_words(
    sentence_token_counts: Sequence[int],
    reference_tokens: Sequence[TokenSpan],
    words: Sequence[TimedWord],
    duration_ms: int,
) -> Alignment:
    """Derive sentence spans from measured word times.

    Each sentence needs at least one exactly matched, usable word. Boundaries
    between sentences bisect the silence between the last word of one sentence
    and the first word of the next; the unit's leading and trailing audio stay
    with the first and last sentence. No word time is invented.
    """
    if not sentence_token_counts:
        raise TimingError("a unit must contain at least one sentence")
    if len(reference_tokens) != sum(sentence_token_counts):
        raise TimingError("reference token counts do not match the sentence map")
    hyp_tokens, token_words, _ambiguous = _hypothesis_tokens(words)
    if not hyp_tokens:
        raise TimingError("timing has no recognised words")
    ops = edit_ops([token.norm for token in reference_tokens], hyp_tokens)
    sentence_for_token, _local_for_token = _sentence_lookup(sentence_token_counts)
    words_by_sentence: list[list[tuple[int, int]]] = [
        [] for _ in sentence_token_counts
    ]
    for op in ops:
        if op.kind != "match" or op.reference_index is None or op.hypothesis_index is None:
            continue
        word = token_words[op.hypothesis_index]
        bounded = _bounded_word(word, duration_ms)
        if bounded is None:
            continue
        words_by_sentence[sentence_for_token[op.reference_index]].append(bounded)

    first_starts: list[int] = []
    last_ends: list[int] = []
    for index, timed in enumerate(words_by_sentence):
        if not timed:
            raise TimingError(
                f"sentence {index} has no recognised word timing; refusing to guess"
            )
        timed.sort()
        first_starts.append(timed[0][0])
        last_ends.append(timed[-1][1])
    for index in range(1, len(first_starts)):
        if first_starts[index] < last_ends[index - 1]:
            raise TimingError("word timings overlap between consecutive sentences")

    spans: list[tuple[int, int]] = []
    cursor = 0
    for index in range(len(sentence_token_counts)):
        start = cursor
        if index + 1 == len(sentence_token_counts):
            end = duration_ms
        else:
            end = (last_ends[index] + first_starts[index + 1]) // 2
        if end <= start:
            raise TimingError(f"sentence {index} has an empty time span")
        if first_starts[index] < start or last_ends[index] > end:
            raise TimingError(f"sentence {index} words fall outside its time span")
        spans.append((start, end))
        cursor = end
    spans = list(validate_sentence_spans(spans, len(sentence_token_counts), duration_ms))
    cues = cues_for_spans(
        sentence_token_counts,
        reference_tokens,
        words,
        spans,
        duration_ms,
    )
    return Alignment(sentence_spans=tuple(spans), cues=cues)


def run_timing_hook(
    spec: str,
    pcm: Pcm,
    request: dict[str, Any],
    *,
    sentence_count: int,
    duration_ms: int,
) -> TimingResult:
    """Run an operator/CTC aligner against the actual synthesized audio."""
    function = load_callable(spec, "timing.callable")
    with tempfile.TemporaryDirectory(prefix="folio-tts-timing-") as directory:
        audio_path = Path(directory) / "audio.wav"
        audio_path.write_bytes(pcm.wav_bytes())
        payload = dict(request)
        payload["audio_path"] = str(audio_path)
        payload["sample_rate"] = pcm.sample_rate
        try:
            raw = function(payload)
        except Exception as error:  # noqa: BLE001 - operator hook surface
            raise TimingError(f"timing.callable failed: {error}") from error
    return parse_timing_result(
        raw, sentence_count=sentence_count, duration_ms=duration_ms
    )
