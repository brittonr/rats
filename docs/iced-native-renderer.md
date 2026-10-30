# Experimental Iced native renderer pilot

This document records the bounded `pilot-iced-native-renderer` result. The package is **experimental** and opt-in. It does not add Iced to maintained Subwayrat/Meteorite scopes or establish a stable third component stack.

## Dependency and source audit

r[iced_native_renderer.dependency_audit]

| Item | Accepted pilot value |
| --- | --- |
| Crate | `iced = 0.14.0`, exact Cargo pin `=0.14.0` |
| Immutable source | Iced tag identity `3997291f318a8bc06fa522f5579836fb3feb94df`; crates.io release timestamp `2025-12-07T20:51:51.386769Z` |
| License | MIT |
| Declared MSRV | Rust 1.88; validated with Rust/Cargo 1.96.0 |
| Features | `default-features = false`, `advanced`, `fira-sans`, `thread-pool`, `tiny-skia`, and `x11`; the audited set is enforced exactly by `tools/check-iced-boundaries.sh` |
| Omitted defaults | `wgpu`, `crisp`, `web-colors`, `linux-theme-detection`, and `wayland` are absent. Image, SVG, canvas, system-information, and multi-window features are also absent. |
| Added by this stack | `advanced` and `fira-sans` add no crates. `iced_runtime = "=0.14.0"` is a direct dependency of `iced-widgets` for the headless `UserInterface`, and `png = "0.18"` is a direct dependency of `iced-widgets` for deterministic snapshot encoding with no optional feature enabled. Both were already in the lockfile, `iced_runtime` as a dependency of `iced` and `png 0.18.1` as a dependency of `image` through `rat-image`, so the lockfile gained one edge and no crate. |
| Embedded font | `FiraSans-Regular.ttf`, version 4.203, shipped inside `iced_graphics 0.14.0` behind `fira-sans`. Its name table states "Licensed under the Open Font License, version 1.1 or later" and "Digitized data copyright 2012-2016, The Mozilla Foundation and Telefonica S.A."; designed by Carrois Corporate GbR and Edenspiekermann AG; "Fira Sans is a trademark of The Mozilla Corporation." The crate ships no separate license file. |
| Renderer/runtime | `iced_tiny_skia` + `softbuffer`, Iced's thread-pool executor, and one X11 `winit` 0.30 window |
| First evidence platform | `x86_64-unknown-linux-gnu`, X11/Xvfb native window path |
| Runtime assumptions | X11 display; dynamically loadable X11 libraries; native text-stack fonts; software-renderable surface |
| Update owner | Rats workspace maintainers through a focused follow-up Cairn; no automatic semver drift |

Iced 0.14 requires an explicit renderer, executor, and window backend when default features are disabled. The workspace enables `tiny-skia`, `thread-pool`, and `x11`, plus the dependency-free `advanced` (window-free `UserInterface` and `Headless` access) and `fira-sans` (embedded default-capable font) features. It does not enable Tokio, Smol, WGPU, or Wayland.

The selected graphics and window graph contains one Iced 0.14 family. It uses `winit 0.30.13`, `softbuffer 0.4.8`, `tiny-skia 0.11.4`, and X11. There is no `wgpu` or `iced_wgpu` node. Duplicate transitive generations remain visible in window, clipboard, Softbuffer, and text dependencies. These dependencies contribute to the defer decision.

`tools/check-iced-boundaries.sh` checks the exact `=0.14.0` pin and audited feature set, then inverse and package trees. Iced, Iced runtime, Winit, and Softbuffer packages are reachable only from the two Iced packages, `iced-widgets` and `iced-showcase`; they are absent from Ratcore, Subwayrat, Meteorite, `rat-showcase`, `met-showcase`, and reusable default feature trees. `tools/check-iced-boundaries.sh --self-test` proves the rail rejects a floating requirement, an unaudited feature, a missing feature, restored default features, and an Iced manifest outside the Iced packages.

## Support window and upgrades

r[iced_native_renderer.support_window]

