# Notification paint widget and interaction boundary

`rat-widgets` now paints notification toasts through one paint-only widget, `rat_widgets::notification_paint::NotificationStackWidget`, over immutable shared Ratcore projections. Dismissal, action invocation, time observation, scheduling, focus, and effects remain in typed adapters or application shells outside paint. Ratcore gained one pure deadline projection, `next_notification_deadline`.

Accepted requirements are in `.cairn/specs/notification-activity-center/spec.md` and `.cairn/specs/ratatui-integration/spec.md`; implementation history is archived with `separate-notification-paint-interaction`.

## Source and dependency record

Revision `ff399f23dda05751c4774d1d13a8421473db0fdc` of `kristoferlund/ratcn` was reviewed as an MIT-licensed behavioral reference for `toast.rs` and `components/toast.rs` (toast paint separation and reference-style repeated rendering). No source region was copied: the widget, layout, wrapping, chrome mapping, and deadline projection are independently authored from the accepted contract and public Ratatui behavior, so no MIT notice distribution obligation was triggered. The `ratcn` runtime, component traits, engine, retained callbacks, two-pass declarations, theme schema, and key map remain unadopted.

No new dependency entered any manifest. `rat-widgets` already depended on `ratcore`, `rat-chrome`, and `ratatui` (default features disabled). Ratcore keeps exactly `blake3`; the consumer fixture adds no dependency beyond the public path/workspace dependencies a third-party consumer would use.

## Inventory

| Owner | State before | Action |
| --- | --- | --- |
| Ratcore `notification_activity_center` | `NotificationRecord`, `NotificationCommand`, `project_notification_surfaces` with toast/inbox/activity/status/action projections; no next-expiry helper | Added `next_notification_deadline(state, now)` and an identity-flow test |
| `rat-widgets` `notification.rs` | Mutable application-facing `Notification` with direct `render`/`render_themed` using ratatui `Paragraph` + `Wrap` (not the accepted terminal-cell helper) | Delegated through compatibility wrappers to the new paint widget; legacy fixed one-row height replaced by content-sized growth and grapheme-safe wrapping (documented corrections) |
| `rat-chrome` `terminal_text` | Accepted grapheme-safe measurement, truncation, and wrapping (`wrap_bounded`) | Consumed unchanged by the paint widget |
| Meteorite `met-overlay` toast | Dioxus/DOM toast with host-owned dismissal callbacks and expiry scan | Success/info/warning toasts publish `role="status"` + `aria-live="polite"`; errors publish `role="alert"` + `aria-live="assertive"` |
| Compatibility callers | `rat-showcase` uses `Notification::*_at` constructors and `render_themed` | Unchanged; short single-line output is byte-identical through the wrapper |

## Deadline projection

r[notification_activity_center.next_deadline]

`next_notification_deadline` returns the earliest future expiry among currently visible active toasts: dismissed, snoozed, acknowledged, persistent (no `expires_at`), and already expired records contribute nothing. It reads no clock, starts no timer, and neither mutates nor prunes state. Covered cases: empty, persistent, dismissed, snoozed, expired, future, equal-time ties (both return the tied instant), multiple future expiries (earliest wins), and unchanged state after projection.

## Paint widget and interaction boundary

r[ratatui_integration.notification_paint_widget], r[ratatui_integration.notification_interaction_boundary]

- `NotificationStackWidget<'a>` holds exactly `&'a [ToastItemProjection]`, three `u16` options, and a `WidgetTheme` of `Color` values. It stores no callback, clock, timer, executor, payload, focus owner, application state, terminal handle, or authorization state; this is visible in the type definition and bound by the mutation test.
- `impl Widget for &NotificationStackWidget` renders one reference repeatedly into `Buffer`s; repeated output is asserted equal and input projections are asserted unchanged (clone comparison).
- Stacking anchors at the viewport top right (shared `TOAST_OFFSET_X/Y` and `POPUP_MARGIN` policy from `popup_chrome`) and stacks downward with a one-row gap; every rect is clamped inside the viewport and toasts that do not fit collapse to zero extent.
- A toast needs one content column and enough remaining rows for its border and every wrapped title row. Without both, its identity remains in the layout with zero height, but it paints no partial border and has no hit target. The stacked 7/8-row and narrow 6/7-column boundary cases exercise collapse and reappearance through public layout, paint, and hit-test APIs.
- Titles wrap through `rat_chrome::terminal_text::wrap_bounded`, the accepted grapheme-safe terminal-cell helper; zero, narrow (1–12 cell), short, stacked, CJK, ZWJ-family, flag, and emoji viewports stay bounded without panic or split clusters.
- `notification_stack_hit` maps a position to the containing toast's shared `NotificationId`; `notification_stack_command` converts a hit plus `NotificationStackIntent::{Dismiss, InvokeAction}` into a typed `NotificationCommand`. Hit testing is geometry only and painting cannot execute an action.

