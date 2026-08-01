# Snapshot Docs Specification Delta

## Purpose

Registers snapshot and evidence adapters through renderer target policy instead of hardcoded supported-label arrays and family matches.

## ADDED Requirements

### Requirement: Registered evidence adapter mapping

r[snapshot_docs.evidence_adapter_registry] Snapshot manifests and parity evidence gates MUST resolve supported evidence adapters and family/target mappings through the renderer target registry, and MUST distinguish visual renderer output from semantic or route-summary evidence.

#### Scenario: Wrong or unknown adapter fails validation

r[snapshot_docs.evidence_adapter_registry.scenario]
- GIVEN a manifest uses an unknown adapter, maps an adapter to the wrong target, duplicates a required evidence role, or supplies semantic projection bytes where visual renderer evidence is required
- WHEN snapshot validation runs
- THEN it MUST reject the entry with deterministic diagnostics while preserving accepted artifact bytes and hashes.