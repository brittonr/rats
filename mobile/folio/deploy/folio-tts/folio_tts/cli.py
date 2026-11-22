"""Command line: serve the pack API, synthesize offline, or import narration."""

from __future__ import annotations

import argparse
import json
import secrets
import sys
from dataclasses import replace
from pathlib import Path

from .asr import AsrError, load_words, transcribe_with_faster_whisper
from .audition import AuditionError, Case, Scorer, run_audition
from .audio import AudioError, local_recording
from .config import Config, ConfigError, VoiceConfig, is_loopback, load_config
from .exporter import BookExport, ExportError, ExportManager, export_to_dict, run_export
from .library import BookLibrary, BookNotFound, LibraryError
from .manifest import ManifestError
from .narration import NarrationError, NarrationOptions, import_narration
from .server import build_service, create_http_server
from .store import AudioStore, StoreError
from .synth import SynthesisEngine, SynthesisError


def _config(args: argparse.Namespace) -> Config:
    config = load_config(args.config)
    if getattr(args, "out", None):
        config = replace(config, output=Path(args.out).expanduser().resolve(strict=False))
    return config


def _print_json(value: object) -> None:
    print(json.dumps(value, ensure_ascii=False, indent=2))


def _book_path(value: str, config: Config) -> Path:
    path = Path(value).expanduser()
    if path.is_file():
        return path.resolve()
    if len(value) == 64 and all(character in "0123456789abcdef" for character in value):
        try:
            return BookLibrary(config.library).resolve(value)
        except BookNotFound as error:
            raise ExportError("book is not in the server allow-list") from error
        except LibraryError as error:
            raise ExportError(str(error)) from error
    raise ExportError(f"book is neither a local EPUB nor a known SHA-256: {value}")


def _cmd_export(args: argparse.Namespace) -> int:
    config = _config(args)
    try:
        export = run_export(Path(args.epub), spine=args.spine, config=config.exporter)
    except ExportError as error:
        print(f"folio-tts: {error}", file=sys.stderr)
        return 1
    _print_json(export_to_dict(export))
    return 0


def _cmd_synth(args: argparse.Namespace) -> int:
    config = _config(args)
    store = AudioStore(config.output)
    engine = SynthesisEngine(config, store, ExportManager(config))
    results = []
    failed = False
    for book in dict.fromkeys(args.book):
        try:
            export = run_export(_book_path(book, config), config=config.exporter)
            result, has_failures = _synth_book(args, config, store, engine, export)
        except (ExportError, LibraryError) as error:
            print(f"folio-tts: {error}", file=sys.stderr)
            result, has_failures = {"book": book, "error": str(error)}, True
        results.append(result)
        failed |= has_failures
    _print_json(results[0] if len(results) == 1 else {"books": results})
    return int(failed)


def _synth_book(
    args: argparse.Namespace, config: Config, store: AudioStore, engine: SynthesisEngine, export: BookExport,
) -> tuple[dict[str, object], bool]:
    voices = (
        [config.voice(voice_id) for voice_id in args.voice]
        if args.voice
        else [voice for voice in config.voices.values() if voice.kind == "tts"]
    )
    if not voices or any(voice is None for voice in voices):
        raise ExportError("choose at least one configured TTS voice with --voice")
    selected: list[VoiceConfig] = [voice for voice in voices if voice is not None]
    chapters = args.chapter or [chapter.spine for chapter in export.chapters]
    for spine in chapters:
        export.chapter(spine)
    summary: dict[str, object] = {"book_sha256": export.book_sha256, "voices": {}}
    failures = 0
    for voice in selected:
        if voice.kind != "tts":
            print(f"folio-tts: voice {voice.id!r} is not a TTS voice", file=sys.stderr)
            failures += 1
            continue
        voice_summary: dict[str, object] = {"chapters": 0, "parts": 0, "error": None}
        for spine in chapters:
            print(f"folio-tts: {voice.id}: spine {spine}", file=sys.stderr)
            try:
                entry = engine.synthesize_chapter(export, voice, spine, force=args.force)
            except (SynthesisError, ExportError, StoreError, AudioError, ManifestError, OSError) as error:
                message = str(error) or error.__class__.__name__
                store.write_last_error(export.book_sha256, voice.id, spine, message)
                print(f"folio-tts: {voice.id}: spine {spine}: {message}", file=sys.stderr)
                voice_summary["error"] = message
                failures += 1
                break
            voice_summary["chapters"] = int(voice_summary["chapters"]) + 1
            voice_summary["parts"] = int(voice_summary["parts"]) + len(entry.parts)
        summary["voices"][voice.id] = voice_summary  # type: ignore[index]
    return summary, bool(failures)


