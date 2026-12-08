# Iced native renderer

Iced is a maintained renderer family (`iced`), target (`iced-native`), and set of five evidence adapters, promoted from the earlier bounded `pilot-iced-native-renderer` result by the Cairn change `promote-iced-first-class`. `iced-widgets` is the stable library and `iced-showcase` is the application shell and evidence harness. Iced is the third required family of the default parity and fixture scopes, and its visual adapter joins the visual snapshot scope. It is not proof of platform support: the promotion record below lists each condition that has no receipt as missing or unsupported, with an owner and a revisit trigger.

The shell also renders a `component adapters` gallery with one live example per visual `iced-widgets` adapter. The gallery is UI-only: it adds no shared fixture row, no visual capture, and no evidence role, and the `input` adapter appears only as documentation because it normalizes native events and draws nothing. See `docs/showcase-component-coverage.md`.

`mobile/iced-showcase-mobile` runs the same `iced-showcase` tree as a native Android arm64 application on the Pixel 9 Pro Fold. It owns the Android event loop, a main-thread wgpu surface, and a tiny-skia-to-wgpu blit; the reusable Iced crates are unchanged. See `docs/mobile-applications.md`.

## Dependency and source audit

r[iced_native_renderer.dependency_audit]

| Item | Accepted value |
| --- | --- |
| Crate | `iced = 0.15.0-dev`, exact git pin `https://github.com/ibaryshnikov/iced` revision `1296490` |
| Immutable source | Git commit `12964902550c35bd984d7628d646cd8190a92af6`; the fork carries the Android event-loop, font-loading, and key-conversion fixes that 0.14.0 lacks |
| License | MIT |
| Declared MSRV | Rust 1.88; built and tested only with Rust/Cargo 1.96.1, so the declared MSRV itself is not exercised |
| Features | `default-features = false`, `advanced`, `fira-sans`, `thread-pool`, `tiny-skia`, `wayland`, and `x11`; the audited set is enforced exactly by `tools/check-iced-boundaries.sh` |
| Resolved graph | 169 unique crates are reachable from `iced-showcase` and 162 from `iced-widgets` on the Linux host, counting normal and build dependencies; enabling `wayland` added 28 to each (141 and 134 before). Resolving only the Iced requirement with this feature set gives 149 crates, 31 more than without `wayland`. The per-feature costs and the duplicate generations are listed below. |
| Omitted defaults | `wgpu`, `crisp`, `web-colors`, and `linux-theme-detection` are absent. Image, SVG, canvas, system-information, and multi-window features are also absent. |
| Added by this stack | `advanced` and `fira-sans` add no crates. `iced_runtime` is the same git revision as `iced` and is a direct dependency of `iced-widgets` for the headless `UserInterface`; `png = "0.18"` is a direct dependency for deterministic snapshot encoding. |
| Embedded font | `FiraSans-Regular.ttf`, version 4.203, shipped inside `iced_graphics 0.15.0-dev` behind `fira-sans`. Its name table states "Licensed under the Open Font License, version 1.1 or later" and "Digitized data copyright 2012-2016, The Mozilla Foundation and Telefonica S.A."; designed by Carrois Corporate GbR and Edenspiekermann AG; "Fira Sans is a trademark of The Mozilla Corporation." The crate ships no separate license file. |
| Renderer/runtime | `iced_tiny_skia` + `softbuffer`, Iced's thread-pool executor, and one `winit` 0.30 window on the X11 or the Wayland path; the Android shell uses the same renderer behind a main-thread wgpu blit |
| First evidence platform | `x86_64-unknown-linux-gnu`: the X11 path under Xvfb and the Wayland path against a desktop compositor |
| Runtime assumptions | A display session, `DISPLAY` for X11 or `WAYLAND_DISPLAY` for Wayland, with Wayland preferred when both are set; the X11 libraries, `libwayland-client`, and `libxkbcommon` are opened with `dlopen` and must be on the loader path; native text-stack fonts; a software-renderable surface |
| Update owner | `iced-maintainers` through a focused change; no automatic semver drift |

Iced 0.15-dev requires an explicit renderer, executor, and window backend when default features are disabled. The workspace enables `tiny-skia`, `thread-pool`, `x11`, and `wayland`, plus the dependency-free `advanced` (window-free `UserInterface` and `Headless` access) and `fira-sans` (embedded default-capable font) features. It does not enable Tokio, Smol, or WGPU.

The selected graphics and window graph contains one Iced 0.15-dev family. It uses the iced-rs `winit` git revision `05b8ff17a06562f0a10bb46e6eaacbe2a95cb5ed`, `softbuffer 0.4.8`, `tiny-skia 0.11.4`, and the X11 and Wayland window backends. The host graph has no `wgpu` or `iced_wgpu` node; the Android application adds both outside the root workspace. Duplicate transitive generations remain visible in window, clipboard, Softbuffer, Wayland toolkit, and text dependencies, and they are part of the accepted dependency cost.

`tools/check-iced-boundaries.sh` checks the exact git source, revision, and audited feature set, then inverse and package trees. The single pin is compared across the root workspace, `mobile/folio/app`, and `mobile/iced-showcase-mobile`; a drift in either standalone workspace fails naming both manifests and both revisions. The same rail compares `docs/iced-fork-delta.md` with the pinned fork range, so a fork commit added or omitted without a classified row fails. Iced, Iced runtime, Winit, Softbuffer, and Wayland client packages are reachable only from the two Iced packages, `iced-widgets` and `iced-showcase`; they are absent from Ratcore, Subwayrat, Meteorite, `rat-showcase`, `met-showcase`, and reusable default feature trees. `tools/check-iced-boundaries.sh --self-test` proves the rail rejects a missing or wrong revision, a registry pin, an unaudited feature, a missing feature, a missing Wayland feature, restored default features, an Iced manifest outside the Iced packages, a divergent standalone-workspace pin, and an omitted fork commit.

### Enabled features and their need

r[iced_native_renderer.dependency_audit.scenario]

