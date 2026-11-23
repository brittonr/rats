"""Bounded narration alignment against timestamped ASR.

Rare, unique normalized phrases anchor the recording to the ebook. Alignment
then runs per chapter inside a window bounded by the next chapter's first
anchor, so a missing or extra edition passage cannot drift the rest of the
book. Sentences below the coverage floor are omitted rather than given
fabricated timings.
"""

from __future__ import annotations

import bisect
from collections import Counter
from dataclasses import dataclass
from difflib import SequenceMatcher

from .config import NarrationConfig
from .exporter import BookExport
from .tokens import AsrToken, BookTokenIndex, SentenceRef, asr_tokens
from .tokens import AsrWord


class AlignmentError(RuntimeError):
    pass


@dataclass(frozen=True)
class Anchor:
    book_start: int
    book_end: int
    asr_start: int
    asr_end: int
    chapter_index: int
    length: int


@dataclass(frozen=True)
class AlignedWord:
    block: int
    start: int
    end: int
    t0: int
    t1: int


@dataclass(frozen=True)
class AlignedSentence:
    ref: SentenceRef
    t0: int
    t1: int
    words: tuple[AlignedWord, ...]
    matched_tokens: int
    total_tokens: int


@dataclass(frozen=True)
class AlignedChapter:
    chapter_index: int
    spine: int
    sentences: tuple[AlignedSentence, ...]
    coverage: float
    confidence: float
    total_tokens: int
    matched_tokens: int
    asr_window: tuple[int, int]
    omitted: tuple[SentenceRef, ...]


@dataclass(frozen=True)
class NarrationAlignment:
    chapters: tuple[AlignedChapter, ...]
    anchor_count: int
    total_tokens: int
    matched_tokens: int
    total_asr_tokens: int


def find_anchors(index: BookTokenIndex, asr: tuple[AsrToken, ...], config: NarrationConfig) -> tuple[Anchor, ...]:
    if not index.tokens or not asr:
        return ()
    norms = [token.norm for token in index.tokens]
    counts = Counter(norms)
    rare_positions = [position for position, norm in enumerate(norms) if counts[norm] <= config.rare_token_max]
    if not rare_positions:
        return ()
    minimum = config.anchor_ngram_min
    maximum = config.anchor_ngram_max
    windows: set[tuple[int, int]] = set()
    for position in rare_positions:
        for length in range(minimum, maximum + 1):
            start_low = max(0, position - length + 1)
            start_high = min(position, len(norms) - length)
            for start in range(start_low, start_high + 1):
                windows.add((start, length))
    phrase_counts: dict[tuple[str, ...], int] = {}
    phrase_first: dict[tuple[str, ...], int] = {}
    for start, length in windows:
        phrase = tuple(norms[start : start + length])
        phrase_counts[phrase] = phrase_counts.get(phrase, 0) + 1
        phrase_first.setdefault(phrase, start)
    phrases = {phrase for phrase, count in phrase_counts.items() if count == 1}
    if not phrases:
        return ()

    asr_norms = [token.norm for token in asr]
    asr_occurrences: dict[tuple[str, ...], list[int]] = {}
    for start in range(len(asr_norms)):
        for length in range(minimum, maximum + 1):
            if start + length > len(asr_norms):
                break
            phrase = tuple(asr_norms[start : start + length])
            if phrase in phrases:
                asr_occurrences.setdefault(phrase, []).append(start)

    candidates: list[Anchor] = []
    for phrase in phrases:
        positions = asr_occurrences.get(phrase)
        if positions is None or len(positions) != 1:
            continue
        book_start = phrase_first[phrase]
        book_end = book_start + len(phrase)
        if book_end > len(index.tokens):
            continue
        chapter_index = index.tokens[book_start].chapter_index
        asr_start = positions[0]
        candidates.append(
            Anchor(
                book_start=book_start,
                book_end=book_end,
                asr_start=asr_start,
                asr_end=asr_start + len(phrase),
                chapter_index=chapter_index,
                length=len(phrase),
            )
        )
    candidates.sort(key=lambda anchor: (-anchor.length, anchor.book_start, anchor.asr_start))

    accepted: list[Anchor] = []
    book_starts: list[int] = []
    for candidate in candidates:
        if len(accepted) >= config.max_anchors:
            break
        position = bisect.bisect_left(book_starts, candidate.book_start)
        if position:
            previous = accepted[position - 1]
            if candidate.book_start < previous.book_end or candidate.asr_start < previous.asr_end:
                continue
        if position < len(accepted):
            following = accepted[position]
            if candidate.book_end > following.book_start or candidate.asr_end > following.asr_start:
                continue
        accepted.insert(position, candidate)
        book_starts.insert(position, candidate.book_start)
    return tuple(accepted)


def _normalise_words(
    matches: list[tuple[int, int]],
    sentence: SentenceRef,
    asr: tuple[AsrToken, ...],
) -> tuple[AlignedWord, ...]:
    words: list[AlignedWord] = []
    previous_end = 0
    for local_index, asr_index in matches:
        if local_index >= len(sentence.tokens):
            continue
        span = sentence.tokens[local_index]
        token = asr[asr_index]
        t0 = max(previous_end, token.start_ms)
        t1 = max(t0, token.end_ms)
        if t1 > t0:
            words.append(
                AlignedWord(
                    block=sentence.sentence.block,
                    start=span.byte_start,
                    end=span.byte_end,
                    t0=t0,
                    t1=t1,
                )
            )
            previous_end = t1
    return tuple(words)


