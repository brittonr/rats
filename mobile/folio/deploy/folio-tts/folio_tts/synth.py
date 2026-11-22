"""Chapter synthesis: samples -> timed segments -> atomic Opus parts -> manifest."""

from __future__ import annotations

import threading
import uuid
from typing import Callable

from .audio import Encoder, FfmpegEncoder, publish_temp
from .backends import Backend, create_backend
from .config import Config, VoiceConfig
from .exporter import BookExport, ExportChapter, ExportManager, Sentence
from .ids import part_name
from .manifest import ChapterEntry, Manifest, Part, Voice, validate_manifest
from .pcm import Pcm, concatenate, frames_to_ms, ms_to_frames
from .store import AudioStore, BookMeta, VoiceMeta


class SynthesisError(RuntimeError):
    pass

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
        backend = self._backend(voice)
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
        rate: int | None = None

        def entry(duration_ms: int, complete: bool) -> ChapterEntry:
            return ChapterEntry(
                spine=chapter.spine,
                duration_ms=duration_ms,
                complete=complete,
                parts=tuple(parts),
                block_hashes=chapter.block_hashes,
                segments=tuple(segments),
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

        for index, sentence in enumerate(chapter.sentences):
            spoken = sentence.text.strip()
            if not spoken:
                continue
            pcm = backend.synthesize(spoken, voice)
            if rate is None:
                rate = pcm.sample_rate
                target_frames = ms_to_frames(self.config.encoder.target_part_ms, rate)
            elif pcm.sample_rate != rate:
                raise SynthesisError("backend changed sample rate within a chapter")
            if not pcm.frames:
                continue
            sentence_start = chapter_frames
            chapter_frames += pcm.frames
            if part_buffer:
                part_buffer.append(pcm)
            else:
                part_buffer = [pcm]
            part_frames += pcm.frames
            segments.append(
                (
                    sentence.block,
                    sentence.start,
                    sentence.end,
                    frames_to_ms(sentence_start, rate),
                    frames_to_ms(chapter_frames, rate),
                )
            )
            if segments[-1][4] <= segments[-1][3]:
                segments.pop()
            if sentence.after_ms:
                pause = Pcm.silence(rate, sentence.after_ms)
                if pause.frames:
                    part_buffer.append(pause)
                    chapter_frames += pause.frames
                    part_frames += pause.frames
            if target_frames is not None and part_frames >= target_frames:
                flush_part(publish_prefix=index + 1 < len(chapter.sentences))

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
