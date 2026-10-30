# Iced Native Renderer Specification

## Purpose

Defines the `iced-native-renderer` capability.

## Requirements

### Requirement: Iced dependency audit

r[iced_native_renderer.dependency_audit] The Iced stack MUST record the selected Iced release/revision, license, Rust/MSRV compatibility, native backend and features, default-feature decision, resolved dependency impact, supported platforms, runtime assumptions, and update owner, and MUST update that record whenever the release, features, or backend change.

#### Scenario: Dependency scope is explicit

r[iced_native_renderer.dependency_audit.scenario]
- GIVEN an Iced version and backend are proposed
- WHEN dependency evidence is reviewed
- THEN every enabled feature and native system assumption MUST have a documented need, incompatible or duplicate dependencies MUST be visible, and Iced MUST remain absent from Ratcore and existing renderer default dependencies.

### Requirement: Iced showcase shell

r[iced_native_renderer.pilot_shell] The system SHALL provide the `iced-showcase` application shell and native binary for maintained renderer family `iced` and target `iced-native`, with framework and backend ownership confined to the Iced packages.

#### Scenario: Iced does not alter the other maintained shells

r[iced_native_renderer.pilot_shell.scenario]
- GIVEN the Iced packages are included in the unified workspace
- WHEN the Iced and existing validation profiles run
- THEN the Iced target MUST build and run through its profile while Subwayrat terminal and Ratzilla and Meteorite launch and dependency behavior remain unchanged.

### Requirement: Iced runtime boundary

r[iced_native_renderer.runtime_boundary] Iced messages MAY normalize into Ratcore commands and events and MAY execute returned declarative effects after pure transitions complete, but Iced elements, tasks, subscriptions, events, windows, themes, renderer state, graphics resources, and executors MUST remain renderer-owned.

#### Scenario: Shared semantics do not require a shared executor

r[iced_native_renderer.runtime_boundary.scenario]
- GIVEN an Iced message represents an intent handled by a Ratcore reducer
- WHEN the Iced update path processes it
- THEN accepted or preserved state, effects, diagnostics, and invalidation intent MUST come from the shared transition while task execution and view construction remain in the Iced shell.

### Requirement: Iced theme projection

r[iced_native_renderer.theme_projection] The Iced package MUST map shared semantic theme roles and component states into Iced-owned style values through checked conversion without adding Iced types to Ratcore.

#### Scenario: Invalid theme input fails before style construction

r[iced_native_renderer.theme_projection.scenario]
- GIVEN a shared theme has malformed colors, missing required roles, unsupported values, or stale source metadata
- WHEN the Iced projection is built
- THEN it MUST return deterministic diagnostics and MUST NOT silently substitute unrelated defaults or partially construct an accepted style set.

### Requirement: Iced fixture commitments

r[iced_native_renderer.fixture_slice] Iced MUST project `theme.tokens`, `chrome.shell`, `dialog.basic`, and the workspace-shell positive and negative replay states from shared data, preserving stable identities, state labels, action enablement, focus, task status, effects, and diagnostics while keeping widget markup and layout Iced-owned. Every other built-in fixture MUST appear as an unsupported or missing Iced cell with a reason and next action until it has evidence.

#### Scenario: Unsupported fixtures remain visible

r[iced_native_renderer.fixture_slice.scenario]
- GIVEN the shared catalog contains fixtures outside the supported Iced set
- WHEN Iced fixture coverage is summarized
- THEN only evidenced fixtures MAY be marked supported and every other fixture MUST remain visible with a reason and next action.

### Requirement: Iced input adapters

r[iced_native_renderer.input_adapters] The Iced package MUST normalize the keyboard, text, pointer, wheel, drag/capture, modifier, resize, focus, and close event classes required by its adapters into renderer-neutral inputs with checked coordinate and scale conversion and deterministic unsupported diagnostics.

#### Scenario: Invalid native geometry preserves state

r[iced_native_renderer.input_adapters.scenario]
- GIVEN an Iced event contains NaN, infinite, negative, overflowing, invalid-scale, stale-target, disabled-target, unsupported-button, unsupported-phase, or impossible geometry data
- WHEN the adapter and shared router evaluate it
- THEN they MUST return a stable diagnostic, MUST NOT store the native event in Ratcore, and MUST preserve the last accepted domain state.

### Requirement: Iced replay evidence

r[iced_native_renderer.replay_evidence] The Iced workspace-shell adapter MUST execute existing renderer-neutral positive and negative replay scripts through the authoritative Ratcore model and reducer and MUST bind accepted state, effects, diagnostics, and semantic projection content to deterministic BLAKE3 evidence.

#### Scenario: Replay does not duplicate behavior