def _cmd_audition(args: argparse.Namespace) -> int:
    # `--out` is the blind packet, not the configured production pack store.
    config = load_config(args.config)
    out = Path(args.out).expanduser().resolve()
    try:
        voices = []
        for voice_id in dict.fromkeys(args.voice):
            voice = config.voice(voice_id)
            if voice is None or voice.kind != "tts":
                raise AuditionError(f"not a configured synthesis voice: {voice_id}")
            voices.append(voice)
        cases = []
        for spec in args.case:
            title, equals, source = spec.partition("=")
            if not equals or not title.strip():
                raise AuditionError("write --case as LABEL=EPUB#SPINE")
            book, marker, spine = source.rpartition("#")
            if not marker or not spine.isascii() or not spine.isdecimal() or len(spine) > 9:
                raise AuditionError("each --case needs a nonnegative EPUB spine index after #")
            index = int(spine)
            export = run_export(_book_path(book, config), spine=index, config=config.exporter)
            cases.append(Case(title.strip(), export, export.chapter(index)))
        scorer = Scorer(args.asr_model, args.asr_device, args.asr_compute_type) if args.asr_model else None
        seed = args.seed if args.seed is not None else secrets.randbits(64)
        result = run_audition(config, cases, voices, out, seed=seed, scorer=scorer)
    except (AuditionError, ExportError, LibraryError, OSError) as error:
        print(f"folio-tts: {error}", file=sys.stderr)
        return 1
    _print_json(result)
    return int(result["failures"] != 0)


def _cmd_narrate(args: argparse.Namespace) -> int:
    config = _config(args)
    store = AudioStore(config.output)
    try:
        if not args.drm_free:
            raise NarrationError("narration import requires --drm-free")
        path = _book_path(args.book, config)
        export = run_export(path, config=config.exporter)
        narrator = args.narrator.strip()
        if not narrator:
            raise NarrationError("--narrator must not be empty")
        licence = args.licence.strip() or "Operator-confirmed DRM-free recording"
        attribution = args.attribution.strip() or (
            f"Read by {narrator}" if narrator else "Operator-supplied DRM-free recording"
        )
        options = NarrationOptions(
            voice_id=args.voice,
            narrator=narrator,
            label=args.label.strip() or narrator or args.voice,
            licence=licence,
            attribution=attribution,
            drm_free_confirmed=args.drm_free,
            replace=args.replace,
            model=args.model,
            language=args.language,
            method="asr-json" if args.asr else "faster-whisper",
        )
        with local_recording(Path(args.audio), config.encoder) as audio:
            if args.asr:
                words = load_words(Path(args.asr))
            else:
                words = transcribe_with_faster_whisper(
                    audio, args.faster_whisper, language=args.language,
                    device=args.asr_device, compute_type=args.asr_compute_type,
                )
            result = import_narration(
                config, store, export, audio=audio, words=words, options=options,
                refinement=args.refine_command, ctc_refine=args.refine_ctc,
            )
    except (
        ExportError,
        AsrError,
        NarrationError,
        StoreError,
        AudioError,
        ManifestError,
        OSError,
    ) as error:
        print(f"folio-tts: narration import failed: {error}", file=sys.stderr)
        return 1
    _print_json(
        {
            "book_sha256": result.book_sha256,
            "voice": result.voice_id,
            "chapters": result.chapters,
            "omitted_chapters": result.omitted_chapters,
            "segments": result.segments,
            "words": result.words,
            "coverage": result.coverage,
            "confidence": result.confidence,
            "anchors": result.anchors,
            "ctc_refined_sentences": result.refined_sentences,
        }
    )
    return 0


def _cmd_serve(args: argparse.Namespace) -> int:
    config = _config(args)
    bind = args.bind or config.server.bind
    if args.tailnet:
        if args.bind:
            bind = args.bind
        elif config.server.tailnet_bind:
            bind = config.server.tailnet_bind
        else:
            print(
                "folio-tts: --tailnet needs server.tailnet_bind or an explicit --bind",
                file=sys.stderr,
            )
            return 1
        if bind in {"0.0.0.0", "::"}:
            print(
                "folio-tts: bind the tailnet address itself, not an all-interfaces wildcard",
                file=sys.stderr,
            )
            return 1
    elif not is_loopback(bind):
        print(
            "folio-tts: refusing a non-loopback bind without --tailnet",
            file=sys.stderr,
        )
        return 1
    port = args.port or config.server.port
    service = build_service(config)
    service.queue.start()
    server = create_http_server(service, bind=bind, port=port)
    print(f"folio-tts: listening on http://{bind}:{port}/folio/audio", file=sys.stderr)
    try:
        server.serve_forever()
    except KeyboardInterrupt:
        pass
    finally:
        server.server_close()
        service.close()
    return 0


