# rats

Combined workspace for the related Rust UI crates:

- `ratcore/` — pure shared logic
- `subwayrat/` — ratatui widget crates under `subwayrat/crates/rat-*`
- `meteorite/` — Dioxus component crates under `meteorite/crates/met-*`
- `iced/` — the native Iced renderer: the `iced/crates/iced-widgets` library and the `iced/crates/iced-showcase` shell and evidence harness

The root `Cargo.toml` is the unified Cargo workspace entrypoint. The old per-project workspace files remain in place for local compatibility.

## Supported first path

The maintained first application path is the `rat-starter` Linux terminal application. It uses public Ratcore/Subwayrat contracts and keeps Crossterm lifecycle and physical input in the application shell.

Browser entrypoints are separate. See the [browser showcase portal](docs/browser-showcase-portal.md) for Meteorite and Ratzilla commands and evidence. The native Iced renderer is maintained, with native evidence for Linux x86_64 on the X11 and Wayland window paths and an Android arm64 showcase shell. This quickstart does not claim Windows or macOS support.

The mobile application paths are `met-showcase-mobile`, a Dioxus mobile shell
around the production Meteorite showcase, and `iced-showcase-mobile`, a native
winit/tiny-skia shell around the production Iced showcase. Both Android arm64
apps are built and verified on a physical Pixel 9 Pro Fold; the Meteorite iOS
source/configuration is in the same crate but requires macOS and Xcode and is
not verified by a checked receipt. See [mobile applications](docs/mobile-applications.md).

`mobile/folio-cutover` builds the Iced shell under Folio's permanent Play
identity (`ch.robitzs.folio`, label `Folio`) with the existing upload key. It is
a package/identity cutover, not an EPUB reader; do not publish it as a Folio
update until the reading features and data migration land. See
[mobile/folio-cutover/README.md](mobile/folio-cutover/README.md).

## Quickstart

Install Nix on Linux, then run these commands. The wrapper enters the checked development shell and starts the application without source edits.

```bash
git clone https://github.com/brittonr/rats.git
cd rats
./subwayrat/.cargo-check.sh run -p rat-starter
```

Press `i` to increment, `r` to reset, `a` to acknowledge the declarative effect, and `q` to quit. Run the focused tests after you exit:

```bash
./tools/check-workspace.sh starter
cargo xtask check workbench
```

Inside an existing Rust development shell, the direct run command is `cargo run -p rat-starter`.

## Package map

| Family | Purpose | Current status |
| --- | --- | --- |
| Ratcore | Renderer-neutral deterministic logic | Preview public library |
| Subwayrat | Ratatui components and Linux terminal shells | Preview libraries; starter maintained on Linux |
| Meteorite | Dioxus components and browser applications | Preview; browser evidence is entrypoint-specific |
| Ratzilla | Browser delivery of Ratatui buffers | Preview backend adapter |
| Iced | Native renderer | Maintained shell and preview library; native evidence is Linux x86_64 and Android arm64 on one device; pinned 0.15-dev fork; non-publishable |
| Mobile | Meteorite (Dioxus) and Iced (native) application shells | Android arm64 verified on one physical device; iOS source path requires macOS; debug only |

The checked [package intent inventory](docs/package-inventory.tsv) records every workspace member, role, maturity, publication intent, target scope, and documentation entrypoint; [package inventory and graduation](docs/package-inventory.md) defines the facade rules, maturity/publication ladders, promotion criteria, and facade minimum.

## Useful commands

The root workspace is the normal validation entrypoint. When host `cargo` is unavailable, use the root-owned wrapper; it selects the working Nix devshell for each focused package check and fails explicitly for unsupported labels.

Every supported profile has a `cargo xtask check <profile>` implementation. The wrapper below keeps every label working: it delegates the expansion profiles to `xtask` from the same devshell (host tools for mobile builds and profiles without a devshell), while the core `metadata`, `ratcore`, `ratcore-format`, and `hygiene` labels keep their direct devshell paths. Inside xtask, missing prerequisites produce a machine-readable `blocked` receipt with `missing-prerequisite:{command,env,file}:<name>` instead of a false success.

