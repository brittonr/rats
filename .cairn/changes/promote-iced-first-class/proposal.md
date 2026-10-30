## Why

`pilot-iced-native-renderer` proved that Ratcore's theme, chrome, workspace replay, pointer-routing, and semantic contracts drive a native retained-mode renderer without a terminal, WebView, or new shared runtime trait. It ended with a **defer** decision and named the conditions for promotion: a maintained owner, an accepted dependency and compile budget, native receipts beyond one Linux windowing path, explicit accessibility ownership, a resolved visual-evidence policy, and a separate Cairn for maintained scopes, stable API and naming, a support window, a platform matrix, accessibility, visual capture, and broader fixture commitments.

The workspace owner has now decided to make Iced a first-class renderer alongside Subwayrat and Meteorite. The dependency and compile budget is accepted; the Rats maintainers own the Iced packages as `iced-maintainers`. This change executes the promotion so that every gate named by the deferral is either met with fresh direct evidence or remains an explicit, owned, non-passing gap. It does not relax any existing evidence rule.

## What Changes

- Record the promotion decision, owner, accepted dependency budget, support window, and per-path platform matrix in the Iced documentation and spec.
- Add `iced/crates/iced-widgets` as the stable, reusable Iced library: checked theme projection, input normalization, semantic projection, headless offscreen capture, and thin component adapters. `iced-showcase` remains the application shell and evidence harness. Existing pilot modules move by clean cutover with no re-export shim.
- Add Iced adapters for the shared headless families (tabs, date picker, time input, tree, listbox, menu, dialog). Each delegates construction, reduction, projection, semantics, and diagnostics to Ratcore. The tabs adapter must reproduce the checked byte-identical adapter receipt.
- Add a deterministic visual-capture path: offscreen tiny-skia rendering with an embedded font, exact-target binding, PNG artifacts, and an `iced-visual` evidence adapter that cannot be satisfied by replay or semantic bytes.
- Promote the `iced` family, `iced-native` target, and Iced evidence adapters to Maintained; replace the experimental pilot scopes with maintained `iced.target` and `iced.evidence`; add Iced as the third required family of `renderer-parity.default` and `showcase-fixtures.default` with honest per-row cells; add the visual adapter to `snapshot-docs.visual`.
- Rename every `pilot` identifier in Ratcore (`IcedPilot`, `iced_pilot`, `iced-pilot` mapping) to its maintained name with regenerated, re-hashed artifacts.
- Add maintained `native-iced` and `native-iced-wayland` host-portability profiles, and remove the experimental profile that only the Iced packages used. Linux x86_64 receipts come from direct runs. Windows and macOS cells and CI jobs are wired but stay `missing` until a real runner produces matching receipts. Add a Linux Wayland windowing path with its own smoke.
- Declare accessibility ownership: Iced maintainers own the semantic projection and keyboard path; native platform accessibility is unsupported because Iced 0.14.0 exposes none.
- Add the Iced profiles to `./tools/check-workspace.sh all`, update validation docs, README, and every wording-only requirement that still calls Iced experimental.

## Out of Scope

- Native platform accessibility, screen-reader behavior, or an AccessKit integration. These wait for upstream Iced support.
- A WGPU backend, browser (WASM) target, mobile targets, or any renderer other than tiny-skia.
- Producing Windows or macOS receipts on this host. Cross-compilation, Xvfb, semantic, replay, or screenshot evidence never satisfies those cells.
- Porting the 39 Arlan Vault ports, the knowledge workflow, or every Subwayrat/Meteorite widget. Such rows remain visible as unsupported with reasons and next actions.
- A universal cross-framework widget, renderer, or runtime trait; moving any Iced type into Ratcore.
- Replacing Subwayrat or Meteorite, or changing their maintained completion claims.
- Regenerating receipts that require a Chromium, Windows, or macOS environment this host cannot provide.

## Impact

- **Files**: new `iced/crates/iced-widgets`; reduced `iced/crates/iced-showcase`; Ratcore renderer taxonomy, parity, catalog, snapshot-manifest, headless-adoption, theme, pointer, key-sequence, action, and host-portability modules and tests; `Cargo.toml`/`Cargo.lock` (Iced features); `tools/` rails, smoke scripts, and the CI workflow; generated docs under `docs/generated/`; accepted specs; README and validation docs.
- **Dependencies**: Iced stays pinned at `=0.14.0`. Features `advanced` and `fira-sans` add no crates; `wayland` adds the Wayland client stack; `iced_runtime` and `png` become direct dependencies at versions already in the lockfile. All terminate in the Iced packages.
- **Platforms**: exact-target claims only. Linux x86_64 X11 is proven by the Xvfb smoke and Linux x86_64 Wayland by a smoke against a compositor, each with its own receipt; Windows x86_64 and macOS aarch64 are graded by direct receipts only and stay missing.
- **Testing**: package tests, byte-identical adapter receipts, deterministic capture and PNG hashes, role-separation negatives, registry and scope negatives, parity and fixture completeness, host-portability inventory and generated-view freshness, dependency-boundary scans, native X11 and Wayland smokes, `check-workspace.sh` profiles, and Cairn gates.
- **Coordination**: supersedes the `defer` decision in `docs/iced-native-renderer.md`. Existing no-Iced decisions for Ratcore, Subwayrat, Dioxus bindings, and terminal integration remain true: Iced dependencies terminate in the two Iced packages.
