# Pointer Input Routing Specification Delta

## Purpose

Adds an Iced native event normalization boundary for the pilot's pointer and window interactions.

## ADDED Requirements

### Requirement: Iced native input adapter

r[pointer_input_routing.iced_adapter] The Iced pilot SHALL normalize required native pointer, wheel, drag/capture, button, modifier, coordinate, scale, resize, focus, and close events into shared pointer or application inputs while leaving native event lifetimes and window behavior renderer-owned.

#### Scenario: Iced coordinate conversion fails safely

r[pointer_input_routing.iced_adapter.scenario]
- GIVEN an Iced event has valid logical coordinates or invalid NaN, infinite, negative, overflowing, zero-scale, stale-target, disabled-target, unsupported-button, or impossible geometry data
- WHEN normalization and routing run
- THEN valid input MUST preserve target/action semantics and invalid input MUST return a deterministic diagnostic without unchecked casting or domain-state mutation.