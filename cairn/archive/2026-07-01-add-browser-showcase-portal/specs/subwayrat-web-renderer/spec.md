# Subwayrat Web Renderer Specification Delta

## Purpose

Extends the existing Ratzilla web showcase shell so it participates in the shared browser showcase portal and derives browser-visible fixture navigation from shared catalog data.

## Requirements

### Requirement: Shared fixture navigation
r[subwayrat_web_renderer.shared_fixture_navigation] The Ratzilla web showcase SHALL expose browser navigation for selected shared showcase fixture IDs by deriving fixture labels, renderer support, evidence text, and unsupported reasons from shared fixture or browser-showcase catalog data while keeping Ratzilla and browser setup isolated from reusable widget crates.

#### Scenario: Ratzilla web shell displays shared fixture context
r[subwayrat_web_renderer.shared_fixture_navigation.scenario]
- GIVEN the shared fixture catalog marks selected fixtures as visible in the Subwayrat browser showcase
- WHEN the Ratzilla web showcase renders its browser shell
- THEN the shell displays stable fixture IDs, labels, renderer support status, evidence text, and help or launch context without requiring crossterm raw mode or terminal process I/O.

#### Scenario: Invalid fixture navigation fails safely
r[subwayrat_web_renderer.shared_fixture_navigation.validation]
- GIVEN the Ratzilla web showcase receives an unknown fixture ID, an unsupported renderer row, missing catalog evidence, or stale fixture metadata
- WHEN navigation state is built or selected
- THEN it returns deterministic diagnostics or unsupported rows and leaves the previous valid selection unchanged instead of panicking or silently hiding the gap.

### Requirement: Browser portal evidence
r[subwayrat_web_renderer.browser_portal_evidence] The Subwayrat web-renderer validation evidence SHOULD include browser-portal status that distinguishes Ratzilla typecheck, linked wasm build, browser bundle, smoke coverage, shared fixture navigation, unsupported native-only paths, and missing browser tooling.

#### Scenario: Portal evidence separates web statuses
r[subwayrat_web_renderer.browser_portal_evidence.scenario]
- GIVEN the browser showcase portal consumes the Ratzilla web entry
- WHEN focused web validation or evidence generation runs
- THEN it reports separate status for wasm typecheck, linked wasm build, browser bundle, smoke coverage, shared fixture navigation, and unsupported native-only paths rather than presenting one ambiguous success state.

#### Scenario: Missing browser tooling fails closed
r[subwayrat_web_renderer.browser_portal_evidence.validation]
- GIVEN Trunk, Chromium, or the selected browser smoke prerequisite is unavailable
- WHEN portal evidence validation is requested
- THEN it records a deterministic setup diagnostic naming the missing tool, affected validation scope, and supported setup path instead of marking portal evidence complete.
