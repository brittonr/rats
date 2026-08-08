# Mounted Tabs Conformance Specification

## Purpose

Defines bounded mounted browser and native-terminal conformance evidence for the existing shared tabs family while preserving shared state, renderer lifecycle, focus, evidence-role, privacy, dependency, and application-authority boundaries.

## ADDED Requirements

### Requirement: Freya testing-pattern source audit

r[mounted_tabs_conformance.source_audit] The system MUST pin the reviewed Freya revision and license, identify the exact testing surfaces reviewed, record independently adapted mount/deliver/settle/observe concepts, identify copied regions or explicitly state that none were copied, and reject Freya framework/runtime coupling.

#### Scenario: Freya remains reference material rather than a dependency

r[mounted_tabs_conformance.source_audit.scenario]
- GIVEN mounted tabs conformance is built or validated
- WHEN workspace metadata, source, lockfile, fixture, and generated artifact boundaries are inspected
- THEN no Freya, Freya-testing, Skia, Torin, Ragnarok, Freya runtime/tree type, copied source region, or mutable sibling checkout MUST be required, and any future copied region MUST be separately identified with its applicable MIT notice.

### Requirement: Existing tabs evidence baseline

r[mounted_tabs_conformance.baseline] The system MUST inventory the authoritative shared tabs model/reducer/projection/semantics, maintained adapter and mounted component paths, exact renderer targets, existing hashes and package checks, and every pre-change focus/runtime evidence gap before changing support status.

#### Scenario: Semantic evidence cannot satisfy the mounted baseline

r[mounted_tabs_conformance.baseline.scenario]
- GIVEN a pure transition receipt, semantic hash, DOM attribute record, route summary, screenshot, Ratatui test buffer, experimental renderer receipt, or stale runtime artifact exists
- WHEN the mounted baseline is classified
- THEN it MUST remain non-mounted or retain its actual evidence class and MUST NOT satisfy a maintained browser-focus or direct native-terminal runtime cell.

### Requirement: Closed mounted tabs scenarios

r[mounted_tabs_conformance.scenarios] The system MUST define a finite versioned tabs-only mounted scenario manifest using existing stable tab, panel, focus, semantic, renderer-target, and adapter identities and MUST NOT introduce a generic component value, arbitrary query/assertion language, property bag, callback, or public driver trait.

#### Scenario: Normal, edge, and malformed mounted objectives remain explicit

r[mounted_tabs_conformance.scenarios.scenario]
- GIVEN horizontal manual or automatic tabs, vertical tabs, disabled or hidden triggers, pointer activation, focus entry or loss, stale or unsupported input, catalog repair or remount, and cleanup objectives
- WHEN the manifest is validated
- THEN every objective MUST name accepted initial state and ordered expected facts, while duplicate IDs, unknown targets, excessive steps, stale generations, impossible expectations, missing cleanup, and unsupported evidence claims MUST fail before a renderer launches.

### Requirement: Production tabs path is the sole behavior oracle

r[mounted_tabs_conformance.production_path] Mounted fixtures MUST construct accepted existing tabs data, invoke the production renderer adapter and focused component, consume `TabsProjection`, and route `SelectionProposed` through an explicit caller `CommitSelection`; a harness MUST NOT mutate tabs state, select or repair identities, or construct semantic output independently.

#### Scenario: Controlled selection remains controlled when mounted

r[mounted_tabs_conformance.production_path.scenario]
- GIVEN manual, automatic, pointer, replacement, and rejected-input scenarios
- WHEN a mounted renderer delivers the scenario
- THEN focus and transition ordering MUST come from `reduce_tabs`, selection MUST change only after the focused caller handles a production proposal, rejection MUST preserve prior accepted state, and the resulting semantic identity MUST agree with the authoritative shared fixture.

### Requirement: Mounted Meteorite tabs driver

r[mounted_tabs_conformance.meteorite_driver] A focused Meteorite driver MUST build and mount the production Dioxus tabs path in the pinned browser target, deliver bounded browser key and pointer events, and correlate actual DOM focus to stable fixture semantic identities without using DOM text or a hand-authored alternate tabs tree as the oracle.

#### Scenario: Browser input and focus lifecycle are observed through the mounted component

r[mounted_tabs_conformance.meteorite_driver.scenario]
- GIVEN a valid mounted tabs scenario or a browser/mount/focus failure
- WHEN the browser driver runs
- THEN it MUST distinguish build, readiness, event delivery, accepted generation, DOM focus correlation, redraw, remount, timeout, browser/protocol failure, ambiguous correlation, and cleanup outcomes; only the complete expected path MAY pass, and automation-delivered input MUST NOT be labeled hardware input or screen-reader behavior.

### Requirement: Mounted Subwayrat tabs driver

r[mounted_tabs_conformance.subwayrat_driver] A focused Subwayrat driver MUST run the production projected tab bar in a real PTY on an exact admitted native target, route concrete Crossterm events through `SubwayTabsAdapter` and the application update path, render through Ratatui, and observe accepted generation plus focus presentation without retaining raw terminal bytes in checked evidence.

