# Showcase fixture coverage

Shared fixtures are renderer-neutral examples projected through an explicit ordered renderer-family scope. The maintained default remains Subwayrat and Meteorite, and its parity baseline is visible in the `rat-showcase` `Parity` tab plus the `met-showcase` `Fixture Parity` section. Every row must name the fixture, family, renderer support, generated documentation target, snapshot evidence status, and any unsupported reason. The registry, scope, compatibility mapping, and three-family evidence are recorded in `docs/renderer-target-policy.md`.

| Fixture | Family | Subwayrat | Meteorite | Docs target | Snapshot evidence | Status |
| --- | --- | --- | --- | --- | --- | --- |
| `dialog.basic` | dialog | supported | supported | `docs/generated/components/dialog-basic.md` | `subwayrat-typst`, `meteorite-dom` | shared |
| `chrome.shell` | chrome | supported | supported | `docs/generated/components/chrome-shell.md` | `subwayrat-typst`, `meteorite-dom` | shared |
| `knowledge.workflow` | knowledge | supported | supported | `docs/generated/components/knowledge-workflow.md` | `subwayrat-typst`, `meteorite-dom` | shared |
| `theme.tokens` | theme | supported | supported | `docs/generated/components/theme-tokens.md` | `subwayrat-typst`, `meteorite-dom` | shared |

Validation rules reject invalid registry/scope declarations; duplicate fixture IDs or family cells; missing, unknown, out-of-scope, or out-of-order required cells; missing state definitions; malformed data keys; unsupported component families; duplicate parity rows; stale family/support rows; missing documentation targets; unknown fixture IDs; and unsupported declarations without reasons. Ordered typed family cells are the source of truth. `ShowcaseRenderer`, fixed Subwayrat/Meteorite summary fields, and `Shared`/`TuiOnly`/`MeteoriteOnly` remain bounded default-scope compatibility projections. A three-family policy test keeps supported, unsupported, and missing cells visible without using that compatibility enum as input. Edge-case validation adds first-class normal, empty, invalid, malformed, oversized, disabled, and unsupported state expectations in `docs/showcase-edge-coverage.md`. Renderer-specific showcases should load only supported fixtures while still surfacing validation diagnostics from the full set.

Accessibility semantic fixtures are tracked separately in `docs/accessibility-semantics.md`: `accessibility.menu-dialog` and `accessibility.tree` hash semantic identities, roles, states, relationships, actions, values, collections, and diagnostics rather than visual showcase bytes. Their pure hashes must not be used as browser, native accessibility, terminal, or screen-reader runtime evidence.
