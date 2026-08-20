# Validated Value Types Specification Delta

## Purpose

Defines explicit unit, range, finiteness, timeline, and calendar types at public and persisted boundaries while allowing primitive arithmetic inside owning implementations.

## ADDED Requirements

### Requirement: Unit and range inventory

r[validated_value_types.inventory] The system MUST inventory selected unit-bearing and bounded public/persisted primitives, including domain, scale, inclusive or exclusive range, zero policy, finite policy, arithmetic behavior, wire encoding, and consumers before replacing them.

#### Scenario: Similar numbers retain different semantics

r[validated_value_types.inventory.scenario]
- GIVEN milliseconds, timestamps, bytes, mebibytes, percentages, unit intervals, normalized progress, pixels, points, em, counts, and calendar components use primitive numbers
- WHEN the inventory is reviewed
- THEN each field MUST have an explicit semantic contract and MUST NOT be unified solely because its backing representation matches another field.

### Requirement: Validated value construction policy

r[validated_value_types.construction] Boundary value types MUST have private representation, named construction and primitive access, explicit finite/range/zero validation, and arithmetic owned by the relevant domain without requiring a universal units framework.

#### Scenario: Invalid value cannot enter operational state implicitly

r[validated_value_types.construction.scenario]
- GIVEN an out-of-range, non-finite, unit-mismatched, or otherwise invalid primitive value
- WHEN a caller attempts to construct an operational model
- THEN construction MUST fail at an explicit conversion boundary with a deterministic error or diagnostic and MUST NOT succeed through silent `From`, public-field mutation, or unchecked clamping.

### Requirement: Explicit temporal values

r[validated_value_types.temporal] Elapsed and duration quantities MUST use `Duration` or a documented focused wrapper, while notification creation/update/expiry/now values MUST use one explicit ordered timeline type distinct from durations and unrelated counters.

#### Scenario: Temporal arithmetic preserves domains

r[validated_value_types.temporal.scenario]
- GIVEN animation delay/duration/elapsed values, cache computation cost, and notification expiry data
- WHEN reducers compare or calculate them
- THEN duration arithmetic MUST not accept an absolute notification time, notification comparisons MUST require the same documented timeline type, and zero/overflow/expiry policy MUST be deterministic without reading an ambient clock.

### Requirement: Bounded progress and percentage values

r[validated_value_types.progress] Human percentages, unit intervals, activity progress, and normalized animation progress MUST use finite bounded types that preserve their documented scale and edge policy and convert between scales only through named checked operations.

#### Scenario: Non-finite or overfull progress is rejected

r[validated_value_types.progress.scenario]
- GIVEN a progress or ratio input is negative, over its maximum, NaN, or infinite
- WHEN it crosses a public model or projection boundary
- THEN conversion MUST fail deterministically before easing, layout, sorting, formatting, or rendering, while valid edge values follow the domain's inclusive or exclusive policy.

### Requirement: Typed byte sizes

r[validated_value_types.byte_size] Cache budgets, entry sizes, accounting inputs, and public size statistics MUST use a byte-size type with explicit byte and mebibyte construction, while primitive atomics MAY remain internal implementation details.

#### Scenario: Cache units cannot be confused

r[validated_value_types.byte_size.scenario]
- GIVEN a cache budget is configured in mebibytes and entries report bytes
- WHEN the cache inserts, replaces, evicts, and reports statistics
- THEN conversion MUST be explicit and checked, accounting MUST remain consistent in bytes, zero-size policy MUST be enforced, and an MiB value MUST NOT be interpreted directly as bytes.

### Requirement: Validated layout and bounded widget values

r[validated_value_types.layout_values] General layout percentages, pixel extents, aspect ratios, snap thresholds, progress-widget values, and bounded count fields selected by the inventory MUST reject non-finite or invalid values once at construction and expose explicit edge/clamp policy.

#### Scenario: Layout value is validated before geometry

