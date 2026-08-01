## Why

Several public APIs encode units and bounded values only in field names or comments. Animation duration, delay, and elapsed time are `u32` milliseconds; notification timestamps are undifferentiated `u64`; cache construction accepts mebibytes while storage counters use bytes; progress and percentages use multiple integer and floating-point scales; flexible layout accepts unchecked percentages, pixels, ratios, and thresholds; Typst points and em values share `Dimension = f32`; and knowledge agenda dates are shape-checked strings. Invalid, non-finite, out-of-range, or unit-mismatched values can therefore travel through multiple layers before being clamped or diagnosed.

The workspace already benefits from opaque terminal cell dimensions and validated split ratios. A focused value-type policy can enforce unit and range invariants once while keeping arithmetic primitives inside implementations.

## What Changes

- Inventory public and persisted unit-bearing or bounded primitives and document their scale, valid range, zero policy, ordering, arithmetic, serialization, and invalid-input behavior.
- Use standard `Duration` or focused temporal wrappers for animation and cache durations, and an explicit ordered notification-time type for created/updated/expiry/now values on the same caller-supplied timeline.
- Introduce `ByteSize` at cache boundaries with explicit byte and mebibyte constructors while retaining primitive atomics internally.
- Introduce finite bounded types for percentages, unit intervals, activity progress, ten-thousandth animation progress, positive ratios, nonnegative pixels, and bounded repeater counts where those values cross public model boundaries.
- Replace the Typst `Dimension` alias with unit-specific points and em types and preserve positive versus nonnegative validation.
- Replace shape-only agenda date strings with a validated canonical date value and harden public agenda date/time construction against invalid month, day, hour, and minute values.
- Keep raw malformed configuration/persistence DTOs separate from validated operational models so deterministic diagnostics and recovery remain available.
- Add conversion, arithmetic-boundary, serialization, edge, NaN/infinity, leap-date, and compatibility evidence.

## Out of Scope

- A generic physical-units framework, dimensional-analysis dependency, or one universal numeric wrapper.
- Scalar `X`, `Y`, width, and height wrappers where `Point`, `Size`, `Rect`, or renderer-native geometry already preserves meaning.
- Docking's canonical non-collapsing `SplitRatio`, owned by `type-docking-identities`; this change may provide general percentage/pixel values used by docking constraints.
- Spreadsheet row/column identity, owned by `type-spreadsheet-addresses`.
- Dynamic slider min/max/step validation that depends on a complete runtime range specification.
- Replacing animation effect/easing/playback strings or other closed vocabularies; those should be feature-specific enums rather than newtypes.
- Changing clocks, reading ambient time, or moving storage/renderer effects into pure cores.

## Impact

- **Files**: Ratcore animation, notification/activity, knowledge adapter and invariant modules; `met-cache`, `met-docking` constraints, `met-layout`; `rat-typst`, `rat-agenda`, `rat-datepicker`, progress widgets; tests, examples, and value-type documentation.
- **API compatibility**: unit-bearing public fields and constructors become typed. Primitive compatibility helpers, where retained, are explicit about units and deprecated after callers migrate.
- **Serialization**: accepted wire scales remain stable through DTO conversion or transparent wrappers; incompatible data fails atomically with field-specific diagnostics.
- **Testing**: valid conversions, zero/range policies, overflow, NaN/infinity, byte/MiB conversion, duration arithmetic, percent/progress bounds, valid/invalid calendar dates, Typst output equivalence, focused package checks, and Cairn gates.