```bash
./tools/check-workspace.sh metadata
./tools/check-workspace.sh ratcore
./tools/check-workspace.sh ratcore-format
./tools/check-workspace.sh met-showcase
./tools/check-workspace.sh mobile-android  # host dx + Android SDK/NDK + JDK
./tools/check-workspace.sh mobile-iced-android  # host cargo + Android SDK/NDK + JDK
tools/build-mobile-folio-android.sh --apk --aab  # Folio package cutover
./tools/check-workspace.sh rat-showcase
./tools/check-workspace.sh starter
./tools/check-workspace.sh consumer-test-kit
./tools/check-workspace.sh performance-short
./tools/check-workspace.sh performance-extended
./tools/check-workspace.sh subwayrat-web
./tools/check-workspace.sh meteorite-showcase-web
./tools/check-workspace.sh iced-showcase
./tools/check-workspace.sh headless-components
./tools/check-workspace.sh docking-identities
./tools/check-workspace.sh spreadsheet-addresses
./tools/check-workspace.sh text-selection
./tools/check-workspace.sh prompt-completion
./tools/check-workspace.sh host-portability
./tools/check-workspace.sh reusable-host-effects
./tools/check-workspace.sh backend-neutral-input
./tools/check-workspace.sh wasm-library-coverage
./tools/check-workspace.sh host-portability-matrix-policy
./tools/check-workspace.sh host-portability-matrix  # fail-closed until every exact direct-host cell exists
./tools/check-workspace.sh browser-accessibility-runtime
./tools/check-workspace.sh downstream-authority
TILE_SOURCE=/absolute/path/to/clean/pinned/tile ./tools/check-workspace.sh downstream-authority-compat
./tools/check-workspace.sh terminal-image-boundary
./tools/check-workspace.sh component-ir-pilot
./tools/check-workspace.sh application-persistence
./tools/check-workspace.sh browser-persistence-runtime
./tools/check-workspace.sh browser-application-effects
./tools/check-workspace.sh editor-document-view-evaluation
./tools/check-workspace.sh component-inspection-evaluation
CHAOSCONTROL_SOURCE=../chaoscontrol ./tools/check-workspace.sh simulation-hooks
./tools/check-workspace.sh hygiene
./tools/check-workspace.sh quality
./tools/check-workspace.sh all
```

Cairn uses the checked-in generated default policy at `cairn-policy/generated/cairn-policy.json`:

```bash
cairn change next --root .
cairn validate --root . --strict
```

Seaglass UI component extraction uses a guarded loop that inventories existing ports,
stages manual candidates, and applies only dependency-free auto candidates:

```bash
tools/extract-seaglass-ui-components inventory --source ../seaglass/seaglass-ui/src/components
tools/extract-seaglass-ui-components next --source ../seaglass/seaglass-ui/src/components
tools/extract-seaglass-ui-components loop --stage --source ../seaglass/seaglass-ui/src/components
tools/extract-seaglass-ui-components apply --component panel --source ../seaglass/seaglass-ui/src/components
```

Direct Cargo commands still work inside a shell that provides the Rust toolchain:

```bash
cargo metadata --locked --no-deps --format-version 1
cargo check -p ratcore -p rat-fuzzy -p met-command-palette
cargo test -p met-command-palette
```

Install the Octet pre-commit hook once per clone and use the repo wrapper when `pre-commit` is not on the direct shell path. The wrapper fails on new Octet stable IDs and stale baseline IDs so the baseline stays current:

```bash
pre-commit install
pre-commit run octet --all-files
bash ./tools/pre-commit-octet.sh
```