The supported Iced release is exactly the pinned `=0.14.0` with the audited feature set above, and the declared Rust MSRV is 1.88, validated with the workspace toolchain. There is no range: a GUI toolkit's API and raster output change between releases, so an exact pin keeps byte-exact evidence meaningful.

`tools/check-iced-boundaries.sh` fails on a floating requirement, any feature outside the audited set, restored default features, a non-exact `iced_runtime`, an Iced manifest outside the Iced packages, or a workspace dependent outside them. An upgrade is a focused change that:

1. updates the audit table: release, tag identity, MSRV, features, duplicate transitive generations, and license and font terms;
2. changes the workspace requirement together with `EXPECTED_ICED_VERSION` and `EXPECTED_ICED_FEATURES` in the boundary rail, which the self-test keeps honest;
3. regenerates every checked Iced artifact: the replay and semantic receipts, the native smoke receipt, and any visual snapshot, because a new rasterizer or font can change bytes;
4. reruns `./tools/check-workspace.sh iced-showcase` and every claimed platform smoke; and
5. refreshes the host-portability receipts for each platform that claims support.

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

Ratcore contains no Iced value or executor type. Its only pilot-aware additions are pure experimental family/target/evidence identities, an experimental scope, adaptive capability metadata, and the renderer-neutral `PointerRenderer::Iced` marker.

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

## Replay and evidence roles

r[iced_native_renderer.replay_evidence] r[interaction_replay.iced_renderer_artifacts] r[snapshot_docs.iced_pilot_evidence]

| Role | Adapter | Status | Artifact / receipt | BLAKE3 |
| --- | --- | --- | --- | --- |
| Compile | `iced-compile` | complete | `docs/generated/iced/compile-receipt.json` | `bf2457a3781079724e014280601233dac326d2620e3cd749c50fcbbb5ace7527` |
| Pure replay | `iced-replay` | complete | `docs/generated/iced/replay-receipt.json` | `6e363089cb4220b06f8e5654ce508e5fd507a0fbdedbced05d3463c5d7c24a70` |
| Semantic projection | `iced-semantic` | complete | `workspace-shell-positive.iced-semantic.txt` | `8988e083ebaac36f9d6949b5e99f42f614fd0c1af44e28902a12f5e6b0551640` |
| Semantic projection | `iced-semantic` | complete | `workspace-shell-negative.iced-semantic.txt` | `11a6308d2b878819217bd390e1c76995b7f4fd1cafc57c20d737cf7921fd35b5` |
| Native render smoke | `iced-native-smoke` | complete on Linux X11/Xvfb | `docs/generated/iced/native-smoke-receipt.json` | `433ac4ed78ed30637b07d90ee8e1f573e1f27c9c4ebc46a3b4663360481128e9` |
| Visual snapshot | `iced-visual` | complete on `x86_64-unknown-linux-gnu` | `docs/generated/iced/visual/chrome-shell.iced-visual.png` | `cb409a1b0ff110cc92d815aebe583fc8f2f6c8a19195fb6e4f9a4717a1cf3076` |
| Visual snapshot | `iced-visual` | complete on `x86_64-unknown-linux-gnu` | `docs/generated/iced/visual/dialog-basic.iced-visual.png` | `02ce7f98b03e404c31671130098605888b0378c8cb1b83e1ac6bf70989348176` |
| Visual snapshot | `iced-visual` | complete on `x86_64-unknown-linux-gnu` | `docs/generated/iced/visual/theme-tokens.iced-visual.png` | `e877bd0422daf16677dddcf6fed2fdb1234a87d645aa6625fe93172951fbd929` |
| Visual snapshot | `iced-visual` | complete on `x86_64-unknown-linux-gnu` | `docs/generated/iced/visual/workspace-shell-negative.iced-visual.png` | `c31e37ba0f4614f0fb4dc6cb2168a8f026a6cd26fcf9bb1e7a6bfea9189fdadc` |
| Visual snapshot | `iced-visual` | complete on `x86_64-unknown-linux-gnu` | `docs/generated/iced/visual/workspace-shell-positive.iced-visual.png` | `6ef6f73f8fe1df16e7a32a011b2dcb180616b6cd6fa396acb8302e78f3bf9661` |
| Visual snapshot | `iced-visual` | complete on `x86_64-unknown-linux-gnu` | `docs/generated/iced/visual-manifest.json` | `7f28caccdd750bee7baead1d071b1793bcf4cbcdca044163487cbfb77023e350` |

