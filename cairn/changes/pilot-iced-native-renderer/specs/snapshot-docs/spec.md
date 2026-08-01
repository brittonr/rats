# Snapshot Docs Specification Delta

## Purpose

Keeps Iced pilot compile, replay, semantic projection, visual snapshot, and native render evidence roles distinct.

## ADDED Requirements

### Requirement: Truthful Iced pilot evidence roles

r[snapshot_docs.iced_pilot_evidence] Iced pilot evidence MUST register compile, pure replay, semantic projection, native render smoke, and visual snapshot as distinct roles, and a role MAY be marked complete only by an artifact or receipt produced through its approved adapter path.

#### Scenario: Semantic output cannot satisfy visual evidence

r[snapshot_docs.iced_pilot_evidence.scenario]
- GIVEN the Iced adapter produces deterministic semantic projection bytes but no approved live renderer capture
- WHEN snapshot documentation status is evaluated
- THEN semantic projection MAY be complete with its own hash, visual snapshot MUST remain pending or unsupported with a reason, and native smoke MUST be evaluated from its separate receipt.