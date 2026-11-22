"""DRM-free narration import: local audio + timestamped ASR -> Folio pack.

Only operator-supplied local files are read. The service never accepts audio
uploads and never downloads a model during import unless the operator
explicitly chooses ``--faster-whisper``. Published parts use the same flat
Opus format and manifest schema as TTS voices, with ``voice.kind`` set to
``narration`` so the reader can skip chapters absent from the recording.
"""

from __future__ import annotations

import json
import shlex
import subprocess
import tempfile
import uuid
from dataclasses import dataclass, replace
from pathlib import Path
from typing import Callable

from . import ctc
from .alignment import AlignedChapter, AlignedSentence, AlignmentError, NarrationAlignment, align_narration
from .asr import AsrError, parse_words
from .audio import Cutter, FfmpegCutter, alignment_clip, publish_temp
from .config import Config
from .exporter import BookExport
from .ids import part_name, valid_voice_id
from .manifest import ChapterEntry, Manifest, Part, Voice, validate_manifest
from .store import AudioStore, VoiceMeta
from .tokens import AsrWord


class NarrationError(RuntimeError):
    pass


@dataclass(frozen=True)
class NarrationOptions:
    voice_id: str
    narrator: str
    label: str
    licence: str
    attribution: str
    drm_free_confirmed: bool
    replace: bool = False
    model: str = "narration"
    language: str | None = None
    method: str = "asr"


@dataclass(frozen=True)
class NarrationResult:
    book_sha256: str
    voice_id: str
    chapters: int
    omitted_chapters: int
    segments: int
    words: int
    coverage: float
    confidence: float
    anchors: int
    refined_sentences: int
    manifest: Manifest


def refine_words(
    command_template: str,
    *,
    export: BookExport,
    audio: Path,
    words: list[AsrWord],
    timeout_s: int = 600,
) -> list[AsrWord]:
    """Run an operator-provided forced aligner/refiner on local files.

    The command receives ``{input}`` and ``{output}`` placeholders and must be
    supplied as an argv template (no shell). This function is optional; failure
    is reported and never silently falls back.
    """
    command = shlex.split(command_template)
    if not command or not any("{input}" in item for item in command) or not any(
        "{output}" in item for item in command
    ):
        raise NarrationError("refinement command needs {input} and {output} placeholders")
    sentences = []
    for chapter_index, chapter in enumerate(export.chapters):
        for sentence_index, sentence in enumerate(chapter.sentences):
            sentences.append(
                {
                    "chapter": chapter_index,
                    "spine": chapter.spine,
                    "sentence": sentence_index,
                    "block": sentence.block,
                    "start": sentence.start,
                    "end": sentence.end,
                    "text": sentence.text,
                }
            )
    request = {
        "audio": str(audio),
        "language": export.language,
        "sentences": sentences,
        "words": [
            {"text": word.text, "start_ms": word.start_ms, "end_ms": word.end_ms}
            for word in words
        ],
    }
    with tempfile.TemporaryDirectory(prefix="folio-align-") as temporary:
        directory = Path(temporary)
        input_path = directory / "input.json"
        output_path = directory / "words.json"
        input_path.write_text(json.dumps(request, ensure_ascii=False), encoding="utf-8")
        argv = [
            item.replace("{input}", str(input_path)).replace("{output}", str(output_path))
            for item in command
        ]
        try:
            completed = subprocess.run(
                argv,
                stdin=subprocess.DEVNULL,
                stdout=subprocess.PIPE,
                stderr=subprocess.PIPE,
                timeout=timeout_s,
                check=False,
            )
        except FileNotFoundError as error:
            raise NarrationError(f"refinement command not found: {argv[0]}") from error
        except subprocess.TimeoutExpired as error:
            raise NarrationError("refinement command timed out") from error
        if completed.returncode != 0:
            detail = completed.stderr.decode("utf-8", "replace").strip()[-2000:]
            raise NarrationError(f"refinement failed with exit {completed.returncode}: {detail}")
        if not output_path.is_file():
            raise NarrationError("refinement command did not write its output file")
        try:
            raw = json.loads(output_path.read_text(encoding="utf-8"))
        except (OSError, json.JSONDecodeError) as error:
            raise NarrationError(f"refinement output is not JSON: {error}") from error
    try:
        refined = parse_words(raw)
    except AsrError as error:
        raise NarrationError(f"refinement output is invalid: {error}") from error
    if not refined:
        raise NarrationError("refinement output has no words")
    return refined


