## Phase 1: Inventory and policy

- [ ] [serial] r[validated_value_types.inventory] Inventory selected public and persisted temporal, byte-size, percent, interval, progress, ratio, pixel, Typst, repeater-count, and calendar primitives with units, scales, bounds, zero/finite policy, arithmetic, wire encoding, and consumers.
- [ ] [serial] r[validated_value_types.construction] Define private representation, standard-type reuse, fallible versus infallible construction, primitive access, arithmetic ownership, raw DTO conversion, and exception criteria without creating a universal quantity framework.
- [ ] [parallel] r[validated_value_types.compatibility] Capture accepted serialized values, Typst output, animation progress, cache accounting, layout rounding, activity percent, and agenda/date behavior before migration.

## Phase 2: Temporal, progress, and cache values

- [ ] [serial] r[validated_value_types.temporal] Migrate animation duration/delay/elapsed and cache computation cost to `Duration` or approved focused wrappers, and migrate notification created/updated/expiry/now values to one explicit ordered timeline type.
- [ ] [parallel] r[validated_value_types.temporal.scenario] Test zero/positive duration policy, delays, completion, subtraction, overflow, expiry boundaries, timeline mismatch prevention, and stable raw DTO conversion.
- [ ] [serial] r[validated_value_types.progress] Add finite bounded percent, unit-interval, activity-progress, and ten-thousandth animation-progress types and migrate reducers/projections that currently clamp or trust raw values.
- [ ] [parallel] r[validated_value_types.progress.scenario] Test exact edges, excluded edges where applicable, negative/overfull, NaN/infinity, easing bounds, percentage formatting, and accepted rendering equivalence.
- [ ] [serial] r[validated_value_types.byte_size] Add `ByteSize` with explicit byte/MiB construction, migrate cache public insertion/budget/stat boundaries and computation duration, and keep raw atomic byte counters internal.
- [ ] [parallel] r[validated_value_types.byte_size.scenario] Test exact conversion, nonzero entry requirements, overflow/saturation, replacement accounting, eviction accounting, and accessor round trips.

## Phase 3: Layout, document, and calendar values

- [ ] [serial] r[validated_value_types.layout_values] Migrate selected general layout percentages, nonnegative pixels, positive aspect ratios, snap thresholds, progress widgets, and bounded repeater counts while leaving canonical docking split ratio to its focused Cairn.
- [ ] [parallel] r[validated_value_types.layout_values.scenario] Add finite/range, zero, min/max relation, rounding, tiny-extent, and direct-field-construction regression tests.
- [ ] [serial] r[validated_value_types.typst_units] Replace `rat-typst::Dimension` with points and em types and enforce positive font/cell values and nonnegative margins.
- [ ] [parallel] r[validated_value_types.typst_units.scenario] Compare default and custom generated Typst output, reject mixed/invalid units, and preserve documented formatting precision.
- [ ] [serial] r[validated_value_types.calendar] Add fully validated canonical agenda dates and valid time construction, migrate knowledge date ranges and agenda/date-picker consumers, and remove shape-only or silently clamped operational paths.
- [ ] [parallel] r[validated_value_types.calendar.scenario] Test leap years, impossible month/day/hour/minute values, canonical parse/display, ordering, inclusive/exclusive ranges, invalid persisted strings, and atomic workflow diagnostics.

## Phase 4: Compatibility and verification

- [ ] [serial] r[validated_value_types.compatibility] Add explicit primitive compatibility/deprecation helpers and raw DTO conversions, preserve accepted wire scales or version them, and document every intentional rounding or fallibility change.
- [ ] [parallel] r[validated_value_types.raw_boundary] Prove malformed external primitives remain diagnosable and cannot partially enter validated operational state.
- [ ] [parallel] r[validated_value_types.boundary] Audit selected public `_ms`, `_secs`, `_bytes`, `_mb`, `_percent`, ratio/progress, point/em, and calendar-string fields and document intentional local/internal exceptions.
- [ ] [serial] r[validated_value_types.verification] Update invariant and feature evidence; run focused formatting, Ratcore, cache, docking/layout, Typst, agenda/date-picker, widget/showcase, metadata, hygiene/quality, and Cairn checks without replacing invalid-value diagnostics with silent clamps.
