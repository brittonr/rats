# folio-tts

Offline audio packs for the Folio reader: Kokoro text-to-speech, DRM-free
narration import, and a small HTTP service that the Android app polls while it
reads. Everything here is Python 3 standard library plus `ffmpeg` (libopus)
and two optional, lazily imported model packages.

The service never parses an EPUB and never accepts EPUB/audio uploads. It
addresses books only by the SHA-256 of a file that is already present in a
server-side root or allow-list. The Rust engine remains the single EPUB parser
and manifest validator (`folio-audio export|verify`).

No model weights are stored in this directory, and importing the service does
not import `kokoro`, `torch`, `numpy`, or `faster-whisper`. Model caches live in
the operator's normal package/Hugging Face cache outside the repository.

## Requirements

- Python 3.11 or newer (3.13 is used by the tests).
- `ffmpeg` with `libopus` for mono Ogg Opus parts.
- The engine's `folio-audio` binary, built from
  `mobile/folio/engine` (`cargo build --bin folio-audio`), or any executable
  that implements the same `export` contract.
- Optional: `kokoro` (with its PyTorch/numpy dependencies) for TTS.
- Optional: `faster-whisper` for word-timestamp extraction from a recording.
- Optional: an operator-provided forced aligner for narration refinement.

## Quick start

```sh
cd mobile/folio/deploy/folio-tts

# 1. Review/edit the configuration; see the full example below.
mkdir -p ~/.config/folio-tts
cp config.example.json ~/.config/folio-tts/config.json
$EDITOR ~/.config/folio-tts/config.json

# 2. Inspect the engine export (no audio/model work).
python3 -m folio_tts --config ~/.config/folio-tts/config.json \
  export /srv/books/book.epub

# 3. Offline TTS for one configured voice, all chapters.
python3 -m folio_tts --config ~/.config/folio-tts/config.json \
  synth /srv/books/book.epub --voice heart

# 4. Serve on loopback (default); use --tailnet for the tailnet bind below.
python3 -m folio_tts --config ~/.config/folio-tts/config.json serve
```

The service stores packs at:

```
<out>/<book-sha256>/<voice-id>/manifest.json
<out>/<book-sha256>/<voice-id>/c<chapter>-p<part>-<generation>.opus
<out>/<book-sha256>/<voice-id>/voice.json        # catalogue metadata
<out>/<book-sha256>/<voice-id>/last-error.json   # failure status
<out>/<book-sha256>/<voice-id>/narration.json    # completed narration state
<out>/<book-sha256>/book.json                    # title/parser/chapter count
```

`manifest.json` is the only file the app downloads besides the `.opus` parts.

## Configuration

All fields are optional except that the book root/allow-list and output must
point at real operator-chosen locations for a useful deployment.

```json
{
  "library": {
    "roots": ["/srv/books"],
    "allowlist": null
  },
  "output": "/srv/folio-audio",
  "exporter": {
    "command": ["/opt/folio/bin/folio-audio"],
    "timeout_s": 120
  },
  "encoder": {
    "ffmpeg": "ffmpeg",
    "bitrate": "32k",
    "sample_rate": 24000,
    "channels": 1,
    "target_part_ms": 300000
  },
  "server": {
    "bind": "127.0.0.1",
    "port": 8765,
    "tailnet_bind": ""
  },
  "queue": {
    "max_pending_per_voice": 6,
    "workers": 1,
    "retry_cooldown_ms": 30000
  },
  "narration": {
    "min_sentence_coverage": 0.5,
    "anchor_ngram_min": 4,
    "anchor_ngram_max": 8,
    "window_tokens": 20000,
    "max_anchors": 4096,
    "rare_token_max": 3,
    "lead_ms": 0,
    "min_confidence": 0.0
  },
  "voices": {
    "heart": {
      "label": "Heart · US English",
      "backend": "kokoro",
      "model": "Kokoro-82M",
      "voice": "af_heart",
      "lang": "en-US",
      "speed": 1.0,
      "licence": "Apache-2.0",
      "attribution": "Kokoro-82M by hexgrad",
      "kind": "tts",
      "backend_config": {"kokoro_lang": "a"}
    }
  }
}
```

