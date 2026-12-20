# Semantic Lens and Time-Travel File Scrubber Specification Delta

## Purpose

Composes `ratcore::timeline_strip`, `ratcore::scrubber`, `ratcore::query`, and `ratcore::fuzzy` into a pure, zero-IO, Aspen-crate-free Semantic Lens & Time-Travel File Scrubber that scrubs **Aspen World Commits / Prolly Snapshots** (`molten-retention-core`) and `ReplayComplete` capsules from Aspen's Time-Travel Debugger (`trace debug`) at 60 fps+ with zero duplicate storage alongside live multi-facet views across `iced-widgets`, Subwayrat, Meteorite, and mobile shells.

## ADDED Requirements

### Requirement: 60 fps+ Aspen World Commit / Prolly Snapshot & `ReplayComplete` capsule rewind with zero duplicate storage

r[semantic_lens_time_travel_scrubber.snapshot_rewind] `ratcore::timeline_strip` and `ratcore::scrubber` MUST compose into a pure `TimeTravelLensModel` binding continuous `ScrubberInput::{Preview, Release, Cancel}` gestures to discrete immutable **Aspen World Commit / Prolly Snapshot** (`molten-retention-core`) and `trace debug` `ReplayComplete` capsule `TimelineSlot` entries (referencing content-addressed commit/Prolly root digests and capsule IDs with zero duplicate storage or payload cloning inside `ratcore`, plus timestamp labels and semantic `TimelineMarker` diff counts): dragging `Preview` MUST update only the preview cursor/reference without mutating the committed snapshot or emitting write effects, `Release` MUST commit the selected World Commit / Prolly Snapshot / `ReplayComplete` capsule exactly once (emitting a generation-guarded `LoadSnapshotEffect` carrying the immutable root/capsule reference to the thin Aspen adapter), and `Cancel` MUST restore the live HEAD or previously committed snapshot cleanly.

#### Scenario: High-rate 60 fps scrubber preview over Aspen Prolly Snapshots and `ReplayComplete` capsules commits once on release

r[semantic_lens_time_travel_scrubber.snapshot_rewind.scenario]
- GIVEN a `TimeTravelLensModel` referencing 120 immutable Aspen World Commit / Prolly Snapshot roots and `trace debug` `ReplayComplete` capsules currently committed at HEAD (index 119)
- WHEN 60 consecutive `ScrubberInput::Preview` steps scrub down to index 42, followed by `Cancel`, and then a second scrub to index 88 (a `ReplayComplete` capsule) followed by `Release`
- THEN zero commit effects or duplicate payload copies MUST be emitted during the 60 preview steps or after `Cancel` (which restores display index 119), and `Release` MUST emit exactly one `LoadSnapshotEffect` referencing slot 88's immutable Aspen root/capsule ID.

### Requirement: Live multi-facet semantic lenses over `ratcore::query` and `ratcore::fuzzy`

r[semantic_lens_time_travel_scrubber.semantic_lenses] `TimeTravelLensModel` MUST evaluate composable multi-facet file and trace lenses strictly through `ratcore::query` (`QuerySchema`, predicates, facets, sort, and grouping) and `ratcore::fuzzy` (instant ranking) over pure DTO projections from `molten-retention-core` and `trace debug`, supporting facets for host provenance, semantic tags, MIME/kind, source kind (`ProllySnapshot` vs `ReplayComplete`), modified window, and snapshot diff status (`Added`, `Modified`, `Deleted`, `Unchanged`) with deterministic evaluation and zero filesystem or Aspen I/O inside `ratcore`.

#### Scenario: Combining host, tag, and diff-status facets filters Aspen snapshot entries deterministically

r[semantic_lens_time_travel_scrubber.semantic_lenses.scenario]
- GIVEN a projected Aspen Prolly Snapshot record set of 500 file entries across hosts `britton-desktop` and `aspen2`
- WHEN a live semantic lens filters by `host == "aspen2"` AND `diff_status == "Modified"` with fuzzy query `"nickel"`
- THEN `evaluate_records` and `fuzzy_score` MUST return a deterministic, stably-ordered subset matching all predicates and highlight positions, and clearing the fuzzy query MUST restore the full facet-filtered set in one transition.

### Requirement: Virtualized zero-duplicate projection and cross-surface Aspen adapter parity

r[semantic_lens_time_travel_scrubber.virtualized_cross_surface] `iced-widgets` MUST render the Semantic Lens file/trace list via `ratcore::viewport` virtualization alongside `iced-widgets::timeline_strip` and `iced-widgets::scrubber` (with HiDPI-snapped markers and 120 Hz spring scrub-settle), while thin Aspen shell adapters in Wayland, Subwayrat, Meteorite, and mobile MUST resolve `molten-retention-core` Prolly Snapshots and `trace debug` `ReplayComplete` capsules by content-addressed reference with zero duplicate storage, share the exact `TimeTravelLensModel` reducer, and match byte for byte in `rats-sim` replay fixtures, including a 60 fps+ frame-stepping simulation receipt.

#### Scenario: 100,000-entry semantic lens materializes only visible viewport rows and matches across surfaces

r[semantic_lens_time_travel_scrubber.virtualized_cross_surface.scenario]
- GIVEN a 100,000-entry lens fixture scrubbed across 30 immutable Aspen World Commit / Prolly Snapshot slots at 60 fps (`16_667 us` steps) in `rats-sim`
- WHEN Iced, Subwayrat, Meteorite, and mobile adapters run the fixture
- THEN Iced MUST materialize only rows in the active `ratcore::viewport` window with zero duplicate snapshot payload buffers, all four surface model receipts MUST match byte for byte, and stale snapshot hydration replies from skipped preview positions MUST be rejected by `ratcore::task_slots`.
