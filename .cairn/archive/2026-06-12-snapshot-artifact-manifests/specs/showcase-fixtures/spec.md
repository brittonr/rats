# Showcase Fixtures Specification Delta

## Purpose

Defines fixture parity evidence visibility.

## Requirements

### Requirement: Snapshot evidence status
r[showcase_fixtures.snapshot_evidence_status] The showcase fixture parity baseline MUST mark a shared renderer as complete only when checked-in snapshot artifacts and generated documentation evidence exist for that fixture/renderer pair.

#### Scenario: Chrome shell moves from pending to complete
r[showcase_fixtures.snapshot_evidence_status.scenario]
- GIVEN `chrome.shell` has checked-in `subwayrat-typst` and `meteorite-dom` snapshot artifacts with matching manifest hashes
- WHEN the parity summary is built for showcases
- THEN the `chrome.shell` row reports complete evidence for both renderers rather than pending artifacts.