Each feature was measured by resolving only the Iced requirement with that one feature removed from the full set, so the counts are the crates that disappear from the 149-crate Iced graph. Features overlap, so a crate needed by two features is counted under neither alone. The workspace manifest, the boundary rail, `iced_showcase::ICED_FEATURES`, and the compile receipt must all list exactly these six features, and an `iced-showcase` test compares the manifest, the constant, and the receipt.

| Feature | Need | Crates it alone adds |
| --- | --- | --- |
| `wayland` | the Wayland window path: `winit` takes it whenever `WAYLAND_DISPLAY` or `WAYLAND_SOCKET` is set, and it has its own receipt and platform cell | 31, described under the Wayland path below |
| `x11` | the X11 window path: one X11 `winit` window plus the clipboard backend it needs | 9: `x11rb`, `x11rb-protocol`, `x11-dl`, `as-raw-xcb-connection`, `clipboard_x11`, `gethostname`, `percent-encoding`, and `ctor` and `tiny-xlib`, which need both `x11` and `tiny-skia` |
| `tiny-skia` | the software renderer used by the native shell and by offscreen capture; selecting it keeps GPU dependencies out | 6: `iced_tiny_skia`, `softbuffer`, `kurbo`, `fastrand`, and `ctor` and `tiny-xlib` shared with `x11`. `tiny-skia` and its helpers are no longer unique to this feature because `sctk-adwaita` draws Wayland window decorations with them. |
| `thread-pool` | the executor that runs Iced tasks and subscriptions; without an executor feature futures do not run | 1: `futures-executor` |
| `advanced` | window-free `UserInterface` and `Headless` access, which offscreen capture and the component tests drive | 0 |
| `fira-sans` | the embedded default font, so captures do not depend on host fonts | 0; the font ships inside `iced_graphics` |

Both Iced packages also depend directly on Ratcore. `iced-widgets` adds `iced_runtime` from the same pinned git revision and `png 0.18`, and `iced-showcase` adds `serde` and `serde_json` for the checked receipts.

### Duplicate transitive generations

Two generations of one crate are visible on the Linux host in these pairs, and each pair comes from a single upstream choice rather than from Rats code:

| Crate | Generations | Pulled in by |
| --- | --- | --- |
| `rustc-hash` | 1.1.0, 2.1.3 | `cosmic-text` 0.15.0 (1.1.0); the `iced_*` crates (2.1.3) |
| `skrifa` | 0.37.0, 0.44.0 | `cosmic-text` 0.15.0 (0.37.0); `swash` 0.2.10 (0.44.0) |
| `read-fonts` | 0.35.0, 0.41.0 | `skrifa` 0.37.0 and `harfrust` (0.35.0); `skrifa` 0.44.0 (0.41.0) |
| `font-types` | 0.10.1, 0.12.2 | each `read-fonts` generation |
| `rustix` | 0.38.44, 1.1.4 | `winit` 0.30.8 (git `05b8ff17`), `calloop` 0.13.0, `calloop-wayland-source` 0.3.0, and `smithay-client-toolkit` 0.19.2 (0.38.44); `softbuffer`, `polling`, `x11rb`, `gethostname`, the `wayland-*` client crates, `calloop` 0.14.5, `calloop-wayland-source` 0.4.1, and `smithay-client-toolkit` 0.20.0 (1.1.4) |
| `linux-raw-sys` | 0.4.15, 0.12.1 | each `rustix` generation |
| `thiserror` and `thiserror-impl` | 1.0.69, 2.0.20 | `calloop` 0.13.0 and `smithay-client-toolkit` 0.19.2 (1.0.69); the `iced_*` crates, `window_clipboard`, `clipboard_x11`, and `smithay-client-toolkit` 0.20.0 (2.0.20) |
| `syn` | 2.0.119, 3.0.3 | `thiserror-impl` 1.0.69, `futures-macro`, and others (2.0.119); `thiserror-impl` 2.0.20, `serde_derive`, `bytemuck_derive` (3.0.3) |
| `smithay-client-toolkit` | 0.19.2, 0.20.0 | `winit` 0.30.8 (git `05b8ff17`) and `sctk-adwaita` (0.19.2); `smithay-clipboard` 0.7.3 (0.20.0) |
| `calloop` | 0.13.0, 0.14.5 | `winit`, `smithay-client-toolkit` 0.19.2, and `calloop-wayland-source` 0.3.0 (0.13.0); `smithay-client-toolkit` 0.20.0 and `calloop-wayland-source` 0.4.1 (0.14.5) |
| `calloop-wayland-source` | 0.3.0, 0.4.1 | each `smithay-client-toolkit` generation |

The text-shaping, `rustix`, `thiserror`, and Wayland toolkit pairs are Iced-internal and cannot be unified without an Iced or `winit` release, which is why an upgrade is a focused change. Resolving for every target adds target-specific pairs that exist only on other platforms: `bitflags`, `jni-sys`, `objc2`, `objc2-foundation`, `redox_syscall`, and `windows-sys`.

### Wayland path

The `wayland` feature is enabled, so Linux has two window paths in one binary. `winit` 0.30.8 (git `05b8ff17`) takes Wayland whenever `WAYLAND_DISPLAY` or `WAYLAND_SOCKET` is set and non-empty, and X11 only when `DISPLAY` is set and neither Wayland variable is. The native smoke reads the session the same way and records the path it took in the receipt's `backend` field, `tiny-skia+wayland+winit` or `tiny-skia+x11+winit`. The two paths have separate checked receipts and separate platform cells, and a receipt for one path never satisfies the other.

Measured cost: resolving the Iced requirement with `wayland` added gives 149 crates instead of 118, which is 31 more. Four of them (`cc`, `find-msvc-tools`, `shlex`, and `getrandom` 0.3.4) were already in `Cargo.lock`, so the lockfile gained 27 package entries and no existing package changed version. They are the Wayland client stack (`wayland-client`, `wayland-backend`, `wayland-sys`, `wayland-scanner`, `wayland-cursor`, `wayland-csd-frame`, and five `wayland-protocols*` crates), the toolkit (`smithay-client-toolkit`, `smithay-clipboard`, `clipboard_wayland`, `sctk-adwaita`, `calloop` 0.14.5, and `calloop-wayland-source`), decoration and cursor support (`ab_glyph`, `ab_glyph_rasterizer`, `owned_ttf_parser`, `xcursor`, and `quick-xml`), and small helpers (`ahash`, `downcast-rs`, and `scoped-tls`). The duplicate generations are in the table above.

