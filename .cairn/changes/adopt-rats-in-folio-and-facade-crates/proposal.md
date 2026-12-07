## Why

Folio is the largest real application built in this repository (`mobile/folio/app/src`, ~11.7k lines of Rust plus a Java shell) and the only one that exercises fold postures, sheets, async catalog work, reading themes, and scrubbing on a device. Yet `mobile/folio/app/Cargo.toml` depends on Iced directly (`ibaryshnikov/iced` rev `1296490`) and on neither `ratcore` nor `iced-widgets`. Every UI-state rule it has learned lives only in Folio:

- fold and hinge layout: single page, spread, tabletop posture, gap following the reported fold (`reader_pages.rs`, `FoldTracker.java`, README "tabletop posture");
- a back stack in which Android Back closes the reader, contents, or settings before exiting;
- generation-guarded async work: `Listening::request_position` request IDs and superseded streaming requests (`f5f0624`);
- four reading themes (Paper, Sepia, Night, Black) with a text-contrast setting, validated nowhere against `ratcore::theme_tokens` contrast rules;
- progress scrubbing where dragging previews a percentage and only release commits (`reader_progress.rs`).

Rats meanwhile has no posture/hinge primitive at all, keeps its generation-guarded `WorkRegistry` inside the `rat-showcase` application, and has a nested `ModalFrame` focus model with no back-stack projection. The libraries are shaped by showcases instead of a consumer.

Separately, the workspace exposes 54 packages from `docs/package-inventory.tsv`, all public libraries at `preview` and all but `ratcore` and `rat-chrome` at `not-approved`. A consumer has no curated entry point per stack (only the existing `meteorite` umbrella re-exports `met-*`) and no documented way for a package to graduate.

## What Changes

- Make `folio-reader` depend on `ratcore` and `iced-widgets` by path, sharing the root workspace's exact Iced pin, while `mobile/folio/app` stays its own Cargo workspace.
- Extract five renderer-neutral primitives driven by Folio into Ratcore, each with an `iced-widgets` adapter and a second in-repo consumer (`iced-showcase`) before any maintained claim:
  - fold/hinge responsive layout state (window size, fold bounds, orientation, posture facts in; single, spread, or tabletop projection and hinge-avoiding gaps out);
  - sheet, drawer, and modal back stack built on `ratcore::focus` `ModalFrame`;
  - generation-guarded async task slots, promoted from `rat-showcase`'s `WorkRegistry` contract rather than duplicated;
  - reading theme tokens validated by the existing `ratcore::theme_tokens` contrast checks;
  - progress scrubber semantics (preview while dragging, commit on release, separate commit targets).
- Replace Folio's local implementations of those rules with the shared primitives by clean cutover, keeping Folio's host test suite green and its reading position unchanged by layout, panel, or posture changes.
- Add curated facades: `ratcore` (the kernel itself after `split-ratcore-governance-into-xtask`), a new `subwayrat` facade at `subwayrat/crates/subwayrat`, the existing `meteorite` umbrella curated to the same rules, a new `rats-iced` facade at `iced/crates/rats-iced`, and `rats-sim`.
- Add a `facade` inventory role and a documented graduation path `experimental → preview → maintained` with publication `not-approved → approved → published`, enforced by `cargo xtask hygiene`.

## Out of Scope

- EPUB parsing, layout of book text, audio playback, narration, Calibre/Bookshelf sync, SAF and folder I/O, `library.json` persistence, Android activity and service code. These stay Folio-owned.
- Publishing any crate; `ship-multi-surface-workbench-demo-and-docs` completes `ratcore 0.1` readiness.
- Changing the Iced pin; `automate-portability-ci-and-unblock-iced-upstream` owns that.
- A universal component, widget, or runtime trait; facades contain only re-exports and features.
- Moving `folio-engine` into the root workspace.

## Impact

- **Files**: `mobile/folio/app/Cargo.toml`, `Cargo.lock`, `reader_pages.rs`, `reader_progress.rs`, `appearance.rs`, `reader_view.rs`, `settings_view.rs`, `lib.rs`, `listening.rs`; new Ratcore modules for posture layout, back stack, task slots, and scrubber; `ratcore::theme_tokens`; `subwayrat/crates/rat-showcase/src/application/operation.rs` (consumes the promoted task slot); `iced/crates/iced-widgets` adapters; `iced/crates/iced-showcase` fixtures; new `subwayrat/crates/subwayrat` and `iced/crates/rats-iced`; `meteorite/crates/meteorite/Cargo.toml`; root `Cargo.toml` members; `docs/package-inventory.tsv`; `docs/mobile-applications.md`; `mobile/folio/README.md`.
- **Dependencies**: `folio-reader` gains `ratcore` and `iced-widgets`. Facades depend only on their stack's `public-library` packages. No new third-party crates.
- **Evidence**: Folio host tests, `rats-sim` properties for the back stack and task slots, Iced adapter receipts, and Pixel 9 Pro Fold posture checks via the existing `tools/build-mobile-folio-reader-android.sh` path.
