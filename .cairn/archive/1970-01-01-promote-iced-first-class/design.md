## Context

The Iced pilot is an experimental, opt-in package: `iced/crates/iced-showcase`, 3.6k lines, 18 tests, one X11/Xvfb native smoke, and four non-visual evidence adapters. Its family `iced`, target `iced-native`, and adapters are `Experimental` in the Ratcore registry, so they are rejected from every maintained scope. `docs/iced-native-renderer.md` records a **defer** decision and lists the conditions for promotion.

Facts that shape this design, each verified against the pinned sources or the repository:

- Iced 0.14.0 contains no accessibility integration. No AccessKit dependency exists in its manifests or in `Cargo.lock`.
- Text depends on the host unless a font is embedded. cosmic-text always loads system fonts and hard-sets the default sans-serif family to "Open Sans". Iced ships `FiraSans-Regular.ttf` behind the dependency-free `fira-sans` feature, and an application can select it by name.
- A window-free capture path exists. `iced::advanced::renderer::Headless` returns RGBA bytes, and `iced_runtime::UserInterface` can build, update, and draw an `Element` without a compositor. Both need only the dependency-free `advanced` feature and a direct `iced_runtime` dependency already present in the lockfile. `iced_test` is not in the lockfile and is not used.
- The `wayland` feature pulls the Wayland client stack and sctk. None of it is in `Cargo.lock`, so enabling it needs a network fetch and a lockfile update.
- Ratcore already supports any number of families through ordered, scope-validated cells. Promotion needs the lifecycle change, a scope change, and an Iced cell on every built-in fixture and parity row (43 each). Any `supported` Iced fixture cell then requires a visual adapter and snapshot artifacts.
- The tabs family has the full conformance kit: an adapter receipt, fixtures, and mounted receipts. Other families rely on delegation tests and `rg` rails.
- Every source change invalidates the host-portability receipts, because receipts bind a source hash and a package-set hash. They can only be refreshed on runners that can execute the matching grade.

## Decisions

### Decision: The workspace owner makes the promotion; maintainers own it

**Choice:** Record the owner decision as the reason the deferral conditions "a maintained owner" and "accepted dependency budget" are met. The owner identity is `iced-maintainers`, replacing `iced-pilot-maintainers` in the host-portability inventory. Every remaining condition is satisfied by evidence or stays a named gap.

**Rationale:** The deferral conditions that are decisions, not evidence, cannot be met by code. Recording them explicitly prevents promotion from silently weakening the other gates.

### Decision: Split into a reusable library and a shell

**Choice:** Add `iced-widgets` as a library with `theme`, `input`, `semantics`, `headless`, and one module per component family. `iced-showcase` keeps `runtime`, `fixtures`, `replay`, `evidence`, `smoke`, and the binary, and imports the moved modules from `iced-widgets`. There is no re-export from the shell. Public names use the `Iced` prefix and never `Pilot`.

**Rationale:** Subwayrat and Meteorite each separate a reusable widget crate from an application shell. A consumer must be able to use Iced adapters without evidence files or a window. The shell stays the single owner of the native runtime, redraw scheduling, tasks, and exit. Ratcore never depends on either package.

### Decision: Adapters are thin and keep the same shape as the other two stacks

**Choice:** An adapter owns one shared state value, converts normalized Iced input into the shared message, applies the shared reducer, and returns the shared transition. A view function turns the shared projection into Iced elements, and an event type carries the element callbacks back to the caller. Caller-owned commits, generations, and stale-message rejection stay exactly as the shared model defines them. No adapter recomputes semantics. Tabs, date picker, time input, tree, and listbox are required; menu and dialog are required to support `dialog.basic` and the headless inventory.

**Rationale:** The component-IR evaluation rejected code generation and kept handwritten thin adapters. Iced follows that decision. Equivalent behavior is proven by the same receipts and delegation checks the other renderers use, not by a new abstraction.

### Decision: Promote in dependency order and keep claims equal to evidence

**Choice:** Capability and evidence land first: library split, headless capture, adapters, visual adapter. The governance change lands once the evidence exists: lifecycle to Maintained, scopes, default-scope cells, snapshot specs, and renames. Iced cells on rows without an adapter or fixture are `unsupported` with a reason and next action, or `missing` with a next action. No Iced cell is `complete` without a named, current evidence path. All 39 Arlan Vault fixtures share one reasoned unsupported cell.

**Rationale:** The registry rejects experimental members in maintained scopes and rejects a maintained child under an experimental parent, so the lifecycle flip is atomic. Flipping it early would assert support that does not yet exist.

### Decision: Visual capture is offscreen, embedded-font, exact-target, and role-separated

