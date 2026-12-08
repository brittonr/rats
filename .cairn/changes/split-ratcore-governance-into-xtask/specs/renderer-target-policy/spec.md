# Renderer Target Policy Specification Delta

## Purpose

Records the accepted ownership split: Ratcore retains the renderer identity,
registry, scope, and validation vocabulary because the public fixture schema
exposes it to `public-library` consumers, while `rats-verify` consumes it
without a public alias.

## MODIFIED Requirements

### Requirement: Pure renderer registry

r[renderer_target_policy.catalog] Ratcore MUST provide a deterministic renderer registry containing renderer families, targets, target-to-family parents, evidence adapters, adapter-to-target mappings, lifecycle state, labels, and replacement or retirement reasons where applicable. The unpublished `rats-verify` crate MUST consume the identical vocabulary without publishing a `renderer_target_policy` alias, and Ratcore MUST NOT depend on `rats-verify`.

#### Scenario: Invalid registry relationship fails closed

r[renderer_target_policy.catalog.scenario]
- GIVEN registry data has empty or duplicate IDs, an unknown parent, a mismatched adapter target, a retired entry without a reason, or an unregistered reference
- WHEN registry validation runs
- THEN it MUST return stable diagnostics naming the identity domain, subject, and invalid relationship without partially accepting the registry.