## Live-region status projection

r[notification_activity_center.toast_status_nodes]

`NotificationActivityState::status_nodes` projects every visible toast as one `SemanticRole::Status` node over the `notification.status` surface. The node name and announcement message are the supplied toast title (or the severity label when the title is blank), and error severity selects `Assertive` while every other severity selects `Polite`. `NotificationStackWidget::status_nodes` delegates to the same projection, so a subscriber consumes the reducer's facts rather than reading paint.

This does not make terminal output a platform accessibility tree. It gives the terminal adapter the same shared status events the DOM adapter exposes, and it keeps the paint widget free of clocks, focus, and scheduling.

## Focus and dismissal

r[ratatui_integration.notification_focus_avoidance]

`NotificationStackOptions::focus_avoid` accepts the caller-reported focused-control rect. A toast whose horizontal span overlaps that rect starts below it, so the stack never covers the focused control; callers that cannot report a focused rect keep the existing top-right anchor. The viewport clamp from `8947769` is unchanged and still tested.

Every Meteorite toast carries a dismiss button, and the shared state also exposes the inbox and status-badge projections, so a timer is not the only way to read a toast's information. Auto-expiry remains a caller-supplied observation.

## Compatibility wrappers

r[ratatui_integration.notification_compatibility]

`Notification` constructors, `is_expired_at`, `render`, and `render_themed` remain available and delegate to the paint widget through `to_toast_projection()`. Because legacy notifications carry no shared lifecycle identity, the compatibility projection uses the reserved `LEGACY_NOTIFICATION_PAINT_ID` (documented, tested) and carries no actions; adapters must not route commands from legacy-path hit tests. Documented output corrections versus the removed legacy paint: content-sized height instead of a fixed one-row box and grapheme-safe wrapping. A buffer-equivalence test asserts the wrapper matches the direct widget for equivalent inputs.

## Consumer fixture

r[ratatui_integration.notification_consumer]

`rat-notification-paint-fixture` is a non-publishable workspace member that compiles and runs like a third-party consumer: it projects surfaces, computes the deadline, renders the same widget reference twice into `Buffer`s and asserts equality, hit-tests a toast, and builds a typed dismiss command — all through public APIs with Ratatui default features disabled (no terminal backend feature), no private imports, no copied source, no component runtime, and no synchronization script.

## Validation

Focused commands (from the repository root):

```bash
./subwayrat/.cargo-check.sh test -p ratcore
./subwayrat/.cargo-check.sh test -p rat-widgets
./subwayrat/.cargo-check.sh run -p rat-notification-paint-fixture --quiet
./subwayrat/.cargo-check.sh test -p met-overlay
./subwayrat/.cargo-check.sh fmt -p ratcore -p rat-widgets -p rat-notification-paint-fixture -- --check
./subwayrat/.cargo-check.sh clippy -p ratcore -p rat-widgets -p rat-notification-paint-fixture --all-targets
nix develop ./meteorite -c cargo check --locked -p rat-widgets -p rat-notification-paint-fixture --target wasm32-unknown-unknown
```

- Pre-change failure (red): `ratcore` lib tests failed `E0425: cannot find function next_notification_deadline` (6 errors); `rat-widgets --test notification_paint_widget` failed `E0432` (missing `notification_paint` module) and `E0599: no method to_toast_projection`.
- Post-change (green): Ratcore 600 lib + 28 integration/doc tests; `rat-widgets` 158 unit (unchanged legacy chrome/expiry tests now exercise the delegated path) + 7 new paint tests + doctests; consumer fixture runs and passes; `met-overlay` 10 tests unchanged.
- Clippy: no findings in touched files; the three remaining `notification/activity.rs` findings and the wider ratcore/ratatui findings are pre-existing on `origin/main` (387 errors baseline on the base commit for `-p ratcore --all-targets`).
- WASM: `rat-widgets` and the fixture compile `--target wasm32-unknown-unknown` with locked deps.
- One red-phase test found a real bug before release: collapsed toasts below the viewport kept an unclamped top row, violating the bounded-rect invariant (`outer.bottom() <= viewport.bottom()`); fixed by clamping the stack cursor to the viewport bottom.
