## Why

Subwayrat notification rendering uses a mutable application-facing type with direct render methods. Ratcore already projects stable toast items from shared notification state.

The current notification core also has expiry facts but no pure helper that identifies the next future expiry. Each host must scan the records or use a fixed timer.

A paint-only Ratatui widget can consume an immutable notification projection. A separate adapter can own messages, scheduling, focus, input, and application authority.

## What Changes

- Inventory Ratcore notification projections, Subwayrat notification rendering, Meteorite toast adapters, host timers, and compatibility callers.
- Add a pure `next_notification_deadline` projection over explicit notification state and caller-supplied time.
- Add a paint-only Subwayrat notification-stack widget that implements `Widget` for a reusable reference.
- Make the widget consume immutable projection, theme, viewport, and renderer options only.
- Keep dismissal, action invocation, time observation, scheduling, and effects in typed adapters or application shells.
- Preserve current render methods through compatibility wrappers.
- Add a standalone consumer compile fixture and render-equivalence tests.
- Record the pinned `ratcn` paint-widget and toast references with source-adoption details.

## Out of Scope

- A universal component trait, retained component tree, callback registry, executor, timer service, or shared renderer runtime.
- Replacement of Dioxus toast primitives or browser-native overlay behavior.
- Notification ingestion, persistence, authorization, external delivery, or operating-system notifications.
- Manual source-copy installation.

## Impact

- **Files**: Ratcore notification projections, `rat-widgets` notification rendering, compatibility methods, consumer fixtures, and evidence documentation.
- **Dependencies**: no runtime, executor, channel, clock, browser, or new renderer dependency enters Ratcore.
- **Compatibility**: current `Notification` render methods remain available and delegate to the paint widget.
- **Testing**: repeated reference rendering, zero and narrow areas, stacked wrapping, expiry deadlines, persistent records, expired records, and typed commands.
