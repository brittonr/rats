## Why

Rats' central claim is that one renderer-neutral model drives terminal, native, and browser surfaces. Today that claim is spread across four showcases (`rat-showcase`, `met-showcase`, `iced-showcase`, and the Ratzilla web terminal in `rat-ratzilla`) that each own their own application model, plus `rat-starter` as the onboarding path. No single application demonstrates the same `AppModel` and `update` running unchanged on every surface, so a newcomer cannot see the architecture working end to end, and the evidence for "same behavior everywhere" is per-family receipts rather than an application.

`README.md` (180 lines) leads with workspace layout and renderer caveats rather than what Rats is for. `ratcore` is inventoried `public-library` / `preview` / `approved` with `documentation = "https://docs.rs/ratcore"`, but it has never been checked against crates.io packaging rules, and until `split-ratcore-governance-into-xtask` it exported this repository's own governance policy.

The four prerequisite changes provide what a flagship needs: a lean kernel and `cargo xtask`, the Core 10 families with one input authority, `rats-sim` for cross-surface replay, curated facades, and automatically refreshed portability evidence.

## What Changes

- Add the Workbench: a pure model crate `crates/rats-workbench` (`AppModel`, `AppMessage`, `update(&mut AppModel, AppMessage) -> Transition`, `subscriptions(&AppModel) -> Vec<Subscription>`, effects as values) and thin shells `subwayrat/crates/rat-workbench` (Subwayrat TUI and Ratzilla web terminal), `iced/crates/iced-workbench` (Iced desktop) with `mobile/iced-workbench-mobile` (Android, following `mobile/iced-showcase-mobile`), and `meteorite/crates/met-workbench` (Meteorite DOM).
- The Workbench uses docking, command palette, virtualized table, tree, query filter, modal dialog, and live theme switching through the Core 10 families, `ratcore::query`, `ratcore::theme_tokens`, and the canonical binding catalog, over a deterministic built-in dataset.
- Prove "one model, four surfaces" with a `rats-sim` replay fixture that yields byte-identical model-state receipts on every shell, plus each surface's own runtime smoke on its exact target.
- Add a split-screen WASM portal in `met-workbench`: a Meteorite DOM pane and an embedded Ratzilla pane, mounted through the existing `meteorite-ratzilla-embedding` contract, bound to one live `AppModel` owned by the portal host, with a time-travel bar that scrubs, returns to live, branches, and exports the message log as a `rats-sim` fixture.
- Rewrite `README.md` product-first: what Rats is, the architecture (kernel, adapters, shells, evidence), a five-minute quickstart within the accepted `developer-onboarding` limits, and a link map; every quickstart command is executed by `cargo xtask check readme-quickstart`.
- Complete `ratcore 0.1` crates.io readiness: package contents, metadata, MSRV, semver policy and baseline, changelog, API inventory, `cargo publish --dry-run`, and fresh `pure-core` cells for every declared target. Publishing itself requires a recorded owner decision.

## Out of Scope

- Publishing any crate without the owner's explicit decision; publishing crates other than `ratcore`.
- Windows, macOS, or iOS Workbench claims; those stay missing until direct receipts exist.
- Network, filesystem persistence, or downstream application data in the Workbench.
- Replacing `rat-starter` as the maintained first path, or deleting the existing showcases.
- A universal `App` or `Runtime` trait; the Workbench model exposes plain functions its shells call.

## Impact

- **Files**: new `crates/rats-workbench`, `subwayrat/crates/rat-workbench`, `iced/crates/iced-workbench`, `meteorite/crates/met-workbench`, `mobile/iced-workbench-mobile`; root `Cargo.toml` members; `README.md`; `ratcore/Cargo.toml`, `ratcore/README.md`, new `ratcore/CHANGELOG.md`; `docs/package-inventory.tsv`; `docs/browser-showcase-portal.md`; `docs/mobile-applications.md`; `docs/renderer-parity-matrix.md`; `xtask/` (`readme-quickstart`, `workbench` checks); `.github/workflows/host-portability.yml` (Workbench profiles).
- **Dependencies**: `rats-workbench` → `ratcore` only. Shells → their stack's facade or packages plus `rats-workbench`. `rats-sim` as dev-dependency.
- **Evidence**: cross-surface replay receipts, Linux PTY smoke, Iced X11 and Wayland smokes, Pixel 9 Pro Fold run, exact-Chromium Meteorite and Ratzilla runs, portal time-travel tests, README quickstart execution, `cargo publish --dry-run -p ratcore`, and `cargo xtask matrix check --require-fresh pure-core`.