r[iced_native_renderer.replay_evidence.scenario]
- GIVEN equivalent workspace-shell scripts run through existing replay and Iced adapters
- WHEN each sequence completes
- THEN authoritative state, focus, task rollups, effects, and diagnostics MUST agree, while Iced layout and semantic artifact formatting remain adapter-owned.

### Requirement: Native Iced render smoke

r[iced_native_renderer.native_smoke] The Iced shell MUST provide bounded native evidence for each claimed windowing path that initializes the selected Iced window and backend, reaches an initial render for fixed fixture IDs, processes at least one application interaction, emits a validated target, version, backend, and result receipt, and exits deterministically.

#### Scenario: Build success is not render success

r[iced_native_renderer.native_smoke.scenario]
- GIVEN the binary compiles but native initialization, display connection, graphics adapter, font loading, first render, interaction, or bounded exit fails
- WHEN smoke validation runs
- THEN native-render status MUST remain incomplete with a diagnostic naming the failed stage and compile evidence MUST NOT satisfy the render requirement.

### Requirement: Iced promotion record

r[iced_native_renderer.promotion_gate] The project MUST record the Iced promotion decision with its named owner, accepted dependency budget, the evidence satisfying each promotion condition, and an owned revisit trigger for every condition that remains unsupported.

#### Scenario: Promotion keeps unproven conditions visible

r[iced_native_renderer.promotion_gate.scenario]
- GIVEN Iced is promoted while a platform path or native accessibility has no receipt
- WHEN the decision record and platform matrix are published
- THEN each such condition MUST be listed as missing or unsupported with an owner, reason, and revisit trigger, and promotion MUST NOT be described as proof of that condition.

### Requirement: Iced dependency boundary

r[iced_native_renderer.boundary] Iced, native windowing, graphics backend, and Iced executor dependencies MUST terminate in the Iced packages `iced-widgets` and `iced-showcase` and MUST NOT enter Ratcore, Subwayrat, Meteorite, or reusable default feature sets.

#### Scenario: Dependency direction remains renderer-owned

r[iced_native_renderer.boundary.scenario]
- GIVEN workspace metadata and source imports are inspected
- WHEN dependency-boundary validation runs
- THEN Ratcore and the other renderer libraries MUST remain free of Iced and native framework types and only the Iced packages MAY own native runtime and graphics resources.

### Requirement: Iced verification

r[iced_native_renderer.verification] The Iced stack MUST publish dependency, theme, fixture, input, adapter, replay, visual, native-smoke, parity, platform, boundary, focused package, lint, and Cairn evidence before closeout, and the Iced profiles MUST run as part of the maintained workspace validation.

#### Scenario: Verification remains bounded and truthful

r[iced_native_renderer.verification.scenario]
- GIVEN the Iced packages are maintained
- WHEN closeout validation runs
- THEN evidence MUST distinguish compile, replay, semantic projection, visual snapshot, and native-render roles, name unsupported capabilities and blockers, preserve existing maintained renderer checks, and MUST NOT claim native accessibility, an unproven platform, or parity for a family that has no adapter.

### Requirement: Iced maintained lifecycle

r[iced_native_renderer.maintained_lifecycle] The renderer registry MUST register family `iced`, target `iced-native`, and the Iced compile, pure-replay, semantic-projection, native-smoke, and visual-snapshot evidence adapters with lifecycle Maintained, and `iced-maintainers` MUST be recorded as the owner of the Iced packages in the host-portability inventory and the promotion record because registry descriptors carry no owner field. Maintained scopes `iced.target` and `iced.evidence` MUST name them, `renderer-parity.default` and `showcase-fixtures.default` MUST require an Iced cell after the Subwayrat and Meteorite cells, and `snapshot-docs.visual` MUST contain the Iced visual adapter and none of the other four. Ratcore MUST contain no Iced framework type.

#### Scenario: A maintained row without Iced evidence fails

r[iced_native_renderer.maintained_lifecycle.scenario]
- GIVEN a maintained parity or fixture row omits its Iced cell, marks the Iced cell complete without evidence, unsupported without a reason, or partial or missing without a next action
- WHEN renderer policy validation runs
- THEN it MUST fail with a stable diagnostic naming the row and Iced family, and the Subwayrat and Meteorite cells and their generated output MUST be unchanged.

### Requirement: Iced widgets package

r[iced_native_renderer.widgets_package] The Iced stack MUST provide the reusable library `iced-widgets` as its stable public package, containing the checked theme projection, input normalization, semantic projection, headless capture, and component adapters, while `iced-showcase` MUST remain the application shell and evidence harness. Public identifiers MUST use the `Iced` prefix without `Pilot`, and every former pilot identifier in Ratcore MUST be renamed by clean cutover with no alias or re-export.

