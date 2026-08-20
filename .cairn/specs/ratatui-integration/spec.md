# Ratatui Integration Specification

## Purpose

Defines the `ratatui-integration` capability.

## Requirements

### Requirement: Ratatui coverage inventory
r[ratatui_integration.coverage_inventory] The system MUST publish a checked-in Ratatui coverage inventory that maps Ratatui API families to a stable feature ID, API family, current workspace owner, Subwayrat status, Meteorite or Ratcore relationship where applicable, evidence links, unsupported or divergent reason, and next action for incomplete work.

#### Scenario: Coverage inventory classifies Ratatui surfaces
r[ratatui_integration.coverage_inventory.scenario]
- GIVEN Ratatui API families for widgets, layout, style, text, symbols, buffers, backends, terminal lifecycle, macros, and feature flags
- WHEN the coverage inventory is rendered or validated
- THEN each row classifies the surface as pass-through, wrapped, showcase-only, renderer-owned, unsupported, or needs-evidence with deterministic evidence or a next action.

#### Scenario: Malformed coverage inventory fails safely
r[ratatui_integration.coverage_inventory.validation]
- GIVEN duplicate feature IDs, missing owner fields, unknown statuses, complete rows without evidence, unsupported rows without reasons, or incomplete rows without next actions
- WHEN the coverage inventory is validated
- THEN deterministic diagnostics are returned and malformed rows are not treated as implementation approval.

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

### Requirement: Ratatui primitive coverage
r[ratatui_integration.primitive_coverage] The system SHOULD classify and demonstrate useful Ratatui primitive families for layout, style, text, and symbols, and MUST keep any shared Rats behavior derived from those primitives as pure explicit-input projection or geometry helpers rather than Ratatui buffer or terminal code.

#### Scenario: Primitive examples guide widget authors
r[ratatui_integration.primitive_coverage.scenario]
- GIVEN Ratatui primitives for flexible layout, spacing, row and column iteration, positions, masked text, text conversion, style shorthands, color or palette decisions, and symbol families
- WHEN coverage docs or showcase examples are rendered
- THEN they show deterministic authoring patterns and identify whether each primitive is pass-through, showcased, a shared-helper candidate, unsupported, or needs further evidence.

#### Scenario: Primitive edge cases fail safely
r[ratatui_integration.primitive_coverage.validation]
- GIVEN zero-sized areas, impossible geometry, invalid color strings, empty or masked text, missing symbols, or unsupported primitive features
- WHEN primitive coverage examples or shared helpers are evaluated
- THEN they clamp, no-op, fallback, or report deterministic diagnostics without panicking or introducing Ratatui buffer dependencies into Ratcore.

### Requirement: Ratatui terminal lifecycle alignment
r[ratatui_integration.terminal_lifecycle] The system SHOULD use Ratatui terminal lifecycle helpers such as `run`, `init`, `try_init`, `restore`, `try_restore`, or `init_with_options` in app shells when they preserve required setup, cleanup, mouse capture, resize, and error-handling behavior, and MUST document any manual lifecycle path that remains necessary.

#### Scenario: Application shell initializes and restores safely
r[ratatui_integration.terminal_lifecycle.scenario]
- GIVEN an application shell needs raw mode, drawing, input dispatch, resize redraws, mouse capture, and terminal cleanup
- WHEN the shell starts, runs, and exits through the selected lifecycle path
- THEN the terminal is initialized, interactions continue to work, resize redraws occur through normal draw calls, and cleanup runs on normal exit without leaving app state inconsistent.

#### Scenario: Lifecycle errors fail safely
r[ratatui_integration.terminal_lifecycle.validation]
- GIVEN terminal setup fails, restoration fails, a draw call returns an error, a panic path is exercised where practical, or a lifecycle helper cannot express required mouse capture behavior
- WHEN the lifecycle shell handles the condition
- THEN it returns or records a deterministic error, attempts safe restoration where possible, and documents any intentional manual path instead of silently skipping cleanup.

### Requirement: Inline viewport decision
r[ratatui_integration.inline_viewport_decision] The system MUST decide whether `rat-inline` uses Ratatui's native inline viewport APIs or remains a specialized inline scrollback renderer, and the chosen path MUST preserve scrollback growth, frame diffing, resize behavior, commit callbacks, and compatibility expectations with documented divergence where applicable.

#### Scenario: Inline renderer follows the chosen viewport path
r[ratatui_integration.inline_viewport_decision.scenario]
- GIVEN inline content grows into terminal scrollback and is rebuilt across frames
- WHEN the chosen inline rendering path renders, resizes, and commits old nodes
- THEN it preserves visible content, emits deterministic updates, handles width changes, and fires commit callbacks according to the documented contract.

