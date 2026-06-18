## Phase 1: Baseline and contract

- [ ] [serial] r[showcase_fixtures.meteorite_knowledge_parity.scenario] Capture the current `knowledge.workflow` parity row, unsupported reason, and available TUI evidence as the baseline.
- [ ] [parallel] r[showcase_fixtures.meteorite_knowledge_parity] Identify the shared fixture fields needed by the Meteorite graph, agenda, metadata, and diagnostics panels.

## Phase 2: Meteorite projection

- [ ] [serial] r[showcase_fixtures.meteorite_knowledge_parity] Implement the Meteorite projection from shared fixture data without duplicating fixture definitions.
- [ ] [parallel] r[showcase_fixtures.meteorite_knowledge_parity_diagnostics] Add positive tests for supported Meteorite rendering and negative tests for stale, missing, or contradictory parity evidence.
- [ ] [parallel] r[showcase_fixtures.meteorite_knowledge_parity.scenario] Update generated documentation and showcase coverage rows for the completed projection.

## Phase 3: Verification and archive

- [ ] [serial] r[showcase_fixtures.meteorite_knowledge_parity_diagnostics.scenario] Verify the parity baseline rejects unsupported-without-reason and complete-without-evidence rows.
- [ ] [parallel] r[showcase_fixtures.meteorite_knowledge_parity.scenario] Run focused `met-showcase` and fixture parity checks.
- [ ] [serial] r[showcase_fixtures.meteorite_knowledge_parity] Sync accepted spec updates, archive the change, and commit the completed work.