At runtime the Wayland path opens `libwayland-client` and `libxkbcommon` with `dlopen`, so a missing library fails startup instead of the build. The smoke reports that, an unreachable compositor, and any other startup failure as a `backend-initialization` failure on the Wayland path; both were observed directly with the `NoWaylandLib` and `NoCompositor` errors `winit` returns. The boundary rail confines `wayland-client` to the two Iced packages like `winit` and `softbuffer`.

The checked Wayland receipt was produced against the desktop session's compositor (niri) with `DISPLAY` unset so X11 could not be used, not against a headless compositor. `tools/run-iced-wayland-smoke.sh` does not start a compositor, so a headless runner has to start one first and export `WAYLAND_DISPLAY` and `XDG_RUNTIME_DIR`.

## Support window and upgrades

r[iced_native_renderer.support_window]

The supported Iced source is exactly the pinned `ibaryshnikov/iced` revision `1296490` (`0.15.0-dev`) with the audited feature set above, and the declared Rust MSRV is 1.88, validated with the workspace toolchain. There is no range: a GUI toolkit's API and raster output change between releases, so an exact pin keeps byte-exact evidence meaningful. The fork is required because 0.14.0 cannot create an Android event loop or preserve nested text at phone scale factors; the 0.15-dev code compiles `iced-widgets` and `iced-showcase` unchanged on both Linux and Android.

`tools/check-iced-boundaries.sh` fails on a missing or wrong git revision, a registry pin, any feature outside the audited set, restored default features, a non-matching `iced_runtime` source/revision, an Iced manifest outside the Iced packages, or a workspace dependent outside them. An upgrade is a focused change that:

1. updates the audit table: git source, revision, MSRV, features, duplicate transitive generations, and license and font terms;
2. changes the workspace requirement together with `EXPECTED_ICED_VERSION`, `EXPECTED_ICED_GIT`, `EXPECTED_ICED_REV`, and `EXPECTED_ICED_FEATURES` in the boundary rail, which the self-test keeps honest;
3. regenerates every checked Iced artifact: the replay and semantic receipts, the native smoke receipt, and any visual snapshot, because a new rasterizer or font can change bytes;
4. reruns `./tools/check-workspace.sh iced-showcase` and every claimed platform smoke; and
5. refreshes the host-portability receipts for each platform that claims support.

The 2026-11-01 fork upgrade completed steps 1–4: the compile and visual
receipts, both native smoke receipts, 62 `iced-showcase` library tests, 144
`iced-widgets` library tests, and the boundary rail passed. Step 5 is pending:
the source-bound host-portability receipts were not regenerated, so the
`native-iced` and `native-iced-wayland` matrix cells are stale until
`tools/run-host-portability-profile.sh` and the normalized matrix are rerun at
the new source hash. See `docs/host-portability.md`.

### Upstream path decision

r[iced_upstream.tracking_decision]

**Decision: track an upstream `iced-rs/iced` release or commit.** The fork is
not a long-lived Rats fork. `docs/iced-fork-delta.md` classifies three hunks as
upstreamable (the core text-editor `Focus`/`Blur` actions, the graphics editor
completion, and the widget focus/blur/touch text-editor behavior) and two as
Android-local (system-font loading and winit key/text conversion). The
upstreamable hunks become upstream pull requests; the Android-local hunks need
an upstream extension point before a Rats-owned Android layer, not a fork, can
own them. `iced-widgets` must then resolve only upstream Iced sources, and the
exact-pin rule and five-step upgrade procedure above remain in force for all
three Iced manifests.

The current pin cannot execute that move yet, so the tracked state is recorded
rather than claimed as complete:

- no upstream `iced-rs` release or commit contains all five fork hunks;
- no upstream pull request is filed, because this environment has no upstream
  remote or owner authorization;
- `mobile/folio/app` and `mobile/iced-showcase-mobile` still require the fork's
  Android behavior, so the one-pin rule prevents moving only the root workspace;
- moving the Android-local text and key glue into a Rats-owned crate is not
  possible through the pinned public API.

At the current fork pin, `cargo xtask check iced-showcase` passes formatting,
the `iced-widgets` and `iced-showcase` tests, the native binary build, checked
evidence validation, the boundary rail and its self-test, and both Linux
native smokes: X11 under Xvfb and Wayland against the desktop session's niri
compositor. That green run is the prerequisite for the decision, not proof that
`iced-widgets` resolves upstream sources. Executing the decision remains
blocked on the external upstream authorization and on an upstream
implementation of the upstreamable hunks; the `cargo tree -p iced-widgets`
scenario stays unproven until then. Step 5 stays pending for the same
source-bound receipt reason recorded above. The local run supplied
`ICED_SMOKE_XVFB` and `ICED_SMOKE_LIBRARY_PATH` with the system Nix store's
x86_64 X11, Wayland, and xkbcommon libraries because the workstation's Nix
fetcher cache was unwritable; without those variables the smoke fails at
library resolution before the renderer starts.

## Component adapters

r[iced_native_renderer.component_adapters]

`iced-widgets` provides one adapter per shared headless family. Each adapter owns one accepted Ratcore state value, converts normalized Iced input into the shared message, applies the shared reducer, and returns the shared transition. Its `view` turns only the shared projection into Iced elements, and an event type carries the element callbacks back to the caller. No adapter recomputes selection, traversal, bounds, arithmetic, validation, or diagnostics. `tools/check-headless-components.sh` requires each adapter to call the shared reducer and projection and rejects a reducer or projection defined anywhere in the package.