#### Scenario: Unsupported inline behavior is explicit
r[ratatui_integration.inline_viewport_decision.validation]
- GIVEN zero-height views, shrinking content, backend setup failures, unsupported native inline viewport semantics, or terminal width changes during rendering
- WHEN the inline path handles the condition
- THEN it emits a deterministic no-op, fallback, diagnostic, or documented divergence and avoids corrupting accepted view-tree state.

### Requirement: Ratatui built-in widget coverage
r[ratatui_integration.builtin_widget_coverage] The system SHOULD classify and, where useful, demonstrate Ratatui built-in widget families including data visualization, canvas shapes, calendar display, block decoration, clear/fill primitives, scrollbars, gauges, sparklines, tables/lists/tabs as pass-through comparison points, and Ratatui branding widgets.

#### Scenario: Built-in widgets are discoverable in showcase evidence
r[ratatui_integration.builtin_widget_coverage.scenario]
- GIVEN selected Ratatui built-ins for charts, gauges, canvas, calendar, decoration, scrolling, progress, and branding
- WHEN the coverage matrix or showcase is opened
- THEN each selected family has deterministic evidence showing whether Rats uses it directly, wraps it with additional behavior, demonstrates it for comparison, or intentionally leaves it unsupported.

#### Scenario: Built-in widget edge states fail safely
r[ratatui_integration.builtin_widget_coverage.validation]
- GIVEN empty datasets, invalid chart ranges, tiny render areas, missing labels, unsupported widget features, or built-ins that should remain pass-through only
- WHEN showcase or wrapper validation runs
- THEN the system renders a safe fallback, records an unsupported reason, or emits a deterministic diagnostic without panicking or mutating application-owned state.

### Requirement: Ratatui core dependency boundary
r[ratatui_integration.core_dependency_boundary] The system MUST classify Subwayrat crates that use Ratatui by dependency role and SHOULD depend on `ratatui-core` or `ratatui-widgets` instead of top-level `ratatui` whenever the crate only needs renderer-neutral widget traits, buffers, layout, style, text, symbols, or built-in widget implementations.

#### Scenario: Reusable crate uses the narrowest Ratatui dependency
r[ratatui_integration.core_dependency_boundary.scenario]
- GIVEN a reusable Subwayrat widget crate only renders to buffers and uses layout, style, text, or built-in widgets without terminal lifecycle or backend APIs
- WHEN its dependency boundary is audited and migrated
- THEN it uses the narrowest Ratatui crate that preserves behavior, keeps public APIs stable, and compiles in native and web-consumed validation profiles.

#### Scenario: Backend feature leakage is rejected
r[ratatui_integration.core_dependency_boundary.validation]
- GIVEN a reusable crate accidentally enables a terminal backend feature, reads terminal state, calls initialization helpers, or imports app-shell event APIs
- WHEN dependency-direction validation runs
- THEN the crate is reported as a backend leak unless it is explicitly classified as an app shell or backend adapter with supporting evidence.

### Requirement: Reference-based Ratatui widget implementations
r[ratatui_integration.reference_widget_impls] The system SHOULD implement Ratatui `Widget` or `StatefulWidget` for references to new or refactored Subwayrat widget types when state ownership allows reuse without consuming the widget, while keeping existing public render methods as compatibility shells unless a separate API change removes them.

#### Scenario: Widget reference renders repeatedly
r[ratatui_integration.reference_widget_impls.scenario]
- GIVEN a Subwayrat widget with immutable configuration and external application state where applicable
- WHEN the same widget reference is rendered across multiple frames or buffers
- THEN rendering succeeds without consuming the widget, preserves external state, and produces the same output as the compatibility render path.

#### Scenario: Invalid reference render fails safely
r[ratatui_integration.reference_widget_impls.validation]
- GIVEN zero-area geometry, invalid model state, stale selection, hidden widget state, disabled interaction state, or unsupported overlay composition
- WHEN the reference-based render path is invoked
- THEN it returns a deterministic no-op, fallback, or diagnostic without panicking, mutating accepted model state incorrectly, or requiring terminal backend access.

### Requirement: Ratatui effects dependency boundary
r[ratatui_integration.effects_dependency_boundary] The system MUST keep terminal buffer effect libraries such as TachyonFX scoped to app shells, showcase code, or renderer-owned Subwayrat adapters unless a separate cross-renderer Cairn approves shared animation semantics.

#### Scenario: Terminal effect dependency is scoped
r[ratatui_integration.effects_dependency_boundary.scenario]
- GIVEN Subwayrat wants terminal-cell effects and Meteorite needs DOM/CSS animation semantics
- WHEN TachyonFX is added to the workspace
- THEN the dependency is owned by `rat-showcase` or a Subwayrat renderer adapter, while `ratcore`, Meteorite crates, and default reusable widget crates remain free of TachyonFX requirements.

