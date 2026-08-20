# Retained interaction surface pilot

The Subwayrat showcase now routes pointer input through one retained, renderer-owned interaction surface committed by the last successful draw. A candidate built during each draw pass commits only after `Terminal::draw` returns success and candidate validation passes; a failed or invalid draw leaves the previous surface committed and routable. Every routed proposal carries the observed surface generation and typed target facts, and the application revalidates current authority before any message or effect.

Accepted requirements are in `.cairn/specs/application-runtime/spec.md` and `.cairn/specs/pointer-input-routing/spec.md`; implementation history is archived with `pilot-retained-interaction-surface`.

## Source and dependency record

Revision `ff399f23dda05751c4774d1d13a8421473db0fdc` of `kristoferlund/ratcn` was reviewed as an MIT-licensed behavioral reference for its retained surface, stable identity paths, and last-successful-render routing. No source region was copied: the pilot is independently authored from the accepted contract, Ratcore's existing pointer-routing core, and public Ratatui behavior, so no MIT notice distribution obligation was triggered. The `ratcn` engine, component trait, two-pass declarations, panic policy, and retained component instances remain unadopted.

No dependency changed. The pilot consumes `ratcore::pointer_input_routing` (hit maps, routes, capture transitions) and `ratcore::focus` modal-frame semantics that were already accepted; Ratcore itself was not modified by this change.

## Inventory

| Owner | State before | Action |
| --- | --- | --- |
| `App.widget_areas` / `App.tab_bar_area` | Mutable `Rect` vectors cleared and repopulated during every draw; input read them directly | Replaced by `interaction_surface::RetainedSurfaceState`; draw pushes typed `HitRegion`s through one candidate |
| `handle_mouse_click` | Raw `x`/`y` scans of live area vectors with no generation, failure, or authority gate | Routes through the committed surface, then revalidates current authority (`active_tab_pointer_targets`, current tab count, current sheet state) |
| Pointer taxonomy | Only `PrimaryDown` and wheel scroll normalized; releases and drags ignored | `PrimaryUp` and `DragUpdate` normalized and routed through the capture lifecycle |
| Draw failure | The loop returned the error and exited; geometry state was undefined | `discard_failed_draw()` keeps the previous surface; commit runs only after success |
| Capture | No pointer capture model | Capture stores typed target plus observed generation; surface replacement cancels capture when the target is absent and swallows the stale release so it cannot activate another region |

## Retained surface model

r[application_runtime.retained_surface]

`InteractionSurface` holds exactly a `SurfaceGeneration`, `ViewportFacts`, an immutable `HitMap` of Ratcore `HitRegion`s, a `FocusProjection` (focused target plus draw order), a `ModalProjection` (modal roots bottom-first plus top trap, aligned with the accepted nested-modal-frame semantics), and bounded diagnostics (≤ 64; regions ≤ 4,096). It stores no component instances, callbacks, payloads, effects, terminal handles, physical events, clocks, executors, or application state; both the surface and the shell state are `Send + Sync`, bound by test.

### Commit lifecycle

r[application_runtime.retained_surface_commit]

`begin_candidate(viewport)` starts one candidate per draw pass; `push_tab_bar_region`, `push_widget_region`, and modal declarations populate it during the same single pass (no second declaration pass). `commit_successful_draw` validates the candidate and swaps it in with the next monotonic generation; `discard_failed_draw` drops a failed candidate. Candidate validation rejects duplicate targets, bounds outside the viewport, z-orders outside `[0, 4096]` or a modal layer not above every non-modal layer, modal capture regions without a declared root, declared roots without a region, top traps that are not the last root, and region or diagnostic overflow. Rejection keeps the previous surface committed and reports the candidate faults.

### Pre-surface input

r[application_runtime.retained_surface_initial]

Before the first successful draw every pointer phase routes to a typed `Unavailable` result with no target selection, no application intent, and no effect; keys, paste (already `IgnoredInput` at normalization), and resize keep their application-owned behavior and are bound by the startup test.

### Generation-bound proposals and current authority

r[application_runtime.retained_surface_generation], r[application_runtime.retained_surface_authority]

`RoutedProposal` carries the observed generation, target identity, optional action, interaction class, capture transition, and region bounds. `validate_proposal` rejects a held proposal whose generation advanced, whose target is absent, or whose target is hidden or disabled in the current surface. `apply_routed_activation` revalidates the proposal and then current application authority: the static per-tab pointer-target list of the *currently active* tab, the current tab count for tab-bar math, and current spreadsheet scroll/grid state for cell translation. Old visible geometry cannot focus, switch, or click anything the current state does not own.

### Capture lifecycle

r[pointer_input_routing.retained_capture]

A primary press on a capturing region starts capture with the target and observed generation. Captured moves and releases route to the captured target only (Ratcore `captured_target` routing). A committed surface that removes the captured target cancels capture and marks the gesture swallowed; the stale move and release return `SwallowedAfterCaptureCancel` and cannot activate another region. A fresh press begins a new gesture normally.

## Pilot boundary

r[application_runtime.retained_surface_boundary]

The pilot is private to the `rat-showcase` binary crate (`pub(crate)`, one new module `src/interaction_surface.rs` plus shell wiring). No Ratcore geometry, component trait, retained callback tree, executor, or public Subwayrat runtime was added; the evidence here does not promote any of them. Promotion requires measured duplication and another named consumer through a separate Cairn.

## Validation

Focused commands (from the repository root):

```bash
./subwayrat/.cargo-check.sh test -p rat-showcase
./subwayrat/.cargo-check.sh test -p ratcore pointer
./subwayrat/.cargo-check.sh test -p ratcore focus
./subwayrat/.cargo-check.sh test -p ratcore
./subwayrat/.cargo-check.sh fmt -p rat-showcase -- --check
./subwayrat/.cargo-check.sh clippy -p rat-showcase --all-targets
./subwayrat/.cargo-check.sh metadata --no-deps --format-version 1
bash tools/check-workspace.sh downstream-authority
```

- Pre-change failure (red): `rat-showcase` lib tests failed `E0422`/`E0425`/`E0433` on every pilot type (`RetainedSurfaceState`, `CommitOutcome`, `PointerRect`, `MAX_SURFACE_DIAGNOSTICS`, ...) because `src/interaction_surface.rs` did not exist.
- Post-change (green): 13 interaction-surface module tests + 3 app-level authority/startup tests, all 71 rat-showcase unit tests and 3 integration tests; Ratcore pointer (12), focus (31), and full suites unchanged (600 lib + 28 integration/doc).
- Coverage: startup input without a surface, last-good-surface after a failed draw, partial-candidate non-routability, generation replacement and resize invalidation, stale generation/identity rejection with no effect, current-authority rejection after a tab switch, duplicate/bounds/z-order/modal-root/diagnostic-overflow candidate rejections preserving previous routing, capture binding, capture cancel on target removal, swallowed stale drag/release, captured release routing, hidden and disabled target diagnostics.
- Clippy and format: no new findings in touched files versus the `origin/main` baseline (353 pre-existing pedantic errors for `-p rat-showcase --all-targets` on the base commit); `fmt --check` passes.
- Two red-phase test repairs found real bugs before release: the commit path originally returned early on capture cancellation without committing the replacement surface, and a borrow conflict in route application forced the generation/bounds extraction to precede capture mutation.