Quality-drain evidence is recorded in `docs/workspace-validation.md` with package slice, baseline findings, positive/negative checks, post-change command results, and remaining blockers. Renderer identity, lifecycle, target scopes, evidence-adapter mappings, and compatibility hashes are recorded in `docs/renderer-target-policy.md`; renderer parity roadmap evidence is recorded in `docs/renderer-parity-matrix.md`. Showcase edge-case coverage is recorded in `docs/showcase-edge-coverage.md`. Ratcore invariant coverage is recorded in `docs/ratcore-invariants.md`. Workspace cleanup classification is recorded in `docs/workspace-hygiene.md`. Popup overlay migration inventory and regression matrix evidence is recorded in `docs/popup-overlay-migration.md`, and Meteorite overlay semantics evidence is recorded in `docs/meteorite-overlay-semantics.md`. Rat showcase shell modularization evidence is recorded in `docs/rat-showcase-shell.md`, and typed application runtime/lifecycle evidence is recorded in `docs/application-runtime.md`. Shared docking core convergence evidence is recorded in `docs/docking-shared-core.md`. Workspace shell replay and Meteorite projection evidence is recorded in `docs/terminal-ide-kit-showcase.md` and `docs/interaction-replay-fixtures.md`. The deferred interactive terminal-session decision, capability matrix, and revisit gate are recorded in `docs/terminal-session-integration.md`. Shared accessibility semantic-tree, renderer-adapter, and platform-limitation evidence is recorded in `docs/accessibility-semantics.md`. Contextual action routing provenance, inventory, pure resolution, workspace pilot, adapter, and replay evidence is recorded in `docs/contextual-action-routing.md`. Layered logical key sequences, binding catalogs, pending resolution, introspection, editing, renderer normalization, and remaining compatibility gaps are recorded in `docs/layered-key-sequence-resolution.md`. Validated temporal, byte-size, progress, layout, Typst, and calendar boundary policy and evidence are recorded in `docs/validated-value-types.md`. The deferred cross-renderer scene-intent evaluation, private fixture hash, feasibility matrix, and promotion triggers are recorded in `docs/scene-intent-evaluation.md`. Adaptive density/contrast/surface/type/state/focus/motion theme mappings, default compatibility hashes, and source provenance are recorded in `docs/theme-token-previews.md`. Deterministic authored-RGB contrast floors, unknown-palette classification, and the recorded ratio table are in `docs/theme-contrast-validation.md`. Stable-identity collection snapshots, variable-extent materialization, anchor repair, table/tree pilots, semantic exposure, compatibility receipts, and Flutter/Qt provenance are recorded in `docs/virtualized-collections.md`. Nested modal focus frames, top-layer trapping, deterministic restoration, and the read-only stack projection are recorded in `docs/focus-nested-modal-frames.md`. The maintained Iced native renderer's promotion record, dependency audit, library adapters, replay and visual artifacts, native receipt, platform matrix, and revisit triggers are recorded in `docs/iced-native-renderer.md`. Provider-neutral deterministic simulation controls, probes, state/oracle projections, the private ChaosControl SDK compatibility harness, entropy inventory, and deferred campaign boundary are recorded in `docs/deterministic-simulation-hooks.md`. The executable headless checklist, tabs ownership model, capability inventory, pinned source audit, thin maintained adapters, and checked semantic parity evidence are recorded in `docs/headless-component-contracts.md`. Canonical docking identities, insertion positions, split ratios, explicit v1 persistence conversion, migration evidence, and raw boundary exceptions are recorded in `docs/typed-docking-identifiers.md`. Nominal spreadsheet row/column indexes and counts, checked A1/ranges, typed state keys, header targets, and compatibility evidence are recorded in `docs/spreadsheet-address-types.md`. Cell-aware grapheme/display-cell snapshots, exact selection extraction, Unicode run policy, adapter ownership, and clipboard isolation are recorded in `docs/text-selection-cell-model.md`. Grapheme-safe terminal-cell measurement, truncation, ellipsis, and wrapping for Subwayrat chrome are recorded in `docs/chrome-terminal-text.md`. Shared bounded prompt sessions, supplied completion/history/validation snapshots, action and terminal adapters, privacy limits, and replay evidence are recorded in `docs/prompt-completion-sessions.md`. Nominal host/exact-target identities, package/effect ownership, narrow capabilities, evidence grades, migration blockers, and generated portability inventories are recorded in `docs/host-portability.md`. Exact compile-only reusable Subwayrat and Meteorite component coverage and caller-owned identity creation are recorded in `docs/wasm-library-coverage.md`. The production Meteorite showcase's exact WASM bundle, mounted Chromium interactions, deterministic receipt, failure paths, and explicit non-claims are recorded in `docs/meteorite-showcase-web-runtime.md`. Typed reusable clipboard, terminal-image, completion, diff, history, and observed-time boundaries and their source-breaking migrations are recorded in `docs/reusable-host-effects.md`. Canonical logical keymap/tree/leader identities, explicit terminal/browser adapters, migration paths, capability gaps, and generated input inventory are recorded in `docs/backend-neutral-input.md`. Meteorite's exact pinned Chromium accessibility-tree runtime receipt, source audit, field capability matrix, privacy bounds, and stronger-evidence limitations are recorded in `docs/browser-accessibility-runtime.md`. The owner-relative contract for downstream canonical identity/state, one-way intent translation, focus/accessibility/persistence boundaries, and optional pinned Tile source compatibility is recorded in `docs/downstream-application-authority.md`. Finite terminal-image admission, staged protocol preparation, explicit writer outcomes, dependency limits, and downstream content authority are recorded in `docs/terminal-image-content-boundary.md`. The measured tabs component-IR alternatives gate and explicit pre-schema codegen rejection are recorded in `docs/rats-component-ir.md`. The isolated versioned native persistence pilot, migration/message contract, mounted browser-storage truthfulness, and downstream authority limits are recorded in `docs/application-persistence.md`. The application-owned authorized clipboard-write and bounded file import/export pilot, exact browser receipt, capability matrix, cleanup, privacy boundary, and non-claims are recorded in `docs/browser-application-effects.md`. The deferred editor document/view evaluation, Unicode-position study, and downstream identity boundary are recorded in `docs/editor-document-view-evaluation.md`. The private bounded on-demand component inspection study and explicit no-public-API defer decision are recorded in `docs/component-inspection-evaluation.md`. Animation parity evidence is recorded in `docs/animation-parity.md`; clockless animation runtime evidence is recorded in `docs/animation-runtime.md`; mounted terminal/browser animation adapter evidence is recorded in `docs/animation-runtime-adapters.md`; finite animation composition evidence is recorded in `docs/animation-composition.md`; Meteorite-hosted Ratzilla terminal embedding evidence is recorded in `docs/meteorite-ratzilla-embedding.md`; self-contained, size-bounded, root/subpath, selected-header, and exact-engine release evidence is recorded in `docs/browser-delivery-evidence.md`. Paint-only notification stack widget, pure deadline projection, compatibility wrappers, and external-style consumer fixture evidence are recorded in `docs/notification-paint-widget.md`. The private Subwayrat retained interaction-surface pilot — generation-bound commit, routing, capture, and authority revalidation — is recorded in `docs/showcase-retained-surface.md`.

