# Terminal image content boundary

## Contract

`rat-image` now separates finite content preparation from terminal effects:

```rust
let limits = rat_image::TerminalImageLimits::conservative();
let prepared = rat_image::prepare_terminal_image(
    rat_image::CheckedTerminalImageRequest { data: encoded, protocol, bounds },
    &limits,
)?;
let outcome = rat_image::write_prepared_terminal_image(&mut application_writer, &prepared)?;
```

Preparation borrows caller bytes and returns a complete finite opaque value. It does not read files, inspect the environment, acquire a terminal, write bytes, retain a decoder, execute a callback, or mutate caller content. Only an explicit writer call can create an effect. `PreparedTerminalImage` debug output reports bounded metadata and byte count, never source or protocol bytes.

The follow-up reusable-host-effects migration removed `render_image_to_terminal`, controlling-terminal acquisition, and ambient protocol detection. Applications now supply `ProtocolEnvironmentSnapshot`, evaluate `TerminalImageWriterCapability`, complete checked preparation, and pass an explicit writer. No default path opens `/dev/tty` or falls back to stdout. Malformed Sixel content still cannot become an implicit placeholder.

## Limits and admission

The checked table is `docs/generated/terminal-image/limits.tsv`. `TerminalImageLimits` has private fields and can only be obtained from validated `TerminalImageLimitInput`, closed protocol/format lists, or conservative defaults. Construction rejects zero, inconsistent, or above-hard-maximum profiles. Request admission rejects empty/oversized input, zero/over-limit terminal dimensions and area, and unadmitted protocols before format work.

PNG, JPEG, GIF and WebP are signature-inspected. Source dimensions are read before full decode, then checked independently by width, height, area and decoded-byte coordinates. Sixel configures `image::Limits` with strict width/height and a finite `max_alloc`; it also conservatively reserves source decode storage, target RGBA, one target palette index per pixel, and the fixed 32,768-bin quantized-color histogram for coexistence. The dependency documents width/height as strict and `max_alloc` as non-strict, so the latter is defense in depth rather than an isolation guarantee. Static GIF/WebP are admitted; animated GIF/WebP are rejected during bounded preflight because animation playback is unsupported.

Kitty and iTerm2 calculate `4 * ceil(n / 3)`, framing, prepared bytes and Kitty chunk count with checked arithmetic before base64 allocation. Sixel uses a fixed-size deterministic quantized histogram and bounds terminal-derived pixels, actual palette, indexed-color work, worst-case bands/passes/payload, and every exact staging append. Protocol bytes are complete in memory before an external writer sees a prefix. No path silently truncates or switches protocol.

## Diagnostics and writer outcomes

`TerminalImageErrorCode` is a stable content-free vocabulary: invalid limits/request, empty/oversized input, unsupported protocol/format, source dimensions, decode/decoded budget, preparation/output budget, writer failure, writer unsupported, and writer denied. Optional diagnostic coordinates contain only a typed limit class and bounded observed/allowed sizes. Raw bytes, paths, environment values, terminal details, dependency errors, secrets and arbitrary strings are not retained.

`write_prepared_terminal_image` loops over short writes and `Interrupted`, flushes after all bytes, and reports exact completion. An immediate failure reports zero bytes; a failure after a successful prefix reports the exact prefix and `may_be_partial() == true`. It does not decode, revalidate, reacquire authority, retry a partial sequence, or promise rollback. The caller owns retry/capture/writer lifecycle policy.

## Dependency and source audit

The checked audit is `docs/generated/terminal-image/dependency-audit.tsv`:

- `image 0.25.10`, exactly locked, `default-features = false`, with PNG/JPEG/GIF/WebP; MIT OR Apache-2.0; crate MSRV 1.88.0.
- `base64 0.23.1`, exactly locked through the workspace; MIT OR Apache-2.0; crate MSRV 1.71.0.
- `image::ImageReader`, `image::Limits`, `guess_format`, `decode`, resize and RGBA conversion are direct API use. No source was copied.
- Kitty APC framing follows the Kitty graphics protocol transmit action; iTerm2 uses OSC 1337 inline image framing; Sixel uses a DCS raster/palette payload. Existing code was conceptually retained and hardened; no external implementation was copied.

