# Showcase edge-case coverage

Selected high-value showcase fixtures now have first-class edge-case catalog expectations. The catalog records normal, empty, invalid, malformed, oversized, disabled, and unsupported states with deterministic diagnostics and renderer visibility metadata.

## Selected slice

| Fixture | State ID | Kind | Subwayrat visibility | Meteorite visibility | Expected diagnostics / reason | Evidence |
| --- | --- | --- | --- | --- | --- | --- |
| `dialog.basic` | `default` | happy path | visible | visible | none | Existing shared fixture row in `docs/showcase-fixture-coverage.md`. |
| `dialog.basic` | `empty` | empty | visible | visible | Empty message renders placeholder text instead of disappearing. | `ratcore::showcase_fixtures::validate` positive test. |
| `dialog.basic` | `invalid-input` | invalid | visible diagnostic | visible diagnostic | `input is rejected before rendering` | Negative validation rejects missing diagnostics. |
| `chrome.shell` | `oversized-content` | oversized | visible clipped shell | visible responsive shell | Oversized content must name clipping or responsive behavior. | Follow-up UI screenshot/snapshot slice. |
| `knowledge.workflow` | `unsupported-web-link-target` | unsupported | visible diagnostic | visible unsupported reason | Missing graph target remains visible with reason. | Follow-up renderer smoke slice. |

## Validation rules

The pure Ratcore validator rejects:

- duplicate edge fixture IDs;
- duplicate state IDs within one fixture;
- missing fixture IDs, state IDs, labels, or coverage references;
- invalid, malformed, or unsupported states without expected diagnostics;
- states without renderer visibility metadata;
- unsupported or hidden renderer states without a reason;
- edge fixtures referencing stale or unknown base fixture IDs.

## Smoke evidence

The first implementation slice validates the shared catalog contract without changing renderer presentation code:

```bash
./tools/check-workspace.sh ratcore
./tools/check-workspace.sh quality
./tools/check-workspace.sh rat-showcase met-showcase
```

Renderer smoke evidence remains explicit:

- `rat-showcase` and `met-showcase` checks passed after the shared edge-case display rows were added to their fixture parity surfaces.
- `rat-showcase` now renders an `Edge states` section in the Parity tab, including `invalid-input` diagnostics and the Meteorite responsive-layout unsupported reason.
- `met-showcase` now renders an `Edge States` section in the Fixture Parity area from the same Ratcore rows.
- Invalid or malformed edge states fail closed in Ratcore before rendering, so renderer shells do not silently omit them.

## Rich read-only component stories

`met-showcase` mounts one synthetic story per new rich component in
`meteorite/crates/met-showcase/src/rich_components.rs`. Every story uses
caller-owned controlled props and emits typed intents; none requires a
downstream checkout or service.

| Story ID | Component | States shown |
| --- | --- | --- |
| `rich-icon` | `Icon`, `StatusBadge` | multi-shape labelled/decorative SVG, caller tone class, live status |
| `rich-data-table` | `DataTable` | rich link/status cells, two groups, row numbers, selected row, row activation |
| `code-viewer` | `CodeViewer` | highlighted lines, final newline, Unicode, line selection, wrap toggle |
| `diff-view` | `DiffView` | modified and renamed files, unified/split modes, old/new gutters |
| `log-view` | `LogView` | bounded stream, error mark, controlled search, follow toggle, appended chunk |
| `dependency-graph` | `DependencyGraph` | branching/merging DAG, list layout, controlled selection |
| `board-view` | `BoardView` | two selectable lanes, a display-only lane, move-request feedback |
| `fact-grid`, `record-inspector`, `activity-list` | `FactGrid`, `RecordInspector`, `ActivityList` | empty/missing/redacted/unavailable values, controlled disclosure, unknown total |
| `record-peek` | `RecordPeek` | loaded subject in the existing modal shell |
| `navigation-rail`, `page-header` | `NavigationRail`, `PageHeader` | compact rail, pin request, current page, page header slots |
| `engineering-recipes` | `EngineeringRecipes` | opt-in square action and supplied status treatments |
| `story-comparison` | `CodeViewer` | two independent panes with per-pane reset and distinct initial selection |

The gallery command remains `cargo run -p met-showcase`. Mounted browser
interaction evidence for these stories is not yet recorded.
