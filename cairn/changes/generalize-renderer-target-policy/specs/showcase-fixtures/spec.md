# Showcase Fixtures Specification Delta

## Purpose

Replaces the two-family fixture coverage source of truth with scoped renderer cells while preserving current Subwayrat/Meteorite compatibility projections.

## ADDED Requirements

### Requirement: Scoped fixture renderer policy

r[showcase_fixtures.renderer_scope_policy] Fixture support, parity baselines, coverage gaps, and generic showcase summaries MUST derive required renderer-family cells from an explicit renderer policy scope and MUST keep supported, unsupported, and missing cells visible for every family in that scope.

#### Scenario: Three-family coverage remains truthful

r[showcase_fixtures.renderer_scope_policy.scenario]
- GIVEN a fixture policy scope contains Subwayrat, Meteorite, and an experimental Iced family
- WHEN fixture coverage is validated and summarized
- THEN all three cells MUST be represented in deterministic order, unsupported cells MUST include reasons, missing cells MUST produce diagnostics, and the existing two-family compatibility view MUST NOT be used as the source of truth.