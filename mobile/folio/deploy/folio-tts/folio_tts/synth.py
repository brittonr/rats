"""Chapter synthesis: samples -> timed segments -> atomic Opus parts -> manifest."""

from __future__ import annotations

import threading
import uuid
from dataclasses import dataclass
from typing import Callable

from . import quality, timing
from .audio import Encoder, FfmpegEncoder, publish_temp
from .backends import Backend, BackendUtterance, create_backend
from .config import Config, VoiceConfig
from .exporter import BookExport, ExportChapter, ExportManager, Sentence
from .ids import part_name
from .manifest import ChapterEntry, Manifest, Part, Voice, validate_manifest
from .pcm import Pcm, concatenate, frames_to_ms, ms_to_frames
from .store import AudioStore, BookMeta, VoiceMeta
from .timing import WordCue
from .tokens import TokenSpan, tokens_in_sentence


class SynthesisError(RuntimeError):
    pass


@dataclass(frozen=True)
class SynthesisUnit:
    """One backend call: a single sentence, or an opt-in paragraph run."""

    sentences: tuple[Sentence, ...]
    text: str


@dataclass(frozen=True)
class UnitAudio:
    pcm: Pcm
    sentence_spans_ms: tuple[tuple[int, int], ...]
    words_ms: tuple[tuple[int, int, int, int, int, int], ...]


def _sentence_has_tokens(sentence: Sentence) -> bool:
    try:
        return bool(tokens_in_sentence(sentence))
    except ValueError:
        return False


def plan_units(sentences: tuple[Sentence, ...], expressive) -> tuple[SynthesisUnit, ...]:
    """Group consecutive sentences from one block for a single model call.

    Grouping is opt-in. Interior pauses come from the model's phrasing; the
    exporter sets ``after_ms`` even at ordinary sentence boundaries. Only the
    last sentence's pause is added to the group's PCM. Never cross a block,
    a forced split inside an unbroken word, or the configured caps.
    """
    if not expressive.enabled:
        return tuple(
            SynthesisUnit((sentence,), sentence.text.strip())
            for sentence in sentences
            if sentence.text.strip()
        )
    units: list[SynthesisUnit] = []
    current: list[Sentence] = []
    current_chars = 0

    def flush() -> None:
        nonlocal current, current_chars
        if current:
            units.append(
                SynthesisUnit(
                    tuple(current),
                    " ".join(sentence.text.strip() for sentence in current),
                )
            )
        current = []
        current_chars = 0

    for sentence in sentences:
        spoken = sentence.text.strip()
        if not spoken:
            flush()
            continue
        if not current:
            current = [sentence]
            current_chars = len(spoken)
            continue
        previous = current[-1]
        next_chars = current_chars + 1 + len(spoken)
        if (
            previous.block == sentence.block
            and len(current) < expressive.max_sentences
            and next_chars <= expressive.max_chars
            and sentence.start > previous.end
            and _sentence_has_tokens(previous)
            and _sentence_has_tokens(sentence)
        ):
            current.append(sentence)
            current_chars = next_chars
        else:
            flush()
            current = [sentence]
            current_chars = len(spoken)
    flush()
    return tuple(units)