| Family | Module | Keyboard (unmodified keystrokes only) | Pointer events | Caller-owned |
| --- | --- | --- | --- | --- |
| tabs | `tabs` | orientation arrows, Home, End, Enter, Space | `Activate(TabId)` | selection commit |
| date picker | `date_picker` | arrows, Page Up, Page Down, Home, End, Enter, Space, Escape | previous and next month, `DayPressed` with date and generation, confirm | selection commit, confirm |
| time input | `time_input` | digits, Up, Down, Left, Right, Enter, Escape | field focus, increment, decrement, commit, cancel, each with generation | value commit |
| tree | `tree` | Up, Down, Home, End, Enter, Escape, Space, and Left and Right by the active row's branch state | row press and disclosure press, each with catalog generation | selection proposal |
| listbox | `listbox` | Up, Down, Home, End, Enter, Escape | open, close, query text, option press | selection commit |
| menu | `menu` | Up, Down, Home, End, Right to enter a submenu, Left to leave it, Enter, Space, Escape | item press, back press, backdrop | action execution |
| dialog | `dialog` | Tab, arrows, Home, End, Enter, Space, Escape, and Shift+Tab | control press, close press, backdrop | action execution, open state |

Every adapter follows the same rules:

- A keystroke carrying any modifier is not a component key, with one exception: a dialog traps focus, so Shift+Tab is its backward traversal. An unrelated key returns `None` so the caller can route it elsewhere.
- A selection or value change is only a proposal. The caller owns the accepted value and commits it through the shared commit message where the family defines one, with the generation or identity that message requires. The tree defines no commit message, so the caller keeps its own selection. A menu or dialog activation is an `OverlayIntent` proposal that carries the catalog generation, and the application resolves the current payload and authorization before it executes anything.
- An event built for an older generation is rejected by the shared reducer with the shared stale diagnostic and leaves state unchanged. Listbox, menu, and dialog messages carry no generation, so a stale option, item, or control press is rejected as an ineligible or invalid target instead, and replacing their catalogs requires a newer generation.
- A pointer press applies a focus message first and the action second. A rejected focus is returned instead of acting, so a press on a stale, disabled, hidden, filtered-out, or removed item never proposes whichever item was active.
- Disabled, hidden, and out-of-bounds items are drawn without a press message. Hidden items are not drawn at all.
- Every interactive cell takes its colors from one shared style resolver, so selected, focused, disabled, emphasized, and invalid have one visual meaning across adapters. Focus draws a ring that always reserves its width, so focus never shifts layout.

Menus and dialogs are overlays. Their open state is caller-controlled (`open` and `dismiss` for the menu, `sync_open` for the dialog), and the shared reducer answers dismissal with ordered `RequestClose` and `FocusReturn` intents rather than closing itself. The view draws the panel and nothing else. Placement, the modal block over the rest of the interface, the outside press that becomes `Backdrop`, and executing `FocusRequest` and `FocusReturn` stay with the application's overlay layer, because Iced buttons are not keyboard-focusable widgets and the adapters execute no focus. The dialog draws a close button only when its accepted policy lets a close button dismiss, so `MenuModel` and `DialogInteractionModel` expose their accepted policy read-only instead of the adapters keeping a second copy.

The tabs adapter reproduces the checked adapter receipt byte for byte, and the headless rail compares it with the Subwayrat and Meteorite receipts. The other adapters are proven against the shared reducer by applying the same message script both ways and comparing every transition and the resulting state. Pointer presses through a real Iced `UserInterface` loop confirm that each projected control publishes exactly its event and that every disabled, absent, or blank cell publishes none. Presses near the edges as well as the center of each cell confirm that hit areas match what is drawn, and pixel regions confirm that labels, marks, rules, and the disabled look are really drawn.

The headless inventory grades each Iced row `candidate`. Keyboard, pointer, dynamic replacement, and fixtures are direct. Physical focus is partial for every family because no mounted native-window receipt proves keyboard focus reaching the focus ring. Semantics is direct for tabs, date picker, tree, and listbox, whose adapters expose `semantics()`, and partial for time input, menu, and dialog, whose shared projections carry no semantic snapshot to map.

## Accessibility ownership

r[iced_native_renderer.accessibility_ownership]

Iced maintainers own `iced-widgets::semantics::project_iced_semantics` and the Iced keyboard path, which is each adapter's `handle_keystroke` and the `input` adapter. The projection delegates to Ratcore: it asks `project_semantic_summary` for the `IcedNative` target, so it validates the snapshot first, emits no nodes for an invalid one and reports the shared issues, and carries every node by its stable identity with the role, name, state, relations, and actions the shared summary computed. It recomputes none of them, and `tools/check-headless-components.sh` rejects a projection that does not delegate or an Iced package that defines a summary of its own.

Every output, valid or not, carries the explicit limitation `the pinned Iced release exposes no accessibility API, so this projection is shared semantic data for the Iced keyboard path and tests, not a native accessibility tree or screen-reader runtime receipt`. Ratcore's `IcedNative` support rows are `summary` for role, name, state, relation, and value, and `unsupported` for actions, never `direct`, each with a reason. Evidence built from Iced rows validates only as a semantic projection: no receipt turns it into browser, native, terminal, or screen-reader evidence.

Native platform accessibility is **unsupported** and is not claimed. The revisit trigger is an Iced release that exposes an accessibility API, adopted by a separate Cairn that adds the platform adapter, measured bounds, and runtime evidence. Until then the Iced `Semantics` inventory cell can be direct only for shared data.

`rats_verify::renderer_parity::publish_iced_accessibility_matrix` publishes the
capability rows from offered exact-target evidence. A passing
`project_iced_semantics` receipt makes `iced.accessibility.projection`
`complete`. Native accessibility is published as `unsupported` with owner
`iced-maintainers` and the revisit trigger above, and no semantic receipt can
change that: `only_a_semantic_receipt_publishes_native_accessibility_unsupported_with_owner_and_trigger`
proves the semantic-only publication, while
`relabeling_a_semantic_receipt_as_runtime_evidence_is_rejected_and_never_promotes_native`
proves a receipt relabeled as native runtime evidence is rejected by the same
validation rules and still publishes native accessibility `unsupported`.

## Package and runtime boundary

r[iced_native_renderer.pilot_shell] r[iced_native_renderer.runtime_boundary]

`iced/crates/iced-widgets` is the reusable library. It never opens a window:

