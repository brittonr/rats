"""Unicode-safe tokenisation with byte offsets into the EPUB block.

The exporter's sentence ranges are UTF-8 byte ranges. Narration cues must use
the same units as TTS cues, so every token carries the byte offsets of its
original text, not Python character indices.
"""

from __future__ import annotations

import re
import unicodedata
from dataclasses import dataclass

from .exporter import BookExport, Sentence

TOKEN_RE = re.compile(r"[^\W_]+(?:['\u2019][^\W_]+)*", re.UNICODE)


def normalize_token(raw: str) -> str:
    value = unicodedata.normalize("NFKC", raw).casefold()
    value = unicodedata.normalize("NFKD", value)
    value = "".join(character for character in value if not unicodedata.combining(character))
    return value.replace("\u2019", "'").strip("'")


@dataclass(frozen=True)
class TokenSpan:
    text: str
    norm: str
    char_start: int
    char_end: int
    byte_start: int
    byte_end: int


def _byte_offsets(text: str) -> list[int]:
    offsets = [0] * (len(text) + 1)
    total = 0
    for index, character in enumerate(text):
        total += len(character.encode("utf-8"))
        offsets[index + 1] = total
    return offsets


def tokens_in_sentence(sentence: Sentence) -> tuple[TokenSpan, ...]:
    offsets = _byte_offsets(sentence.text)
    spans: list[TokenSpan] = []
    for match in TOKEN_RE.finditer(sentence.text):
        norm = normalize_token(match.group(0))
        if not norm:
            continue
        byte_start = sentence.start + offsets[match.start()]
        byte_end = sentence.start + offsets[match.end()]
        if byte_start < sentence.start or byte_end > sentence.end or byte_end <= byte_start:
            raise ValueError("token falls outside its sentence byte range")
        spans.append(
            TokenSpan(
                text=match.group(0),
                norm=norm,
                char_start=match.start(),
                char_end=match.end(),
                byte_start=byte_start,
                byte_end=byte_end,
            )
        )
    return tuple(spans)


@dataclass(frozen=True)
class SentenceRef:
    chapter_index: int
    sentence_index: int
    sentence: Sentence
    tokens: tuple[TokenSpan, ...]
    first_token: int


@dataclass(frozen=True)
class BookToken:
    global_index: int
    chapter_index: int
    sentence_index: int
    local_index: int
    span: TokenSpan

    @property
    def norm(self) -> str:
        return self.span.norm


@dataclass(frozen=True)
class BookTokenIndex:
    export: BookExport
    sentences: tuple[SentenceRef, ...]
    tokens: tuple[BookToken, ...]
    chapter_sentence_bounds: tuple[tuple[int, int], ...]
    chapter_token_bounds: tuple[tuple[int, int], ...]

    @classmethod
    def build(cls, export: BookExport) -> "BookTokenIndex":
        sentences: list[SentenceRef] = []
        tokens: list[BookToken] = []
        chapter_sentence_bounds: list[tuple[int, int]] = []
        chapter_token_bounds: list[tuple[int, int]] = []
        for chapter_index, chapter in enumerate(export.chapters):
            sentence_start = len(sentences)
            token_start = len(tokens)
            for sentence_index, sentence in enumerate(chapter.sentences):
                spans = tokens_in_sentence(sentence)
                first_token = len(tokens)
                ref = SentenceRef(
                    chapter_index=chapter_index,
                    sentence_index=sentence_index,
                    sentence=sentence,
                    tokens=spans,
                    first_token=first_token,
                )
                sentences.append(ref)
                for local_index, span in enumerate(spans):
                    tokens.append(
                        BookToken(
                            global_index=len(tokens),
                            chapter_index=chapter_index,
                            sentence_index=len(sentences) - 1,
                            local_index=local_index,
                            span=span,
                        )
                    )
            chapter_sentence_bounds.append((sentence_start, len(sentences)))
            chapter_token_bounds.append((token_start, len(tokens)))
        return cls(
            export=export,
            sentences=tuple(sentences),
            tokens=tuple(tokens),
            chapter_sentence_bounds=tuple(chapter_sentence_bounds),
            chapter_token_bounds=tuple(chapter_token_bounds),
        )

    def sentence(self, index: int) -> SentenceRef:
        return self.sentences[index]

    def chapter_tokens(self, chapter_index: int) -> tuple[BookToken, ...]:
        start, end = self.chapter_token_bounds[chapter_index]
        return self.tokens[start:end]


@dataclass(frozen=True)
class AsrWord:
    text: str
    start_ms: int
    end_ms: int


@dataclass(frozen=True)
class AsrToken:
    global_index: int
    word_index: int
    norm: str
    start_ms: int
    end_ms: int


def asr_tokens(words: list[AsrWord]) -> tuple[AsrToken, ...]:
    tokens: list[AsrToken] = []
    for word_index, word in enumerate(words):
        spans = [
            match.group(0)
            for match in TOKEN_RE.finditer(word.text)
            if normalize_token(match.group(0))
        ]
        count = len(spans)
        if not count:
            continue
        duration = max(0, word.end_ms - word.start_ms)
        for index, raw in enumerate(spans):
            norm = normalize_token(raw)
            start = word.start_ms + round(duration * index / count)
            end = word.start_ms + round(duration * (index + 1) / count)
            if end < start:
                end = start
            tokens.append(
                AsrToken(
                    global_index=len(tokens),
                    word_index=word_index,
                    norm=norm,
                    start_ms=start,
                    end_ms=end,
                )
            )
    return tuple(tokens)
