# Validated value types

This slice makes units, finite/range policy, and calendar validity explicit where primitive values cross selected public, persistence, or renderer boundaries. Primitive arithmetic remains inside each owning implementation. It does **not** introduce a generic units framework.

## Boundary inventory

| Domain / owner | Previous primitive | Operational type | Unit / scale and bounds | Zero, finite, arithmetic, and ordering policy | Raw / wire compatibility | Consumers |
| --- | --- | --- | --- | --- | --- | --- |
| Ratcore animation duration, delay, elapsed | public `u32` milliseconds | `std::time::Duration`, `AnimationTime`, `AnimationDuration`, `AnimationDelay` | elapsed duration; duration is positive, delay/elapsed are nonnegative | `AnimationIntent::new` rejects zero duration; `AnimationDuration::try_millis` rejects zero; subtraction uses checked delay removal; reduced-motion division cannot create a zero duration; completion saturates at full progress | `RawAnimationTiming` and the explicitly named `new_ms`, `with_delay_ms`, and `advance_animation_ms` boundaries retain millisecond scale | Ratcore reducer, clockless player, Subwayrat TachyonFX projection, Meteorite CSS projection |
| Ratcore animation progress | public `u32` | `NormalizedAnimationProgress` | exact inclusive ten-thousandths, `0..=10_000` | construction rejects overfull values; integer easing stays bounded; output preserves prior integer rounding | `get()` exposes the historical ten-thousandth scalar only at adapter/output boundaries | animation projections, parity hashes, both showcases |
| Notification ordering | unrelated `u64` fields/arguments | `NotificationTime` | caller-owned ordered timeline tick; no implied epoch or wall-clock unit | every created/updated/expiry/now comparison requires the same nominal type; expiry remains `expires_at <= now`; no ambient clock is read | `from_timeline_tick` and `*_at_timeline_tick` helpers explicitly name the unchanged raw scale | notification center validation, toast/status projection, renderer adapters |
| Activity progress | `Option<u8>` | `Option<Percent>` | inclusive human percent `0..=100` | overfull values fail in `try_with_progress_percent`; accepted state is not clamped | accessor returns exact `u8`; no serialized schema changed in this non-persisted model | activity tray and status surfaces |
| Shared normalized widget/layout fraction | unchecked/clamped `f64` | `UnitInterval` | finite inclusive `0.0..=1.0` | NaN, infinity, negative, and overfull values fail before rendering; rounded percent is a named projection | no wire format; compatibility `try_*_fraction` helpers validate before state mutation | Meteorite split props, Subwayrat `ProgressBar`, Ratzilla/showcase adapters |
| Shared clock time | separate hour/minute primitives | `ClockTime` | 24-hour time, hour `0..=23`, minute `0..=59` | impossible components fail; no silent clamping | renderer form input remains raw text until complete conversion succeeds | Meteorite time input, Rat agenda operational time |
| Cache budget, entry size, accounting, statistics | constructor MiB plus public byte counters | `met_cache::ByteSize` | canonical exact bytes; explicit checked `from_mib` conversion | zero is representable for empty statistics but cache budgets below one MiB and zero-sized entries are rejected; add/subtract are saturating; atomics remain private raw bytes | `RawPutEntry` retains historical `size_bytes` and `computation_millis`, returns the original DTO on failure; `new_mib` is explicit | tiered cache insertion, eviction, replacement, clear, statistics |
| Cache computation cost | public `u64` milliseconds | `Duration` | elapsed computation duration | duration arithmetic is saturating at atomic conversion; report uses seconds only for display | raw DTO retains integer milliseconds | eviction score, hit accounting, average cost, display |
| Flexible size percentage | unchecked `SizeValue::Percentage(f32)` | `LayoutFraction` | finite inclusive `0.0..=1.0` | invalid values fail before geometry; serde uses checked `TryFrom<f32>` | enum shape and numeric scalar remain stable for accepted JSON | Meteorite flexible layout constraints |
| Flexible pixel values | unchecked `SizeValue::Pixels(f32)` and thresholds | `PixelExtent` | finite nonnegative pixels | NaN/infinity/negative values fail; zero is allowed; zero parent makes pixel-to-percent conversion unavailable rather than infinite | accepted serde scalar remains unchanged | size constraints and snap threshold policy |
| Flexible aspect ratio | `Option<f32>` | `AspectRatio` | finite strictly positive width/height ratio | zero, negative, NaN, and infinity fail before division | checked serde scalar retains accepted representation | constraint geometry |
| Flexible min/max relation | mutable public fields | private `SizeConstraints` fields plus fallible builders | minimum must not exceed maximum for comparable units | invalid updates return `MinimumExceedsMaximum` and preserve the prior value; geometry inputs are validated before arithmetic | malformed nested numeric serde values fail during deserialization | flexible renderer constraint seam |
| Typst font and page measurements | `Dimension = f32` for points and em | `PositiveTypstPoints`, `TypstPoints`, `TypstEm` | font points and em are finite positive; page-margin points are finite nonnegative | invalid values fail before `Options` mutation or document generation; points and em are not assignment-compatible | named `try_with_*_pt/em` helpers accept prior scalars; formatter preserves prior integer/fraction text | `rat-typst` prelude/document exporter |
| Gregorian agenda dates | public or shape-checked components/strings | `CalDate` | canonical years `0001..=9999`, valid Gregorian month/day/leap policy | private components; fallible construction/parsing; total ordering; derived day/month arithmetic clamps only valid calendar transitions and saturates at supported year bounds | `RawKnowledgeAgendaItem` retains source strings; validation is complete and atomic; accepted text remains `YYYY-MM-DD` | Ratcore knowledge workflow, Rat agenda, both date pickers |
| Agenda ranges and times | unchecked ranges and clamped time construction | private `DateRange`, shared `ClockTime` | range start inclusive/end exclusive and strictly increasing; valid 24-hour time | malformed ranges/times fail before filtering or rendering | no persisted schema in this slice | Rat agenda data source/state/rendering |
| Repeater count | mutable `u32` | `RepeaterCount` | inclusive `1..=99` | zero and overfull construction fail; UI increment/decrement saturate within the accepted domain | display remains org-style decimal text such as `++2m` | Subwayrat date-picker repeater |

