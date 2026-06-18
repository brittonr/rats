## Phase 1: Profile and diagnostic baseline

- [x] [serial] r[workspace_validation.tooling_profiles] Inventory current wrapper labels, direct commands, pre-commit/Octet paths, and README-documented validation flows.
- [x] [serial] r[workspace_validation.prerequisite_diagnostics] Capture baseline diagnostics for unsupported labels and unavailable prerequisites where safe.
- [x] [parallel] r[workspace_validation.validation_receipts] Define the concise evidence fields that validation docs or receipts must record.

## Phase 2: Tighten tooling

- [x] [serial] r[workspace_validation.tooling_profiles] Add or document named profiles for metadata, package checks, showcase checks, formatting, and quality gates.
- [x] [parallel] r[workspace_validation.prerequisite_diagnostics] Make unsupported profiles and missing prerequisites fail with deterministic diagnostics naming supported alternatives.
- [x] [parallel] r[workspace_validation.validation_receipts] Update validation notes or helper output to cite profile, package, command, result, and blocker fields.

## Phase 3: Verify and archive

- [x] [serial] r[workspace_validation.tooling_profiles.scenario] Run positive checks for each touched validation profile or record exact blockers.
- [x] [serial] r[workspace_validation.prerequisite_diagnostics.scenario] Run negative checks for unsupported profile names and at least one missing or simulated prerequisite path.
- [x] [parallel] r[workspace_validation.validation_receipts.scenario] Validate Cairn artifacts, sync accepted spec updates, and archive the change with evidence.