- `theme` projects checked shared source data into Iced `Color`, `Border`, `Shadow`, state color, and native-logical-pixel values;
- `input` owns actual `iced::Event` conversion plus renderer-local cursor, button, modifier, and capture state;
- `headless` builds, updates, and draws an `Element` through `iced_runtime::UserInterface` into the tiny-skia renderer and reads straight RGBA pixels back. It refuses to construct unless the embedded Fira Sans is registered, and keeps the interface alive until the pixels are read because the renderer holds only weak references to text paragraphs.

`iced/crates/iced-showcase` is a library-plus-binary package for the shell and evidence:

- `replay` runs the existing workspace scripts through `WorkspaceShellReplayTarget` and `run_replay`;
- `runtime` defines Iced-owned messages and a pure update output; returned effects are interpreted only after update returns;
- `fixtures` adapts the bounded shared fixture slice;
- `evidence` prevents compile, replay, semantic, native, and visual roles from satisfying one another;
- `smoke` owns the checked native receipt schema;
- the binary owns `Element`, widgets, subscriptions, tasks, window settings, native event lifetime, redraw scheduling, and exit.

Ratcore contains no Iced value or executor type. Its only Iced-aware additions are pure plain-text identities (the `iced` family, the `iced-native` target, and five evidence adapters), their maintained scopes and cells, the embedded bytes of the three shared checked captures, the adaptive capability metadata under the `iced` field, `ActionRendererAdapter::Iced`, `RendererKeyCapabilities::iced()`, the `IcedNative` semantic target, and the renderer-neutral `PointerRenderer::Iced` marker.

Accepted `RunWorkspaceFixture` messages execute the authoritative Ratcore target and return semantic evidence publication plus redraw intents. Unsupported fixture messages preserve the model with deterministic diagnostics. Selecting the current fixture and `NoOp` preserve state, effects, diagnostics, and invalidation. Tests compare all three paths and prove the shell appends effects only after receiving the pure output.

## Theme projection

r[iced_native_renderer.theme_projection] r[theme_tokens.iced_projection]

The Nickel v2 source records the mounted Iced capability mapping under the `iced` field. Shared Ratatui and Meteorite mappings are unchanged except for refreshed source identities. The checked Iced mapping reports:

| Family | Iced mapping |
| --- | --- |
| Surface/elevation | supported through Iced-owned border/shadow values |
| Typography | approximated by weight/size; font discovery and exact metrics remain platform-owned |
| Control metrics | supported in native logical pixels |
| Focus indicator | supported in native logical pixels |
| Interaction state | supported for base, hover, press, selected, focused, disabled, and invalid roles |
| Contrast | approximated by authored palette emphasis; native forced-color observation is not exposed by the pinned Iced release |
| Motion | supported as semantic metadata; animation execution remains renderer-owned |

`project_iced_theme` validates source BLAKE3, schema generation, variant, complete and unique role sets, canonical `#rrggbb` colors, capability status, and native metric units before constructing any style set. Negative tests cover stale source/generation, unsupported variant, duplicate/missing roles, malformed colors, and unsupported mapping behavior. Light and dark previews expose primary/secondary/background/surface/text/muted/success/warning/error roles, focus, disabled state, and error-as-danger semantics. No Iced value is generated in Ratcore.

## Fixtures and semantic projection

r[iced_native_renderer.fixture_slice] r[showcase_fixtures.iced_pilot]

| Fixture | Status | Evidence / reason | Next action |
| --- | --- | --- | --- |
| `theme.tokens` | supported | checked source-to-Iced projection and live native mount | Keep source and capability metadata fresh. |
| `chrome.shell` | supported | shared chrome IDs, action IDs, disabled Help control, title/menu/status surfaces, caller slot, and narrow overflow/truncation tests | Add another shell only through a focused consumer slice. |
| `workspace-shell.positive` | supported | authoritative state/replay hash, focus `pane:task`, task rollup `working`, split/status/focus effects | Keep semantic bytes fresh when shared replay changes. |
| `workspace-shell.negative` | supported | disabled, stale, unsupported-wait, and impossible-geometry diagnostics with preserved accepted state | Keep negative diagnostics visible. |
| `dialog.basic` | supported | the shared `DialogInteractionModel` through `IcedDialogAdapter`: title, caller-owned body copy, an enabled primary Delete that starts focused, and Cancel; Enter accepts and Esc closes; a pressed control reports its proposed action and the fixture opens again with initial focus; the title, body, labels, order, and focus must equal the shared `dialog-basic.meteorite.html` snapshot, so drift on either side fails a test; a tiny surface clips without panicking | Keep the content equal to the shared snapshot. Native accessibility stays a documented non-claim. |
| `knowledge.workflow` | unsupported | no maintained Iced knowledge-app consumer | Name a consumer before adaptation. |

The coverage validator requires every built-in showcase fixture and both selected replay fixtures to remain visible. Only the five evidenced rows may be supported, each naming its adapter and its visual capture; unsupported rows require reasons and next actions.

## Input and pointer boundary

r[iced_native_renderer.input_adapters] r[pointer_input_routing.iced_adapter]

The package directly consumes actual Iced keyboard, text, mouse, touch, window resize, focus, close, and redraw events. It maps pointer positions, buttons, wheel units, modifiers, and inferred drag/capture phases to `ratcore::pointer_input_routing`, then routes through shared hit maps with `PointerRenderer::Iced`. Native event objects and timestamps are dropped.

Checked geometry accepts logical coordinates or divides physical coordinates by a finite positive scale. It rejects NaN, infinity, negative values, overflow, zero/invalid scale, non-positive surfaces, and out-of-surface points before integer conversion. Unsupported buttons/window phases and a position-dependent event before cursor movement fail with stable diagnostics. Adapter state is restored after every rejected event. Shared route tests additionally cover disabled and stale targets, drag start/update/commit/cancel capture, wheel input, modifiers, and impossible geometry.

Shared wheel deltas are whole units. High-resolution wheels and touchpads report fractions of a line or pixel per event, so the adapter keeps the unemitted fraction per unit (renderer-local, restored with the rest of the adapter state on rejection) and emits a wheel event only once a whole unit has accumulated; a change of unit starts a new remainder.

## Replay and evidence roles

r[iced_native_renderer.replay_evidence] r[interaction_replay.iced_renderer_artifacts] r[snapshot_docs.iced_pilot_evidence]

