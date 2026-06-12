## Phase 1: Specification and core generation

- [x] [serial] r[snapshot_docs.real_artifact_baselines.scenario] Baseline the existing ratcore snapshot tests before core changes.
- [x] [serial] r[snapshot_docs.real_artifact_baselines] Add pure built-in snapshot artifact, manifest, and documentation source builders.
- [x] [serial] r[snapshot_docs.generated_manifest_publication] Add generated manifest/docs rendering helpers for checked-in evidence.
- [x] [parallel] r[showcase_fixtures.snapshot_evidence_status] Update built-in parity status so `chrome.shell` reflects complete evidence after artifacts land.

## Phase 2: Checked-in evidence

- [x] [serial] r[snapshot_docs.real_artifact_baselines] Add checked-in snapshot artifacts for `dialog.basic`, `chrome.shell`, and `theme.tokens`.
- [x] [serial] r[snapshot_docs.generated_manifest_publication.scenario] Add generated manifest and component documentation evidence with BLAKE3 hashes.
- [x] [parallel] r[showcase_fixtures.snapshot_evidence_status.scenario] Update showcase fixture coverage docs to cite complete shared artifact evidence.

## Phase 3: Verification and archive

- [x] [serial] r[snapshot_docs.real_artifact_baselines.scenario] Verify generated evidence tests reject stale artifact or documentation bytes.
- [x] [serial] r[snapshot_docs.generated_manifest_publication] Run `./tools/check-workspace.sh all` and Cairn validation.
- [x] [serial] r[snapshot_docs.real_artifact_baselines] Sync accepted specs, archive the change, and commit the completed work.
