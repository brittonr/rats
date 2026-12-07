# Workbench Demo Specification Delta

## Purpose

Defines the flagship Workbench application that runs one `AppModel` unchanged on Subwayrat, Iced, Meteorite, and Ratzilla, its split-screen time-travel portal, and the product-first README.

## ADDED Requirements

### Requirement: One renderer-free Workbench model

r[workbench_demo.model] `crates/rats-workbench` MUST depend only on Ratcore and MUST expose `AppModel`, `AppMessage`, effect values, `update(&mut AppModel, AppMessage) -> Transition`, and `subscriptions(&AppModel) -> Vec<Subscription>` as plain items, with no trait for shells to implement and no ambient clock, randomness, filesystem, network, or environment access.

#### Scenario: A renderer dependency in the model is rejected

r[workbench_demo.model.scenario]
- GIVEN a probe adding `ratatui` or `dioxus` to `rats-workbench`
- WHEN `cargo xtask hygiene` runs
- THEN it MUST fail naming the package and dependency.

### Requirement: Workbench features use shared families

r[workbench_demo.features] The Workbench MUST provide docking, command palette, virtualized table, tree, query filter, modal dialog, and live theme switching through the Core 10 families, `ratcore::query`, `ratcore::theme_tokens`, and the canonical binding catalog over a deterministic built-in dataset, and MUST NOT reimplement any of those behaviors in a shell.

#### Scenario: Theme switching is a message, not a shell setting

r[workbench_demo.features.scenario]
- GIVEN the Workbench open with a docked table and an open dialog
- WHEN the theme command is invoked from the palette on any surface
- THEN one `AppMessage` MUST change the theme in `AppModel`, every pane MUST render the new tokens, and table selection and dialog state MUST be unchanged.

### Requirement: Four surfaces, one behavior

r[workbench_demo.four_surfaces] Thin shells `rat-workbench` (Subwayrat TUI and Ratzilla web terminal), `iced-workbench` (Iced desktop, with `mobile/iced-workbench-mobile` for Android), and `met-workbench` (Meteorite DOM) MUST run the same `rats-sim` fixture through their own dispatch paths and produce byte-identical `AppModel` receipts, and each surface MUST additionally have its own runtime smoke on its exact target.

#### Scenario: A shell-local rule breaks model equality

r[workbench_demo.four_surfaces.scenario]
- GIVEN a probe in `iced-workbench` that filters table rows locally instead of through `AppMessage`
- WHEN the cross-surface replay runs
- THEN the Iced receipt MUST differ from the others and the check MUST fail naming the surface and first differing step.

### Requirement: Evidence claims per exact surface

r[workbench_demo.surface_evidence] Workbench support MUST be published per surface and exact target only from matching direct runtime evidence: Linux x86_64 PTY, Iced Linux X11 and Wayland, Android arm64 on a physical device, and exact Chromium for Meteorite and Ratzilla; model receipts MUST NOT satisfy any runtime cell, and Windows, macOS, and iOS MUST stay missing.

#### Scenario: Model receipts do not claim a browser runtime

r[workbench_demo.surface_evidence.scenario]
- GIVEN a passing Meteorite model receipt and no exact-Chromium mounted run
- WHEN Workbench evidence is published
- THEN the Meteorite runtime cell MUST be missing with a next action.

### Requirement: Single-model split-screen portal

r[workbench_demo.portal] The `met-workbench` portal MUST mount a Meteorite DOM pane and an embedded Ratzilla pane through the `meteorite-ratzilla-embedding` contract, MUST keep exactly one live `AppModel` in the portal host, and both panes MUST render projections of it and send typed intents to it without storing model state.

#### Scenario: Input in one pane appears in the other

r[workbench_demo.portal.scenario]
- GIVEN the portal with both panes mounted
- WHEN a tree node is selected with the keyboard in the Ratzilla pane
- THEN the DOM pane MUST show the same selection after the same dispatch, and no second model value MUST exist in either pane.

### Requirement: Pure time travel and export

r[workbench_demo.time_travel] The portal MUST keep an append-only log of dispatched messages including effect outcomes, MUST rebuild the model at step N by replaying steps `1..=N` from the initial model without executing effects, MUST reject new input while scrubbed with a typed diagnostic unless the user returns to live or branches, and MUST export and import the log as a `rats-sim` fixture.

#### Scenario: Scrubbing reproduces the live model

r[workbench_demo.time_travel.scenario]
- GIVEN a live session of 200 messages
- WHEN the user scrubs to step 120, back to step 200, exports, and imports the fixture into a fresh portal
- THEN the model at step 200 MUST equal the live model byte for byte, no effect MUST execute during scrubbing, and the imported session MUST reproduce the same receipt.

### Requirement: Product-first README with executed quickstart

r[workbench_demo.readme] `README.md` MUST open with what Rats is and its kernel, adapter, shell, and evidence architecture, MUST keep the accepted onboarding limits (maintained `rat-starter` first path, at most five commands before its first run), MUST list each Workbench surface with its exact evidence status, and `cargo xtask check readme-quickstart` MUST execute every quickstart command.

#### Scenario: A broken quickstart command fails the check

r[workbench_demo.readme.scenario]
- GIVEN a README quickstart command naming a package that does not exist
- WHEN `cargo xtask check readme-quickstart` runs
- THEN it MUST fail naming the command and its exit status.