The positive and negative state/snapshot hashes equal the existing Ratcore workspace replay evidence. Iced semantic bytes separately bind fixture, adapter, generator, state, focus, task rollup, effect markers, diagnostics, and BLAKE3. Validation rejects missing/duplicate/unknown fixtures, mismatched shared outcomes, stale bytes/hash, wrong adapters, and semantic output reclassified as visual evidence.

## Visual capture

r[iced_native_renderer.visual_capture]

`iced-widgets::snapshot` and `iced-showcase::visual` produce visual snapshots without a window. Each supported fixture is drawn by the same `iced-showcase::views` functions as the native shell into the tiny-skia software renderer at a fixed logical size and a scale of one, using the Fira Sans that Iced embeds. A surface refuses to construct when that font is not registered, and a test proves every character the fixtures draw exists in it, because a missing glyph would fall back to the host's fonts and make the bytes host-dependent. The pixels are encoded as an 8-bit RGBA PNG at one compression level with only the critical chunks, so the bytes depend on the pixels and the pinned `png` release alone.

`docs/generated/iced/visual-manifest.json` binds each PNG to its fixture, the `iced-visual` adapter, the exact Cargo target triple, the Iced release, the renderer, the font family and a BLAKE3 over the font bytes Iced's font system holds, the pixel size, and the BLAKE3 of the PNG. Bytes are exact per target. The checked captures belong to `x86_64-unknown-linux-gnu`, the generator refuses to run from any other target, and every other target reports the visual role pending instead of comparing against bytes another target produced.

Validation only reads. It checks the manifest's shape (one entry per supported fixture, all under the `iced-visual` adapter), every artifact against its entry (present, a PNG, the recorded size, the recorded BLAKE3), and a fresh offscreen capture of each fixture against the same entry. Each kind of difference has its own stable code: `BytesDrifted`, `SizeDrifted`, `FontDrifted`, `RendererDrifted`, `VersionDrifted`, `TargetDrifted`, `SemanticAsVisual`, `WrongAdapter`, `MissingArtifact`, `NotPng`, and `OrphanArtifact`, plus manifest-shape codes. A drifted artifact is reported and never rewritten: only `iced-showcase --generate-evidence` writes captures, so a re-baseline is always a reviewed, explicit act. The Ratcore snapshot validator accepts the same entries and rejects one relabeled as the semantic adapter.

These are software-rendered captures of fixture views. They are not screenshots of a native window and do not show what a window displays on a real screen. The native smoke receipt remains the only native-window evidence.

## Native smoke and platform matrix

r[iced_native_renderer.native_smoke]

`tools/run-iced-native-smoke.sh` builds an isolated X11 display with Xvfb, supplies explicit Nix X11 runtime libraries, applies a 45-second timeout, opens one 900x650 Iced window, receives an initial native frame, sends `workspace-shell.positive` through the application message/update path, observes a subsequent frame, writes the receipt, exits through an Iced task, validates the schema, and compares bytes with the checked receipt. Tiny Skia is software-rendered, so no GPU adapter is selected or claimed.

| Target/platform | Status | Evidence / limitation |
| --- | --- | --- |
| Linux `x86_64-unknown-linux-gnu`, X11/Xvfb | complete for bounded native smoke | initial and post-interaction frame receipt; fixed fixtures/version/backend/target |
| Linux Wayland | unsupported by this pilot build | The `wayland` feature is disabled, and there is no checked Wayland smoke receipt |
| Linux physical desktop/display | untested | Xvfb is a real native window/backend path but not a physical display or screenshot |
| macOS | unverified | no build/window/runtime receipt |
| Windows | unverified | no build/window/runtime receipt |
| Browser/mobile | unsupported by this pilot | separate targets and backend policy required |
| Native accessibility/platform semantics | unsupported | no AccessKit/platform API or assistive-technology receipt |
| Pixel/visual snapshot | complete for offscreen software rendering on Linux x86_64 | exact per target; not a native-window screenshot or physical display capture; other targets pending |

