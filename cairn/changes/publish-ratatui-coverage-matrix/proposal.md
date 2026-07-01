## Why

Ratatui 0.30 split core traits, built-in widgets, backends, macros, and initialization helpers into a more explicit modular surface. This workspace already uses Ratatui heavily, but the current roadmap does not say which Ratatui APIs are pass-through dependencies, which ones Subwayrat should wrap, which ones belong only in app shells, and which ones intentionally stay unsupported.

Without a checked inventory, future work can drift into ad hoc wrappers, backend feature leaks, or duplicate widgets that Ratatui already provides. A coverage matrix gives the workspace a durable decision record before implementation work starts.

## What Changes

- Add a Ratatui coverage inventory that maps Ratatui modules, widgets, features, lifecycle helpers, and backend surfaces to workspace owner, status, evidence, unsupported reason, and next action.
- Add pure validation for malformed inventory rows when the inventory is promoted into Ratcore or existing parity tooling.
- Link the inventory from the renderer parity and workspace validation docs so future Cairn changes can cite one source of truth.
- Classify pass-through, wrap-now, showcase-only, renderer-owned, unsupported, and needs-evidence decisions.

## Impact

- **Files**: `docs/ratatui-coverage.md`, possible `ratcore::renderer_parity` or new `ratcore::ratatui_integration` validation helpers, `docs/renderer-parity-matrix.md`, `docs/workspace-validation.md`, and this Cairn delta under `ratatui-integration`.
- **Testing**: positive inventory validation for complete rows, negative validation for missing owner/status/evidence/reason/next action, focused `ratcore` checks if validation code is added, docs checks, and Cairn validation/gates when the CLI is available.