If `library.allowlist` is set it is authoritative; roots are then ignored. The
allow-list is a JSON object `{ "<sha256>": "/path/book.epub" }` or an array of
paths/objects with `path` and optional `sha256`. Otherwise every `*.epub`
below each root is hashed and addressed by its digest. Symlinks that resolve
outside a configured root are ignored.

The `system` voice id is reserved by the Android app and is rejected by this
service's configuration and narration import.

Environment overrides are intentionally narrow: `FOLIO_TTS_CONFIG`,
`FOLIO_TTS_OUTPUT`, `FOLIO_TTS_BOOKS` (path-separated roots),
`FOLIO_TTS_ALLOWLIST`, `FOLIO_TTS_EXPORTER` (a shell-like argv string),
`FOLIO_TTS_FFMPEG`, `FOLIO_TTS_BIND`, and `FOLIO_TTS_PORT`. They exist for
supervisors; prefer the JSON file for reviewed deployments.

### Tailnet binding

The default is loopback. The service refuses a non-loopback `--bind` unless
`--tailnet` is passed, and `--tailnet` requires either an explicit `--bind` or
`server.tailnet_bind`:

```sh
# e.g. tailscale ip -4
python3 -m folio_tts --config ~/.config/folio-tts/config.json \
  serve --tailnet --bind 100.101.102.103 --port 8765
```

There is no public-bind shortcut and no TLS terminator here. Put the service
behind the tailnet (or a reverse proxy you operate) if that is required.

## Engine export contract

The Python service invokes:

```
folio-audio export <EPUB> [<SPINE>]
```

and validates one JSON object on stdout:

```json
{
  "book_sha256": "64 lowercase hex",
  "title": "Book title",
  "language": "en-US",
  "parser": "folio-engine/...",
  "chapter_count": 2,
  "chapters": [{
    "spine": 0,
    "label": "Chapter label",
    "block_hashes": ["sha256 per chapter block"],
    "sentences": [{
      "block": 0, "start": 0, "end": 12,
      "text": "A sentence.", "after_ms": 320
    }]
  }]
}
```

`text` must be the exact UTF-8 slice `block_text[start..end]`; ranges are byte
offsets. The exporter's `parser` and block hashes are copied into the
manifest so the engine can reject stale audio. The service verifies the
reported `book_sha256` against the file bytes and rejects
duplicate/unordered chapters, invalid ranges, and malformed digests.

## HTTP API

Base path: `/folio/audio`. Responses are JSON unless a part is being served.
There is no CORS, upload, listing, delete, or path-parameter fallback.

| Method | Path | Result |
| --- | --- | --- |
| GET | `/folio/audio` | probe `{ok,service,version}` |
| GET | `/folio/audio/<sha>/voices` | `{"voices":[...]}` |
| GET/HEAD | `/folio/audio/<sha>/<voice>/manifest.json` | published manifest |
| GET/HEAD | `/folio/audio/<sha>/<voice>/<part-file>` | Opus part, with ranges |
| POST | `/folio/audio/<sha>/<voice>/chapter/<n>` | idempotent lazy queue request |

`<sha>` must be a 64-character lowercase SHA-256 and must resolve through the
server-side library. Voice ids are 1–64 ASCII bytes, starting alphanumeric,
then alphanumeric/`-`/`_` (same rule as `folio-engine`). Part names are safe
flat file names listed by the manifest; requests for anything else are 404.

`voices` entries contain at least `id`, `label`, `status`, and may contain
`kind`, `narrator`, `licence`, `attribution`, `model`, `lang`, `speed`:

```json
{"voices": [{
  "id": "heart", "label": "Heart · US English", "status": "partial",
  "kind": "tts", "licence": "Apache-2.0",
  "attribution": "Kokoro-82M by hexgrad", "model": "Kokoro-82M"
}]}
```

Statuses: `ready` (all chapters/last narrated span complete), `partial` (some
published), `queued` (a job is waiting/running and nothing is published yet),
`failed` (last attempt failed and nothing is published), `available` (voice is
configured but has no audio). A narration pack whose import completed is
`ready` even when the reader-app later skips unvoiced chapters.

