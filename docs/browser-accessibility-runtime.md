# Meteorite browser accessibility runtime evidence

## Evidence boundary

This rail proves what one pinned headless Chromium accessibility tree exposes after Dioxus mounts accepted Ratcore semantic fixtures through `met_widgets::project_dom_semantics`. Its evidence class is `browser-accessibility-tree-runtime`.

It does **not** prove screen-reader usability, speech or braille delivery, assistive-platform action invocation, physical keyboard focus, WCAG conformance, certification, native/AccessKit behavior, visual fidelity, or parity across browsers, operating systems, and assistive technologies. Browser-tree presence never authorizes an application action.

## Pinned source and tooling audit

| Item | Immutable/resolved identity | License and source | Use and limitation |
| --- | --- | --- | --- |
| Chromium | `Chrome/149.0.7827.53` from the Chrome for Testing `149.0.7827.53` build, pinned by archive SHA-256 `0207382ebc846a97ea9bf0a81663c9ff60b1c267dc9648b8c9be89463338c6e0` and binary SHA-256 `aece0caaa8d7eae9efd2e916d348c662ecc5f7dacf4ea45fde05438ebdfdce5e` in `tools/provision-chrome-for-testing.sh`; Nix source marker `chromium-149.0.7827.53` at nixpkgs revision `8c3cede7ddc26bd659d2d383b5610efbd2c7a16e` | Chrome for Testing build published by Google; its published third-party notices apply and the repository does not redistribute the binary | Runs `--headless=new --disable-gpu --no-sandbox --disable-dev-shm-usage` with an isolated temporary profile and loopback-only DevTools port. The harness records the runtime `package_source` from the binary's `--version` output, so a Chrome for Testing capture cannot be labelled `nixpkgs`. The exact `Chrome/149.0.7827.53` product and protocol `1.3` are the only runtime targets claimed. |
| Chrome DevTools Protocol | protocol `1.3` reported by the pinned browser | Chromium/Chrome DevTools Protocol BSD-3-Clause source | `Accessibility.getPartialAXTree` is the evidence source. DOM calls are limited to stable fixture correlation/readiness; they cannot substitute for an absent AX tree. |
| Dioxus CLI/web | Dioxus crates `0.7.10` (source marker `dioxus 0.7.10`), `dx 0.7.9`, web target, wasm-bindgen CLI `0.2.121` | Dioxus MIT OR Apache-2.0; crates.io/Nix package | Builds and mounts the focused Meteorite fixture. `dx` reports the patch-version difference, then completes the build. Exact wasm-bindgen/js-sys/web-sys versions match the CLI-supported tool version. |
| Tungstenite | `tungstenite 0.30.0` in `tools/browser-accessibility-harness/Cargo.lock` | MIT; crates.io | Standalone tooling-only loopback WebSocket client for CDP. It is not a root workspace or runtime dependency. |
| Harness hashing/JSON | resolved `blake3 1.8.6`, `serde_json 1.0.151`, locked with registry checksums by the standalone tool | BLAKE3 CC0/Apache-2.0; Serde MIT OR Apache-2.0 | Encodes bounded normalized evidence and its content hash. Raw protocol objects never enter checked artifacts. |

Host requirements are the Meteorite Nix development shell, `dx`, the pinned Chromium package or the provisioned Chrome for Testing build, loopback TCP, wasm32 support, and finite process/filesystem access in the harness. Missing browser, build, readiness, CDP, AX-tree, correlation, privacy, normalization, cleanup, or freshness conditions are non-passing. There is no DOM-text, screenshot, or stale-receipt fallback.

## Chrome for Testing policy

The provisioned Chrome for Testing build reports `Google Chrome for Testing
149.0.7827.53` from `--version` and `Chrome/149.0.7827.53` with protocol `1.3`
from `Browser.getVersion`. Rails that validate the CDP product and protocol are
admissible and record `package_source: "chrome-for-testing"`; rails that compare
the `--version` brand text to `Chromium 149.0.7827.53` refuse the Chrome for
Testing build and stay blocked rather than relabelled as Chromium.