def align_narration(
    export: BookExport,
    words: list[AsrWord],
    config: NarrationConfig,
) -> NarrationAlignment:
    index = BookTokenIndex.build(export)
    asr = asr_tokens(words)
    if not index.tokens:
        return NarrationAlignment((), 0, 0, 0, len(asr))
    if not asr:
        raise AlignmentError("ASR produced no timestamped tokens")
    anchors = find_anchors(index, asr, config)
    anchor_by_chapter: dict[int, list[Anchor]] = {}
    for anchor in anchors:
        anchor_by_chapter.setdefault(anchor.chapter_index, []).append(anchor)
    for values in anchor_by_chapter.values():
        values.sort(key=lambda anchor: anchor.book_start)

    total_chapters = len(export.chapters)
    # Boundary for chapter i is the first anchor in any later chapter.
    boundary_for: list[int | None] = [None] * total_chapters
    nearest: int | None = None
    for chapter_index in range(total_chapters - 1, -1, -1):
        boundary_for[chapter_index] = nearest
        anchors_here = anchor_by_chapter.get(chapter_index)
        if anchors_here:
            nearest = anchors_here[0].asr_start

    asr_norms = [token.norm for token in asr]
    cursor = 0
    aligned_chapters: list[AlignedChapter] = []
    total_matched = 0
    for chapter_index, chapter in enumerate(export.chapters):
        chapter_tokens = index.chapter_tokens(chapter_index)
        if not chapter_tokens:
            continue
        window_start = max(0, min(cursor, len(asr)))
        boundary = boundary_for[chapter_index]
        candidate_end = boundary if boundary is not None else len(asr)
        maximum_window = max(config.window_tokens, len(chapter_tokens) * 3 + 256)
        window_end = min(len(asr), candidate_end, window_start + maximum_window)
        if window_end < window_start:
            window_end = window_start
        if window_end <= window_start:
            continue
        chapter_norms = [token.norm for token in chapter_tokens]
        window_norms = asr_norms[window_start:window_end]
        matcher = SequenceMatcher(None, chapter_norms, window_norms, autojunk=False)
        mapping: dict[int, int] = {}
        max_matched_asr = -1
        for block in matcher.get_matching_blocks():
            for offset in range(block.size):
                local = block.a + offset
                target = window_start + block.b + offset
                mapping[local] = target
                max_matched_asr = max(max_matched_asr, target)
        if max_matched_asr >= 0:
            cursor = max(cursor, max_matched_asr + 1)
        total_tokens = len(chapter_tokens)
        chapter_sentence_span = index.chapter_sentence_bounds[chapter_index]
        aligned: list[AlignedSentence] = []
        omitted: list[SentenceRef] = []
        accepted_matches = 0
        for sentence_global in range(*chapter_sentence_span):
            ref = index.sentences[sentence_global]
            if not ref.tokens:
                continue
            local_matches: list[tuple[int, int]] = []
            for local_index in range(len(ref.tokens)):
                absolute = ref.first_token + local_index - index.chapter_token_bounds[chapter_index][0]
                target = mapping.get(absolute)
                if target is not None:
                    local_matches.append((local_index, target))
            ratio = len(local_matches) / len(ref.tokens)
            if ratio < config.min_sentence_coverage or not local_matches:
                omitted.append(ref)
                continue
            token_times = [(local, asr[target]) for local, target in local_matches]
            t0 = min(token.start_ms for _local, token in token_times)
            t1 = max(token.end_ms for _local, token in token_times)
            if t1 < t0:
                omitted.append(ref)
                continue
            aligned.append(
                AlignedSentence(
                    ref=ref,
                    t0=t0,
                    t1=t1,
                    words=_normalise_words(local_matches, ref, asr),
                    matched_tokens=len(local_matches),
                    total_tokens=len(ref.tokens),
                )
            )
            accepted_matches += len(local_matches)
        total_matched += accepted_matches
        coverage = accepted_matches / total_tokens if total_tokens else 0.0
        precision = accepted_matches / max(1, window_end - window_start)
        recall = accepted_matches / total_tokens if total_tokens else 0.0
        confidence = 2 * precision * recall / (precision + recall) if precision + recall else 0.0
        if aligned and confidence >= config.min_confidence:
            aligned_chapters.append(
                AlignedChapter(
                    chapter_index=chapter_index,
                    spine=chapter.spine,
                    sentences=tuple(aligned),
                    coverage=coverage,
                    confidence=confidence,
                    total_tokens=total_tokens,
                    matched_tokens=accepted_matches,
                    asr_window=(window_start, window_end),
                    omitted=tuple(omitted),
                )
            )
        else:
            # Keep the cursor honest when a whole chapter is absent from the
            # recording; later chapters still get their own anchors.
            if not mapping and boundary is not None:
                cursor = max(cursor, boundary)
    return NarrationAlignment(
        chapters=tuple(aligned_chapters),
        anchor_count=len(anchors),
        total_tokens=len(index.tokens),
        matched_tokens=total_matched,
        total_asr_tokens=len(asr),
    )