## Construction and raw-boundary policy

- Operational wrappers have private scalar representation and named constructors/accessors.
- Float-backed constructors test finiteness before range checks. Accepted values never rely on `clamp` to repair NaN or infinity.
- Raw DTOs preserve malformed animation/cache/knowledge input until an atomic conversion succeeds. A failed cache conversion returns the original `RawPutEntry`; a failed knowledge conversion leaves the source `RawKnowledgeAgendaItem` unchanged.
- Standard `Duration` is used for elapsed values. `NotificationTime` remains separate because its scalar is an ordered caller timeline, not an elapsed duration or claimed Unix time.
- Cache atomics and local interpolation/geometry arithmetic deliberately remain primitive after explicit extraction.
- Compatibility helpers include their unit or scale in the name. No blanket primitive `From` implementation silently accepts malformed bounded values.

## Compatibility evidence

- Animation still projects exact ten-thousandth values and uses the previous integer linear/quadratic rounding. Millisecond helpers convert exactly to `Duration`.
- The clockless player uses `AnimationTime`, `AnimationDuration`, and `AnimationDelay` for new lifecycle inputs.
- Cache MiB conversion remains `1 MiB = 1_048_576 bytes`; replacement, eviction, clear, statistics, and display continue accounting in bytes. Accepted raw DTO fields retain byte and millisecond names/scales.
- `TieredCache::put` plans eviction before it mutates anything. A rejected put leaves entries, byte accounting, eviction counters, and the memory-pressure budget unchanged; the replaced key is never its own eviction victim; and an accepted put leaves the cache within the byte budget adapted for that request and within the 10,000-entry bound. A put is rejected only when entries old enough to evict cannot cover the shortfall between the projected size and that budget, so the error reports the shortfall and the evictable bytes.
- `UnitInterval` split projection preserves floor-to-integer percentage behavior and a total of 100. Progress display preserves rounded whole percentages.
- Default/custom Typst output retains `pt`/`em` spelling and previous scalar precision; tests assert default generation plus custom `2pt`, `12pt`, `0.5em`, and `1.25em` output.
- Accepted dates round-trip exactly as canonical `YYYY-MM-DD`; impossible dates and noncanonical text now fail instead of participating in lexical comparison. Agenda date range end remains exclusive, while knowledge item end remains inclusive.
- Repeater output remains unchanged for accepted counts.

