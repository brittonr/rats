# Headless Date-Picker Model

This document records the bounded calendar pilot, ownership inventory, shared policy, compatibility changes, and evidence.

<!-- r[impl date_picker_model.inventory] -->
<!-- r[verify date_picker_model.inventory.scenario] -->
## Ownership inventory

| Fact or operation | Owner before migration | Canonical owner after migration | Renderer or caller state that remains local |
|---|---|---|---|
| Valid date arithmetic | Ratcore `CalDate` | Ratcore `CalDate` | None. |
| Active date and displayed month | Subwayrat selected date; Meteorite display signals | Ratcore `DatePickerState` | DOM or terminal focus execution. |
| Accepted selected date | Subwayrat local state and Meteorite controlled property | Caller-controlled fact in `DatePickerState` | Meteorite property and callback; Subwayrat immediate-commit adapter. |
| Today | Caller with a Meteorite compatibility fallback | Explicit `DatePickerFacts` | Caller chooses the value. Ratcore reads no clock. |
| Minimum, maximum, week start, and repair behavior | Not shared | Explicit facts and `DatePickerPolicy` | Components expose or choose policy values. |
| Day, week, and month movement | Separate terminal actions and browser callbacks | `reduce_date_picker` | Physical key normalization. |
| External selected-value synchronization | Meteorite effect; absent from terminal behavior | `ReplaceFacts` and `ExternalDateSyncPolicy` | Dioxus effect only reports changed controlled facts. |
| Calendar rows and day positions | Separate renderer loops | `project_date_picker` | Ratatui coordinates and DOM markup. |
| Selection, confirmation, cancellation, and close | Direct state mutation or callbacks | Ordered `DatePickerIntent` values | Callback execution and application authority. |
| Accessibility facts | Browser attributes only | Shared semantic snapshot from projected slots | DOM role and attribute mapping. |

The pilot includes calendar date-picker interaction only. It excludes `TimeInput`, date ranges, recurrence, free-text parsing, locale providers, timezone conversion, holidays, and host calendar discovery.

<!-- r[impl date_picker_model.policy] -->
<!-- r[verify date_picker_model.policy.scenario] -->
## Shared policy

1. The caller supplies today, optional minimum and maximum dates, selected value, week start, and generation.
2. Reversed bounds and out-of-range selected values are rejected atomically. Today can be outside selectable bounds because it is a supplied marker, not an accepted selection.
3. Active date, displayed month, and selected date are separate roles.
4. Day movement uses one calendar day. Week movement uses seven days.
5. Month movement preserves the day when possible and clamps it for short months. Leap-year behavior comes from `CalDate`.
6. The default bounds policy clamps navigation to the nearest accepted date. The reject policy preserves state and returns a diagnostic.
7. Navigation changes active date and displayed month. It never changes selected date.
8. Activation returns `SelectionProposed(active)`. Only `CommitSelection` changes the caller-controlled selection.
9. The default external replacement policy synchronizes active date and displayed month when the selected value changes. Updating today or still-satisfied bounds does not reset a browsed month; newly restrictive bounds still clamp the active date. A selected-only policy is also explicit.
10. Replacement facts require a newer generation. Pointer focus and selection commits require the current generation.
11. Confirm returns the selected date when present. Otherwise, it returns the active date. Confirm and cancel then return `CloseRequested`.
12. The projection always contains 42 slots. It derives weekday headers, blanks, day cells, row, column, active, selected, today, disabled, actions, focus facts, and semantics from accepted state.
13. Labels are fixed English labels. They are not a locale support claim.

## Intentional compatibility changes

- Subwayrat keeps its local selected-date API by processing navigation, proposal, and immediate commit in that order.
- Meteorite remains controlled. It calls `on_change` after a proposal and waits for a changed `value` property before the shared selection changes.
- Meteorite month controls now move the active date through shared month-clamping policy. They do not own independent display signals.
- Both adapters support active date independently from selected date.
- The Iced adapter `iced-widgets::date_picker` follows the controlled Meteorite contract. A day press sends `FocusDate` with the generation observed when the view was built and sends `Activate` only if that focus was accepted. The result is a proposal; the caller commits it with the generation it observed. A press built for an older generation or outside the bounds returns the shared rejection and proposes nothing. Disabled days and blank slots publish no press.
- Browser arrow keys move by day or week. Page Up and Page Down move by month. Home and End move to month boundaries.
- Rejected dates do not call selection callbacks and do not mutate selected state.
- Optional confirm, cancel, and close callbacks follow reducer intent order.
- Sunday-first display is explicit. Monday remains the compatibility default.

<!-- r[impl date_picker_model.boundary] -->
<!-- r[verify date_picker_model.boundary.scenario] -->
## Framework and authority boundary

`ratcore/src/headless/date_picker.rs` imports no renderer, physical event, callback, clock, locale, timezone, executor, filesystem, process, network, persistence, or downstream application type.

Subwayrat owns Ratatui layout and drawing. Meteorite owns Dioxus signals, DOM focus, event objects, markup, and callback invocation. Applications must attach current authority before they schedule, persist, or execute any effect from a date intent.

<!-- r[impl date_picker_model.verification] -->
<!-- r[verify date_picker_model.verification.scenario] -->
## Evidence

- Ratcore tests cover leap dates, short months, year limits, day, week, month, bounds, stale generation, invalid replacement, navigation, activation, commit, confirm, cancel, today-only replacement without month jumps, external bounds repair and selection synchronization, fixed grid slots, actions, focus, and semantic validation.
- `rat-datepicker` tests preserve terminal behavior and prove navigation, proposal, and immediate commit order.
- `met-datepicker` tests prove controlled selection, rejected-state preservation, confirmation order, cancellation order, and close order.
- Boundary scans reject clock, locale, timezone, framework, callback, executor, I/O, and application authority in the shared module.
- Focused package tests, full Ratcore tests, touched formatting, strict adapter Clippy, dependency checks, Cairn gates, and strict validation are recorded in `docs/workspace-validation.md`.
- Whole-library Ratcore strict Clippy remains blocked by inherited findings outside the date-picker module. The date-picker gate does not weaken those lints or claim that debt as fixed.

Calendar arithmetic by itself is not completion evidence. Transition, selection authority, adapter, semantic, and negative-state tests must also pass.
