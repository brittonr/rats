# Snapshot Docs Specification Delta

## Purpose

Defines generated visual snapshot documentation evidence.

## Requirements

### Requirement: Real artifact baselines
r[snapshot_docs.real_artifact_baselines] The system MUST publish checked-in snapshot artifacts for the `dialog.basic`, `chrome.shell`, and `theme.tokens` fixtures for every supported renderer in the shared snapshot baseline, with BLAKE3 hashes computed from the exact checked-in artifact bytes.

#### Scenario: Baseline artifacts validate against manifest hashes
r[snapshot_docs.real_artifact_baselines.scenario]
- GIVEN the checked-in shared snapshot baseline artifacts exist under `docs/generated/snapshots/`
- WHEN snapshot validation compares the manifest to the artifact bytes
- THEN `dialog.basic`, `chrome.shell`, and `theme.tokens` have fresh `subwayrat-typst` and `meteorite-dom` evidence entries with matching BLAKE3 hashes.

### Requirement: Generated manifest publication
r[snapshot_docs.generated_manifest_publication] The system SHALL publish generated documentation evidence from the snapshot manifest, including a manifest table and component pages that cite renderer labels, artifact paths, logical sizes, generator metadata, source fixture references, and BLAKE3 hashes.

#### Scenario: Generated docs cite real snapshot evidence
r[snapshot_docs.generated_manifest_publication.scenario]
- GIVEN the shared snapshot manifest is regenerated
- WHEN documentation evidence is reviewed
- THEN the checked-in generated docs list the real artifact paths and BLAKE3 hashes instead of placeholder evidence strings.
