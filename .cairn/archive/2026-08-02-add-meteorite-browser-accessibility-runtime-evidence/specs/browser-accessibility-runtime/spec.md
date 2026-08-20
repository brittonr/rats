# Meteorite Browser Accessibility Runtime Evidence Specification

## Purpose

Defines a pinned, mounted, bounded browser accessibility-tree evidence rail for Meteorite while preserving semantic, DOM, visual, screen-reader, native, focus, and action evidence boundaries.

## ADDED Requirements

### Requirement: Browser accessibility runtime source audit

r[browser_accessibility_runtime.source_audit] The system MUST record the exact browser binary/revision, automation and accessibility protocol/client, Dioxus/web target, package source, licenses, host requirements, execution flags, lifecycle, dependency impact, and evidence limitations used by the browser accessibility runtime rail.

#### Scenario: DOM scraping cannot substitute for browser accessibility output

r[browser_accessibility_runtime.source_audit.scenario]
- GIVEN the selected browser or accessibility protocol is unavailable, incompatible, or does not expose the required tree
- WHEN the rail runs
- THEN it MUST return a non-passing infrastructure or unsupported outcome and MUST NOT silently use DOM attributes, rendered text, screenshots, or pure semantic records as browser accessibility-tree evidence.

### Requirement: Semantic-to-browser capability matrix

r[browser_accessibility_runtime.capability_matrix] The system MUST classify every bounded semantic role, state, property, relation, action exposure, collection fact, focus join, and live-announcement fact through Meteorite DOM projection to the pinned browser as direct, transformed, omitted by design, unsupported, volatile/unreliable, or untested, with a reason and next action for every non-direct cell.

#### Scenario: Browser transformation remains explicit

r[browser_accessibility_runtime.capability_matrix.scenario]
- GIVEN the browser merges, infers, renames, reorders, or omits one DOM semantic fact
- WHEN capability evidence is published
- THEN the fact MUST retain its observed classification and MUST NOT be asserted as byte-for-byte direct support, screen-reader behavior, native behavior, or cross-browser parity.

### Requirement: Mounted production semantic fixture

r[browser_accessibility_runtime.mounted_fixture] Browser fixtures MUST build accepted existing Ratcore semantic snapshots, validate them through production semantic logic, map them through production Meteorite DOM projection, and mount them through a Meteorite-owned component path without a second hand-authored semantic tree.

#### Scenario: Rejected semantic snapshot does not mount partially

r[browser_accessibility_runtime.mounted_fixture.scenario]
- GIVEN a semantic fixture has a duplicate, cycle, dangling relation, stale generation, incompatible role/state/action, or malformed value
- WHEN the mounted fixture attempts projection
- THEN the previous accepted or content-free failure presentation MUST remain, no partial browser semantic subtree MAY be emitted, and deterministic diagnostics MUST identify the rejection.

### Requirement: Bounded browser accessibility harness

r[browser_accessibility_runtime.harness] A focused browser-only harness MUST mount the exact fixture, wait for bounded readiness, obtain the pinned browser accessibility tree, classify lifecycle/protocol failures, clean up resources, and avoid making the harness a dependency of ordinary package builds.

#### Scenario: Harness lifecycle failure is non-passing

r[browser_accessibility_runtime.harness.scenario]
- GIVEN build, server/load, readiness, protocol, browser process, capture, or cleanup fails or times out
- WHEN the evidence run completes
- THEN the result MUST remain failed, blocked, timed out, or cleanup-failed as applicable and MUST NOT preserve or publish a passing accessibility receipt from an earlier run.

### Requirement: Honest browser-tree normalization

r[browser_accessibility_runtime.normalization] Browser accessibility records MUST correlate to stable accepted semantic fixture identities and normalize only allowlisted fields, excluding volatile browser/backend/process IDs, raw objects, geometry, timestamps, paths, handles, and ambient page data without adding or rewriting semantic meaning.

#### Scenario: Normalization cannot manufacture a missing role