#### Scenario: Effect dependency leak fails safely
r[ratatui_integration.effects_dependency_boundary.validation]
- GIVEN `ratcore`, a Meteorite crate, or a default reusable Subwayrat widget crate starts depending on TachyonFX without an approved parity Cairn
- WHEN dependency-direction validation or review runs
- THEN the dependency is reported as a renderer-boundary leak with a deterministic next action to move the usage into a renderer adapter or open a parity change.

### Requirement: Ratatui effects feature policy
r[ratatui_integration.effects_feature_policy] The system SHOULD declare TachyonFX with explicit features and SHOULD keep default features disabled unless the selected owner records why default features, runtime effect strings, or DSL parsing are required.

#### Scenario: Effect feature set is explicit
r[ratatui_integration.effects_feature_policy.scenario]
- GIVEN a Subwayrat app shell or adapter needs TachyonFX for native terminal effects
- WHEN the dependency is declared
- THEN the manifest names the selected TachyonFX features, avoids unreviewed default feature expansion, and records whether the DSL feature is unsupported, deferred, or explicitly accepted.

#### Scenario: Unsupported effect feature fails safely
r[ratatui_integration.effects_feature_policy.validation]
- GIVEN a runtime effect string, disabled DSL path, unsupported effect family, zero-sized render area, or missing terminal-effect support is requested
- WHEN the effect adapter evaluates the request
- THEN it produces a deterministic no-op, fallback, or diagnostic instead of panicking, mutating shared state, or requiring Meteorite to mimic terminal-cell semantics.

### Requirement: Paint-only notification widget

r[ratatui_integration.notification_paint_widget] Subwayrat SHALL provide a notification-stack widget that renders immutable shared projection, explicit theme, viewport, and renderer options through `Widget` for a reusable reference.

#### Scenario: Reference rendering is repeatable

r[ratatui_integration.notification_paint_widget.scenario]
- GIVEN one immutable notification projection and one widget reference
- WHEN multiple buffers render it
- THEN output MUST be deterministic and rendering MUST NOT change notification, focus, timer, application, or renderer state.

### Requirement: Notification paint and interaction boundary

r[ratatui_integration.notification_interaction_boundary] Dismissal, action invocation, time observation, scheduling, focus, and effects MUST remain in typed adapters or application shells outside the paint widget.

#### Scenario: Paint cannot execute an action

r[ratatui_integration.notification_interaction_boundary.scenario]
- GIVEN a toast has dismiss and action targets
- WHEN the widget renders it
- THEN it MUST expose paint only, while hit-tested input MUST become a typed command for current application validation.

### Requirement: Renderer-owned notification layout

r[ratatui_integration.notification_layout] Subwayrat MUST own terminal-cell stacking, width, wrapping, clipping, borders, and styles while consuming shared semantic notification facts.

#### Scenario: Narrow stack remains bounded

r[ratatui_integration.notification_layout.scenario]
- GIVEN multiple Unicode notifications and a zero, narrow, or short viewport
- WHEN the stack renders
- THEN all rectangles and wrapped rows MUST remain bounded without panic, grapheme splitting, or mutation of shared state.

### Requirement: Notification render compatibility

r[ratatui_integration.notification_compatibility] Existing Subwayrat notification constructors and render methods MUST delegate through documented compatibility wrappers until removal has a separate migration.

#### Scenario: Compatibility wrapper matches direct widget output

r[ratatui_integration.notification_compatibility.scenario]
- GIVEN equivalent legacy and shared projection inputs
- WHEN both render paths draw the same viewport and theme
- THEN their buffers MUST match except for documented stack or Unicode corrections.

### Requirement: Public notification consumer fixture

r[ratatui_integration.notification_consumer] A non-publishable consumer MUST compile the paint widget and deadline projection through public APIs without private imports or copied source.

#### Scenario: Consumer proves public composition

r[ratatui_integration.notification_consumer.scenario]
- GIVEN an external-style Cargo package with Ratcore, `rat-widgets`, and Ratatui dependencies
- WHEN it compiles a repeated reference render and typed dismissal flow
- THEN compilation MUST succeed without a component runtime, terminal backend feature, or source synchronization script.

### Requirement: Notification paint source adoption and verification

r[ratatui_integration.notification_paint_verification] The change MUST record source adoption and provide deadline, render, mutation, Unicode, compatibility, consumer, adapter, dependency, and focused-package evidence.

#### Scenario: Paint snapshots do not prove lifecycle ownership

r[ratatui_integration.notification_paint_verification.scenario]
- GIVEN all Ratatui buffers match expected output
- WHEN completion is evaluated
- THEN typed command, deadline, no-clock, no-callback, and shared-identity boundary checks MUST also pass.
