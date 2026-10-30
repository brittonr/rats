# Snapshot Docs Specification Delta

## Purpose

Records that the Iced visual adapter produces approved visual evidence and joins the maintained visual scope.

## MODIFIED Requirements

### Requirement: Truthful Iced evidence roles

r[snapshot_docs.iced_pilot_evidence] Iced evidence MUST register compile, pure replay, semantic projection, native render smoke, and visual snapshot as distinct roles, and a role MAY be marked complete only by an artifact or receipt produced through its approved adapter path.

#### Scenario: Semantic output cannot satisfy visual evidence

r[snapshot_docs.iced_pilot_evidence.scenario]
- GIVEN the Iced adapter produces deterministic semantic projection bytes and a separate offscreen visual capture bound to its exact target
- WHEN snapshot documentation status is evaluated
- THEN semantic projection MAY be complete with its own hash, visual snapshot MAY be complete only from the capture produced through the visual adapter and MUST remain pending or unsupported with a reason on every other target, native smoke MUST be evaluated from its separate receipt, and semantic bytes relabeled as visual MUST be rejected.