def refine_anchored(
    alignment: NarrationAlignment, audio: Path, config: Config, language: str,
) -> tuple[NarrationAlignment, int]:
    if language.lower().replace("_", "-").split("-", 1)[0] not in ("", "en"):
        raise NarrationError("--refine-ctc requires English text (set --language en if untagged)")
    sentences = [sentence for chapter in alignment.chapters for sentence in chapter.sentences]
    chapters = []
    count = index = 0
    with tempfile.TemporaryDirectory(prefix="folio-ctc-") as temporary:
        clip = Path(temporary) / "sentence.wav"
        for chapter in alignment.chapters:
            refined = []
            for sentence in chapter.sentences:
                prev = sentences[index - 1].t1 if index else 0
                after = sentences[index + 1].t0 if index + 1 < len(sentences) else sentence.t1 + 150
                index += 1
                # Reserve ASR-only timing for partially matched sentences. A
                # forced aligner cannot recover text the narrator did not say.
                refined.append(sentence)
                if not sentence.words or len(sentence.words) != sentence.total_tokens:
                    continue
                text = sentence.ref.sentence.text
                try:
                    tokens = ctc.transcript(text)
                except ctc.UnsupportedText:
                    continue
                if len(tokens) != len(sentence.words) or prev > sentence.t0 or after < sentence.t1:
                    continue
                left = max((prev + sentence.t0) // 2, sentence.t0 - 150, 0)
                right = min((after + sentence.t1) // 2, sentence.t1 + 150)
                if not 80 <= right - left <= 30_000:
                    continue
                alignment_clip(config.encoder, audio, clip, left, right)
                try:
                    timings = ctc.align({"audio_path": clip, "text": text, "language": language})["words"]
                    words = tuple(
                        replace(word, t0=left + cue["start_ms"], t1=left + cue["end_ms"])
                        for word, cue in zip(sentence.words, timings, strict=True)
                    )
                    cursor = left
                    for word in words:
                        if not cursor <= word.t0 < word.t1 <= right:
                            raise ValueError("CTC timings are outside the anchored window or out of order")
                        cursor = word.t1
                except (ValueError, RuntimeError, OSError) as error:
                    where = f"spine {chapter.spine}, block {sentence.ref.sentence.block}"
                    raise NarrationError(f"CTC refinement failed at {where}: {error}") from error
                refined[-1] = replace(sentence, t0=words[0].t0, t1=words[-1].t1, words=words)
                count += 1
            chapters.append(replace(chapter, sentences=tuple(refined)))
    return replace(alignment, chapters=tuple(chapters)), count


def _voice(options: NarrationOptions, export: BookExport) -> Voice:
    language = options.language or export.language or "und"
    return Voice(
        id=options.voice_id,
        model=options.model,
        voice=options.voice_id,
        lang=language,
        speed=1.0,
        licence=options.licence,
        attribution=options.attribution,
        kind="narration",
        narrator=options.narrator,
    )


def _relative_words(sentence, chapter_start: int, segment_t0: int, segment_t1: int) -> tuple[tuple[int, int, int, int, int], ...]:
    cues: list[tuple[int, int, int, int, int]] = []
    previous_end = segment_t0
    for word in sentence.words:
        t0 = max(segment_t0, min(word.t0 - chapter_start, segment_t1))
        t1 = max(t0, min(word.t1 - chapter_start, segment_t1))
        if t1 <= t0 or t1 <= previous_end:
            continue
        if word.end > sentence.ref.sentence.end or word.start < sentence.ref.sentence.start:
            continue
        cues.append((word.block, word.start, word.end, t0, t1))
        previous_end = t1
    return tuple(cues)


def _build_chapter(
    chapter: AlignedChapter,
    *,
    export: BookExport,
    source: Path,
    voice_dir: Path,
    cutter: Cutter,
    target_part_ms: int,
    lead_ms: int,
    generation: str,
    export_chapter,
) -> ChapterEntry:
    if not chapter.sentences:
        raise NarrationError("cannot publish an empty aligned chapter")
    chapter_start = max(0, min(sentence.t0 for sentence in chapter.sentences) - lead_ms)
    normalized: list[tuple[AlignedSentence, int, int]] = []
    previous_end = 0
    for sentence in chapter.sentences:
        t0 = max(chapter_start, sentence.t0, previous_end)
        t1 = max(t0, sentence.t1)
        if t1 <= t0:
            continue
        normalized.append((sentence, t0, t1))
        previous_end = t1
    if not normalized:
        raise NarrationError("ASR sentence times overlap and cannot be ordered")
    chapter_end = normalized[-1][2]
    if chapter_end <= chapter_start:
        raise NarrationError("aligned chapter has no positive duration")

    parts: list[Part] = []
    part_index = 0
    part_start = chapter_start
    part_sentences: list = []
    last_end = chapter_start

    def flush(cut_end: int) -> None:
        nonlocal part_index, part_start, part_sentences
        if not part_sentences or cut_end <= part_start:
            return
        name = part_name(export_chapter.spine, part_index, generation)
        encoded = cutter.cut_temp(source, part_start, cut_end, voice_dir)
        publish_temp(encoded, voice_dir / name)
        parts.append(
            Part(
                audio=name,
                t0=part_start - chapter_start,
                duration_ms=cut_end - part_start,
                size=encoded.size,
                sha256=encoded.sha256,
            )
        )
        part_index += 1
        part_start = cut_end
        part_sentences = []

    for sentence, clipped_t0, clipped_t1 in normalized:
        if part_sentences and (
            clipped_t0 - part_start >= target_part_ms or clipped_t1 - part_start > target_part_ms
        ):
            flush(clipped_t0)
        part_sentences.append(sentence)
        last_end = max(last_end, clipped_t1)
    flush(last_end)
    if not parts:
        raise NarrationError("narration chapter produced no audio parts")
    if parts[-1].t0 + parts[-1].duration_ms != chapter_end - chapter_start:
        raise NarrationError("narration parts do not cover the chapter")

    segments: list[tuple[int, int, int, int, int]] = []
    words: list[tuple[int, int, int, int, int]] = []
    for sentence, sentence_t0, sentence_t1 in normalized:
        seg_t0 = max(0, sentence_t0 - chapter_start)
        seg_t1 = max(seg_t0, sentence_t1 - chapter_start)
        if seg_t1 <= seg_t0:
            continue
        segments.append(
            (
                sentence.ref.sentence.block,
                sentence.ref.sentence.start,
                sentence.ref.sentence.end,
                seg_t0,
                seg_t1,
            )
        )
        words.extend(_relative_words(sentence, chapter_start, seg_t0, seg_t1))
    if not segments:
        raise NarrationError("narration chapter produced no sentence cues")
    for part in parts:
        for cue in segments:
            if part.t0 <= cue[3] < part.t0 + part.duration_ms and cue[4] > part.t0 + part.duration_ms:
                raise NarrationError("narration sentence spans a part boundary")
    entry = ChapterEntry(
        spine=export_chapter.spine,
        duration_ms=chapter_end - chapter_start,
        complete=not chapter.omitted,
        parts=tuple(parts),
        block_hashes=export_chapter.block_hashes,
        segments=tuple(segments),
        words=tuple(words),
        coverage=round(chapter.coverage, 4),
        confidence=round(chapter.confidence, 4),
    )
    return entry


def import_narration(
    config: Config,
    store: AudioStore,
    export: BookExport,
    *,
    audio: Path,
    words: list[AsrWord],
    options: NarrationOptions,
    cutter: Cutter | None = None,
    generation_factory: Callable[[], str] | None = None,
    refinement: str | None = None,
    ctc_refine: bool = False,
) -> NarrationResult:
    if not options.drm_free_confirmed:
        raise NarrationError("narration import requires confirmation that the recording is DRM-free")
    if not valid_voice_id(options.voice_id) or options.voice_id == "system":
        raise NarrationError("voice id must be a safe ASCII slug")
    audio = Path(audio).expanduser()
    if not audio.is_file():
        raise NarrationError(f"narration audio is not a readable file: {audio}")
    existing = store.load_manifest(export.book_sha256, options.voice_id)
    if existing is not None and not options.replace:
        raise NarrationError("this narration voice already exists; pass --replace to rebuild")
    if existing is not None and existing.voice.kind != "narration":
        raise NarrationError("refusing to replace a synthesized voice pack with a narration import")
    if refinement:
        words = refine_words(refinement, export=export, audio=audio, words=words)
    try:
        alignment = align_narration(export, words, config.narration)
    except AlignmentError as error:
        raise NarrationError(f"narration alignment failed: {error}") from error
    refined_sentences = 0
    if ctc_refine:
        alignment, refined_sentences = refine_anchored(alignment, audio, config, options.language or export.language or "")
    voice = _voice(options, export)
    voice_dir = store.voice_dir(export.book_sha256, options.voice_id)
    voice_dir.mkdir(parents=True, exist_ok=True)
    cutter = cutter or FfmpegCutter(config.encoder)
    generation = (generation_factory or (lambda: uuid.uuid4().hex[:12]))()
    chapters: list[ChapterEntry] = []
    omitted_chapters: list[int] = []
    chapter_reports: list[dict[str, object]] = []
    for chapter in alignment.chapters:
        export_chapter = export.chapter(chapter.spine)
        entry = _build_chapter(
            chapter,
            export=export,
            source=audio,
            voice_dir=voice_dir,
            cutter=cutter,
            target_part_ms=config.encoder.target_part_ms,
            lead_ms=config.narration.lead_ms,
            generation=generation,
            export_chapter=export_chapter,
        )
        chapters.append(entry)
        chapter_reports.append(
            {
                "spine": entry.spine,
                "coverage": entry.coverage,
                "confidence": entry.confidence,
                "sentences": len(entry.segments),
                "omitted_sentences": len(chapter.omitted),
                "words": len(entry.words),
            }
        )
    published_spines = {chapter.spine for chapter in chapters}
    for chapter in export.chapters:
        if chapter.spine not in published_spines:
            omitted_chapters.append(chapter.spine)
    chapters.sort(key=lambda chapter: chapter.spine)
    manifest = Manifest(
        version=1,
        book_sha256=export.book_sha256,
        parser=export.parser,
        voice=voice,
        chapters=chapters,
    )
    validate_manifest(
        manifest,
        expected_sha=export.book_sha256,
        expected_voice=options.voice_id,
        expected_parser=export.parser,
    )
    store.save_manifest(manifest)
    store.write_voice_meta(
        export.book_sha256,
        VoiceMeta(
            id=options.voice_id,
            label=options.label,
            kind="narration",
            model=options.model,
            voice=options.voice_id,
            lang=voice.lang,
            speed=1.0,
            licence=options.licence,
            attribution=options.attribution,
            narrator=options.narrator,
        ),
    )
    coverage = (
        alignment.matched_tokens / alignment.total_tokens if alignment.total_tokens else 0.0
    )
    confidence_values = [chapter.confidence for chapter in chapters]
    confidence = (
        sum(confidence_values) / len(confidence_values) if confidence_values else 0.0
    )
    store.save_narration_state(
        export.book_sha256,
        options.voice_id,
        {
            "version": 1,
            "complete": True,
            "method": options.method,
            "refinement": bool(refinement) or ctc_refine,
            "ctc_refined_sentences": refined_sentences,
            "anchors": alignment.anchor_count,
            "coverage": round(coverage, 4),
            "confidence": round(confidence, 4),
            "chapters": chapter_reports,
            "omitted_chapters": sorted(omitted_chapters),
        },
    )
    store.clear_last_error(export.book_sha256, options.voice_id)
    return NarrationResult(
        book_sha256=export.book_sha256,
        voice_id=options.voice_id,
        chapters=len(chapters),
        omitted_chapters=len(omitted_chapters),
        segments=sum(len(chapter.segments) for chapter in chapters),
        words=sum(len(chapter.words) for chapter in chapters),
        coverage=round(coverage, 4),
        confidence=round(confidence, 4),
        anchors=alignment.anchor_count,
        refined_sentences=refined_sentences,
        manifest=manifest,
    )
