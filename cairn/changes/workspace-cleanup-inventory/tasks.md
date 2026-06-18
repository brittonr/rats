## Phase 1: Inventory drift

- [ ] [serial] r[workspace_hygiene.inventory] Search for TODO, FIXME, stale split-workspace instructions, old showcase package names, direct SSH ratcore dependencies, and outdated validation commands.
- [ ] [serial] r[workspace_hygiene.inventory] Classify findings as accepted compatibility, actionable cleanup, blocked, or follow-up Cairn work.
- [ ] [parallel] r[workspace_hygiene.dependency_consistency] Define negative patterns that must not be reintroduced into manifests or docs.

## Phase 2: Clean high-signal items

- [ ] [serial] r[workspace_hygiene.inventory] Add `docs/workspace-hygiene.md` with finding IDs, status, evidence path, decision, and next action.
- [ ] [parallel] r[workspace_hygiene.dependency_consistency] Fix high-confidence stale references or dependency anomalies while preserving intentional compatibility files.
- [ ] [parallel] r[workspace_hygiene.cleanup_validation] Add validation, grep checks, or focused tests for positive accepted patterns and negative stale patterns.

## Phase 3: Verify and archive

- [ ] [serial] r[workspace_hygiene.dependency_consistency.scenario] Run negative checks proving stale SSH dependencies, duplicate package names, or outdated root commands are rejected or reported.
- [ ] [parallel] r[workspace_hygiene.cleanup_validation.scenario] Run focused package or documentation checks for changed files and record blockers.
- [ ] [serial] r[workspace_hygiene.inventory.scenario] Validate Cairn artifacts, sync accepted spec updates, and archive the change.