Validation note: the root wrapper uses a rustc-wrapper-free target directory and clears inherited rustc wrapper settings before package checks, which avoids the devshell sccache artifact issue that previously blocked `rat-showcase`. It still treats any `extern location ... does not exist` diagnostic as a failed check instead of silently passing. See `docs/workspace-validation.md` for current details.

## Showcases

Showcase packages were renamed to avoid duplicate package names in one workspace:

- `subwayrat/crates/rat-showcase` (`rat-showcase`)
- `meteorite/crates/met-showcase` (`met-showcase`)

`rat-showcase` includes a `Chrome` tab for the `rat-chrome` structural UI primitives: title bars, menu/dropdown navigation, context menus, toolbars, status bars, breadcrumbs, tooltips, split panes, overlay frames, and dialog frames.

Run the native Subwayrat showcase through its Nix app:

```bash
nix run .#rat-showcase
```

Use the Cargo command only for checks and Typst export from an active Rust development shell:

```bash
cargo check -p rat-showcase
cargo run -p rat-showcase -- --export-typst showcase.typ
```

Run the browser component gallery:

```bash
cargo run -p met-showcase
```

`met-showcase` renders every maintained Meteorite, table, tree, date, overlay,
markdown, command-palette, leader-key, and layout component in one page. The
browser showcase portal documents serving and bundle commands in
`docs/browser-showcase-portal.md`.

The gallery also exposes direct routes:

- `?story=<id>` opens one interactive story preset, for example
  `?story=code-viewer` or `?story=log-view@error`.
- `?compare=<pane>,<pane>` opens exactly two independent panes, for example
  `?compare=code-viewer@highlighted@390x844@light@reduced,log-view@error`.
  Each pane has its own story/state, viewport, theme, motion, focus scope and
  reset. Build facts come from separately supplied deployment manifests; an
  absent or malformed right-hand manifest stays visibly unverified.
- The gallery index links every component to its section anchor under
  `#met-section-*`, including components that have no standalone preset.

Component story inventory, edge-state rows, and the source-checked coverage
rail live in `docs/showcase-component-coverage.md` and
`docs/showcase-edge-coverage.md`. When adding a widget:

1. Add or extend its example in `met-showcase` (the existing section may be
   enough).
2. Add the component id to `COMPONENT_EXAMPLES` and its section anchor to
   `GALLERY_SECTION_BY_COMPONENT` in
   `meteorite/crates/met-showcase/src/coverage.rs`.
3. If the widget has a controllable state worth comparing, add a story entry
   in `meteorite/crates/met-showcase/src/stories.rs`, a `StoryPreset` arm in
   `rich_components.rs`, and a state list.
4. Run `cargo xtask check showcase-coverage`.

Theme and stylesheet ownership (standard, context-only, scoped, and
overlay/portal roots) is documented in `docs/meteorite-theme-ownership.md`.

Discover browser showcase entrypoints, fixture coverage, launch commands, and evidence status in `docs/browser-showcase-portal.md`. The Arlan Vault contract and current semantic-only/unsupported grades are in `docs/arlan-vault-port-plan.md`; the checked Glyph Protocol boundary is in `docs/terminal-glyph-protocol.md`.

Run the Subwayrat Ratzilla web showcase through its Nix app:

```bash
nix run .#rat-ratzilla
```

The `subwayrat-web` validation profile also runs headless Chromium render and interaction smoke checks for the Ratzilla bundle.

## References

- [ratatui/tachyonfx](https://github.com/ratatui/tachyonfx) — Ratatui terminal effects library considered for scoped Subwayrat animation polish and future cross-renderer animation parity planning.

## License

Licensed under the [MIT License](LICENSE), except where component-specific licenses apply (for example, `mobile/folio/engine` is licensed under Apache-2.0).
