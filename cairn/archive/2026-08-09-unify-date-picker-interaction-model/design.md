## Context

Subwayrat `CalendarGridState` stores selected date, displayed month, today, and week start. Its action handler moves the selected date and synchronizes the displayed month.

Meteorite stores displayed year and month in Dioxus signals. It synchronizes display state from a controlled value. Month buttons change display state, and day buttons call the consumer directly.

## Decisions

### 1. Use `CalDate` and explicit calendar facts

**Choice:** The shared model uses the accepted `CalDate` type. The caller supplies today, minimum and maximum dates, week start, and generation.

The reducer does not read a clock, locale, timezone, environment, or browser setting.

**Rationale:** Calendar decisions require explicit and reproducible facts.

### 2. Distinguish active, displayed, and selected dates

**Choice:** The model stores an active date and displayed month. The selected date remains caller-controlled and enters through initialization or commit messages.

Activation returns `SelectionProposed(CalDate)`. A standalone Subwayrat adapter can commit that proposal immediately to preserve its current local ownership.

**Rationale:** Keyboard focus, visible month, and accepted application value are different roles.

### 3. Define semantic navigation

**Choice:** Messages cover previous and next day, week, and month, first and last day of month, direct date focus, activate, confirm, cancel, external selected-date replacement, and policy replacement.

Physical keys, click coordinates, DOM events, and terminal events remain adapter inputs.

**Rationale:** Equivalent semantic navigation can run without a renderer.

### 4. Repair dates deterministically

**Choice:** Month movement uses documented clamping for short months. Range bounds reject or clamp only according to explicit policy.

External selected-date replacement can synchronize active and displayed state through one documented policy. Stale generations and invalid ranges preserve accepted state.

**Rationale:** Hidden clamping and signal effects can produce different dates across renderers.

### 5. Project a complete calendar grid

**Choice:** The projection contains the month label, weekday headers, leading slots, day cells, row and column position, today, selected, active, disabled, and eligible-action facts.

The semantic projection uses grid and date-cell relationships from the same accepted projection. Renderers choose DOM or terminal layout.

**Rationale:** Navigation, rendering, and accessibility must use one calendar computation.

### 6. Keep selection and effects outside Ratcore

**Choice:** The reducer returns selection, confirmation, cancellation, and close intents. It does not call consumers, persist dates, schedule events, or execute downstream commands.

The caller attaches current application authority after it receives an intent.

**Rationale:** A reusable date picker proposes values but does not own application effects.

### 7. Adapt both renderer paths

**Choice:** `rat-datepicker` and `met-datepicker` normalize physical input into shared messages and consume shared projections.

Dioxus signals and Ratatui widget state remain adapter storage. They do not become alternate date-policy owners.

**Rationale:** Cross-renderer value comes from shared transitions, not one shared executor.

### 8. Keep time input separate

**Choice:** This change does not migrate `TimeInput`. A later change can evaluate partial-digit buffers, native numeric input, commit policy, and time-field focus.

**Rationale:** Time text entry has different editing and validation behavior from calendar navigation.

## Validation Strategy

- Test leap years, short months, year edges, range bounds, week starts, and invalid ranges.
- Test navigation, activation, controlled commit, confirmation, cancellation, and external replacement.
- Compare projections, intents, semantics, and diagnostics across browser and terminal adapters.
- Prove that no ambient clock, locale, timezone, renderer, callback, or application authority enters Ratcore.
- Run focused package, formatting, lint, dependency, evidence, and Cairn checks.

## Risks

- Existing renderers use different selection ownership. Compatibility adapters must make commit order explicit.
- Locale support is absent. The projection must not imply translated month or weekday support.
- Date bounds can change active state. Repair policy must not silently commit a new selected date.
