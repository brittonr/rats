# Mobile UI primitives

Meteorite mobile primitives use pure projection helpers plus thin Dioxus shells. The projection helpers take immutable inputs and return display state, bounds, diagnostics, and typed intents without reading DOM state, browser globals, clocks, or mutating caller-owned data.

| Primitive | Evidence |
| --- | --- |
| ActionSheet | Groups normal, destructive, disabled, and cancel actions; rejects duplicate IDs, missing cancel, missing destructive role metadata, and stale selections. |
| MobileAppBar / TopAppBar | Projects safe-top title, subtitle, back affordance, actions, and disabled/narrow diagnostics. |
| BottomNavigation / MobileTabBar | Projects visible routes, selected route, badges, safe-bottom height, route intents, missing/hidden/overflow diagnostics. |
| BottomSheet | Projects detents, current panel bounds, drag progress, dismiss/drag intents, and invalid detent/stale pointer diagnostics. |
| FloatingActionButton / SpeedDial | Projects safe-area-aware anchor, expanded secondary actions, collision checks, and action intents. |
| PullToRefresh | Projects pull progress, armed/cancel state, refresh intent, and disabled/nested-scroll/non-primary/in-flight diagnostics. |
| SafeArea / KeyboardAvoidingView | Projects protected insets, keyboard-aware content bounds, and invalid/occluded viewport diagnostics. |
| MobileSearchBar | Projects normalized query, suggestions, recents, submit/select/cancel intents, stale-result and keyboard diagnostics. |
| SegmentedControl / FilterChips | Projects single-select and multi-toggle choices with badges, disabled state, overflow, and stale selection diagnostics. |
| SwipeableListItem / SwipeActions | Projects swipe side, reveal width, commit/cancel intent, and stale/disabled/out-of-bounds diagnostics. |

`met-showcase` includes a Mobile UI Primitives section that renders each shell from the same projection data used by tests.
