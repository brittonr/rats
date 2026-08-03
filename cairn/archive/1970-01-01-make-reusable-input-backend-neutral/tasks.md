## Phase 1: Input inventory and compatibility baseline

- [x] [serial] r[backend_neutral_input.inventory] Inventory concrete and logical key types, maps, default bindings, parser/formatter/help paths, tree/leader consumers, renderer adapters, replay, and application dispatch ownership.
- [x] [parallel] r[backend_neutral_input.inventory.scenario] Capture direct, Ratatui-re-exported, transitive, feature-gated, example/test-only, and browser/native backend dependencies so indirect Crossterm coupling remains visible.
- [x] [serial] r[backend_neutral_input.compatibility] Freeze accepted terminal key parsing/formatting, one-stroke resolution, tree defaults, leader behavior, help labels, release/repeat policy, and renderer capability diagnostics before migration.

## Phase 2: Logical keymap and reusable widget migration

- [x] [serial] r[backend_neutral_input.logical_model] Adopt the existing validated Ratcore logical key/modifier/stroke/sequence identities for reusable storage and add only the focused builders/accessors needed by current consumers.
- [x] [parallel] r[backend_neutral_input.logical_model.scenario] Test malformed/unsupported keys, modifier canonicalization, nominal backend/location/display separation, deterministic equality/hash/order, and equal-text non-conversion.
- [x] [serial] r[backend_neutral_input.keymap] Convert `rat-keymap` canonical chord/map storage, override parsing, formatting, description, and resolution to logical strokes while keeping layered binding catalogs authoritative for application actions.
- [x] [parallel] r[backend_neutral_input.keymap.scenario] Test local one-stroke navigation, deterministic overrides/help, multi-stroke handoff, and rejection of direct application-effect dispatch from compatibility maps.
- [x] [serial] r[backend_neutral_input.widgets] Convert `rat-tree` defaults/examples/tests and `rat-leaderkey` input APIs to logical strokes or `MenuInput` with no Crossterm types in portable signatures or dependencies.
- [x] [parallel] r[backend_neutral_input.widgets.scenario] Feed equivalent terminal/browser logical inputs through tree and leader reducers and compare state, actions, labels, and diagnostics.

## Phase 3: Backend adapters and platform conventions

- [x] [serial] r[backend_neutral_input.adapters] Move Crossterm extraction to `rat-showcase::terminal::input` or a narrowly named adapter and retain independent Ratzilla, DOM/Dioxus, and Iced normalization edges over shared logical policy.
- [x] [parallel] r[backend_neutral_input.adapters.scenario] Test press/release/repeat, composition, unknown keys, physical location, Ctrl/Alt/Shift/Meta/Super/Hyper capabilities, unsupported modifiers, and pending-state preservation without guessed strokes.
- [x] [serial] r[backend_neutral_input.conventions] Project default sequences and modifier labels from accepted application binding catalogs/capabilities and remove OS/environment-based Ctrl/Meta rewriting from shared behavior.
- [x] [parallel] r[backend_neutral_input.conventions.scenario] Compare explicit Control and Meta application profiles, reserved/unsupported capability diagnostics, and identical action provenance without host-name branching.
- [x] [serial] r[backend_neutral_input.compatibility] Provide documented conversion/migration for existing Crossterm `KeyCombo`, `Map::resolve`, tree, and leader callers without leaving backend aliases in canonical reusable APIs.
- [x] [parallel] r[backend_neutral_input.compatibility.scenario] Prove accepted terminal presses preserve behavior, rejected release/repeat remains explicit, and browser consumers do not transitively enable the compatibility adapter.

## Phase 4: Dependency and parity verification

- [x] [serial] r[backend_neutral_input.verification] Add transitive feature/source checks proving portable `rat-keymap`, `rat-tree`, and `rat-leaderkey` contain no Crossterm dependency or event type.
- [x] [parallel] r[backend_neutral_input.verification.scenario] Seed re-exported backend aliases, hidden default features, callback/event storage, duplicate neutral vocabularies, OS modifier branches, and universal-keyboard overclaims.
- [x] [serial] r[backend_neutral_input.verification] Run focused formatting/tests/lints, layered replay, tree/leader packages, `rat-showcase`, WASM/subwayrat-web, Ratatui feature policy, host-portability boundary, metadata, and Cairn gates.
- [x] [serial] r[backend_neutral_input.verification] Publish API migration, adapter capability matrix, exact remaining keyboard/IME/layout/accessibility gaps, and bounded closeout evidence.