r[validated_value_types.layout_values.scenario]
- GIVEN percentage, pixel, aspect-ratio, threshold, progress, or bounded-count input violates its finite, range, zero, or min/max relation
- WHEN layout or widget state is constructed
- THEN it MUST return a deterministic validation outcome before geometry arithmetic and MUST NOT rely on every renderer to clamp the value independently.

### Requirement: Typst unit separation

r[validated_value_types.typst_units] Typst font size and page margin MUST use a points type, terminal cell dimensions MUST use an em type, and positive versus nonnegative constraints MUST be enforced before document generation.

#### Scenario: Points and em cannot be exchanged

r[validated_value_types.typst_units.scenario]
- GIVEN exporter options contain font, margin, cell-width, and cell-height measurements
- WHEN options are constructed or updated
- THEN points MUST NOT be accepted in em fields or em in points fields without explicit conversion, invalid values MUST fail before output, and accepted defaults MUST preserve equivalent generated Typst.

### Requirement: Validated calendar values

r[validated_value_types.calendar] Knowledge and agenda date/time values MUST represent valid calendar dates and clock times, provide canonical parsing/formatting and ordering, and reject impossible components rather than relying on shape-only strings, public invalid fields, or silent clamping.

#### Scenario: Impossible date fails closed

r[validated_value_types.calendar.scenario]
- GIVEN input contains an invalid month, day, leap date, hour, or minute
- WHEN adapter, parser, or constructor conversion runs
- THEN it MUST return a deterministic field-specific diagnostic, preserve prior accepted agenda/workflow state, and MUST NOT compare or render the value as a valid date/time.

### Requirement: Raw value compatibility boundary

r[validated_value_types.raw_boundary] Persisted and configured DTOs MAY retain documented primitive scales, but conversion into validated operational values MUST be complete and atomic, preserve invalid source data for recovery, and avoid moving storage or clock ownership into pure cores.

#### Scenario: Malformed DTO does not partially convert

r[validated_value_types.raw_boundary.scenario]
- GIVEN a raw record contains valid fields plus one invalid unit, range, non-finite value, or calendar string
- WHEN DTO conversion runs
- THEN the operational record MUST be rejected as a whole with a deterministic diagnostic and the original accepted state or recovery bytes MUST remain available.

### Requirement: Value-type compatibility

r[validated_value_types.compatibility] The migration MUST preserve accepted serialized scales and user-visible rounding/output unless it supplies a versioned migration and documented behavior change, and primitive API compatibility helpers MUST name their units explicitly.

#### Scenario: Existing accepted value remains stable

r[validated_value_types.compatibility.scenario]
- GIVEN an existing valid animation, cache, layout, Typst, or agenda value
- WHEN it is converted through the new boundary and projected or serialized
- THEN its documented semantic value and output MUST remain equivalent, or a versioned migration and evidence MUST name the intentional difference.

### Requirement: Primitive value boundary audit

r[validated_value_types.boundary] Selected public unit-suffixed, ratio/progress, measurement, and calendar-string primitives MUST be migrated or retained only as documented internal arithmetic, renderer geometry, dynamic-range, or raw DTO exceptions.

#### Scenario: Remaining primitive has an owner

r[validated_value_types.boundary.scenario]
- GIVEN a closeout audit finds a selected raw unit or bounded primitive
- WHEN evidence is reviewed
- THEN the value MUST identify its owner, boundary classification, validation point, and reason a newtype or standard type would not improve safety.

### Requirement: Validated value verification

r[validated_value_types.verification] The change MUST publish boundary, overflow, non-finite, unit-conversion, temporal, byte-accounting, Typst-output, calendar, raw-DTO, compatibility, focused package, lint, and Cairn evidence.

#### Scenario: Verification proves invariants and compatibility

r[validated_value_types.verification.scenario]
- GIVEN the selected values have migrated
- WHEN closeout validation runs
- THEN evidence MUST show invalid values fail before operational use, valid values preserve documented semantics and wire/output behavior, primitive arithmetic remains internal, and every remaining raw boundary is explicit.