| Role | Adapter | Status | Artifact / receipt | BLAKE3 |
| --- | --- | --- | --- | --- |
| Compile | `iced-compile` | complete | `docs/generated/iced/compile-receipt.json` | `14765e46fbea85499b0aaa4aa3c0568f1b53251b7fe1ddaf15c367bea9e5b603` |
| Pure replay | `iced-replay` | complete | `docs/generated/iced/replay-receipt.json` | `6e363089cb4220b06f8e5654ce508e5fd507a0fbdedbced05d3463c5d7c24a70` |
| Semantic projection | `iced-semantic` | complete | `workspace-shell-positive.iced-semantic.txt` | `8988e083ebaac36f9d6949b5e99f42f614fd0c1af44e28902a12f5e6b0551640` |
| Semantic projection | `iced-semantic` | complete | `workspace-shell-negative.iced-semantic.txt` | `11a6308d2b878819217bd390e1c76995b7f4fd1cafc57c20d737cf7921fd35b5` |
| Native render smoke | `iced-native-smoke` | complete on Linux X11 under Xvfb | `docs/generated/iced/native-smoke-x11-receipt.json` | `433ac4ed78ed30637b07d90ee8e1f573e1f27c9c4ebc46a3b4663360481128e9` |
| Native render smoke | `iced-native-smoke` | complete on Linux Wayland against the niri desktop compositor | `docs/generated/iced/native-smoke-wayland-receipt.json` | `35f57968c33bb3ed5270510c1130237bcc9b8a698008feef776edb37a8d74c58` |
| Visual snapshot | `iced-visual` | complete on `x86_64-unknown-linux-gnu` | `docs/generated/iced/visual/chrome-shell.iced-visual.png` | `cb409a1b0ff110cc92d815aebe583fc8f2f6c8a19195fb6e4f9a4717a1cf3076` |
| Visual snapshot | `iced-visual` | complete on `x86_64-unknown-linux-gnu` | `docs/generated/iced/visual/dialog-basic.iced-visual.png` | `02ce7f98b03e404c31671130098605888b0378c8cb1b83e1ac6bf70989348176` |
| Visual snapshot | `iced-visual` | complete on `x86_64-unknown-linux-gnu` | `docs/generated/iced/visual/theme-tokens.iced-visual.png` | `e877bd0422daf16677dddcf6fed2fdb1234a87d645aa6625fe93172951fbd929` |
| Visual snapshot | `iced-visual` | complete on `x86_64-unknown-linux-gnu` | `docs/generated/iced/visual/workspace-shell-negative.iced-visual.png` | `c31e37ba0f4614f0fb4dc6cb2168a8f026a6cd26fcf9bb1e7a6bfea9189fdadc` |
| Visual snapshot | `iced-visual` | complete on `x86_64-unknown-linux-gnu` | `docs/generated/iced/visual/workspace-shell-positive.iced-visual.png` | `6ef6f73f8fe1df16e7a32a011b2dcb180616b6cd6fa396acb8302e78f3bf9661` |
| Visual snapshot | `iced-visual` | complete on `x86_64-unknown-linux-gnu` | `docs/generated/iced/visual-manifest.json` | `7f28caccdd750bee7baead1d071b1793bcf4cbcdca044163487cbfb77023e350` |

The positive and negative state/snapshot hashes equal the existing Ratcore workspace replay evidence. Iced semantic bytes separately bind fixture, adapter, generator, state, focus, task rollup, effect markers, diagnostics, and BLAKE3. Validation rejects missing/duplicate/unknown fixtures, mismatched shared outcomes, stale bytes/hash, wrong adapters, and semantic output reclassified as visual evidence.

Six mounted Core 10 family receipts are produced by the production
`iced-widgets` adapters through `HeadlessSurface`:
`mounted-{dialog,menu,listbox,command-palette,tree,date-time-validated}.iced-tiny-skia.v1`
in `docs/generated/headless/`. Each binds the mounted frame, accepted frame,
both frames around one refused input, and the embedded font identity; they are
input-and-paint evidence for bounded fixtures, not native-window or
screen-reader evidence. `docs/core-ten-conformance.md` defines the scenarios and
their non-claims.

## Visual capture

r[iced_native_renderer.visual_capture]

`iced-widgets::snapshot` and `iced-showcase::visual` produce visual snapshots without a window. Each supported fixture is drawn by the same `iced-showcase::views` functions as the native shell into the tiny-skia software renderer at a fixed logical size and a scale of one, using the Fira Sans that Iced embeds. A surface refuses to construct when that font is not registered, and a test proves every character the fixtures draw exists in it, because a missing glyph would fall back to the host's fonts and make the bytes host-dependent. The pixels are encoded as an 8-bit RGBA PNG at one compression level with only the critical chunks, so the bytes depend on the pixels and the pinned `png` release alone.

`docs/generated/iced/visual-manifest.json` binds each PNG to its fixture, the `iced-visual` adapter, the exact Cargo target triple, the Iced release, the renderer, the font family and a BLAKE3 over the font bytes Iced's font system holds, the pixel size, and the BLAKE3 of the PNG. Bytes are exact per target. The checked captures belong to `x86_64-unknown-linux-gnu`, the generator refuses to run from any other target, and every other target reports the visual role pending instead of comparing against bytes another target produced.

Validation only reads. It checks the manifest's shape (one entry per supported fixture, all under the `iced-visual` adapter), every artifact against its entry (present, a PNG, the recorded size, the recorded BLAKE3), and a fresh offscreen capture of each fixture against the same entry. Each kind of difference has its own stable code: `BytesDrifted`, `SizeDrifted`, `FontDrifted`, `RendererDrifted`, `VersionDrifted`, `TargetDrifted`, `SemanticAsVisual`, `WrongAdapter`, `MissingArtifact`, `NotPng`, and `OrphanArtifact`, plus manifest-shape codes. A drifted artifact is reported and never rewritten: only `iced-showcase --generate-evidence` writes captures, so a re-baseline is always a reviewed, explicit act. The Ratcore snapshot validator accepts the same entries and rejects one relabeled as the semantic adapter.

