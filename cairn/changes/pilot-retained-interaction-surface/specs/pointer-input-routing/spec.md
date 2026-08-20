# Pointer Input Routing Specification Delta

## Purpose

Defines retained hit-map generation and capture cleanup for the private interaction-surface pilot.

## ADDED Requirements

### Requirement: Retained surface pointer routing

r[pointer_input_routing.retained_surface] Normalized pointer input in the showcase pilot MUST route through the immutable hit map from the last committed surface.

#### Scenario: Partial candidate hit map is never visible

r[pointer_input_routing.retained_surface.scenario]
- GIVEN a failed draw produced some candidate regions
- WHEN a pointer event arrives
- THEN routing MUST use the previous committed hit map and MUST NOT select any partial candidate target.

### Requirement: Generation-bound pointer capture

r[pointer_input_routing.retained_capture] Pointer capture MUST store a typed target and its observed surface generation, and surface replacement MUST cancel capture when that target is absent or stale.

#### Scenario: Removed drag target cannot redirect release

r[pointer_input_routing.retained_capture.scenario]
- GIVEN a target captures a drag and a later committed surface removes it
- WHEN move or release arrives
- THEN capture MUST cancel with a diagnostic and the event MUST NOT activate another region.

### Requirement: Retained hit-map validation

r[pointer_input_routing.retained_validation] Candidate hit maps MUST reject duplicate target identities, invalid bounds, invalid modal roots, and unsupported capture relationships before surface commit.

#### Scenario: Invalid candidate preserves previous routing

r[pointer_input_routing.retained_validation.scenario]
- GIVEN a candidate has duplicate targets or a modal capture region without its declared modal root
- WHEN validation runs
- THEN commit MUST fail, diagnostics MUST identify the candidate fault, and previous routing MUST remain unchanged.
