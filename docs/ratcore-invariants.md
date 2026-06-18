# Ratcore invariant catalog

Ratcore is the renderer-neutral functional core for Subwayrat and Meteorite. These invariants name the shared assumptions that can be tested without terminal, browser, filesystem, process, clock, or renderer setup.

## Invariants

| ID | Shared model / operation | Preconditions | Postconditions | Deterministic diagnostics | Renderer consumers |
| --- | --- | --- | --- | --- | --- |
| rc-inv-001 | `action_registry::build_registry` | Action IDs, labels, categories, source names, shortcut scopes, keys, and modifiers are non-empty after trimming. Enabled shortcuts are unique per scope/key/modifier tuple. | Valid descriptors appear in sorted projection snapshots. Malformed or duplicate-ID descriptors are omitted. Shortcut conflicts fail closed by disabling affected projections. | `ActionRegistryIssueCode::{EmptyId, EmptyLabel, EmptyCategory, EmptySource, EmptyShortcutScope, EmptyShortcutKey, EmptyShortcutModifier, DuplicateId, ShortcutConflict}`. | Subwayrat menus/keymaps/help, Meteorite command palettes/toolbars, shared action surfaces. |
| rc-inv-002 | `showcase_fixtures::validate_showcase_fixtures` | Fixture IDs and titles are non-empty, families are supported, each fixture has at least one state, state IDs/labels/data keys are non-empty, renderer metadata is present and unique, unsupported renderers include reasons. | Coverage is sorted by fixture ID and still reports visible gaps even when validation issues exist. Supported shared fixtures report `FixtureCoverageKind::Shared` with no gaps. | `FixtureIssueCode::{DuplicateFixtureId, MalformedFixture, UnsupportedFamily, MissingState, InvalidStateData, UnsupportedRenderer}`. | `rat-showcase` fixture tabs, `met-showcase` fixture sections, generated fixture docs. |
| rc-inv-003 | `showcase_fixtures::validate_fixture_parity_baseline` | Every parity row references a known accepted fixture, has a generated documentation target, includes Subwayrat and Meteorite renderer metadata, and matches current fixture family/support. Unsupported renderers include reasons. | Rows are sorted by fixture ID. Stale or malformed parity rows return diagnostics before renderer projection and do not hide referenced fixture coverage. | `FixtureIssueCode::{ParityDuplicateRow, ParityMissingRenderer, ParityMissingUnsupportedReason, ParityUnknownFixture, ParityRejectedFixture, ParityStaleCoverage, ParityMissingDocumentationTarget}`. | Cross-renderer showcase parity docs, release evidence, future parity matrix work. |
| rc-inv-004 | `docking`, `focus`, `query`, `tree`, `viewport`, `terminal_ide_kit` pure cores | Callers provide in-memory model state and explicit operation inputs; renderer adapters translate UI events before invoking Ratcore. | Operations return model updates, projections, or diagnostics without reading files, invoking processes, consulting clocks, or depending on renderer geometry except where geometry is an explicit value. | Module-specific validation issue enums or typed fallback values; new shared behavior must add stable diagnostic classes before renderer fallback logic. | Subwayrat ratatui adapters and Meteorite Dioxus adapters. |

## Test coverage

`ratcore/src/invariant_tests.rs` exercises the catalog through public pure APIs:

- positive action registry and fixture inputs produce valid projections and shared coverage;
- duplicate action IDs report `DuplicateId`, omit the invalid ID, and keep unrelated actions available;
- malformed fixtures report duplicate, malformed, unsupported-family, invalid-state, and unsupported-renderer diagnostics while keeping coverage visible;
- stale parity rows report missing documentation, missing renderer metadata, and stale coverage deterministically.

Run the focused profile from the repository root:

```bash
./tools/check-workspace.sh ratcore
```

Evidence for this slice: `./tools/check-workspace.sh ratcore` passed after adding the invariant catalog tests, including 145 unit tests and 6 doc tests.

## Adapter boundary

Renderer crates should remain thin imperative shells:

1. translate terminal/browser events into explicit Ratcore inputs;
2. call a pure Ratcore operation;
3. render the returned model, projection, or diagnostics;
4. keep filesystem, process, clock, environment, terminal, and browser side effects outside Ratcore.

When a renderer needs shared decision logic, add or extend a Ratcore invariant first, then test it with plain in-memory inputs and both positive and negative cases.
