# Semantic Lens and Time-Travel File Scrubber Specification Delta

## Purpose

Composes `ratcore::timeline_strip`, `ratcore::scrubber`, `ratcore::query`, and `ratcore::fuzzy` into a pure Semantic Lens & Time-Travel File Scrubber replacing folder-only file managers with 60 fps+ immutable snapshot rewind and live multi-facet views across `iced-widgets`, Subwayrat, Meteorite, and mobile shells.

## ADDED Requirements

### Requirement: 60 fps+ immutable snapshot timeline rewind with non-mutating preview

r[semantic_lens_time_travel_scrubber.snapshot_rewind] `ratcore::timeline_strip` and `ratcore::scrubber` MUST compose into a pure `TimeTravelLensModel` binding continuous `ScrubberInput::{Preview, Release, Cancel}` gestures to discrete immutable snapshot `TimelineSlot` entries (carrying snapshot ID, timestamp label, and semantic `TimelineMarker` diff counts): dragging `Preview` MUST update only the preview snapshot pointer without mutating the committed snapshot or emitting write effects, `Release` MUST commit the selected snapshot exactly once (emitting a generation-guarded `LoadSnapshotEffect`), and `Cancel` MUST restore the live HEAD or previously committed snapshot cleanly.

#### Scenario: High-rate 60 fps scrubber preview commits once on release and restores HEAD on cancel

r[semantic_lens_time_travel_scrubber.snapshot_rewind.scenario]
- GIVEN a `TimeTravelLensModel` with 120 immutable snapshots currently committed at HEAD (index 119)
- WHEN 60 consecutive `ScrubberInput::Preview` steps scrub down to index 42, followed by `Cancel`, and then a second scrub to index 88 followed by `Release`
- THEN zero commit effects MUST be emitted during the 60 preview steps or after `Cancel` (which restores display index 119), and `Release` MUST emit exactly one `LoadSnapshotEffect` for snapshot index 88.

### Requirement: Live multi-facet semantic lenses over `ratcore::query` and `ratcore::fuzzy`

r[semantic_lens_time_travel_scrubber.semantic_lenses] `TimeTravelLensModel` MUST evaluate composable multi-facet file lenses strictly through `ratcore::query` (`QuerySchema`, predicates, facets, sort, and grouping) and `ratcore::fuzzy` (instant ranking), supporting facets for host provenance, semantic tags, MIME/kind, modified window, and snapshot diff status (`Added`, `Modified`, `Deleted`, `Unchanged`) with deterministic evaluation and zero filesystem I/O inside `ratcore`.

#### Scenario: Combining host, tag, and diff-status facets filters snapshot entries deterministically

r[semantic_lens_time_travel_scrubber.semantic_lenses.scenario]
- GIVEN a snapshot record set of 500 file entries across hosts `britton-desktop` and `aspen2`
- WHEN a live semantic lens filters by `host == "aspen2"` AND `diff_status == "Modified"` with fuzzy query `"nickel"`
- THEN `evaluate_records` and `fuzzy_score` MUST return a deterministic, stably-ordered subset matching all predicates and highlight positions, and clearing the fuzzy query MUST restore the full facet-filtered set in one transition.

### Requirement: Virtualized projection and cross-surface parity

r[semantic_lens_time_travel_scrubber.virtualized_cross_surface] `iced-widgets` MUST render the Semantic Lens file list via `ratcore::viewport` virtualization alongside `iced-widgets::timeline_strip` and `iced-widgets::scrubber` (with HiDPI-snapped markers and 120 Hz spring scrub-settle), while Subwayrat, Meteorite, and mobile shells MUST share the exact `TimeTravelLensModel` reducer and match byte for byte in `rats-sim` replay fixtures, including a 60 fps+ frame-stepping simulation receipt.

#### Scenario: 100,000-entry semantic lens materializes only visible viewport rows and matches across surfaces

r[semantic_lens_time_travel_scrubber.virtualized_cross_surface.scenario]
- GIVEN a 100,000-entry lens fixture scrubbed across 30 snapshots at 60 fps (`16_667 us` steps) in `rats-sim`
- WHEN Iced, Subwayrat, Meteorite, and mobile adapters run the fixture
- THEN Iced MUST materialize only rows in the active `ratcore::viewport` window, all four surface model receipts MUST match byte for byte, and stale snapshot hydration replies from skipped preview positions MUST be rejected by `ratcore::task_slots`.