## Production mounted fixture

`met_widgets::BrowserAccessibilityFixture` constructs the maintained `accessibility.menu-dialog` and `accessibility.tree` snapshots and a hidden-state variant derived from the accepted menu snapshot. Every snapshot passes production Ratcore validation and production `project_dom_semantics` before the generic mount path emits nodes. Parent/child structure and fixture-scoped relation IDs are derived from accepted identities; there is no second role/state/name tree.

A deliberately duplicated semantic snapshot is sent through the same projection. Its projected node count must be zero, and the mounted shell records no authorized semantic effects. A separate fixture-local button changes a bounded `idle` status to `activated`; CDP clicks it and waits for the mounted Dioxus state transition before AX capture. The browser harness additionally compares mounted fixture generation/hash values against `browser-semantic-manifest.json`; stale semantic source bytes cannot produce a receipt.

The focused fixture package is `met-accessibility-runtime-fixture`. It contains no browser/CDP dependency. Browser lifecycle and protocol types exist only in the standalone `tools/browser-accessibility-harness` workspace.

## Mounted knowledge graph interaction

`BrowserMountedKnowledgeGraphFixture` mounts the production `KnowledgeGraph` component with three nodes and two edges. The fixture applies selection only after a typed `SelectDocument` intent. It records `ActivateDocument` intents without document effects.

The harness sends ArrowRight and Enter through CDP. It also sends single-click and double-click pointer input. The receipt records the selected identity, intent counts, DOM focus, rejected Escape input, and zero authorized effects.

This receipt proves browser-automation delivery in the pinned Chromium target. It does not prove hardware input, screen-reader behavior, visual parity, or application authorization.

## Mounted searchable listbox interaction

`BrowserListboxFixture` mounts the production `SearchableSelect` component. The component obtains option order, active and selected identities, filtering, open state, and semantic attributes from the Ratcore listbox projection.

The harness focuses the combobox and verifies its listbox and option roles. It sends ArrowDown and Enter, then waits for the caller-controlled value to change. It sends Escape and verifies that the callback count does not change. It also verifies that intermediate composition input does not filter the options. After composition ends, it filters to one option and selects that option with pointer input.

The receipt records only the scenario verdict, final option label, and callback count. It does not retain typed query text, raw events, DOM handles, or application payloads. See `docs/headless-listbox-model.md` for model authority and adapter limits.

## Browser observations and normalization

The harness correlates each DOM element by fixture-scoped `data-semantic-key`, asks Chromium for that element's partial AX tree, and retains only:

- stable semantic fixture/node identity;
- ignored status;
- AX role, accessible name, and description;
- allowlisted disabled, selected, checked, expanded, required, invalid, range/value, hierarchy-level, focus, and live-region properties.

Browser/backend node IDs, DOM node IDs, process IDs, raw objects, handles, geometry, traversal IDs, timestamps, paths, screenshots, user profiles, unrestricted protocol logs, and ambient page content are excluded. Names/descriptions must occur in the generated finite fixture-text allowlist. Node count is limited to 64, semantic depth to 16, relations to 128, text to 8 KiB, and the final artifact to 64 KiB. Missing roles or properties remain failures; normalization never inserts expected semantic values.

Repeated browser captures are byte-identical. Meaningful receipt order follows accepted fixture order rather than volatile browser node identity. Chromium's ignored representation of `aria-hidden` remains visible as `ignored: true`. A production-linked enabled menu item is focused through the mounted DOM and must expose AX `focused: true`; this is browser focus evidence only.

## Capability matrix

The checked matrix at `docs/generated/accessibility/browser-capability-matrix.tsv` covers every bounded semantic role plus names, descriptions, states, range/text values, collection facts, relationships, action exposure, focus, and live structure/delivery. Allowed statuses are `direct`, `transformed`, `omitted-by-design`, `unsupported`, `volatile-unreliable`, and `untested`. Every non-direct row has a reason and next action.

