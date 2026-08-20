## Phase 1: Inventory drift

- [x] [serial] r[workspace_hygiene.inventory] Search for TODO, FIXME, stale split-workspace instructions, old showcase package names, direct SSH ratcore dependencies, and outdated validation commands.
- [x] [serial] r[workspace_hygiene.inventory] Classify findings as accepted compatibility, actionable cleanup, blocked, or follow-up Cairn work.
- [x] [parallel] r[workspace_hygiene.dependency_consistency] Define negative patterns that must not be reintroduced into manifests or docs.

## Phase 2: Clean high-signal items

- [x] [serial] r[workspace_hygiene.inventory] Add `docs/workspace-hygiene.md` with finding IDs, status, evidence path, decision, and next action.
- [x] [parallel] r[workspace_hygiene.dependency_consistency] Fix high-confidence stale references or dependency anomalies while preserving intentional compatibility files.
- [x] [parallel] r[workspace_hygiene.cleanup_validation] Add validation, grep checks, or focused tests for positive accepted patterns and negative stale patterns.

## Phase 3: Verify and archive

- [x] [serial] r[workspace_hygiene.dependency_consistency.scenario] Run negative checks proving stale SSH dependencies, duplicate package names, or outdated root commands are rejected or reported.
- [x] [parallel] r[workspace_hygiene.cleanup_validation.scenario] Run focused package or documentation checks for changed files and record blockers.
- [x] [serial] r[workspace_hygiene.inventory.scenario] Validate Cairn artifacts, sync accepted spec updates, and archive the change.
