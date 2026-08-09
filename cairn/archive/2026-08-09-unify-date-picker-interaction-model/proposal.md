## Why

Subwayrat and Meteorite share `CalDate`, but they do not share date-picker behavior. Subwayrat mutates selected date and displayed month through terminal actions. Meteorite stores displayed year and month in signals, synchronizes them from properties, and selects dates in DOM callbacks.

The implementations can differ at month boundaries, external value replacement, focus, confirmation, cancellation, and invalid input. A shared date-picker reducer can align these decisions while renderers retain native input and layout behavior.

## What Changes

- Define a pure date-picker model with active date, displayed month, caller-controlled selected date, today, bounds, week-start policy, and input generation.
- Add typed messages for day, week, and month navigation, direct date focus, activation, confirm, cancel, external value replacement, and policy replacement.
- Define deterministic repair for month boundaries, range bounds, leap years, external updates, and stale messages.
- Return date selection and close behavior as typed caller intents.
- Project calendar rows, day cells, labels, active and selected facts, actions, and semantic-tree records.
- Adapt `rat-datepicker` calendar and Meteorite `DatePicker` to the same reducer and projection.
- Add keyboard, pointer, external-update, range, and cross-renderer evidence.

## Out of Scope

- Time input, date ranges, recurrence, timezone conversion, locale data, parsing free text, or calendar-provider integration.
- Reading the system clock or inferring today, locale, week start, holidays, or timezone from the host.
- Shared DOM focus execution, terminal layout, popup placement, styling, or callback execution.
- Application persistence, authorization, scheduling effects, or downstream calendar commands.
- A universal form-control or temporal-input trait.

## Impact

- **Files**: a Ratcore date-picker interaction module, `rat-datepicker`, `met-datepicker`, semantic fixtures, headless inventory, and evidence documentation.
- **Dependencies**: no chrono, locale, timezone, browser, terminal, Dioxus, Ratatui, clock, async, or I/O dependency enters Ratcore.
- **Compatibility**: existing selected-date mutation and Meteorite controlled properties need adapters with documented callback order.
- **Coordination**: consume `CalDate`, validated values, semantic-tree, backend-input, headless, and Dioxus command-model contracts.
- **Testing**: leap years, month edges, range bounds, external replacement, stale input, selection authority, keyboard and pointer parity, semantics, focused packages, lint, and Cairn gates.