A missing display, invalid receipt, runtime-library failure, backend/window initialization failure, timeout, early close, missing initial frame, rejected interaction, or missing post-interaction frame cannot produce a passing receipt. Compile and semantic evidence do not satisfy this role.

## Experimental parity and decision

r[renderer_parity_matrix.iced_pilot_rows] r[iced_native_renderer.promotion_gate]

| Capability | Iced status | Evidence role | Diagnostics / gap | Next action |
| --- | --- | --- | --- | --- |
| Package/native target | complete experimental | compile + native smoke | Linux X11 only | Add platform receipts before maintenance consideration. |
| Shared themes | complete for bounded presets | pure tests + native smoke | exact font metrics and forced colors remain local/untested | Add platform preference and font evidence if promoted. |
| Chrome shell | partial | semantic projection + native smoke | one fixture; no dialog/overlay/accessibility commitment | Name an application consumer before broader widgets. |
| Workspace shell | complete for two logical scripts | pure replay + semantic projection + native smoke interaction | no executor/effect service beyond bounded publication/redraw | Wire only app-owned effects through another Cairn. |
| Keyboard/text/pointer/window input | partial | adapter tests | no IME, pen, full key catalog, physical multi-window, or platform runtime matrix | Add only events required by a maintained native app. |
| Visual snapshots | unsupported | none | no approved capture adapter | Review a capture path separately. |
| Native accessibility | unsupported | none | no platform semantics receipt | Establish an accessibility owner and runtime harness. |

**Decision: defer.** Keep `iced-showcase` as an experimental, opt-in package and preserve its focused validation profile, but do not promote Iced into maintained renderer scopes or a public component API. The pilot demonstrates meaningful reuse of theme, chrome, pointer, and workspace semantics and a reliable bounded Linux software-rendered smoke. It also adds a large dependency/compile surface, serves no named maintained native application, has one-platform evidence, and lacks visual and native accessibility proof.

Revisit only when a maintained native application names an owner and needs this exact shared slice, the dependency/compile budget is accepted, Linux plus at least one additional platform has native receipts, accessibility ownership is explicit, and visual evidence policy is resolved. Promotion then requires a separate Cairn for maintained scopes, stable API/naming, support window, platform matrix, accessibility, visual capture, and broader fixture commitments. Deferral does not authorize additional Iced dependencies elsewhere.

## Validation

r[iced_native_renderer.boundary] r[iced_native_renderer.verification]

Focused commands:

```bash
./tools/check-workspace.sh iced-showcase
./tools/check-workspace.sh ratcore
./tools/check-workspace.sh met-showcase
./tools/check-workspace.sh rat-showcase
./tools/check-workspace.sh metadata hygiene quality
cairn gate proposal pilot-iced-native-renderer --root . --policy cairn-policy/generated/cairn-policy.json
cairn gate design pilot-iced-native-renderer --root . --policy cairn-policy/generated/cairn-policy.json
cairn gate tasks pilot-iced-native-renderer --root . --policy cairn-policy/generated/cairn-policy.json
cairn validate --root . --strict
```

The dedicated profile format-checks and tests all package targets, builds the native binary, validates checked evidence, proves dependency direction, and runs the bounded native window smoke. Maintained renderer regressions remain separate and unchanged; the experimental profile is not added to `all`.

The root quality gate was run fail-closed. Its first pass identified one touched build-script `.expect()`; that production panic path was removed. The repeat run reported 1,692 workspace findings and failed on the current unbaselined stable-ID queue in pre-existing Ratcore/Subwayrat debt; it reported no `iced-showcase` path before that queue stopped the gate. Existing strict findings in touched adaptive/policy source remain visible. No baseline ID, lint, or Cargo quality policy was added or weakened to close this pilot.
