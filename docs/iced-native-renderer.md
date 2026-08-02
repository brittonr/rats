# Experimental Iced native renderer pilot

This document records the bounded `pilot-iced-native-renderer` result. The package is **experimental** and opt-in. It does not add Iced to maintained Subwayrat/Meteorite scopes or establish a stable third component stack.

## Dependency and source audit

r[iced_native_renderer.dependency_audit]

| Item | Accepted pilot value |
| --- | --- |
| Crate | `iced = 0.13.1`, exact Cargo pin `=0.13.1` |
| Immutable source | Iced tag/packaged VCS identity `9bfbd7cda79aceef2d115b8bb35e8f3257dcabf2`; crates.io release timestamp `2024-09-19T05:24:46Z` |
| License | MIT |
| Declared MSRV | Rust 1.80; validated with Rust/Cargo 1.96.0 |
| Features | `default-features = false`, `tiny-skia` only |
| Omitted defaults | `wgpu`, `fira-sans`, and `auto-detect-theme` are intentionally absent; no image, SVG, canvas, system-information, or multi-window feature is enabled |
| Renderer/runtime | `iced_tiny_skia` + `softbuffer`, Iced's default thread-pool executor, one `winit` 0.30 window |
| First evidence platform | `x86_64-unknown-linux-gnu`, X11/Xvfb native window path |
| Runtime assumptions | X11 or Wayland display; dynamically loadable X11/Wayland libraries; fonts discoverable through the native text stack; software-renderable surface |
| Update owner | Rats workspace maintainers through a focused follow-up Cairn; no automatic semver drift |

The `tiny-skia` feature is the only non-default Iced feature justified by the pilot: it provides a native software renderer while avoiding the `wgpu` graphics-adapter graph. The pilot uses only immediate `Task::done`/exit work, so no Tokio, async-std, or Smol executor feature is enabled. Iced's `iced_winit` dependency still enables its default X11 and Wayland window features; this is visible rather than represented as a renderer feature choice.

A normal dependency tree contains 181 distinct rendered package/version rows for `iced-showcase` and adds 1,883 lines to the unified lockfile while removing 121 lines during resolution. The selected graphics/window spine is one Iced 0.13 family, `winit 0.30.13`, `softbuffer 0.4.8`, `tiny-skia 0.11.4`, X11, and Wayland. There is no `wgpu`/`iced_wgpu` node. Duplicate transitive generations remain visible around `calloop`, `calloop-wayland-source`, Smithay client toolkit, `rustix`, `linux-raw-sys`, `thiserror`, and TTF parsing; they arise across Winit, clipboard, softbuffer, and text dependencies and contribute to the defer decision.

`tools/check-iced-boundaries.sh` checks inverse and package trees. Iced, Winit, Softbuffer, Tiny Skia, and Iced runtime packages terminate in `iced-showcase`; they are absent from Ratcore, Subwayrat, Meteorite, `rat-showcase`, `met-showcase`, and reusable default feature trees.

## Package and runtime boundary

r[iced_native_renderer.pilot_shell] r[iced_native_renderer.runtime_boundary]

`iced/crates/iced-showcase` is a library-plus-binary package:

- `theme` projects checked shared source data into Iced `Color`, `Border`, `Shadow`, state color, and native-logical-pixel values;
- `input` owns actual `iced::Event` conversion plus renderer-local cursor, button, modifier, and capture state;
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

The Nickel v2 source now records the mounted experimental Iced capability mapping. Shared Ratatui and Meteorite mappings remain unchanged except for refreshed source identities. The checked Iced mapping reports:

| Family | Iced pilot mapping |
| --- | --- |
| Surface/elevation | supported through Iced-owned border/shadow values |
| Typography | approximated by weight/size; font discovery and exact metrics remain platform-owned |
| Control metrics | supported in native logical pixels |
| Focus indicator | supported in native logical pixels |
| Interaction state | supported for base, hover, press, selected, focused, disabled, and invalid roles |
| Contrast | approximated by authored palette emphasis; native forced-color observation is outside the pilot |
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
| `dialog.basic` | unsupported | dialog lifetime, focus trap, and native accessibility are outside the pilot | Open a focused dialog Cairn only for a maintained consumer. |
| `knowledge.workflow` | unsupported | no maintained Iced knowledge-app consumer | Name a consumer before adaptation. |

