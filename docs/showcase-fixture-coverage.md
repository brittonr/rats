# Showcase fixture coverage

Shared fixtures are renderer-neutral examples that can be projected into Subwayrat and Meteorite showcases. The parity baseline is release-facing and visible in the `rat-showcase` `Parity` tab plus the `met-showcase` `Fixture Parity` section. Every row must name the fixture, family, renderer support, generated documentation target, snapshot evidence status, and any unsupported reason.

| Fixture | Family | Subwayrat | Meteorite | Docs target | Snapshot evidence | Status |
| --- | --- | --- | --- | --- | --- | --- |
| `dialog.basic` | dialog | supported | supported | `docs/generated/components/dialog-basic.md` | `subwayrat-typst`, `meteorite-dom` | shared |
| `chrome.shell` | chrome | supported | supported | `docs/generated/components/chrome-shell.md` | `subwayrat-typst`, `meteorite-dom` | shared |
| `knowledge.workflow` | knowledge | supported | supported | `docs/generated/components/knowledge-workflow.md` | `subwayrat-typst`, `meteorite-dom` | shared |
| `theme.tokens` | theme | supported | supported | `docs/generated/components/theme-tokens.md` | `subwayrat-typst`, `meteorite-dom` | shared |

Validation rules reject duplicate fixture IDs, missing state definitions, malformed data keys, unsupported component families, duplicate parity rows, stale family/support rows, missing renderer labels, missing documentation targets, unknown fixture IDs, and unsupported renderer declarations without reasons. Edge-case validation adds first-class normal, empty, invalid, malformed, oversized, disabled, and unsupported state expectations in `docs/showcase-edge-coverage.md`. Renderer-specific showcases should load only supported fixtures while still surfacing validation diagnostics from the full set.

Accessibility semantic fixtures are tracked separately in `docs/accessibility-semantics.md`: `accessibility.menu-dialog` and `accessibility.tree` hash semantic identities, roles, states, relationships, actions, values, collections, and diagnostics rather than visual showcase bytes. Their pure hashes must not be used as browser, native accessibility, terminal, or screen-reader runtime evidence.
