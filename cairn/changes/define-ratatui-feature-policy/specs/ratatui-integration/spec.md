# Ratatui Integration Specification Delta

## Purpose

Defines a workspace Ratatui feature policy so reusable widgets stay backend-free by default, app shells own terminal backends explicitly, optional data/performance features are justified, and unstable Ratatui APIs require deliberate opt-in.

## Requirements

### Requirement: Ratatui feature policy
r[ratatui_integration.feature_policy] The system MUST define a checked-in Ratatui feature policy that identifies which crate families may enable backend features, data or palette features, layout or performance features, macros, widget-specific features, portable compatibility features, scrolling-region behavior, underline color support, and unstable Ratatui APIs, with owner, reason, evidence, and fallback expectations.

#### Scenario: Approved feature use is explicit
r[ratatui_integration.feature_policy.scenario]
- GIVEN an app shell, backend adapter, reusable widget crate, web/Ratzilla consumer, or documentation-only example needs a Ratatui feature
- WHEN the feature policy is evaluated
- THEN approved feature use names the owning crate family, feature name, reason, compatibility scope, validation evidence, and fallback or unsupported behavior where applicable.

#### Scenario: Unapproved feature use fails safely
r[ratatui_integration.feature_policy.validation]
- GIVEN a reusable crate enables a backend feature, a web-consumed crate enables an incompatible feature, an unstable feature appears without approval, or an optional feature lacks owner/evidence/reason
- WHEN feature policy validation or hygiene checks run
- THEN deterministic diagnostics identify the offending crate and feature, and the feature is not treated as accepted workspace policy until a Cairn change approves it.