Key observed outcomes:

- dialog, menu/menuitem, tree/treeitem, heading, progressbar, status, direct labels, disabled, tree selection/expansion/level, numeric range, browser focus, and live structure are direct in the exact bounded AX scope;
- listbox and option roles have direct mounted DOM checks, but remain transformed in the matrix because the normalized AX fixture does not capture those component nodes;
- labelled/described relations become required computed names/descriptions; the bounded dialog's described-by target takes precedence over its source description and remains classified as transformed;
- hidden nodes become ignored AX nodes;
- menuitem selected state is omitted by Chromium for this role;
- collection position/set-size and backend relations are not normalized because their protocol representation is not stable enough;
- unmounted roles/states and live announcement delivery remain explicitly untested;
- semantic action exposure is omitted by design from browser authority.

## Action and privacy separation

The fixture's only browser handler changes local test status and produces no host or semantic effect. Existing Ratcore semantic action checks still require current generation, visible/enabled state, action exposure, valid value, and typed action identity. Contextual routing and application authorization remain subsequent independent gates. The harness observes a browser node and focus only; it never invokes a semantic, platform, or assistive action.

Self-tests prove a role mismatch cannot be normalized into success, volatile backend IDs are absent, and unexpected text fails privacy validation. Runtime negative checks prove a missing browser and stale semantic hash publish no receipt. Rejected snapshots mount no partial semantic subtree.

## Checked artifacts

| Artifact | SHA-256 | Role |
| --- | --- | --- |
| `docs/generated/accessibility/browser-semantic-manifest.json` | `cbf149b8be8798f07815ed16483c7f8fb5158a8d1be5d03ef9beab3a2392169c` | Production semantic/DOM projection identity and finite text source. |
| `docs/generated/accessibility/browser-capability-matrix.tsv` | `f0d34826c049837b510f68ce23ea22dd319af3a5f46a20a16193e1db4e9ec6fe` | Field-by-field browser capability truth. |
| `docs/generated/accessibility/browser-runtime-receipt.json` | `bbe6af6431b9d52ba43b8936e4c1514f982e9722b9524d6ad593f045248a9c7d` | Normalized pinned `Chrome/149.0.7827.53` AX-tree and mounted-component receipt produced by the Chrome for Testing build. |

The runtime receipt also hashes its canonical body with BLAKE3 and embeds the matrix hash. Artifact hashes must be updated only after the complete source/build/runtime/privacy rail passes.

## Closeout evidence

The accepted requirement text is `.cairn/specs/browser-accessibility-runtime/spec.md`; the completed proposal/design/tasks are archived at `.cairn/archive/2026-08-02-add-meteorite-browser-accessibility-runtime-evidence/`. Strict Cairn validation passed before and after semantic sync/archive with no issues or findings. `browser-accessibility-runtime`, `metadata`, `hygiene`, and maintained aggregate `all` passed; the browser profile remains intentionally excluded from `all` because it requires heavy external runtime infrastructure.

Standalone harness `cargo clippy --all-targets -- -D warnings` passed. Strict whole `met-widgets`/fixture dependency lint remains blocked by the repository's pre-existing Ratcore and Meteorite findings (the observed runs reported 171 Ratcore and 106 `met-widgets` errors outside this focused harness); ordinary package checks and focused production projection tests pass. Fail-closed root `quality` still reports the existing workspace set of stable Octet IDs absent from `tools/octet-baseline-stable-ids.txt`; it names no browser accessibility source path, and this change does not alter that baseline or lint policy.

## Validation

Run:

```bash
./tools/check-workspace.sh browser-accessibility-runtime
```

The profile checks package independence and focused semantic, projection, listbox, and knowledge graph tests. It also runs strict harness Clippy.

The runtime gate generates the semantic manifest and builds the Dioxus fixture. It performs two pinned Chromium captures and compares the normalized bytes. Then it checks the committed receipt, stale-manifest failure, missing-browser failure, privacy boundaries, and authority boundaries.