These are software-rendered captures of fixture views. They are not screenshots of a native window and do not show what a window displays on a real screen. The native smoke receipts remain the only native-window evidence.

## Native smoke and platform matrix

r[iced_native_renderer.native_smoke]

Every window path runs the same bounded sequence: the shell opens one 900x650 window, receives an initial native frame, sends `workspace-shell.positive` through the application message/update path, observes a subsequent frame, writes the receipt, and exits through an Iced task. Tiny Skia is software-rendered, so no GPU adapter is selected or claimed. The sequence is a pure state machine, `iced_showcase::smoke::SmokeRun`, so its order is unit-tested: only a frame, then an accepted interaction, then another frame passes, and the first ending wins, so a recorded pass is never overwritten by a later close or deadline.

The path is selected from the session the way `winit` selects it: Wayland when `WAYLAND_DISPLAY` or `WAYLAND_SOCKET` is non-empty, otherwise X11 when `DISPLAY` is non-empty, otherwise a `display-preflight` failure. Windows and macOS need no display variable. The receipt's `backend` names the path actually taken.

`tools/run-iced-native-smoke.sh` runs the X11 path. It builds an isolated X11 display with Xvfb, supplies explicit Nix X11 runtime libraries, unsets `WAYLAND_DISPLAY`, applies a 45-second timeout, validates the schema, and compares bytes with `native-smoke-x11-receipt.json`. `tools/run-iced-wayland-smoke.sh` runs the Wayland path against an existing compositor with `DISPLAY` unset, validates the receipt, and compares bytes with `native-smoke-wayland-receipt.json`. It does not start a compositor.

| Target/platform | Status | Evidence / limitation |
| --- | --- | --- |
| Linux `x86_64-unknown-linux-gnu`, X11/Xvfb | complete for bounded native smoke | initial and post-interaction frame receipt; fixed fixtures/version/backend/target |
| Linux `x86_64-unknown-linux-gnu`, Wayland | complete for bounded native smoke on one compositor | the same receipt, recorded as `tiny-skia+wayland+winit`, produced against niri with `DISPLAY` unset; no headless-compositor run and no second compositor; a separate cell from X11 |
| Linux window screenshot | untested | neither path captured the window; Xvfb is not a physical display, and the Wayland run was not captured |
| macOS | unverified | no build/window/runtime receipt |
| Windows | unverified | no build/window/runtime receipt |
| Android arm64, Pixel 9 Pro Fold, `iced-showcase` | complete for the bounded showcase | `mobile/iced-showcase-mobile` + `tools/build-mobile-iced-android.sh --verify`; native winit/android-main loop, main-thread wgpu surface, tiny-skia renderer, wgpu blit; five touch tabs render the theme, chrome, dialog, adapter, and workspace sections; chrome and dialog actions publish; no fatal logcat; one device, debug signing only; see `docs/mobile-applications.md` |
| Browser and other mobile | unsupported | separate targets and backend policy required; Iced iOS is not attempted |
| Native accessibility/platform semantics | unsupported | no AccessKit/platform API or assistive-technology receipt |
| Pixel/visual snapshot | complete for offscreen software rendering on Linux x86_64 | exact per target; not a native-window screenshot or physical display capture; other targets pending |

Every failure ends in a validated receipt that names its stage, and none produces a passing receipt. A missing display is `display-preflight`, an unsupported target is `unsupported-platform`, and a window or renderer that cannot start is `backend-initialization`. That includes the panic `winit` raises instead of returning an error when it cannot create its event loop, which the runner contains so the receipt is still written. A close before completion is `close-before-complete`, a rejected interaction is `interaction`, and a 30-second deadline names the stage that never completed: `initial-render`, `interaction`, or `post-interaction-render`. The 45-second outer timeout is longer than that deadline, so a stalled run writes a named-stage receipt before anything kills it. A failure receipt records how far the run got and is rejected when its progress flags contradict its stage. The evidence matrix reports a failing receipt with its path, stage, and diagnostic, and compile and semantic evidence never satisfy the role.

Observed directly: no display variable, an X11 server that does not exist, a Wayland socket that does not exist (`NoCompositor`), and a missing `libwayland-client` (`NoWaylandLib`) each produced a receipt naming `display-preflight` or `backend-initialization`. The deadline, early close, and rejected interaction are covered by unit tests of the state machine; the deadline thread was not driven to expiry in a live window.

### Platform matrix cells

The host-portability matrix grades Iced with two maintained profiles generated from the inventory and owned by `iced-maintainers`:

| Profile | Cells | Required grades |
| --- | --- | --- |
| `native-iced` | `x86_64-unknown-linux-gnu`, `x86_64-pc-windows-msvc`, `aarch64-apple-darwin` | compile, native tests, and the bounded window smoke; on Linux that is the X11 path |
| `native-iced-wayland` | `x86_64-unknown-linux-gnu` | the bounded Wayland window smoke; compile and tests are the same build and are not repeated |

`tools/run-host-portability-profile.sh` runs each grade on a matching host and writes a receipt bound to the source hash. The Linux grades call the checked wrappers and compare their receipts. The Windows and macOS grades run the binary and validate the receipt it wrote, because the checked receipts belong to Linux. `.github/workflows/host-portability.yml` runs the Linux X11 grades, the Linux Wayland grade under a headless Weston, and the Windows and macOS grades.

At the refresh recorded in `docs/generated/host-portability-matrix/receipt.txt` (source hash `dd44836d88a76f6bc54d70a4c2a5d31adc90cb6f`), the Linux `native-iced` cell and the separate `native-iced-wayland` cell are `supported` by direct receipts from this machine, refreshed together with the other Linux profiles. The Windows and macOS cells are `missing`, and no Linux receipt satisfies them. The Windows and macOS grades and the headless-Weston step have never run, so they are wiring and not evidence. The tests that compare against checked evidence skip on targets that own none, so the native-test grade should not fail there for that reason; that is untested.

A receipt is bound to a source hash that covers the Iced crates, so any later change to them makes these receipts `stale` until the grades are run again. Before the refresh, an earlier set of these receipts showed this on real data: its compile receipt predated a workflow edit, and the matrix reported `compile=stale` and demoted the whole X11 cell while the Wayland cell stayed `supported`.