Protocol references:

- <https://sw.kovidgoyal.net/kitty/graphics-protocol/>
- <https://iterm2.com/documentation-images.html>
- <https://vt100.net/docs/vt3xx-gp/chapter14.html>

The dependency graph and licenses are not process-containment evidence. Safe Rust narrows memory-corruption exposure but does not prove codec correctness, allocation impossibility, adversarial-file support, terminal-emulator safety, or deployment security.

## Allocation and compatibility evidence

`docs/generated/terminal-image/allocation-inventory.tsv` separates encoded input, metadata, decode, resize/RGBA, palette/index work, base64, framing/chunks, Sixel staging, fallback, rows, supplied protocol facts, writer capability and writes. In particular, resize occurs after decode and is never presented as source admission.

`docs/generated/terminal-image/compatibility.tsv` records the valid Kitty/iTerm2/Sixel/placeholder/row/detection behavior and intentional changes. `docs/generated/terminal-image/corpus.tsv` lists deterministic in-memory generated malformed/limit/writer fixtures plus the checked lifecycle and PTY transmit cases. No large or third-party corpus bytes are checked in.

Tests are preparation/protocol-byte compatibility evidence, not visual correctness. There is no live emulator, screenshot, browser/native accessibility, screen reader, speech/braille or cross-platform terminal receipt.

## Kitty image lifecycle

The explicit lifecycle surface is `prepare_kitty_transmit`,
`prepare_kitty_place`, `prepare_kitty_delete_placement`,
`prepare_kitty_delete_image`, `prepare_kitty_cleanup`,
`prepare_kitty_replace`, and `prepare_kitty_unicode_placeholder`. It keeps the
caller authoritative:

- `KittyIdAllocator` is bounded caller-owned state; image and placement ids are
  non-zero and never allocated from ambient storage.
- Transmit, place, delete, replace, and cleanup commands always include
  `q=2`, so terminal replies cannot leak into stdin. The legacy anonymous
  `prepare_terminal_image` Kitty path is retained unchanged for compatibility.
- Replacement emits `a=d,d=I` for the old image before retransmitting, because
  Kitty requires existing image data and placements to be deleted first.
  Re-placing the same image/placement id with `a=p` is the flicker-free resize
  path.
- `prepare_kitty_cleanup` emits one data delete per unique caller-owned image
  id and is bounded by the prepared-byte budget.
- The opt-in Unicode-placeholder path creates a virtual placement with `U=1`
  and emits `U+10EEEE` cells whose foreground colour carries the image id and
  whose combining diacritics carry row/column (and the high id byte). Cells
  are limited to 255 rows and columns. This is not a tmux support claim.
- `KittyImageSource::Rgba8` transmits checked `f=32,s=<width>,v=<height>` raw
  RGBA8 within the existing source and decoded-byte limits.

## Terminal-state oracle evidence

`tools/host-portability-terminal-smoke` carries a deterministic reference VT
interpreter (`rats-reference-vt-oracle-v1`). It reconstructs cells,
scrollback, alternate-screen state, Kitty image records, placements, and
terminal responses, and the same oracle is shared by the PTY integrity and
Kitty conformance harnesses. The conformance corpus covers chunked transmit,
`c`/`r` sizing, RGBA8, place/resize, delete/replace/cleanup, Unicode
placeholders, malformed control data, and `q=2` reply suppression. One
transmit case runs through a real PTY before the oracle interprets it, so the
claim covers the terminal-output path rather than only in-process bytes.

```bash
cargo run --manifest-path tools/host-portability-terminal-smoke/Cargo.toml \
  --bin kitty-conformance
./tools/check-workspace.sh terminal-integrity
```

The receipt names the interpretation profile (`rats-reference-vt-oracle-v1`)
and reports `ghostty_vt=unavailable` with the exact dependency. It does not
produce a libghostty-backed passing receipt. The maintained gate rebuilds the
harness into the configured `CARGO_TARGET_DIR`, runs the eleven Kitty
conformance cases, the starter PTY scenarios, and the renderer-integrity
checkpoints twice, and compares
`docs/generated/terminal-integrity/receipt.txt` byte for byte.

