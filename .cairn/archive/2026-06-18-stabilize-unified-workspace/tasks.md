## Phase 1: Baseline the workspace

- [x] [serial] r[workspace_validation.known_good_command_matrix] Inventory the current root, package, showcase, formatting, and quality commands from README, tools, and existing validation notes.
- [x] [serial] r[workspace_validation.baseline_stability_evidence] Run the smallest safe baseline checks and record command, result, and pre-existing blockers.
- [x] [parallel] r[workspace_validation.known_good_command_matrix.scenario] Identify unsupported labels or missing prerequisites that should produce deterministic diagnostics.

## Phase 2: Stabilize documentation and entrypoints

- [x] [serial] r[workspace_validation.known_good_command_matrix] Update the root validation matrix with supported labels, command profiles, evidence shape, and known blockers.
- [x] [parallel] r[workspace_validation.baseline_stability_evidence] Update `docs/workspace-validation.md` with baseline and post-change evidence for the selected stabilization slice.
- [x] [parallel] r[workspace_validation.known_good_command_matrix] Tighten tooling or docs only where the baseline shows an ambiguous or missing command path.

## Phase 3: Verify and archive

- [x] [serial] r[workspace_validation.known_good_command_matrix.scenario] Run positive validation for each supported command profile touched by the change.
- [x] [serial] r[workspace_validation.baseline_stability_evidence.scenario] Run negative validation for unsupported labels, missing prerequisites, or known blocked root checks.
- [x] [parallel] r[workspace_validation.baseline_stability_evidence] Validate Cairn artifacts, sync accepted spec updates, and archive the change when evidence is recorded.