**Choice:** Capture renders a fixture `Element` through `UserInterface` into the tiny-skia renderer at a fixed logical size and scale, with `Fira Sans` as the default font, ASCII or Latin-1 text only, and no window. Artifacts are PNG files with a manifest entry binding fixture, adapter `iced-visual`, target triple, Iced version, renderer, font identity, size, and BLAKE3. Capture is byte-exact per exact target. Replay, semantic, compile, and native-smoke bytes can never satisfy the visual role, and the reverse holds.

**Rationale:** Visual snapshots that depend on the host font stack are not evidence. Embedding the font removes the largest source of drift, and exact-target binding handles the rest, as the Chromium receipts already do. A drifted capture fails closed rather than being re-baselined silently.

### Decision: Platform support is per exact path from direct receipts

**Choice:** The platform matrix lists Linux x86_64 X11, Linux x86_64 Wayland, Windows x86_64 MSVC, and macOS aarch64. Two maintained host-portability profiles carry them. `native-iced` requires compile, native-host-test, and native-runtime-smoke on each native target, and on Linux its smoke takes the X11 path. `native-iced-wayland` is Linux only and requires only its own runtime smoke, because its compile and test evidence is the same build. The experimental profile and its matrix status, which only the Iced packages used, are removed. Linux receipts are produced here. Windows and macOS jobs are added to the existing workflow, and those cells stay `missing` until a runner produces fresh matching receipts. Xvfb, cross-compilation, semantic, and visual evidence never satisfy another path. The Wayland smoke runs against whichever compositor `WAYLAND_DISPLAY` names, a headless Weston in CI and the desktop compositor when run locally, and is graded separately from X11.

**Rationale:** This is the repository's existing rule for every maintained renderer. Six Windows and macOS cells are already `missing` for Subwayrat and Meteorite, so Iced is not held to a stricter or looser standard.

### Decision: Accessibility ownership is explicit and native support is unsupported

**Choice:** Iced maintainers own `project_iced_semantics`, a projection of Ratcore `SemanticSnapshot` values that validates first, emits no nodes on an invalid snapshot, maps nodes by stable identity without recomputing meaning, and carries an explicit limitation. Native platform accessibility is `unsupported` for the pinned release, with the revisit trigger "an Iced release that exposes an accessibility API" and a separate Cairn.

**Rationale:** Subwayrat is maintained without a native accessibility API under the same rule. Claiming more would contradict the pinned dependency.

### Decision: The support window is the pinned release

**Choice:** `iced = "=0.14.0"` stays exact. An upgrade is a focused change that updates the dependency audit, regenerates visual artifacts, reruns every Iced rail, and refreshes receipts. The declared Rust MSRV is 1.88, validated with the workspace toolchain. `tools/check-iced-boundaries.sh` enforces the exact pin and the feature set.

**Rationale:** A GUI toolkit's API and raster output change between releases. An exact pin keeps byte-exact evidence meaningful.

### Decision: Fixture commitments are the evidenced set

**Choice:** Supported on Iced: `theme.tokens`, `chrome.shell`, `dialog.basic`, and the workspace-shell positive and negative replays. `knowledge.workflow` and the 39 Arlan Vault fixtures stay unsupported with reasons unless evidence is added by this change.

**Rationale:** The deferral required "broader fixture commitments", and a commitment must be one the project can prove.

### Decision: Rails and receipts are separated

**Choice:** Iced package format, tests, build, evidence, boundary, and native smoke join `./tools/check-workspace.sh all`. Host-portability receipt regeneration is a distinct step: Linux receipts are regenerated here, and cells needing Chromium, Windows, or macOS execution are reported as stale or missing rather than fabricated.

**Rationale:** The matrix-policy rail was already failing on stale receipts before this change. Hiding that would be dishonest, and regenerating receipts that were not produced by a matching direct run would violate the evidence policy.

## Risks / Trade-offs

- **Cross-machine raster drift.** The embedded font and software renderer make output deterministic on one target, but swash, cosmic-text, or tiny-skia could differ on another. Capture is exact-target bound, and any other target needs its own receipt.
- **Dependency growth.** `wayland` adds a client stack and lock entries. The cost is accepted, confined to the Iced packages, and checked by the boundary rail.
- **Scope.** Seven adapters, a visual adapter, a library split, a registry promotion, and a platform profile are one change. Tasks are serial where they share files and verified one commit at a time.
- **Receipts remain stale.** Any source change invalidates the existing host-portability receipts. Refreshing the Linux native ones is in scope, while Chromium, Windows, and macOS cells need real runners and are reported honestly.
- **Windows and macOS stay `missing`.** First-class here means maintained, owned, graded, and CI-wired, not proven on every platform.
- **Compile time.** The Iced graph adds roughly 30 seconds to a debug build and more to `all`. The budget is accepted.
