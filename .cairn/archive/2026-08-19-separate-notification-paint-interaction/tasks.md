## Phase 1: Inventory and baseline

- [x] [serial] r[notification_activity_center.paint_source] Inventory Ratcore notification state, Subwayrat rendering, Meteorite adapters, host timers, commands, and compatibility callers.
- [x] [parallel] r[notification_activity_center.paint_source.scenario] Trace one notification identity through toast, inbox, activity, status, and renderer paint inputs.
- [x] [serial] r[ratatui_integration.notification_paint_verification] Record pinned `ratcn` toast references, MIT terms, copied regions, rejected runtime coupling, and notice result.
- [x] [parallel] r[ratatui_integration.notification_paint_verification.scenario] Add repeated-render and deadline tests. Run them and record the pre-change API or behavior failures.

## Phase 2: Shared deadline projection

- [x] [serial] r[notification_activity_center.next_deadline] Add `next_notification_deadline` over explicit shared state and caller-supplied time.
- [x] [parallel] r[notification_activity_center.next_deadline.scenario] Test empty, persistent, dismissed, expired, equal-time, future, and multiple-expiry records.

## Phase 3: Paint widget and adapter

- [x] [serial] r[ratatui_integration.notification_paint_widget] Add an immutable notification-stack widget and implement `Widget` for a reusable reference.
- [x] [parallel] r[ratatui_integration.notification_paint_widget.scenario] Render the same widget reference repeatedly and prove all accepted state remains unchanged.
- [x] [serial] r[ratatui_integration.notification_layout] Add terminal stacking, clipping, theme, border, and accepted grapheme-safe wrapping policy.
- [x] [parallel] r[ratatui_integration.notification_layout.scenario] Test zero, narrow, short, stacked, and Unicode viewports without overflow or panic.
- [x] [serial] r[ratatui_integration.notification_interaction_boundary] Route hit-tested dismissal and action input into typed notification commands outside paint.
- [x] [parallel] r[ratatui_integration.notification_interaction_boundary.scenario] Prove the widget stores no callback, clock, timer, executor, payload, focus owner, or authorization state.

## Phase 4: Compatibility and consumer evidence

- [x] [serial] r[ratatui_integration.notification_compatibility] Delegate legacy constructors and render methods through documented compatibility wrappers.
- [x] [parallel] r[ratatui_integration.notification_compatibility.scenario] Compare direct widget and compatibility wrapper buffers for equivalent inputs.
- [x] [serial] r[ratatui_integration.notification_consumer] Add a non-publishable external-style consumer for public projection, deadline, widget, and command APIs.
- [x] [parallel] r[ratatui_integration.notification_consumer.scenario] Compile the consumer without private imports, source copies, runtime dependencies, or terminal backend features.
- [x] [parallel] r[ratatui_integration.notification_paint_verification] Run Ratcore, `rat-widgets`, Meteorite adapter, WASM, dependency, format, Clippy, and Cairn checks.
