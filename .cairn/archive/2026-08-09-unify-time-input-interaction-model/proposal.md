## Why

Subwayrat and Meteorite use `ClockTime`, but they do not share time-input behavior. Subwayrat stores field focus and a partial digit buffer. It also supports field movement and wrapped increments. Meteorite uses two native number inputs and emits each complete valid value.

The implementations can differ for partial input, invalid values, focus movement, external replacement, commit timing, and callback order. A shared reducer can align these decisions while each renderer keeps its native text and focus behavior.

## What Changes

- Define a pure time-input model with accepted time, bounded field drafts, active field, generation, and explicit commit policy.
- Add typed messages for field focus, text replacement, terminal digit entry, increment, decrement, commit, cancel, and external value replacement.
- Return candidate changes, commit requests, and focus requests as typed caller intents.
- Define deterministic behavior for partial digits, invalid ranges, stale input, external replacement, field movement, and wrapped increments.
- Project named hour, separator, and minute parts with edit, validation, action, focus, and semantic facts.
- Adapt `rat-datepicker::TimeInput` and `met-datepicker::TimeInput` to the shared reducer and projection.
- Add terminal, browser, controlled-value, negative-state, and cross-renderer evidence.

## Out of Scope

- Calendar dates, date ranges, recurrence, durations, seconds, time zones, locale data, and free-form temporal parsing.
- Native DOM input selection, input-method-editor lifetime, terminal layout, browser focus execution, styling, and callback execution.
- Reading the system clock or host locale.
- Persistence, scheduling, authorization, and downstream calendar commands.
- A universal form-control or temporal-input trait.

## Impact

- **Files**: a Ratcore time-input module, both date-picker crates, semantic fixtures, inventory, and evidence documentation.
- **Dependencies**: no renderer, clock, locale, time-zone, executor, or I/O dependency enters Ratcore.
- **Compatibility**: adapters preserve controlled Meteorite values and documented Subwayrat immediate-commit behavior.
- **Coordination**: use `ClockTime`, headless component, semantic-tree, backend-input, and application-authority contracts.
- **Testing**: partial input, bounds, field focus, commit order, external replacement, stale generations, renderer parity, lint, and Cairn gates.
