# Linux terminal starter

`rat-starter` is the maintained first application path for a clean Rats checkout. Its support claim is limited to the checked Linux terminal package and commands in this document.

## Architecture

The pure core is in `subwayrat/crates/rat-starter/src/lib.rs`. `Model`, `Message`, `Transition`, `Effect`, `Diagnostic`, and invalidation data form the typed application boundary.

The shell is in `subwayrat/crates/rat-starter/src/terminal.rs`. It is the only owner of Crossterm events, raw mode, the alternate screen, cursor visibility, and Ratatui drawing. It normalizes physical events before it calls `update`. Effects are declarative values. The shell returns their outcomes as later typed messages.

The starter does not define a universal Rats runtime trait. It does not execute files, processes, clipboard operations, network requests, or downstream commands.

## Commands

From the repository root on Linux:

```bash
./subwayrat/.cargo-check.sh run -p rat-starter
./tools/check-workspace.sh starter
./tools/check-workspace.sh terminal-integrity
```

Inside a development shell that supplies Cargo, Rust, GCC, and terminal dependencies:

```bash
cargo run -p rat-starter
cargo test -p rat-starter
```

## Input

| Input | Result |
| --- | --- |
| `i`, `+`, or Up | Increment the bounded counter |
| `r` | Reset the counter |
| `a` | Request a declarative acknowledgment effect |
| `q` or Escape | Shut down cleanly |
| Other input | Preserve state and record a typed rejection |

## Evidence and limits

The `starter` workspace profile checks package tests, strict Clippy, package inventory freshness and malformed seeds, documentation commands, metadata, license agreement, a direct Linux PTY interaction, the missing-TTY failure, and terminal restoration.

The PTY scenario starts at 80x24, observes the initial viewport and counter,
resizes the live terminal to 100x30, sends accepted input, requires exactly one
`Count: 3` record while rejecting stale counts, quits, and checks restoration
markers. A second session sets `NO_COLOR=1` and requires the
`colour: none (NO_COLOR)` label plus the focus, error, and selection cues.
Unit tests cover one-draw-per-input-batch, idle redraw, partial setup, and
cleanup behavior through the same lifecycle state machine.

This evidence does not claim Windows, macOS, browser, native Iced, native shell
scrollback, OSC 8, an embedded terminal, downstream application, or universal
runtime support. Browser applications remain separate entrypoints in
`docs/browser-showcase-portal.md`.

## Terminal-state oracle

`tools/host-portability-terminal-smoke` carries a deterministic reference VT
interpreter (`rats-reference-vt-oracle-v1`). It interprets the PTY byte stream
into cells, scrollback, alternate-screen state, Kitty image records,
placements, and responses, so scenarios assert interpreted records instead of
wire substrings.

```bash
cargo run --manifest-path tools/host-portability-terminal-smoke/Cargo.toml \
  --bin starter-pty-smoke -- target/debug/rat-starter
cargo build --manifest-path tools/host-portability-terminal-smoke/Cargo.toml \
  --bin render-integrity-fixture
cargo run --manifest-path tools/host-portability-terminal-smoke/Cargo.toml \
  --bin render-pty-integrity -- \
  tools/host-portability-terminal-smoke/target/debug/render-integrity-fixture
cargo build --manifest-path tools/host-portability-terminal-smoke/Cargo.toml \
  --bin render-retention-fixture
cargo run --manifest-path tools/host-portability-terminal-smoke/Cargo.toml \
  --bin render-retention-pty -- \
  tools/host-portability-terminal-smoke/target/debug/render-retention-fixture
```

The commands above use the harness crate's own target directory. The maintained
`terminal-integrity` profile builds the starter and fixture into the configured
`CARGO_TARGET_DIR` (or `target/terminal-integrity`), runs the starter PTY,
Kitty conformance, renderer-integrity, and retention cases twice, and compares the
deterministic output with `docs/generated/terminal-integrity/receipt.txt`.
The receipt names `rats-reference-vt-oracle-v1` and `ghostty_vt=unavailable`;
it is not a libghostty-vt-backed receipt. The separate dev-only
`tools/check-ghostty-oracle.sh runtime` rail pins `libghostty-vt 0.2.2` and
runs the real-library Kitty and typst oracles behind the optional `ghostty-vt`
features; it never enters the default workspace build. See
`docs/libghostty-vt-oracle-provisioning.md`.

The renderer fixture drives the maintained Ratatui/Crossterm output path with
supplied CJK, combining, emoji, long wrapped lines, and a clipped record list.
The harness checks wide-cell widths, combining attachment, wrapping, and
tail rows that appear only after a taller resize. An ignored or unavailable
case cannot produce a passing receipt.

The retention fixture drives the `rat-streaming` bounded head/tail buffer
through the same real PTY path. It streams deterministic records in chunks and
accepts scripted `n`, `k`, `j`, `g`, and `f` input for streaming updates,
scroll-away, scroll-down, top, and follow resume. The harness checks the exact
visible record window, omission notice and count, follow state, and alternate
screen cleanup at each checkpoint, so a deleted, reordered, duplicated, or
stale row fails.

## Drain verification

Pre-change `metadata` and `rat-showcase` profiles passed. The requested but nonexistent pre-change `application-runtime` wrapper label failed with the expected unsupported-profile diagnostic.

Post-change `starter`, `metadata`, and `hygiene` profiles pass. The starter
profile includes 10 binary unit tests, strict no-dependency Clippy,
inventory/document/license policy, malformed seeds, a build, the missing-TTY
negative, and direct Linux PTY render/input/resize/effect/cleanup evidence.

The root `quality` profile was run and failed before lint findings with Octet status `integration-failure`, Cargo exit 101, and no `results.jsonl`. Focused starter Clippy reports no warning. The broader `host-portability` profile passes its 21 focused policy tests, then fails on pre-existing source-coordinate drift in untouched Arlan Vault, mounted-tabs, and showcase CLI files. No lint baseline, evidence grade, or support claim was weakened.
