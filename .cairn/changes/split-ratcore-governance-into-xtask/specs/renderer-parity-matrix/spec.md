# Renderer Parity Matrix Specification Delta

## Purpose

Names the owner of the release-facing parity policy after moving it out of
Ratcore.

## MODIFIED Requirements

### Requirement: Renderer scope policy

r[renderer_parity_matrix.renderer_scope_policy] Generic renderer parity rows MUST validate against an explicit ordered renderer-family scope from the shared `ratcore::showcase_renderers` vocabulary, while the release-facing parity policy lives in the unpublished `rats-verify` crate and specialized target/backend matrices MUST retain their separately named concrete renderer scopes.

#### Scenario: Generic and specialized matrices expand independently

r[renderer_parity_matrix.renderer_scope_policy.scenario]
- GIVEN a new experimental renderer family and native target are registered
- WHEN general feature parity, full mouse, browser, and embedded-Ratzilla rows are validated
- THEN only scopes that explicitly include the experimental family or target MUST require its cell, and existing specialized matrices MUST NOT gain or omit columns implicitly.