r[browser_accessibility_runtime.normalization.scenario]
- GIVEN the pinned browser omits or changes an expected role, name, state, relation, collection fact, or focus join
- WHEN normalization runs
- THEN the observed absence/change MUST remain a failure or reasoned capability classification and normalization MUST NOT insert the expected Ratcore value merely to match the source snapshot.

### Requirement: Browser accessibility runtime receipts

r[browser_accessibility_runtime.receipts] Checked receipts MUST contain bounded schema, fixture identity, semantic generation/hash, renderer target, adapter and browser identity, allowlisted normalized browser facts, capability status, diagnostics, and artifact hash under a distinct browser accessibility-tree runtime evidence class.

#### Scenario: Runtime receipt does not become screen-reader proof

r[browser_accessibility_runtime.receipts.scenario]
- GIVEN a mounted fixture exposes every required direct fact in the pinned browser tree
- WHEN evidence is summarized
- THEN browser accessibility-tree runtime MAY be complete for that exact scope, while screen-reader usability, WCAG/certification, native/AccessKit behavior, speech/braille, assistive action delivery, other browsers/platforms, and visual fidelity MUST remain separately unsupported or untested.

### Requirement: Browser focus and semantic action separation

r[browser_accessibility_runtime.focus_actions] The rail MAY observe browser accessibility focus only when the capability matrix supports it, but semantic action requests MUST still pass current semantic generation, visibility, enablement, action exposure, value, contextual routing, and application authorization and MUST NOT execute because a browser node is present.

#### Scenario: Accessible node presence grants no action

r[browser_accessibility_runtime.focus_actions.scenario]
- GIVEN a browser tree contains a node whose semantic action is disabled, hidden, stale, unsupported, malformed, or contextually blocked
- WHEN the runtime rail inspects or focuses the node
- THEN no accepted application effect MUST be emitted, normal typed diagnostics MUST remain, and physical or assistive-platform action delivery MUST NOT be claimed.

### Requirement: Accessibility runtime fixture privacy

r[browser_accessibility_runtime.privacy] Browser accessibility artifacts MUST contain only finite repository-owned fixture text and allowlisted normalized semantic fields and MUST exclude ambient/user page content, credentials, paths, process/browser handles, raw protocol logs, screenshots, timestamps, and unrestricted failure data.

#### Scenario: Unexpected page content fails closed

r[browser_accessibility_runtime.privacy.scenario]
- GIVEN capture discovers text or metadata outside the approved fixture allowlist or exceeds node/text/artifact limits
- WHEN normalization or receipt generation runs
- THEN the artifact MUST be rejected or safely redacted with a non-passing diagnostic and MUST NOT publish the unexpected data.

### Requirement: Browser tooling dependency boundary

r[browser_accessibility_runtime.boundary] Ratcore, ordinary Meteorite and Subwayrat runtime builds, component props, and public semantic APIs MUST remain independent of browser automation/protocol clients, browser processes, native accessibility, AccessKit, screen-reader, platform handle, and harness executor types.

#### Scenario: Ordinary build does not require accessibility browser tooling

r[browser_accessibility_runtime.boundary.scenario]
- GIVEN the browser harness and browser binary are absent
- WHEN normal Ratcore, Meteorite component, Subwayrat, or showcase compilation that does not select the evidence profile runs
- THEN dependency resolution and runtime APIs MUST remain valid and no stale receipt MAY be treated as fresh browser evidence.

### Requirement: Browser accessibility runtime verification

r[browser_accessibility_runtime.verification] Closeout MUST publish source/tool identity, capability matrix, mounted fixture, harness lifecycle, normalization, receipt, focus/action, privacy, dependency, focused package/browser, and Cairn evidence with exact evidence class and limitations.

#### Scenario: Verification preserves all stronger evidence gaps

r[browser_accessibility_runtime.verification.scenario]
- GIVEN the pinned headless-browser rail passes
- WHEN accessibility and renderer status are updated
- THEN only the named browser accessibility-tree runtime scope MAY advance and every stronger screen-reader, native, physical-focus, assistive-action, cross-browser/platform, certification, and product claim MUST retain separate evidence or a visible unsupported/untested reason.