#### Scenario: Test backends cannot substitute for direct terminal runtime

r[mounted_tabs_conformance.subwayrat_driver.scenario]
- GIVEN unit replay, a Ratatui `TestBackend`, regular-file redirection, a mismatched target, malformed terminal input, PTY setup or resize failure, early exit, source closure, timeout, or cleanup failure
- WHEN direct terminal conformance is evaluated
- THEN the result MUST remain semantic, simulated, blocked, failed, timed out, or cleanup-failed as applicable and MUST NOT publish a passing direct native-terminal runtime receipt.

### Requirement: Generation-bound deterministic settlement

r[mounted_tabs_conformance.settlement] Renderer drivers MUST settle on explicit mount, accepted-generation, rendered-frame, and cleanup markers under finite external lifecycle deadlines; semantic success and normalized receipt bytes MUST NOT depend on sleeps, ambient timestamps, unrestricted polling output, or stale files.

#### Scenario: Repeated mounted runs normalize identically

r[mounted_tabs_conformance.settlement.scenario]
- GIVEN the same source, scenario, target, adapter, browser or PTY mechanism, and explicit fixture inputs
- WHEN each mounted driver runs repeatedly
- THEN normalized receipts MUST be byte-identical, while missing markers, sleep-only readiness, stale fallback, timeout, or post-cleanup mutation MUST remain non-passing.

### Requirement: Bounded mounted tabs receipts

r[mounted_tabs_conformance.receipts] Checked receipts MUST contain bounded schema and scenario identity, source identity, exact target and adapter identity, event-delivery class, initial and final accepted generation, selected and focused tab identities, ordered transition classes, semantic snapshot hash, renderer-local focus observation, typed diagnostics, cleanup status, and canonical body hash.

#### Scenario: Evidence roles and target scopes cannot be relabeled

r[mounted_tabs_conformance.receipts.scenario]
- GIVEN a pure semantic receipt, mounted browser focus receipt, native PTY receipt, browser accessibility-tree receipt, visual artifact, hardware-input claim, or assistive-technology claim
- WHEN receipt validation or renderer status aggregation runs
- THEN each MUST retain its exact role and target, wrong or stale identities/hashes/order/state MUST fail, and no receipt MAY satisfy a different role, renderer target, browser engine, operating system, or maintained component family.

### Requirement: Mounted fixture privacy

r[mounted_tabs_conformance.privacy] Mounted conformance artifacts MUST contain only finite repository fixture identities, closed state/event/status/diagnostic values, bounded tool and target identities, generations, and hashes and MUST exclude raw DOM or HTML, accessibility objects, terminal input/output bytes, screenshots, arbitrary labels or user text, paths, environment, credentials, handles, timestamps, process output, and unrestricted errors.

#### Scenario: Unexpected runtime material fails closed

r[mounted_tabs_conformance.privacy.scenario]
- GIVEN a driver observes unexpected text, raw protocol or terminal material, an unknown metadata field, or data exceeding node, event, text, diagnostic, or artifact bounds
- WHEN normalization or receipt generation runs
- THEN the artifact MUST be rejected or content-freely diagnosed, the unexpected material MUST NOT be published, and no prior receipt MAY be reused as success.

### Requirement: Renderer and authority boundary

r[mounted_tabs_conformance.boundary] Ratcore and reusable/default component packages MUST remain independent of renderer frameworks, browser automation, PTY/process lifecycle, executors, ambient clocks, filesystem acquisition, Freya/Skia, arbitrary inspection/query APIs, platform objects, and application/downstream effect authority; those mechanisms MUST remain in focused fixture shells or standalone evidence tooling.

#### Scenario: Runtime observation grants no application authority

r[mounted_tabs_conformance.boundary.scenario]
- GIVEN a mounted driver observes a focused or selected tab
- WHEN ordinary packages build without evidence tooling or a caller considers an application action
- THEN the observation MUST NOT mutate accepted state outside the production reducer, execute an effect, persist or repair state, attach external identity/revision/capability/authorization, expand a maintained scope, or require browser/PTY tooling for ordinary compilation.

### Requirement: Mounted tabs conformance verification

r[mounted_tabs_conformance.verification] Closeout MUST publish the source audit, baseline, scenario manifest, production-path checks, mounted browser and exact native-terminal receipts, deterministic settlement, privacy and dependency boundaries, focused workspace profiles, documentation, package/runtime results, and Cairn gate evidence with exact limitations.

#### Scenario: Closeout advances only exact mounted tabs cells

r[mounted_tabs_conformance.verification.scenario]
- GIVEN all focused mounted tabs checks pass
- WHEN headless and renderer status is updated
- THEN only the exact evidenced tabs target/capability cells MAY advance, while pixel parity, visual snapshots, hardware input, terminal-native accessibility, screen readers, assistive actions, other browsers or operating systems, unrelated components, native renderer promotion, downstream integration, and whole-product support MUST remain separately evidenced or visibly unsupported/untested.