The coverage validator requires every built-in showcase fixture and both selected replay fixtures to remain visible. Only the four evidenced rows may be supported; unsupported rows require reasons and next actions.

## Input and pointer boundary

r[iced_native_renderer.input_adapters] r[pointer_input_routing.iced_adapter]

The package directly consumes actual Iced keyboard, text, mouse, touch, window resize, focus, close, and redraw events. It maps pointer positions, buttons, wheel units, modifiers, and inferred drag/capture phases to `ratcore::pointer_input_routing`, then routes through shared hit maps with `PointerRenderer::Iced`. Native event objects and timestamps are dropped.

Checked geometry accepts logical coordinates or divides physical coordinates by a finite positive scale. It rejects NaN, infinity, negative values, overflow, zero/invalid scale, non-positive surfaces, and out-of-surface points before integer conversion. Unsupported buttons/window phases and a position-dependent event before cursor movement fail with stable diagnostics. Adapter state is restored after every rejected event. Shared route tests additionally cover disabled and stale targets, drag start/update/commit/cancel capture, wheel input, modifiers, and impossible geometry.

## Replay and evidence roles

r[iced_native_renderer.replay_evidence] r[interaction_replay.iced_renderer_artifacts] r[snapshot_docs.iced_pilot_evidence]

| Role | Adapter | Status | Artifact / receipt | BLAKE3 |
| --- | --- | --- | --- | --- |
| Compile | `iced-compile` | complete | `docs/generated/iced/compile-receipt.json` | `a4f04708d9959eb71ed2d0fd6eb0d5b6eca8268dc8fb6f459ac24341d663650d` |
| Pure replay | `iced-replay` | complete | `docs/generated/iced/replay-receipt.json` | `6e363089cb4220b06f8e5654ce508e5fd507a0fbdedbced05d3463c5d7c24a70` |
| Semantic projection | `iced-semantic` | complete | `workspace-shell-positive.iced-semantic.txt` | `8988e083ebaac36f9d6949b5e99f42f614fd0c1af44e28902a12f5e6b0551640` |
| Semantic projection | `iced-semantic` | complete | `workspace-shell-negative.iced-semantic.txt` | `11a6308d2b878819217bd390e1c76995b7f4fd1cafc57c20d737cf7921fd35b5` |
| Native render smoke | `iced-native-smoke` | complete on Linux X11/Xvfb | `docs/generated/iced/native-smoke-receipt.json` | `6fefc32509b674eccb15bdc1a2082fa830c8d3ff9b795c5ed2d3733039869fc6` |
| Visual snapshot | no approved adapter | unsupported | none | none |

The positive and negative state/snapshot hashes equal the existing Ratcore workspace replay evidence. Iced semantic bytes separately bind fixture, adapter, generator, state, focus, task rollup, effect markers, diagnostics, and BLAKE3. Validation rejects missing/duplicate/unknown fixtures, mismatched shared outcomes, stale bytes/hash, wrong adapters, and semantic output reclassified as visual evidence.

## Native smoke and platform matrix

r[iced_native_renderer.native_smoke]

`tools/run-iced-native-smoke.sh` builds an isolated X11 display with Xvfb, supplies explicit Nix X11 runtime libraries, applies a 45-second timeout, opens one 900x650 Iced window, receives an initial native frame, sends `workspace-shell.positive` through the application message/update path, observes a subsequent frame, writes the receipt, exits through an Iced task, validates the schema, and compares bytes with the checked receipt. Tiny Skia is software-rendered, so no GPU adapter is selected or claimed.

| Target/platform | Status | Evidence / limitation |
| --- | --- | --- |
| Linux `x86_64-unknown-linux-gnu`, X11/Xvfb | complete for bounded native smoke | initial and post-interaction frame receipt; fixed fixtures/version/backend/target |
| Linux Wayland | untested | Winit support resolves, but no checked Wayland smoke receipt |
| Linux physical desktop/display | untested | Xvfb is a real native window/backend path but not a physical display or screenshot |
| macOS | unverified | no build/window/runtime receipt |
| Windows | unverified | no build/window/runtime receipt |
| Browser/mobile | unsupported by this pilot | separate targets and backend policy required |
| Native accessibility/platform semantics | unsupported | no AccessKit/platform API or assistive-technology receipt |
| Pixel/visual snapshot | unsupported | no approved renderer capture path |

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
