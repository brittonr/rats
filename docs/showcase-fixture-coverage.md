# Showcase fixture coverage

Shared fixtures are renderer-neutral examples that can be projected into Subwayrat and Meteorite showcases.

| Fixture | Family | Subwayrat | Meteorite | Status |
| --- | --- | --- | --- | --- |
| `dialog.basic` | dialog | supported | supported | shared |
| `chrome.shell` | chrome | supported | supported | shared |
| `knowledge.workflow` | knowledge | supported | pending | TUI-only until Meteorite graph/agenda panels are wired |
| `theme.tokens` | theme | supported | supported | shared |

Validation rules reject duplicate fixture IDs, missing state definitions, malformed data keys, unsupported component families, and unsupported renderer declarations without reasons. Renderer-specific showcases should load only supported fixtures while still surfacing validation diagnostics from the full set.
