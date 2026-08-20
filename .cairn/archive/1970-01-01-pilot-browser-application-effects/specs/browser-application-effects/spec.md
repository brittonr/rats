# Browser Application Effects Specification Delta

## Purpose

Defines bounded application-owned browser clipboard and file import/export adapters that execute only after current capability, privacy, user-activation, and authorization checks.

## ADDED Requirements

### Requirement: Feature-specific browser capabilities

r[browser_application_effects.capabilities] Browser clipboard write, file selection/read, and file export/download MUST use separate bounded capability facts, limits, prerequisites, and typed completed/unsupported/rejected/failed outcomes and MUST NOT be represented by a universal platform service.

#### Scenario: Missing prerequisite executes nothing

r[browser_application_effects.capabilities.scenario]
- GIVEN a request is unsupported, denied, insecure, unfocused, missing required user activation, malformed, or above a reviewed bound
- WHEN the browser adapter evaluates it
- THEN no Web API or fallback mechanism MUST execute and a content-free typed outcome MUST return through the application boundary.

### Requirement: Current application authority attaches at execution

r[browser_application_effects.authority] The owning application MUST attach and revalidate current operation identity, model/resource generation, narrow capability, privacy policy, user authorization, and downstream authorization where applicable immediately before a browser effect executes.

#### Scenario: Equal values do not attach authority

r[browser_application_effects.authority.scenario]
- GIVEN request IDs, generations, filenames, resource labels, or UUID/string bytes are equal across Rats, browser, and downstream domains
- WHEN an effect is prepared
- THEN only explicitly attached current typed identities and authorization MAY permit execution, and stale, duplicate, wrong-domain, or revoked input MUST produce no effect.

### Requirement: Bounded browser clipboard write

r[browser_application_effects.clipboard_write] A browser clipboard adapter MAY execute an authorized bounded `ClipboardRequest` through the selected secure-context write mechanism and MUST return a later typed outcome without reading clipboard content, retaining handles, or selecting an alternate native/terminal mechanism.

#### Scenario: Clipboard write is direct or visibly degraded

r[browser_application_effects.clipboard_write.scenario]
- GIVEN a current authorized request and exact browser capability state
- WHEN the user-activated write runs
- THEN direct success MUST return completed, cancellation/denial/unavailability/failure MUST remain distinct, and no clipboard read, process command, OSC 52, stdout, or silent fallback may occur.

### Requirement: Bounded browser file import

r[browser_application_effects.file_import] Browser file import MUST begin with explicit user selection, admit only reviewed count/metadata/byte/format bounds, copy approved facts or bytes into a feature-specific snapshot, drop browser handles, and leave final application/downstream validation authoritative.

#### Scenario: Invalid selection creates no snapshot

r[browser_application_effects.file_import.scenario]
- GIVEN selection is cancelled, multiple when only one is allowed, oversized, malformed, undecodable, stale, unauthorized, or from an unsupported mechanism
- WHEN import is evaluated
- THEN no accepted feature snapshot or downstream command MUST be emitted and the prior application state MUST remain unchanged.

### Requirement: Bounded browser file export

r[browser_application_effects.file_export] Browser export MUST consume already prepared finite bytes plus validated supplied filename/media facts, require current user/application authorization, initiate only the selected download mechanism, and release temporary object URLs, listeners, elements, and buffers under finite cleanup policy.

#### Scenario: Export cleanup is deterministic

r[browser_application_effects.file_export.scenario]
- GIVEN export succeeds, is cancelled, is rejected before execution, fails during browser setup, or the component unmounts
- WHEN cleanup runs
- THEN owned temporary resources MUST be released at most once, no alternate persistence/network path may run, and outcome MUST not expose exported content or browser handles.

### Requirement: Mounted browser effects pilot

r[browser_application_effects.mounted_pilot] A maintained pilot MUST route one clipboard-write and one file import/export flow through production-linked Meteorite application messages, observe accepted outcomes in an exact browser, and keep reusable components data-only.

#### Scenario: Event delivery does not prove an effect

r[browser_application_effects.mounted_pilot.scenario]
- GIVEN a browser click/change event is dispatched
- WHEN the pilot runs
- THEN evidence MUST observe the current authorized request and typed mechanism outcome; event dispatch, a DOM label, or a prepared payload alone MUST NOT count as effect completion.

### Requirement: Browser effect evidence privacy

r[browser_application_effects.privacy] Checked browser-effect receipts and diagnostics MUST exclude clipboard/file bytes, arbitrary filenames and paths, object URLs, DOM/JS/browser handles, permission payloads, raw exceptions, credentials, ambient page data, and downstream secrets.

#### Scenario: Private content is rejected from artifacts

r[browser_application_effects.privacy.scenario]
- GIVEN an effect processes repository fixture bytes or user-selected content
- WHEN artifacts and diagnostics are normalized
- THEN only allowlisted scenario/identity/capability/outcome, bounded byte-count/media-class, and hash facts MAY remain, and unexpected content MUST fail evidence publication.

### Requirement: Browser application effects verification

r[browser_application_effects.verification] Validation MUST include capability/authority unit tests, exact WASM build, mounted direct and negative browser scenarios, no-fallback/source scans, finite cleanup, privacy bounds, host-effect inventory freshness, reusable dependency boundaries, and Cairn gates.

#### Scenario: Pilot does not widen browser support

r[browser_application_effects.verification.scenario]
- GIVEN the pilot passes in one exact browser
- WHEN closeout is published
- THEN support MUST remain limited to the tested mechanisms/scenarios and MUST NOT imply clipboard read, directories, persistent handles, network transfer, native effects, all browsers, security certification, downstream authorization, or release readiness.