def build_parser() -> argparse.ArgumentParser:
    parser = argparse.ArgumentParser(prog="folio-tts", description=__doc__)
    parser.add_argument("--config", help="JSON configuration file")
    subparsers = parser.add_subparsers(dest="command", required=True)

    serve = subparsers.add_parser("serve", help="run the HTTP audio pack service")
    serve.add_argument("--bind", help="listen address (default: loopback from config)")
    serve.add_argument("--port", type=int, help="listen port")
    serve.add_argument("--tailnet", action="store_true", help="allow the configured tailnet bind")
    serve.add_argument("--out", help="override the audio output directory")
    serve.set_defaults(handler=_cmd_serve)

    export = subparsers.add_parser("export", help="run folio-audio export and validate it")
    export.add_argument("epub")
    export.add_argument("spine", nargs="?", type=int)
    export.add_argument("--out", help="unused; accepted for a uniform command line")
    export.set_defaults(handler=_cmd_export)

    synth = subparsers.add_parser("synth", help="offline batch synthesis")
    synth.add_argument("book", nargs="+", help="local EPUB paths or server-side book SHA-256 values")
    synth.add_argument("--voice", action="append", default=[], help="voice id (repeatable)")
    synth.add_argument("--chapter", action="append", type=int, default=[], help="spine index (repeatable)")
    synth.add_argument("--force", action="store_true", help="rebuild completed chapters")
    synth.add_argument("--out", help="override the audio output directory")
    synth.set_defaults(handler=_cmd_synth)

    audition = subparsers.add_parser("audition", help="render a blind, timed voice comparison")
    audition.add_argument("--case", action="append", required=True, help="LABEL=EPUB#SPINE (repeatable)")
    audition.add_argument("--voice", action="append", required=True, help="voice ID (at least two)")
    audition.add_argument("--out", required=True, help="new directory for blind clips and answer key")
    audition.add_argument("--seed", type=int, help="reproduce the blind assignment")
    audition.add_argument("--asr-model", help="optional local faster-whisper model or model size for WER")
    audition.add_argument("--asr-device", default="auto")
    audition.add_argument("--asr-compute-type", default="auto")
    audition.set_defaults(handler=_cmd_audition)

    narrate = subparsers.add_parser("narrate", help="import a DRM-free local recording")
    narrate.add_argument("book", help="local EPUB path or server-side book SHA-256")
    narrate.add_argument("--audio", required=True, help="local recording file or a directory of ordered MP3 tracks")
    source = narrate.add_mutually_exclusive_group(required=True)
    source.add_argument("--asr", help="word-timestamped ASR JSON")
    source.add_argument("--faster-whisper", metavar="MODEL", help="extract words with faster-whisper")
    narrate.add_argument("--language", help="language hint for faster-whisper/refinement")
    narrate.add_argument("--asr-device", default="auto", help="faster-whisper device, e.g. cpu or cuda")
    narrate.add_argument("--asr-compute-type", default="auto", help="e.g. int8 on CPU")
    narrate.add_argument("--voice", required=True, help="new narration voice id")
    narrate.add_argument("--narrator", required=True, help="narrator name for attribution")
    narrate.add_argument("--label", default="", help="reader label (default: narrator)")
    narrate.add_argument("--model", default="narration", help="manifest model label")
    narrate.add_argument("--licence", default="", help="rights statement for the recording")
    narrate.add_argument("--attribution", default="", help="attribution shown by the reader")
    refiner = narrate.add_mutually_exclusive_group()
    refiner.add_argument("--refine-command", help="optional external aligner argv template")
    refiner.add_argument("--refine-ctc", action="store_true", help="refine fully anchored English sentences with Wav2Vec2")
    narrate.add_argument("--drm-free", action="store_true", help="confirm the recording is DRM-free")
    narrate.add_argument("--replace", action="store_true", help="replace an existing narration voice")
    narrate.add_argument("--out", help="override the audio output directory")
    narrate.set_defaults(handler=_cmd_narrate)
    return parser


def main(argv: list[str] | None = None) -> int:
    parser = build_parser()
    args = parser.parse_args(argv)
    try:
        return args.handler(args)
    except ConfigError as error:
        print(f"folio-tts: configuration error: {error}", file=sys.stderr)
        return 2