## Promotion record

r[renderer_parity_matrix.iced_pilot_rows] r[iced_native_renderer.promotion_gate]

**Decision: promote.** This replaces the earlier decision to defer, which rested on a missing owner, an unaccepted dependency budget, one-platform evidence, and the lack of visual and accessibility policy. The owner and the visual and accessibility policy now exist, and the evidence that exists is exact per target. Promotion records the work done. It does not claim a platform or a native accessibility path that has no receipt.

**Owner:** `iced-maintainers`, the owner recorded for both Iced packages in the host-portability inventory. The owner is responsible for the Iced projection of Ratcore semantic snapshots, the Iced keyboard path, the support window, and every revisit trigger below. The renderer registry carries no owner field for any family, so the owner is recorded here and in that inventory.

**Accepted dependency budget:** the exact `ibaryshnikov/iced` revision `1296490` (`0.15.0-dev`) with the audited feature set, the direct `iced_runtime` and `png` dependencies, and the duplicate transitive generations in the audit above. Any further Iced feature, a floating requirement, or an Iced manifest outside `iced-widgets` and `iced-showcase` fails `tools/check-iced-boundaries.sh`; an upgrade is a focused change as described under the support window.

| Condition | Status | Evidence | Owner | Revisit trigger |
| --- | --- | --- | --- | --- |
| Maintained lifecycle | met | registry lifecycles, the `iced.target` and `iced.evidence` scopes, the third family of both default scopes, and the negative cell tests in `docs/renderer-target-policy.md` | `iced-maintainers` | none |
| Stable library | met | `iced-widgets`: theme, input, semantics, snapshot, and seven component adapters, driven by an external consumer test without the showcase | `iced-maintainers` | none |
| Fixture commitments | met | `theme.tokens`, `chrome.shell`, `dialog.basic`, and two workspace replay fixtures supported with captures; every other fixture visible as unsupported with a reason and next action | `iced-maintainers` | a maintained consumer names another fixture |
| Visual evidence | met on `x86_64-unknown-linux-gnu` only | five byte-exact PNG captures bound to target, release, renderer, font, size, and BLAKE3; the three shared captures are in the shared snapshot baseline and parity gate | `iced-maintainers` | another target needs its own captures generated on that target |
| Native render smoke, Linux X11 | met on Xvfb | `native-smoke-x11-receipt.json`, byte-identical on a fresh run | `iced-maintainers` | none |
| Native render smoke, Linux Wayland | met on one compositor | `native-smoke-wayland-receipt.json`, produced against niri with `DISPLAY` unset | `iced-maintainers` | a runner with a headless compositor reproduces it; another compositor is a separate claim |
| Native render smoke, Windows x86_64 MSVC | missing | no receipt; Linux evidence never satisfies this path | `iced-maintainers` | a Windows runner produces matching direct receipts |
| Native render smoke, macOS aarch64 | missing | no receipt; Linux evidence never satisfies this path | `iced-maintainers` | a macOS runner produces matching direct receipts |
| Platform matrix cells | met for Linux, missing for Windows and macOS | `native-iced` and `native-iced-wayland` are defined; their Linux cells are supported by direct receipts refreshed with the other Linux profiles; the Windows and macOS cells are missing and wired in the workflow | `iced-maintainers` | a Windows or macOS runner produces matching receipts |
| Accessibility ownership | met for the projection | `iced_widgets::semantics` projects the shared semantic summary with an explicit limitation; valid and invalid snapshots are tested | `iced-maintainers` | none for the projection |
| Native platform accessibility | unsupported | Iced 0.15.0-dev exposes no accessibility API, and no assistive-technology receipt exists | `iced-maintainers` | an Iced release exposes an accessibility API, adopted by a separate Cairn |
| Dependency audit refresh | met | the audit records each feature's measured need, the resolved graph, the Wayland cost, the direct dependencies, and the duplicate generations with their dependents | `iced-maintainers` | an Iced or `winit` upgrade or a feature change |
| Iced profiles in `./tools/check-workspace.sh all` | met | `check_iced_showcase` is part of `all`; its Wayland smoke is opt-in because it opens a window | `iced-maintainers` | none |

Promotion is not evidence of any row marked missing or unsupported. Xvfb, cross compilation, replay, semantic, and visual bytes never satisfy another platform path or grade.

## Validation

r[iced_native_renderer.boundary] r[iced_native_renderer.verification]

Focused commands:

```bash
./tools/check-workspace.sh iced-showcase
ICED_WAYLAND_SMOKE=1 ./tools/check-workspace.sh iced-showcase
./tools/check-workspace.sh ratcore
./tools/check-workspace.sh met-showcase
./tools/check-workspace.sh rat-showcase
./tools/check-workspace.sh metadata hygiene quality
cairn gate proposal promote-iced-first-class --root . --policy cairn-policy/generated/cairn-policy.json
cairn gate design promote-iced-first-class --root . --policy cairn-policy/generated/cairn-policy.json
cairn gate tasks promote-iced-first-class --root . --policy cairn-policy/generated/cairn-policy.json
cairn validate --root . --strict
```

The dedicated profile format-checks and tests all package targets, builds the native binary, validates checked evidence, proves dependency direction, and runs the bounded X11 window smoke. Maintained renderer regressions remain separate and unchanged. `./tools/check-workspace.sh all` runs the `iced-showcase` profile. Its Wayland smoke is opt-in with `ICED_WAYLAND_SMOKE=1`, because it opens a window on the compositor named by `WAYLAND_DISPLAY`, and the first command above skips it with a note instead of a receipt.

At the original pilot closeout the root quality gate was run fail-closed. Its first pass identified one touched build-script `.expect()`; that production panic path was removed. The repeat run reported 1,692 workspace findings and failed on the current unbaselined stable-ID queue in pre-existing Ratcore/Subwayrat debt; it reported no `iced-showcase` path before that queue stopped the gate. Existing strict findings in touched adaptive/policy source remain visible. No baseline ID, lint, or Cargo quality policy was added or weakened to close the pilot, and none is added or weakened by the promotion.