`POST .../chapter/<n>` returns:

- `202` newly queued, or an idempotent duplicate still queued/running;
- `200` already complete;
- `404 unknown_book`, `unknown_voice`, or `unknown_chapter`;
- `409 narration_voice`/`voice_not_configured`;
- `429 queue_full` when the per-voice bound is reached (the app asks for the
  current chapter and the next two; six pending is the default);
- `502 book_unavailable` when the exporter fails, or `synthesis_failed` during
  the retry cooldown after a failed chapter.

The queue is in memory and bounded per voice; completed chapters are
idempotent because the manifest is authoritative. Restarting the service loses
only queued work, which can be requested again.

Part requests honour one RFC 7233 `bytes=` range (including suffix ranges) and
return `206` with `Content-Range`; malformed, multiple, or unsatisfiable
ranges return `416` with `Content-Range: bytes */<size>`. A manifest part whose
file size no longer matches is reported as an internal error rather than
served. There is no EPUB download and no audio upload.

## Manifest

Version 1 matches `folio-engine`'s `Manifest`:

```json
{
  "version": 1,
  "book_sha256": "…",
  "parser": "folio-engine/…",
  "voice": {
    "id": "heart", "model": "Kokoro-82M", "voice": "af_heart",
    "lang": "en-US", "speed": 1.0,
    "licence": "Apache-2.0", "attribution": "Kokoro-82M by hexgrad",
    "kind": "tts"
  },
  "chapters": [{
    "spine": 0, "duration_ms": 1250, "complete": true,
    "parts": [{"audio": "c000000-p000-abcdef123456.opus",
               "t0": 0, "duration_ms": 1250,
               "size": 1234, "sha256": "…"}],
    "block_hashes": ["…"],
    "segments": [[0, 0, 12, 0, 500]],
    "words": [[0, 0, 5, 0, 150]],
    "coverage": 0.93,
    "confidence": 0.88
  }]
}
```

- Times are milliseconds into the chapter timeline. They are derived from the
  returned PCM sample count (and `after_ms` silence), not from guesses or file
  metadata.
- Parts are ~5 minutes by default, but cuts happen only *between* sentences.
  Every part is fully written, fsynced, re-hashed, and atomically renamed
  before it can be referenced.
- A new synthesis publishes a playable prefix after each finished part,
  marked `complete: false` until the last part is ready. The manifest is
  replaced atomically. A failed encode leaves the last usable prefix in place;
  a retry or rebuild keeps that index until it can publish its replacement.
  Old generations stay on disk for readers using a cached index.
- `segments` are full sentence byte ranges in reading order, with one part per
  cue. The Android client downloads one part at a time and resumes at the last
  cue's byte end. No sentence may span a part boundary.
- `words` is optional and is emitted by narration import (matched ASR words).
  `coverage`/`confidence` are optional and are emitted for imported narration.
- TTS voices use `kind: "tts"`; narration uses `kind: "narration"` and may omit
  chapters with no voiced text so the app can skip them.

## TTS backends

### Kokoro

`voices.<id>.backend = "kokoro"` uses `kokoro.KPipeline` lazily on the first
synthesized chapter. The default `backend_config.kokoro_lang` is the Kokoro
one-letter language pack (`a` for American English, `b` for British English,
etc.). `voice.voice` is the Kokoro voice name (`af_heart`, `am_michael`, …),
and `voice.speed` is passed on each call. Output is converted from Kokoro's
mono floating-point PCM at 24 kHz to mono 16-bit PCM.

Install `kokoro` in the service environment if you enable these voices; the
service does not download weights during startup, tests, or `export`.

### Alternate/premium callable

Set `backend` to `"callable"` and provide
`backend_config.callable = "package.module:function"`. The callable receives a
dict:

```python
{
  "text": "sentence text",
  "voice": { "...manifest voice fields...": "...", "label": "..." },
  "language": "en-US",
  "sample_rate": 24000,
  "speed": 1.0,
}
```

and returns one of:

