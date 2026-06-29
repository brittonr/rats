# Desktop Shell Capability Evidence

This document records the focused implementation evidence for the 2026-06-29 Cairn desktop capability drain.

## Shared pure cores

- `ratcore::pointer_input_routing` defines renderer-neutral pointer events, hit maps, route selection, diagnostics, and Meteorite/Subwayrat route projections.
- `ratcore::docking` now includes window/panel shell validation and geometry plus drag/resize sessions, previews, commits, and renderer projection metadata.
- `ratcore::notification_activity_center` defines notification/activity records, lifecycle commands, toast/inbox/activity/status/action projections, and Meteorite/Subwayrat projection wrappers.
- `ratcore::action_registry` now includes desktop menu schema, validation, focus projection, renderer projection, keybinding editor model, and shortcut edit reducer.
- `ratcore::chrome_primitives` defines Meteorite chrome models and component-shell projections for title bars, menus, toolbars, status bars, breadcrumbs, overlays, and dialogs.
- `met-widgets::chrome` renders those projections through Dioxus components that emit typed action IDs without owning caller content.

## Positive and negative coverage

The ratcore test suite includes positive routes/projections/reducers and negative fail-closed cases for:

- overlapping, hidden, disabled, stale, empty, modal, pass-through, unsupported pointer inputs;
- duplicate/stale/empty/hidden/invalid shell state, tiny geometry, control overflow;
- drag start/update/preview/commit, stale targets, disabled affordances, missing starts, unsupported phases, impossible resizes, canceled sessions;
- notification duplicates, empty titles, malformed actions, expired entries, unsupported severity/status, stale commands, disabled actions, unsupported commands;
- desktop menu hierarchy, separators, checked/radio state, duplicate IDs, missing parents, duplicate mnemonics, radio failures, accelerator conflicts, missing actions;
- keybinding search/change projection, empty registries, disabled actions, duplicate overrides, reserved shortcuts, malformed overrides, conflicts, empty captures, unsupported keys, stale actions;
- Meteorite chrome component projections, caller-owned content slots, duplicate IDs, empty labels, disabled active controls, tiny containers, overflow, missing actions, truncation.

## Renderer boundary

Renderer-specific drawing remains shell-owned. The implemented shared projections expose renderer markers and typed payloads so Meteorite and Subwayrat adapters can consume identical semantics while preserving local DOM/ratatui drawing and event ownership.

Meteorite coverage now includes a `met-showcase` Desktop Chrome section with title bar, menu bar, toolbar, status bar, breadcrumb, overlay-frame, and dialog-frame states. The section surfaces normal, disabled, truncated, tiny, overflow, and diagnostic projections while preserving caller-owned content slots.

## Validation

Baseline before edits: `./tools/check-workspace.sh ratcore` passed.

Post-change focused check: `./tools/check-workspace.sh ratcore` passed.