#### Scenario: The library works without the showcase

r[iced_native_renderer.widgets_package.scenario]
- GIVEN an external consumer depends only on `iced-widgets` and Ratcore
- WHEN it builds an Iced element for a shared component family and drives it with normalized input
- THEN it MUST NOT need `iced-showcase`, evidence files, or a native window, and Ratcore MUST NOT depend on either Iced package.

### Requirement: Iced component adapters

r[iced_native_renderer.component_adapters] Each Iced component adapter MUST delegate model construction, reduction, projection, semantics, and diagnostics to the matching Ratcore headless family, MUST convert only normalized Iced input into the shared message and only the shared projection into Iced elements, MUST preserve generation and caller-owned commit semantics, and MUST NOT recompute shared meaning. The required adapter set is tabs, date picker, time input, tree, listbox, menu, and dialog.

#### Scenario: Tabs reproduce the checked adapter receipt

r[iced_native_renderer.component_adapters.scenario]
- GIVEN the canonical tabs state and the keyboard, pointer, and invalid-input script used by the Subwayrat and Meteorite adapters
- WHEN the Iced tabs adapter runs the script
- THEN its receipt MUST be byte-identical to the checked adapter receipt, and malformed, stale, hidden, or disabled input MUST return the shared diagnostic and preserve the accepted state.

### Requirement: Iced support window

r[iced_native_renderer.support_window] The workspace MUST pin Iced to one exact release with an enumerated feature set, MUST confine Iced and its window, graphics, and executor dependencies to the Iced packages, and MUST require any upgrade to be a focused change that updates the dependency audit, regenerates visual artifacts, reruns every Iced rail, and refreshes receipts.

#### Scenario: Pin or feature drift fails the boundary rail

r[iced_native_renderer.support_window.scenario]
- GIVEN the Iced requirement is changed from the exact pin, gains a feature outside the audited set, or appears in a manifest outside the Iced packages
- WHEN the dependency-boundary rail runs
- THEN it MUST fail and name the manifest or feature.

### Requirement: Iced platform matrix

r[iced_native_renderer.platform_matrix] Iced support MUST be claimed per exact target and windowing path only from fresh direct native receipts. The matrix MUST list Linux x86_64 X11, Linux x86_64 Wayland, Windows x86_64 MSVC, and macOS aarch64, and any path without a matching direct receipt MUST remain missing or unsupported with a reason. Xvfb, cross-compilation, semantic, replay, and visual evidence MUST NOT satisfy another path or grade.

#### Scenario: Linux receipts do not support Windows or macOS

r[iced_native_renderer.platform_matrix.scenario]
- GIVEN fresh Linux X11 compile, test, and native-smoke receipts exist and no Windows or macOS receipt exists
- WHEN the platform matrix is evaluated
- THEN the Linux X11 cells MAY be supported and the Windows and macOS cells MUST be missing, and a Wayland cell MUST remain separate from the X11 cell.

### Requirement: Iced accessibility ownership

r[iced_native_renderer.accessibility_ownership] Iced maintainers MUST own the Iced projection of Ratcore semantic snapshots and the Iced keyboard path. The projection MUST validate the snapshot first, emit no nodes for an invalid snapshot, map nodes by stable identity without recomputing role, name, state, relation, or action, and carry an explicit limitation. Native platform accessibility MUST be unsupported while the pinned Iced release exposes no accessibility API and MUST NOT be claimed.

#### Scenario: Semantic projection is not native accessibility

r[iced_native_renderer.accessibility_ownership.scenario]
- GIVEN a valid and an invalid semantic snapshot
- WHEN the Iced projection runs
- THEN the valid snapshot MUST project every node with its shared identity and the invalid snapshot MUST project none and report its issues, and no output MAY be classified as native accessibility or screen-reader evidence.

### Requirement: Iced visual capture

r[iced_native_renderer.visual_capture] Iced visual snapshots MUST be produced by offscreen software rendering at a fixed logical size and scale with an embedded font, MUST bind fixture, adapter, target triple, Iced version, renderer, font identity, size, and BLAKE3 to each PNG artifact, and MUST be byte-exact per exact target. Compile, replay, semantic, and native-smoke bytes MUST NOT satisfy the visual role, and visual bytes MUST NOT satisfy any other role.

#### Scenario: Drifted or relabeled capture fails closed

r[iced_native_renderer.visual_capture.scenario]
- GIVEN a capture whose bytes, size, font, renderer, version, or target differ from its manifest entry, or semantic bytes attached to a visual entry
- WHEN snapshot validation runs
- THEN it MUST fail with a stable diagnostic and MUST NOT re-baseline the artifact.
