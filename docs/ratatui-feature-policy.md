# Ratatui feature policy

This policy is acceptance evidence for `r[ratatui_integration.feature_policy]`. It keeps reusable Subwayrat crates backend-free by default, makes app-shell backend opt-in explicit, and requires owner/reason/evidence/fallback fields before optional or unstable Ratatui features are treated as approved workspace policy.

The executable contract is `rats_verify::ratatui_integration::validate_ratatui_feature_policy` plus `validate_ratatui_feature_uses`.

Policy statuses:

- `approved`: the feature may be enabled for the named crate family when owner, reason, evidence, compatibility scope, and fallback are present.
- `forbidden`: the feature is explicitly rejected for the named crate family and must fail closed when detected.
- `requires-change`: the feature is not accepted implementation policy yet and needs a future Cairn change before use.

| Crate family | Ratatui feature | Status | Owner | Compatibility scope | Reason | Evidence | Fallback / fail-closed behavior | Next action |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `app-shell` | `crossterm` | approved | rat-showcase owners | native terminal app shell only | terminal lifecycle, raw mode, and event dispatch are app-shell side effects | `subwayrat/crates/rat-showcase/Cargo.toml`; `docs/rat-showcase-shell.md` | reusable crates stay backend-free and delegate events through pure models |  |
| `backend-adapter` | `crossterm` | approved | terminal adapter owners | named native terminal adapters only | physical terminal event extraction may require an explicit Crossterm edge | `subwayrat/crates/rat-showcase/src/terminal/input.rs`; `docs/backend-neutral-input.md` | normalize events to Ratcore logical strokes before reusable behavior |  |
| `reusable-widget` | `crossterm` | forbidden | workspace policy | backend-free native and web-consumed widget crates | terminal backend features leak side effects into reusable widgets |  | move backend access to app shells or backend adapters | Open a focused Cairn if a reusable crate needs backend ownership. |
| `ratzilla-web` | `crossterm` | forbidden | rat-ratzilla owners | web-consumed wasm profile | crossterm is a native terminal backend and is incompatible with the browser boundary |  | use Ratzilla/browser input adapters and Ratcore route normalization | Keep `subwayrat-web` profile reporting browser-boundary diagnostics. |
| `optional-data` | `serde` | approved | crate-specific owners | optional serialization feature only | serialization support is acceptable when a crate owns data exchange or fixtures | `subwayrat/crates/rat-nodegraph/Cargo.toml`; `subwayrat/crates/rat-widgets/Cargo.toml` | keep serde optional and disabled from the root Ratatui default feature set |  |
| `theme-docs` | `palette` | approved | theme-token owners | documented palette conversion only | palette conversion may support theme previews when evidence names the consumer | `docs/theme-token-previews.md`; `ratcore::theme_tokens` | fall back to checked-in theme tokens when palette conversion is absent |  |
| `calendar-widget` | `widget-calendar` | approved | rat-datepicker owners | calendar widget family only | calendar-specific feature use belongs with date picker and agenda surfaces | `subwayrat/crates/rat-datepicker`; `subwayrat/crates/rat-agenda` | keep date math in Ratcore calendar helpers when renderer-neutral |  |
| `layout-experiment` | `layout-cache` | approved | layout owners | measured layout-performance experiments | layout caching is allowed only with a documented measurement or compatibility reason | `docs/renderer-parity-matrix.md`; `docs/workspace-validation.md` | fall back to deterministic uncached layout computation |  |
| `private-experiment` | `unstable` | approved | experiment owner named by future Cairn | private experiments only; not public reusable crates | unstable APIs may be explored privately when callers do not depend on them | `docs/ratatui-coverage.md`; `.cairn/changes/define-ratatui-feature-policy` | public crates require a follow-up Cairn before exposing unstable behavior |  |
| `workspace-policy` | `macros` | requires-change | workspace policy | unapproved public API surface | macros add implicit API surface and need an owner decision before adoption |  | write explicit builders or local helper functions until a Cairn approves macros | Approve macro use through a focused Cairn with owner and tests. |

## Feature-use validation

A feature-use report names a crate, crate family, Ratatui feature, and whether the crate is native-only or web-consumed. The pure validator fails closed when:

- a feature use has no accepted policy row;
- a feature use matches a `forbidden` policy row;
- a web-consumed crate uses `crossterm`;
- a row omits owner, reason, fallback, required evidence, or required next action;
- a status is unknown or a policy key is duplicated.

Positive feature-use evidence covers `rat-showcase` using `crossterm` through the `app-shell` approval. Negative evidence covers a reusable widget leaking `crossterm`, a Ratzilla/web crate using `crossterm`, and an unapproved unstable feature.

Focused commands:

```bash
./tools/check-workspace.sh metadata
nix develop ./ratcore -c cargo tree -e features -i ratatui
./tools/check-workspace.sh ratcore
```
