"""Render a blind listening set through the same pipeline as Folio packs."""

from __future__ import annotations

import csv
import html
import json
import random
import subprocess
import sys
from dataclasses import dataclass
from pathlib import Path
from tempfile import TemporaryDirectory
from time import perf_counter

from .asr import AsrError, transcribe_with_faster_whisper
from .audio import AudioError
from .config import Config, VoiceConfig
from .exporter import BookExport, ExportChapter, ExportError, ExportManager
from .manifest import ChapterEntry, ManifestError
from .store import AudioStore, StoreError
from .synth import SynthesisEngine, SynthesisError


class AuditionError(RuntimeError):
    pass


@dataclass(frozen=True)
class Case:
    title: str
    book: BookExport
    chapter: ExportChapter


@dataclass(frozen=True)
class Scorer:
    model: str
    device: str
    compute_type: str

    def score(self, audio: Path, case: Case, voice: VoiceConfig) -> dict[str, int | float | str | None]:
        from .quality import word_error_counts

        language = (case.book.language or voice.lang).replace("_", "-").split("-", 1)[0].lower()
        words = transcribe_with_faster_whisper(
            audio, self.model, language=language or None, device=self.device, compute_type=self.compute_type,
        )
        reference = " ".join(sentence.text for sentence in case.chapter.sentences)
        errors, count = word_error_counts(reference, " ".join(word.text for word in words))
        return {"model": self.model, "errors": errors, "reference_words": count, "wer": errors / count if count else None}


def _clip(config: Config, store: AudioStore, case: Case, voice: str, chapter: ChapterEntry, target: Path) -> None:
    if not chapter.parts or not chapter.duration_ms:
        raise AuditionError("this chapter has no audio to compare")
    directory = store.voice_dir(case.book.book_sha256, voice)
    # File names come from validated, locally generated Part entries. Remux
    # rather than re-encode so the audition uses the same Opus packets as Folio.
    index = directory / "audition.concat"
    try:
        index.write_text("".join(f"file {part.audio}\n" for part in chapter.parts), encoding="utf-8")
        result = subprocess.run(
            [config.encoder.ffmpeg, "-nostdin", "-v", "error", "-f", "concat", "-safe", "1", "-i", str(index),
             "-map", "0:a:0", "-map_metadata", "-1", "-c:a", "copy", "-f", "ogg", str(target)],
            capture_output=True, timeout=180, check=False,
        )
        if result.returncode:
            raise AuditionError(f"ffmpeg could not assemble the clip: {result.stderr.decode(errors='replace').strip()}")
        if not target.stat().st_size:
            raise AuditionError("ffmpeg returned an empty listening clip")
    except subprocess.TimeoutExpired as error:
        raise AuditionError("ffmpeg timed out assembling the listening clip") from error
    finally:
        index.unlink(missing_ok=True)


def run_audition(
    config: Config,
    cases: list[Case],
    voices: list[VoiceConfig],
    out: Path,
    *,
    seed: int,
    scorer: Scorer | None,
) -> dict[str, int | str]:
    if not cases or len(voices) < 2:
        raise AuditionError("select at least one chapter and two distinct voices")
    try:
        out.mkdir(mode=0o700, parents=True, exist_ok=False)
    except FileExistsError as error:
        raise AuditionError("audition output already exists; choose a new directory") from error

    rng = random.Random(seed)
    attempts: list[dict[str, object]] = []
    sections: list[str] = []
    # A fresh store never reuses cached production audio or alters its index.
    with TemporaryDirectory(prefix="render-", dir=out) as scratch:
        store = AudioStore(Path(scratch))
        engine = SynthesisEngine(config, store, ExportManager(config))
        for case_number, case in enumerate(cases, start=1):
            order = rng.sample(voices, len(voices))
            sections.append(f"<h2>{html.escape(case.title)}</h2>")
            for clip_number, voice in enumerate(order, start=1):
                clip = f"case-{case_number:02d}-clip-{clip_number:02d}"
                print(f"folio-tts: rendering {clip}", file=sys.stderr)
                path = out / f"{clip}.opus"
                row: dict[str, object] = {
                    "case": case.title, "book_sha256": case.book.book_sha256, "spine": case.chapter.spine,
                    "clip": clip, "voice": voice.manifest_fields(), "audio_seconds": None,
                    "render_seconds": None, "rtf": None, "asr": None,
                }
                try:
                    start = perf_counter()
                    chapter = engine.synthesize_chapter(case.book, voice, case.chapter.spine, force=True)
                    elapsed = perf_counter() - start
                    _clip(config, store, case, voice.id, chapter, path)
                    seconds = chapter.duration_ms / 1000
                    row.update(audio_seconds=seconds, render_seconds=round(elapsed, 4), rtf=round(elapsed / seconds, 4))
                except (AuditionError, SynthesisError, ExportError, ManifestError, StoreError, AudioError, OSError) as error:
                    path.unlink(missing_ok=True)
                    row["render_error"] = str(error)
                if path.is_file():
                    sections.append(
                        f'<p>{clip}<br><audio controls preload="none" src="{path.name}"></audio></p>'
                    )
                    if scorer is not None:
                        try:
                            row["asr"] = scorer.score(path, case, voice)
                        except AsrError as error:
                            row["asr_error"] = str(error)
                else:
                    sections.append(f"<p>{clip}: unavailable</p>")
                attempts.append(row)

    (out / "listen.html").write_text(
        '<!doctype html><meta charset="utf-8"><meta name="viewport" content="width=device-width">'
        '<title>Folio voice audition</title><h1>Folio voice audition</h1>'
        '<p>Listen before opening the answer key. Record your choices in scores.csv.</p>\n' + "\n".join(sections),
        encoding="utf-8",
    )
    (out / "answer-key.json").write_text(
        json.dumps({"seed": seed, "clips": attempts}, ensure_ascii=False, indent=2) + "\n", encoding="utf-8",
    )
    with (out / "scores.csv").open("w", encoding="utf-8", newline="") as handle:
        writer = csv.writer(handle)
        writer.writerow(("clip", "naturalness", "pronunciation", "stability", "notes"))
        writer.writerows((row["clip"], "", "", "", "") for row in attempts if "render_error" not in row)
    return {
        "listen": str(out / "listen.html"),
        "clips": sum("render_error" not in row for row in attempts),
        "failures": sum("render_error" in row or "asr_error" in row for row in attempts),
    }