The libghostty-vt backend is an opt-in, dev-only checked path. The tools
manifest pins `libghostty-vt = "=0.2.2"` and its sys crate behind the
`ghostty-vt` feature; `default = []` and the feature-gated binaries keep it
out of every default workspace build. `tools/check-ghostty-oracle.sh policy`
verifies the dependency, lock checksums, feature gating, root-workspace
exclusion, and receipt shape; `runtime` builds the vendored libghostty with
Zig 0.15.2, builds the real `rat-starter` terminal shell, and runs the 13
Kitty cases plus the typst page-change oracle. `PtySession` is generic over
`TerminalStateOracle`; the `pty-transmit` case selects `GhosttyTerminal` and
asserts image count, the placement cell rectangle, and zero response bytes
through the captured PTY bytes, and the `pty-subwayrat-shell` case interprets
the real shell's PTY output and resizes it from 40x12 to 60x20. `CellReadback`
exposes the visible cells, scrollback and a staleness fingerprint that is
invalidated by resize, redraw, stream updates and image lifecycle changes, so
#27's scenarios reuse the same read-back instead of adding a second oracle.
`ghostty_vt_oracle()` returns the real backend only under the feature; without
it the seam remains fail-closed with `GhosttyVtUnavailable`, and the
`terminal-integrity` receipt still labels its evidence
`rats-reference-vt-oracle-v1` with `ghostty_vt=unavailable`. See
`docs/libghostty-vt-oracle-provisioning.md` and
`docs/generated/libghostty-oracle/checked.txt`. These tests do not claim
Ghostty parity, other emulators, tmux support, or visual correctness. The
`rat-starter` case is cell/read-back evidence for one Subwayrat terminal
shell, not image-output, screenshot, pixel or accessibility evidence.

## Downstream authority

The library accepts bytes, protocol, limits, dimensions and a writer supplied by its caller. It does not:

- read a path or network response;
- decide trust, capture/privacy policy or user authorization;
- spawn a process, role worker, sandbox or async task;
- persist content, cache a downstream object, schedule retries, or poll state;
- own Tile daemon/resource/view IDs, revisions, workers, captures or effects;
- move terminal/image state into Ratcore.

A Tile or other downstream frontend may enforce stronger limits, run this leaf inside its admitted isolated worker, supply a capture-aware writer, or bypass the codec entirely. Successful Rats preparation grants no capture/view/effect authority and proves no Tile compatibility or worker isolation. The owner-relative rules remain `docs/downstream-application-authority.md`.

## Closeout evidence

The original focused profile passed package formatting, 19 unit tests, doc tests, strict all-target Clippy, exact dependency/metadata checks, source/effect boundaries, artifact freshness and generated negative seeds. The reusable-host-effects follow-up adds explicit writer-capability coverage and removes ambient acquisition while retaining the finite preparation/writer tests. Root metadata, hygiene and the updated maintained `all` aggregate pass. Strict Cairn validation reports all 20 tasks complete with no issues or findings.

The fail-closed workspace quality run still reports the existing stable IDs absent from `tools/octet-baseline-stable-ids.txt`, but the current Octet artifact has **zero `rat_image` findings** after splitting the boundary/tests and replacing every finding in the touched package. No lint, baseline or quality policy was weakened.

The accepted requirements are `.cairn/specs/terminal-image-content-boundary/spec.md`; completed planning/task evidence is archived under `.cairn/archive/2026-08-02-harden-terminal-image-content-boundary/`.

## Validation and claim boundary

```bash
./tools/check-workspace.sh terminal-image-boundary
```

The profile checks source/dependency pins, artifacts, forbidden effect/dependency paths, focused format/test/strict Clippy, malformed/resource/writer evidence, ordinary workspace metadata and artifact freshness. It is maintained and infrastructure-free.

Passing evidence supports only the tested finite library contract. It does not establish arbitrary untrusted-image safety, codec correctness, complete decompression-bomb resistance, process isolation, terminal-emulator safety, visual fidelity, accessibility, or downstream product support.
