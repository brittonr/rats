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

The PTY scenario renders, sends accepted and rejected input, changes terminal geometry before launch, observes the effect path, quits, and checks restoration markers. Unit tests cover partial setup and cleanup behavior through the same lifecycle state machine.

This evidence does not claim Windows, macOS, browser, native Iced, downstream application, or universal runtime support. Browser applications remain separate entrypoints in `docs/browser-showcase-portal.md`.

## Drain verification

Pre-change `metadata` and `rat-showcase` profiles passed. The requested but nonexistent pre-change `application-runtime` wrapper label failed with the expected unsupported-profile diagnostic.

Post-change `starter`, `metadata`, and `hygiene` profiles pass. The starter profile includes 12 unit tests, strict no-dependency Clippy, inventory/document/license policy, malformed seeds, a build, the missing-TTY negative, and direct Linux PTY render/input/resize/effect/cleanup evidence.

The root `quality` profile was run and failed before lint findings with Octet status `integration-failure`, Cargo exit 101, and no `results.jsonl`. Focused starter Clippy reports no warning. The broader `host-portability` profile passes its 21 focused policy tests, then fails on pre-existing source-coordinate drift in untouched Arlan Vault, mounted-tabs, and showcase CLI files. No lint baseline, evidence grade, or support claim was weakened.
