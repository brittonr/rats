## Phase 1: Inventory schema

- [ ] [serial] r[ratatui_integration.coverage_inventory] Define the Ratatui coverage row fields, status vocabulary, evidence rules, unsupported reason rules, and next-action rules.
- [ ] [parallel] r[ratatui_integration.coverage_inventory.scenario] Add positive inventory rows for Ratatui module families that are pass-through, wrapped, showcase-only, renderer-owned, unsupported, and needs-evidence.
- [ ] [parallel] r[ratatui_integration.coverage_inventory.validation] Add negative inventory cases for duplicate IDs, missing owner, missing status, missing evidence, unsupported rows without reasons, and incomplete rows without next actions.

## Phase 2: Publish matrix

- [ ] [serial] r[ratatui_integration.coverage_inventory] Create `docs/ratatui-coverage.md` with Ratatui API families, Rats workspace owners, current status, evidence links, unsupported reasons, and next actions.
- [ ] [parallel] r[ratatui_integration.coverage_inventory.scenario] Link the matrix from renderer parity and workspace validation docs without changing accepted behavior.
- [ ] [parallel] r[ratatui_integration.coverage_inventory.validation] Verify stale or malformed rows fail closed if a pure validator is added.

## Phase 3: Validation

- [ ] [serial] [depends:verification] Run focused docs/ratcore checks if validation code is added, local structure checks for the Cairn package, and Cairn validation/gates when the CLI is available.
