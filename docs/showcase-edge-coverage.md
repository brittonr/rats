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