class SynthesisEngine:
    def __init__(
        self,
        config: Config,
        store: AudioStore,
        exports: ExportManager,
        *,
        encoder: Encoder | None = None,
        backend_factory: Callable[[VoiceConfig], Backend] = create_backend,
        generation_factory: Callable[[], str] | None = None,
    ):
        self.config = config
        self.store = store
        self.exports = exports
        self.encoder = encoder or FfmpegEncoder(config.encoder)
        self.backend_factory = backend_factory
        self.generation_factory = generation_factory or (lambda: uuid.uuid4().hex[:12])
        self._backends: dict[str, Backend] = {}
        self._locks: dict[tuple[str, str], threading.Lock] = {}
        self._guard = threading.Lock()

    def _lock_for(self, sha: str, voice: str) -> threading.Lock:
        with self._guard:
            return self._locks.setdefault((sha, voice), threading.Lock())

    def _backend(self, voice: VoiceConfig) -> Backend:
        with self._guard:
            backend = self._backends.get(voice.id)
            if backend is None:
                backend = self.backend_factory(voice)
                self._backends[voice.id] = backend
            return backend

    def ensure_book_meta(self, export: BookExport) -> BookMeta:
        meta = BookMeta(
            sha256=export.book_sha256,
            title=export.title,
            language=export.language,
            parser=export.parser,
            chapter_count=export.chapter_count,
        )
        existing = self.store.load_book_meta(export.book_sha256)
        if existing != meta:
            self.store.save_book_meta(meta)
        return meta

    def synthesize_chapter(
        self,
        export: BookExport,
        voice: VoiceConfig,
        spine: int,
        *,
        force: bool = False,
        generation: str | None = None,
    ) -> ChapterEntry:
        if voice.kind == "narration":
            raise SynthesisError("narration voice packs are imported, not synthesized")
        chapter = export.chapter(spine)
        lock = self._lock_for(export.book_sha256, voice.id)
        with lock:
            manifest = self.store.load_manifest(export.book_sha256, voice.id)
            if manifest is not None and not force:
                existing = manifest.chapter(spine)
                if existing is not None and existing.complete:
                    return existing
            if manifest is not None and manifest.parser != export.parser:
                raise SynthesisError(
                    "existing manifest was created by a different parser; rebuild the voice pack"
                )
            self.ensure_book_meta(export)
            # A retry or explicit rebuild leaves the previously published
            # timeline seekable until the replacement chapter is complete.
            stream_prefix = manifest is None or manifest.chapter(spine) is None
            if manifest is None:
                manifest = Manifest(
                    version=1,
                    book_sha256=export.book_sha256,
                    parser=export.parser,
                    voice=Voice(
                        id=voice.id,
                        model=voice.model,
                        voice=voice.voice,
                        lang=voice.lang,
                        speed=voice.speed,
                        licence=voice.licence,
                        attribution=voice.attribution,
                        kind=voice.kind,
                        narrator=voice.narrator,
                    ),
                    chapters=[],
                )
            def publish(entry: ChapterEntry) -> None:
                updated = manifest.with_chapter(entry)
                validate_manifest(
                    updated,
                    expected_sha=export.book_sha256,
                    expected_voice=voice.id,
                    expected_parser=export.parser,
                )
                self.store.save_manifest(updated)

            entry = self._synthesize_chapter(
                export,
                voice,
                chapter,
                generation=generation or self.generation_factory(),
                on_prefix=publish if stream_prefix else None,
            )
            publish(entry)
            self.store.write_voice_meta(
                export.book_sha256,
                _voice_meta(voice),
            )
            self.store.clear_last_error(export.book_sha256, voice.id)
            return entry

    def _synthesize_chapter(
        self,
        export: BookExport,
        voice: VoiceConfig,
        chapter: ExportChapter,
        *,
        generation: str,
        on_prefix: Callable[[ChapterEntry], None] | None,
    ) -> ChapterEntry:
        directory = self.store.voice_dir(export.book_sha256, voice.id)
        directory.mkdir(parents=True, exist_ok=True)
        target_frames: int | None = None
        chapter_frames = 0
        part_start_frames = 0
        part_frames = 0
        part_index = 0
        part_buffer: list[Pcm] = []
        parts: list[Part] = []
        segments: list[tuple[int, int, int, int, int]] = []
        words: list[tuple[int, int, int, int, int]] = []
        rate: int | None = None

        def entry(duration_ms: int, complete: bool) -> ChapterEntry:
            return ChapterEntry(
                spine=chapter.spine,
                duration_ms=duration_ms,
                complete=complete,
                parts=tuple(parts),
                block_hashes=chapter.block_hashes,
                segments=tuple(segments),
                words=tuple(words),
            )

        def flush_part(publish_prefix: bool = False) -> None:
            nonlocal part_index, part_start_frames, part_buffer, part_frames
            if not part_buffer:
                return
            assert rate is not None
            pcm = concatenate(part_buffer) if len(part_buffer) > 1 else part_buffer[0]
            start_ms = frames_to_ms(part_start_frames, rate)
            end_ms = frames_to_ms(part_start_frames + pcm.frames, rate)
            if end_ms <= start_ms:
                raise SynthesisError("synthesized part has no measurable duration")
            name = part_name(chapter.spine, part_index, generation)
            encoded = self.encoder.encode_temp(pcm, directory)
            final = directory / name
            publish_temp(encoded, final)
            parts.append(
                Part(
                    audio=name,
                    t0=start_ms,
                    duration_ms=end_ms - start_ms,
                    size=encoded.size,
                    sha256=encoded.sha256,
                )
            )
            part_index += 1
            part_start_frames += pcm.frames
            part_buffer = []
            part_frames = 0
            if publish_prefix and on_prefix is not None:
                on_prefix(entry(end_ms, False))

        units = plan_units(
            chapter.sentences, voice.expressive or self.config.expressive
        )
        for unit_index, unit in enumerate(units):
            unit_audio = self._synthesize_unit(
                voice, unit, unit_index=unit_index, unit_count=len(units)
            )
            pcm = unit_audio.pcm
            if rate is None:
                rate = pcm.sample_rate
                target_frames = ms_to_frames(self.config.encoder.target_part_ms, rate)
            elif pcm.sample_rate != rate:
                raise SynthesisError("backend changed sample rate within a chapter")
            if not pcm.frames:
                raise SynthesisError("backend returned an empty synthesis unit")
            unit_start_frames = chapter_frames
            unit_frames = pcm.frames
            chapter_frames += pcm.frames
            if part_buffer:
                part_buffer.append(pcm)
            else:
                part_buffer = [pcm]
            part_frames += pcm.frames
            if len(unit_audio.sentence_spans_ms) != len(unit.sentences):
                raise SynthesisError("sentence timing count does not match the unit")
            sentence_frame_spans: list[tuple[int, int]] = []
            for sentence, (start_ms, end_ms) in zip(
                unit.sentences, unit_audio.sentence_spans_ms
            ):
                sentence_start = unit_start_frames + min(
                    unit_frames, ms_to_frames(start_ms, rate)
                )
                sentence_end = unit_start_frames + min(
                    unit_frames, ms_to_frames(end_ms, rate)
                )
                if sentence_end <= sentence_start:
                    raise SynthesisError("sentence timing has no measurable duration")
                sentence_frame_spans.append((sentence_start, sentence_end))
                segments.append(
                    (
                        sentence.block,
                        sentence.start,
                        sentence.end,
                        frames_to_ms(sentence_start, rate),
                        frames_to_ms(sentence_end, rate),
                    )
                )
            for sentence_index, block, start, end, word_start, word_end in unit_audio.words_ms:
                if not 0 <= sentence_index < len(sentence_frame_spans):
                    raise SynthesisError("word cue refers to an unknown sentence")
                span_start, span_end = sentence_frame_spans[sentence_index]
                start_frames = unit_start_frames + min(
                    unit_frames, ms_to_frames(word_start, rate)
                )
                end_frames = unit_start_frames + min(
                    unit_frames, ms_to_frames(word_end, rate)
                )
                if (
                    start_frames < span_start
                    or end_frames > span_end
                    or end_frames <= start_frames
                ):
                    raise SynthesisError("word cue falls outside its sentence")
                cue = (
                    block,
                    start,
                    end,
                    frames_to_ms(start_frames, rate),
                    frames_to_ms(end_frames, rate),
                )
                if words and cue[3] < words[-1][4]:
                    raise SynthesisError("word cues are not in non-decreasing time order")
                words.append(cue)
            if unit.sentences[-1].after_ms:
                pause = Pcm.silence(rate, unit.sentences[-1].after_ms)
                if pause.frames:
                    part_buffer.append(pause)
                    chapter_frames += pause.frames
                    part_frames += pause.frames
            if target_frames is not None and part_frames >= target_frames:
                flush_part(publish_prefix=unit_index + 1 < len(units))

        flush_part()
        duration_ms = frames_to_ms(chapter_frames, rate) if rate is not None else 0
        if parts and parts[-1].t0 + parts[-1].duration_ms != duration_ms:
            raise SynthesisError("part timeline does not cover the chapter")
        # Keep sentence boundaries away from part boundaries: the app resumes at
        # the last cue end after downloading one part at a time.
        for cue in segments:
            containing = [part for part in parts if part.t0 <= cue[3] < part.t0 + part.duration_ms]
            if not containing:
                raise SynthesisError("sentence starts outside every part")
            part = containing[0]
            if cue[4] > part.t0 + part.duration_ms:
                raise SynthesisError("sentence spans a part boundary")
        return entry(duration_ms, True)

    def _voice_payload(self, voice: VoiceConfig) -> dict[str, object]:
        return {**voice.manifest_fields(), "label": voice.label}

    def _run_backend(
        self, backend: Backend, voice: VoiceConfig, unit: SynthesisUnit
    ) -> BackendUtterance:
        group = getattr(backend, "synthesize_group", None)
        if callable(group):
            result = group(tuple(sentence.text.strip() for sentence in unit.sentences), voice)
            if isinstance(result, Pcm):
                return BackendUtterance(pcm=result)
            if not isinstance(result, BackendUtterance):
                raise SynthesisError("synthesize_group must return BackendUtterance")
            return result
        return BackendUtterance(pcm=backend.synthesize(unit.text, voice))

    def _tokens_for_unit(
        self, unit: SynthesisUnit
    ) -> tuple[tuple[TokenSpan, ...], ...]:
        try:
            return tuple(tokens_in_sentence(sentence) for sentence in unit.sentences)
        except ValueError as error:
            raise SynthesisError(f"cannot map sentence bytes to tokens: {error}") from error

    @staticmethod
    def _timed_words(words) -> tuple[timing.TimedWord, ...]:
        return tuple(
            timing.TimedWord(text=word.text, start_ms=word.start_ms, end_ms=word.end_ms)
            for word in words
        )

    def _cues_to_words(
        self,
        unit: SynthesisUnit,
        tokens_by_sentence: tuple[tuple[TokenSpan, ...], ...],
        cues: tuple[WordCue, ...],
    ) -> tuple[tuple[int, int, int, int, int, int], ...]:
        words: list[tuple[int, int, int, int, int, int]] = []
        for cue in cues:
            if not 0 <= cue.sentence_index < len(unit.sentences):
                raise SynthesisError("word cue refers to an unknown sentence")
            spans = tokens_by_sentence[cue.sentence_index]
            if not 0 <= cue.token_index < len(spans):
                raise SynthesisError("word cue refers to an unknown token")
            span = spans[cue.token_index]
            sentence = unit.sentences[cue.sentence_index]
            words.append(
                (
                    cue.sentence_index,
                    sentence.block,
                    span.byte_start,
                    span.byte_end,
                    cue.start_ms,
                    cue.end_ms,
                )
            )
        return tuple(words)

    def _asr_for_unit(
        self, voice: VoiceConfig, unit: SynthesisUnit, pcm: Pcm
    ) -> quality.AsrResult:
        asr_config = voice.asr or self.config.asr
        language = quality.asr_language(asr_config.language or voice.lang)
        try:
            return quality.run_asr(
                asr_config,
                pcm,
                reference_text=unit.text,
                language=language or "",
                voice=self._voice_payload(voice),
                ffmpeg=self.config.encoder.ffmpeg,
            )
        except quality.QualityError as error:
            raise SynthesisError(f"ASR failed while verifying synthesized audio: {error}") from error

    def _unit_timing(
        self,
        voice: VoiceConfig,
        unit: SynthesisUnit,
        utterance: BackendUtterance,
        asr_result: quality.AsrResult | None,
    ) -> tuple[
        tuple[tuple[int, int], ...], tuple[tuple[int, int, int, int, int, int], ...]
    ]:
        pcm = utterance.pcm
        duration_ms = pcm.duration_ms
        timing_config = voice.timing or self.config.timing
        asr_config = voice.asr or self.config.asr
        if duration_ms <= 0:
            raise SynthesisError("synthesized unit has no measurable duration")
        if len(unit.sentences) == 1:
            spans = ((0, duration_ms),)
            source = self._timed_words(utterance.words)
            if not source and asr_result is not None and asr_result.words:
                source = self._timed_words(asr_result.words)
            if not source:
                return spans, ()
            tokens_by_sentence = self._tokens_for_unit(unit)
            counts = tuple(len(spans) for spans in tokens_by_sentence)
            flat = tuple(span for spans in tokens_by_sentence for span in spans)
            try:
                cues = timing.cues_for_spans(
                    counts, flat, source, spans, duration_ms
                )
            except timing.TimingError as error:
                raise SynthesisError(f"word timing failed: {error}") from error
            return spans, self._cues_to_words(unit, tokens_by_sentence, cues)

        tokens_by_sentence = self._tokens_for_unit(unit)
        counts = tuple(len(spans) for spans in tokens_by_sentence)
        flat = tuple(span for spans in tokens_by_sentence for span in spans)

        def cues_for_source(
            spans: tuple[tuple[int, int], ...], source
        ) -> tuple[tuple[int, int, int, int, int, int], ...]:
            if not source:
                return ()
            try:
                cues = timing.cues_for_spans(
                    counts, flat, source, spans, duration_ms
                )
            except timing.TimingError as error:
                raise SynthesisError(f"word timing failed: {error}") from error
            return self._cues_to_words(unit, tokens_by_sentence, cues)

        if utterance.sentence_times_ms is not None:
            try:
                spans = timing.validate_sentence_spans(
                    utterance.sentence_times_ms, len(unit.sentences), duration_ms
                )
            except timing.TimingError as error:
                raise SynthesisError(f"model sentence timing failed: {error}") from error
            source = (
                self._timed_words(asr_result.words)
                if asr_result is not None and asr_result.words
                else self._timed_words(utterance.words)
            )
            return spans, cues_for_source(spans, source)

        if timing_config.mode == "callable":
            request = {
                "text": unit.text,
                "language": voice.lang,
                "voice": self._voice_payload(voice),
                "sentences": [
                    {
                        "index": index,
                        "text": sentence.text,
                        "block": sentence.block,
                        "start": sentence.start,
                        "end": sentence.end,
                    }
                    for index, sentence in enumerate(unit.sentences)
                ],
            }
            try:
                result = timing.run_timing_hook(
                    timing_config.callable,
                    pcm,
                    request,
                    sentence_count=len(unit.sentences),
                    duration_ms=duration_ms,
                )
            except (timing.TimingError, quality.QualityError) as error:
                raise SynthesisError(f"operator timing failed: {error}") from error
            if result.sentences is not None:
                source = result.words
                if not source:
                    source = (
                        self._timed_words(asr_result.words)
                        if asr_result is not None and asr_result.words
                        else self._timed_words(utterance.words)
                    )
                return result.sentences, cues_for_source(result.sentences, source)
            try:
                alignment = timing.align_words(
                    counts, flat, result.words, duration_ms
                )
            except timing.TimingError as error:
                raise SynthesisError(f"operator word timing failed: {error}") from error
            return alignment.sentence_spans, self._cues_to_words(
                unit, tokens_by_sentence, alignment.cues
            )

        if asr_config.mode != "off":
            measured = asr_result
            if measured is None:
                measured = self._asr_for_unit(voice, unit, pcm)
            if not measured.words:
                raise SynthesisError(
                    "grouped synthesis needs word timing but ASR returned none"
                )
            try:
                alignment = timing.align_words(
                    counts, flat, self._timed_words(measured.words), duration_ms
                )
            except timing.TimingError as error:
                raise SynthesisError(f"ASR word timing failed: {error}") from error
            return alignment.sentence_spans, self._cues_to_words(
                unit, tokens_by_sentence, alignment.cues
            )

        if utterance.words:
            try:
                alignment = timing.align_words(
                    counts, flat, self._timed_words(utterance.words), duration_ms
                )
            except timing.TimingError as error:
                raise SynthesisError(f"model word timing failed: {error}") from error
            return alignment.sentence_spans, self._cues_to_words(
                unit, tokens_by_sentence, alignment.cues
            )

        raise SynthesisError(
            "grouped synthesis needs real timing: configure asr.mode or "
            "timing.callable, or use a backend that exposes sentence/word times"
        )

    def _synthesize_unit(
        self,
        voice: VoiceConfig,
        unit: SynthesisUnit,
        *,
        unit_index: int,
        unit_count: int,
    ) -> UnitAudio:
        backend = self._backend(voice)
        quality_config = voice.quality or self.config.quality
        attempts = quality_config.retries + 1 if quality_config.enabled else 1
        last_message = ""
        for attempt in range(attempts):
            utterance = self._run_backend(backend, voice, unit)
            if not utterance.pcm.frames:
                raise SynthesisError("backend returned no audio for a synthesis unit")
            asr_result: quality.AsrResult | None = None
            if quality_config.enabled:
                asr_result = self._asr_for_unit(voice, unit, utterance.pcm)
                verification = quality.verify_text(unit.text, asr_result)
                if not verification.accepted(quality_config.min_accuracy):
                    last_message = (
                        f"{verification.errors} token errors in "
                        f"{verification.reference_count} reference tokens"
                    )
                    if attempt + 1 < attempts:
                        continue
                    raise SynthesisError(
                        f"synthesis unit {unit_index + 1}/{unit_count} was rejected "
                        f"by ASR after {attempts} attempt(s): {last_message}"
                    )
            spans, words = self._unit_timing(
                voice, unit, utterance, asr_result
            )
            return UnitAudio(
                pcm=utterance.pcm,
                sentence_spans_ms=spans,
                words_ms=words,
            )
        raise SynthesisError(
            f"synthesis unit {unit_index + 1}/{unit_count} was rejected: {last_message}"
        )


def _voice_meta(voice: VoiceConfig) -> VoiceMeta:
    return VoiceMeta(
        id=voice.id,
        label=voice.label,
        kind=voice.kind,
        model=voice.model,
        voice=voice.voice,
        lang=voice.lang,
        speed=voice.speed,
        licence=voice.licence,
        attribution=voice.attribution,
        narrator=voice.narrator,
    )