## Remaining primitive audit and explicit exceptions

| Primitive boundary | Classification / validation point | Reason retained / next action |
| --- | --- | --- |
| `RawAnimationTiming::{duration_ms, delay_ms}` and animation `*_ms` helpers | raw/compatibility boundary; converted before operational reduction | Preserves the accepted millisecond API scale while making unit extraction explicit. |
| `RawPutEntry::{size_bytes, computation_millis}` and private cache atomics/counters | raw DTO or internal arithmetic | Raw fields preserve recovery bytes; atomics require integer storage. Public insertion/statistics use typed values. |
| Cache hit rate, access frequency, eviction weights, and memory efficiency `f64` | internal/dynamic statistical arithmetic | These are derived metrics with feature-specific relation policy, not independently accepted unit-bearing model fields. |
| Flexible layout tree/operation `ratio: f32` | existing docking split model validates `0.1..=0.9`; renderer arithmetic is local | Canonical docking split identity/range migration belongs to `type-docking-identities`; this change owns general constraint percentages/pixels/aspect ratios only. |
| Renderer `Rect` x/y/width/height and mouse positions | renderer geometry | Geometry types already preserve role; wrapping each scalar adds no boundary invariant. |
| `met-widgets::Progress` value/max signals | renderer-owned dynamic range | Dynamic value/max relation needs a complete reactive range contract; Subwayrat's fixed unit-interval progress boundary was selected here. Invalid Dioxus dynamic-range policy remains an explicit future slice rather than silent shared fallback. |
| Slider min/max/step values | renderer-owned dynamic range | Explicitly out of scope until a complete runtime range specification exists. |
| Display seconds/percent/Typst scalar locals | projection-only arithmetic after validated extraction | Values do not re-enter operational state. |
| `ratcore::query::DateRange` strings | query language atom | Query schema/date grammar is a separate persistence/search contract; knowledge and agenda operational dates are migrated here. |

## Verification

Focused positive and negative evidence covers:

- duration delay/completion, zero duration, explicit millisecond conversion, bounded easing, and reduced-motion behavior;
- clockless animation time roles, time regression, invalid transitions, lifecycle outputs, playback, and schedule intent;
- notification expiry boundaries and overfull activity progress;
- byte/MiB exact conversion, overflow/saturation, zero entry rejection, replacement/clear/eviction accounting, rejected-put atomicity, budget and entry-bound enforcement across replacement and memory pressure, typed statistics, and malformed raw DTO retention;
- finite/range/zero/min-max relation checks for intervals, layout fractions, pixels, aspect ratios, progress bars, and repeaters;
- default/custom Typst generation and NaN/infinity/negative/zero rejection before option mutation;
- Gregorian leap years, impossible dates/times, canonical parse/display/order, range endpoint policy, and malformed raw knowledge conversion.

The focused package commands are recorded in `docs/workspace-validation.md`. Ratcore remains a pure in-memory owner: no renderer, filesystem, process, network, executor, or ambient clock dependency was added.

The root Octet gate was run fail-closed and remains blocked by the unbaselined full-target finding queue, including strict findings in migrated and existing files. No stable ID was added and no lint or baseline was weakened merely to close this Cairn slice.
