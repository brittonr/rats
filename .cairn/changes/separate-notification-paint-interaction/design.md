## Context

Ratcore supplies `NotificationSurfaceProjections` with a toast stack. Subwayrat has a separate `Notification` type that owns content, lifetime facts, and render methods.

Meteorite has a data-driven toast component and browser-native toast primitives. Host code owns time observation and dismissal callbacks.

## Dependencies

This change depends on `make-terminal-text-grapheme-safe`. Notification wrapping must use the accepted terminal-cell helper.

## Reference Source

The design review used `kristoferlund/ratcn` commit `ff399f23dda05751c4774d1d13a8421473db0fdc`. The reviewed files were `toast.rs` and `components/toast.rs`.

Ratcn uses the MIT license. Rats will use its existing notification model and independent widget types. No source region is approved for copying.

## Decisions

### 1. Keep Ratcore notification authority

**Choice:** `NotificationRecord`, lifecycle commands, and surface projections remain the shared semantic source.

The paint widget does not create a second toast model.

**Rationale:** One notification identity must drive toast, inbox, activity, and status surfaces.

### 2. Add a pure deadline projection

**Choice:** `next_notification_deadline(state, now)` returns the earliest future expiry for a visible active notification.

Persistent records and already expired records do not produce a future deadline. The function reads no clock and starts no timer.

**Rationale:** Hosts can schedule one wake-up from explicit facts without fixed polling.

### 3. Add a paint-only reference widget

**Choice:** The Subwayrat widget consumes an immutable toast projection, a theme, a viewport, and renderer options.

`impl Widget for &NotificationStackWidget` supports repeated rendering without consuming the widget. Rendering does not mutate notification or application state.

**Rationale:** Plain Ratatui applications can use the paint layer without an interaction runtime.

### 4. Keep interaction in adapters

**Choice:** Dismissal and action activation emit typed `NotificationCommand` values through the caller's adapter.

The widget stores no callback, clock, timer, executor, focus owner, application payload, or authorization state.

**Rationale:** Rendering cannot authorize notification effects.

### 5. Keep renderer behavior local

**Choice:** Subwayrat owns cell geometry, stacking direction, width, wrapping, borders, and styles.

Meteorite keeps DOM placement, portals, browser focus, and Dioxus callbacks. Both can consume shared semantic projections.

**Rationale:** Shared lifecycle meaning does not require equal markup or cells.

### 6. Preserve compatibility wrappers

**Choice:** Current Subwayrat `Notification` constructors and render methods remain available during migration.

The wrappers build the accepted paint input and delegate to the reference widget. Deprecated paths need a documented replacement before removal.

**Rationale:** The API can improve without an unrelated source break.

### 7. Use a real consumer fixture

**Choice:** A small non-publishable consumer compiles public APIs without private module access.

The fixture does not copy component source and does not claim shadcn-style installation.

**Rationale:** Public usability is stronger evidence than an in-crate unit test.

## Validation Strategy

- Add deadline tests for empty, persistent, future, equal-time, expired, dismissed, and multiple records.
- Render one and multiple toasts through a widget reference.
- Test zero, narrow, and constrained viewports with Unicode content.
- Compare compatibility wrapper buffers with direct widget buffers.
- Prove repeated rendering preserves all accepted state.
- Compile the consumer against public APIs.
- Run Ratcore, `rat-widgets`, Meteorite adapter, WASM, dependency, and Cairn checks.

## Risks

- The legacy `Notification` type has less semantic data than Ratcore records. The adapter must not invent missing authority.
- Stack layout can change current single-toast placement. Compatibility fixtures must bind the initial policy.
- A host can ignore the returned deadline. The API cannot guarantee timely redraw.