- `{"sample_rate": 24000, "samples": [floats in [-1, 1]]}`
- `{"sample_rate": 24000, "pcm16_base64": "<base64 mono little-endian>"}`
- `{"sample_rate": 24000, "wav_path": "/local/mono16.wav"}`
- a `folio_tts.pcm.Pcm`
- `(sample_rate, samples)`

The returned sample count drives timings; ffmpeg resamples/encodes to the
configured mono Opus rate/bitrate. Raise an exception on failure; nothing is
published. This is an operator-configured in-process plugin, not a sandbox.

## Narration import (DRM-free)

```sh
python3 -m folio_tts --config ~/.config/folio-tts/config.json narrate \
  /srv/books/book.epub --audio /srv/recordings/book.m4b \
  --asr /srv/recordings/book.words.json \
  --voice narrated-by-alex --narrator "Alex Example" \
  --licence "CC BY 4.0" --attribution "Read by Alex Example" --drm-free
```

`--book` may be a local EPUB or a server-side SHA-256. A local audio file is
required; there is no HTTP upload path. `--drm-free` is a required explicit
assertion. `--replace` rebuilds an existing narration pack; the old manifest
stays readable if the rebuild fails.

ASR JSON accepts a word array, `{"words":[...]}`, or
`{"segments":[...]}` (faster-whisper style). Each word needs `text` or `word`
and either `start_ms`/`end_ms` or seconds in `start`/`end`:

```json
{"words":[{"text":"The","start_ms":0,"end_ms":180},
          {"text":"lantern","start_ms":180,"end_ms":560}]}
```

Alternatively, `--faster-whisper MODEL` lazy-imports `faster_whisper` and
requests word timestamps. That opt-in can download a model into the normal
Hugging Face cache; it is never run by the test suite or by startup.

Alignment normalizes Unicode text, selects unique rare 4–8 token phrases as
anchors, and aligns each chapter inside a window bounded by the next chapter's
first anchor (with a token cap). Sentences below
`narration.min_sentence_coverage` are omitted instead of receiving fabricated
timings; chapters with no matched sentences are omitted from the manifest and
listed in `narration.json`. `coverage` is the accepted matched-token fraction;
`confidence` is a precision/recall F1 over the chapter window. This is what
handles missing/extra passages between editions of the same text.

Optional external refinement: `--refine-command` takes an argv template with
`{input}` and `{output}` placeholders, for example:

```sh
--refine-command "python3 /opt/align/refine.py {input} {output}"
```

The input JSON contains `audio`, `language`, all export `sentences`, and the
current `words`; the output must be ASR-style word timestamps. The command is
run without a shell, its failure is fatal, and its output is re-aligned with
the same anchor/bounded pass. No aligner is bundled.

Imported audio is cut into the same mono Ogg Opus part format. Chapter audio is
contiguous from the first to the last matched sentence; unmatched speech
inside that range remains audible but is not assigned a cue. Parts are cut at
matched sentence boundaries.

## Tests

Focused, model-free fixtures cover sample-derived timing, pause accounting,
part cuts, atomic manifest/part publication on failure, SHA checks, HTTP
ranges, queue/refusal statuses, manifest constraints, narration alignment
across an edition gap, omitted chapters, and failed replacement:

```sh
cd mobile/folio/deploy/folio-tts
python3 -m unittest discover -s folio_tts/tests -t . -v
```

The tests use fake PCM encoders/cutters and never invoke Kokoro, ffmpeg,
faster-whisper, the network, or `folio-audio`.

## Limitations

- Chapters can be generated out of order because the app can jump ahead. An
  in-progress index exposes only fully written parts, never the part being encoded.
- Unreferenced old part generations are retained. Clean them with an
  operator-side retention job after the app has refreshed its cache.
- The service has one in-process queue per configured output; running two
  service processes against the same output directory is not supported.
- `faster-whisper` and Kokoro are optional and untested against live weights
  here; the deterministic tests cover the timing/publication code around them.
- Narration import expects narration order to follow EPUB spine order, which is
  what the reader presents. It does not reorder chapters from audio metadata.
