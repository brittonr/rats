## Context

Primitive values currently carry several incompatible meanings:

- Ratcore animation uses milliseconds and progress in `0..=10_000` but exposes raw integers.
- Notification records compare caller-supplied creation, update, expiry, and `now` values without a type proving they share a timeline.
- `met-cache` accepts MiB at construction, stores bytes, and records computation milliseconds.
- Layout and widget code clamps ratios and percentages repeatedly, sometimes after accepting NaN or infinity.
- `rat-typst::Dimension` represents both points and em.
- Knowledge agenda validation accepts any `YYYY-DD-DD`-shaped digits, while `rat-agenda::Date` has public invalid states and can index by an invalid month.

The objective is not to hide all arithmetic. It is to make units and invariants explicit at public, persistence, and cross-module boundaries and unwrap only inside the owning implementation.

## Decisions

### 1. Inventory semantics before choosing types

**Choice:** For each candidate field record its domain, scale/unit, finite requirement, inclusive/exclusive bounds, zero policy, overflow policy, comparison timeline, persistence encoding, and whether invalid values must remain representable for diagnostics.

**Rationale:** A percentage that allows `0` and `100` is not interchangeable with a split ratio that must exclude both edges, even if both can be converted to a unit interval.

### 2. Prefer standard types where they express the contract

**Choice:** Use `std::time::Duration` for elapsed/duration quantities when it does not harm target compatibility. Use focused wrappers only when serialization scale, bounded range, or domain distinction is not expressed by the standard type.

Absolute or caller-ordered notification values use a distinct `NotificationTime` (or equivalently named) type rather than `Duration`. Its ordering and shared-timeline requirement are documented without falsely claiming Unix seconds or milliseconds if the current contract does not define an epoch.

**Rationale:** Standard duration arithmetic avoids proliferating `Millis` wrappers, while absolute and elapsed time remain different domains.

### 3. Keep arithmetic representation private

**Choice:** Validated wrappers have private fields and expose named constructors/accessors such as `ByteSize::from_bytes`, `ByteSize::from_mib`, `Percent::try_from_u8`, `UnitInterval::try_from_f64`, and `TypstPoints::try_new`. Internal loops, interpolation, atomics, and renderer calculations may use primitives after explicit extraction.

**Rationale:** Newtypes protect boundaries; forcing wrapper arithmetic through every local expression adds noise without additional safety.

### 4. Reject non-finite values explicitly

**Choice:** Float-backed values validate finiteness before range checks. NaN and infinities never reach `clamp`, ordering, serialization, or geometry arithmetic as accepted values. Positive aspect ratios and nonnegative pixel extents receive domain-specific constructors.

**Rationale:** Floating-point `clamp` and comparisons do not provide a clear invariant for NaN, and silent fallback obscures malformed input.

### 5. Use separate scales for percent and normalized progress

**Choice:** Human percent values, unit-interval ratios, and animation progress retain distinct types when their scales or edge policies differ. Conversion is named and checked. Animation's `0..=10_000` representation becomes an opaque normalized-progress type so easing functions cannot accept arbitrary `u32` values. Activity percent becomes bounded to `0..=100`.

**Rationale:** A single `Progress(f64)` would lose exact existing scales and edge semantics.

### 6. Introduce byte size at cache API boundaries

**Choice:** `ByteSize` uses checked/saturating operations appropriate to existing cache accounting, with explicit byte and MiB constructors. Cache entries can require nonzero size at validated insertion. Atomic counters store raw bytes internally and convert at accessor boundaries. Computation cost uses `Duration`.

**Rationale:** This eliminates the most direct unit mismatch while retaining efficient atomics.

### 7. Separate Typst points and em

**Choice:** Replace `Dimension` with `TypstPoints` and `TypstEm` (or concise module-local equivalents). Font size is positive points, page margin is nonnegative points, and cell width/height are positive em. Document generation extracts scalar values only when formatting Typst source.

**Rationale:** Field suffixes do not prevent assigning a points constant to an em field.

### 8. Make calendar values fully valid

**Choice:** Introduce a canonical validated date type for knowledge agenda start/end values, with real Gregorian month/day/leap-year checks and canonical `YYYY-MM-DD` formatting/ordering. `rat-agenda` date and time fields become private or use validated components; constructors return `Result` for invalid input instead of public construction or silent clamping. Parsing and persisted raw text fail through deterministic diagnostics.

**Rationale:** Shape-only validation accepts impossible dates, and public components bypass constructor policy.

### 9. Preserve raw input and wire formats at adapters

**Choice:** Persisted/configured DTOs may retain primitive fields in their documented scale. Conversion validates the complete record atomically into operational types. Existing accepted JSON/text remains stable unless a schema version and migration are supplied. Invalid source bytes are retained according to caller recovery policy.

**Rationale:** Validated operational models should not make corrupt external data impossible to report.

### 10. Migrate in focused slices

**Choice:** Implement temporal/progress Ratcore values, cache sizes/durations, layout/widget bounds, Typst units, and calendar values as independently testable slices. A small private macro may derive repetitive traits, but types remain domain-local unless two consumers demonstrably share semantics.

**Rationale:** One cross-workspace quantity module would create unnecessary coupling between UI, cache, document, and calendar crates.

## Validation strategy

- Table-driven constructor/accessor tests for every inclusive/exclusive boundary and zero policy.
- NaN, positive/negative infinity, negative, overfull, overflow, and unsupported scale tests.
- Duration subtraction/delay/completion and normalized easing output tests.
- Byte/MiB exact conversion, nonzero entry size, saturating accounting, and atomic accessor tests.
- Typst default/custom output snapshots proving unit formatting remains equivalent.
- Gregorian valid/invalid dates, leap years, ordering, range endpoints, and parsing/format round trips.
- Raw DTO conversion tests proving invalid data is atomic and accepted wire scales remain stable.
- Static audit of public `_ms`, `_secs`, `_bytes`, `_mb`, `_percent`, ratio/progress, point/em, and date-string primitives with documented exceptions.

## Risks / Trade-offs

- Public constructors becoming fallible will require source migration. Keep fallibility visible rather than restoring silent clamping through `From`.
- `Duration` serialization is not automatically the existing millisecond integer. Persisted DTOs must name their scale.
- Too many nearly identical wrappers can hurt usability. Add a type only where it enforces a unit, range, timeline, or role at a meaningful boundary.
- Exact float-to-rational/progress conversion can change rounding. Preserve and test current user-visible rounding policy.
- Calendar consolidation may cross crate boundaries. Keep the validated core dependency direction explicit and avoid pulling renderer crates into Ratcore.
