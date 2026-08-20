# Mobile UI Primitives Specification

## Purpose

Defines Meteorite mobile UI primitives that expose renderer-neutral projection state, safe diagnostics, typed intents, thin Dioxus shells, and showcase evidence for mobile-first workflows.

## Requirements

### Requirement: Action sheet projection model
r[mobile_action_sheet.projection_model] The system MUST provide pure renderer-neutral projection helpers for `ActionSheet` that derive grouped actions, action roles, disabled reasons, destructive/cancel ordering, preferred focus, safe-bottom inset, and typed selection/cancel intents from immutable action data without reading DOM state, browser globals, clocks, or mutating application data.

#### Scenario: Action sheet projects grouped actions
r[mobile_action_sheet.projection_model.scenario]
- GIVEN an action sheet opens with grouped normal actions, one destructive action, disabled actions with reasons, and a cancel affordance
- WHEN the projection is computed
- THEN it returns deterministic display state, layout data, accessibility metadata, and typed intents without requiring a Dioxus runtime.

#### Scenario: Action sheet rejects malformed inputs
r[mobile_action_sheet.projection_model.validation]
- GIVEN action identifiers are duplicated, every action is disabled, a required cancel action is missing, a destructive action lacks explicit role metadata, or a selected action is no longer present
- WHEN the projection is computed
- THEN it returns a deterministic diagnostic, hidden affordance, clamp, or no-op intent and leaves accepted application state unchanged.

### Requirement: Action sheet component shell
r[mobile_action_sheet.component_shell] The system SHALL provide a Meteorite shell for `ActionSheet` that renders projection output, uses theme tokens and CSS custom properties, preserves accessibility semantics, and emits typed intents rather than directly mutating application state.

#### Scenario: Action sheet shell emits typed intents
r[mobile_action_sheet.component_shell.scenario]
- GIVEN a valid projection for `ActionSheet` and callbacks supplied by the application shell
- WHEN the component renders and the user activates an enabled action
- THEN the component renders the expected visual state, exposes accessible labels and roles, and emits the expected typed intent to the caller.

#### Scenario: Action sheet shell fails safely
r[mobile_action_sheet.component_shell.validation]
- GIVEN disabled state, stale interaction data, malformed props, unsupported platform input, or a viewport too small for the requested layout
- WHEN the shell renders
- THEN it renders a safe fallback or diagnostic, suppresses unsupported intents, and does not panic or mutate caller-owned state.

### Requirement: Action sheet showcase evidence
r[mobile_action_sheet.showcase_evidence] The system SHOULD include `met-showcase` coverage for `ActionSheet` demonstrating ready, active, disabled, invalid, tiny-viewport, and accessibility states using the same projection data as tests.

#### Scenario: Action sheet showcase demonstrates behavior
r[mobile_action_sheet.showcase_evidence.scenario]
- GIVEN the Meteorite showcase opens the mobile UI section
- WHEN the action sheet example is inspected
- THEN the showcase visibly demonstrates the mobile behavior, emitted intents, and safe diagnostics with enough evidence for future renderer comparisons.

### Requirement: App bar projection model
r[mobile_app_bar.projection_model] The system MUST provide pure renderer-neutral projection helpers for `MobileAppBar` / `TopAppBar` that derive title/subtitle labels, navigation slot, trailing action slots, overflow actions, optional search state, safe-top inset, and typed navigation/action intents from pure input data without reading DOM state, browser globals, clocks, or mutating application data.

#### Scenario: App bar projects route chrome
r[mobile_app_bar.projection_model.scenario]
- GIVEN a route supplies a back affordance, title, subtitle, primary action, secondary actions, and safe-area inset
- WHEN the projection is computed
- THEN it returns deterministic display state, layout data, accessibility metadata, and typed intents without requiring a Dioxus runtime.

#### Scenario: App bar rejects malformed route chrome
r[mobile_app_bar.projection_model.validation]
- GIVEN the title is missing, action identifiers are duplicated, the active route cannot go back, the viewport is too narrow, or an action is disabled
- WHEN the projection is computed
- THEN it returns a deterministic diagnostic, hidden affordance, clamp, or no-op intent and leaves accepted application state unchanged.

### Requirement: App bar component shell
r[mobile_app_bar.component_shell] The system SHALL provide a Meteorite shell for `MobileAppBar` / `TopAppBar` that renders projection output, uses theme tokens and CSS custom properties, preserves accessibility semantics, and emits typed intents rather than directly mutating application state.

#### Scenario: App bar shell emits typed intents
r[mobile_app_bar.component_shell.scenario]
- GIVEN a valid projection for `MobileAppBar` / `TopAppBar` and callbacks supplied by the application shell
- WHEN the component renders and the user activates navigation or an action
- THEN the component renders the expected visual state, exposes accessible labels and roles, and emits the expected typed intent to the caller.

#### Scenario: App bar shell fails safely
r[mobile_app_bar.component_shell.validation]
- GIVEN disabled state, stale interaction data, malformed props, unsupported platform input, or a viewport too small for the requested layout
- WHEN the shell renders
- THEN it renders a safe fallback or diagnostic, suppresses unsupported intents, and does not panic or mutate caller-owned state.

### Requirement: App bar showcase evidence
r[mobile_app_bar.showcase_evidence] The system SHOULD include `met-showcase` coverage for `MobileAppBar` / `TopAppBar` demonstrating ready, active, disabled, invalid, tiny-viewport, and accessibility states using the same projection data as tests.

#### Scenario: App bar showcase demonstrates behavior
r[mobile_app_bar.showcase_evidence.scenario]
- GIVEN the Meteorite showcase opens the mobile UI section
- WHEN the app bar example is inspected
- THEN the showcase visibly demonstrates the mobile behavior, emitted intents, and safe diagnostics with enough evidence for future renderer comparisons.

### Requirement: Bottom navigation projection model
r[mobile_bottom_navigation.projection_model] The system MUST provide pure renderer-neutral projection helpers for `BottomNavigation` / `MobileTabBar` that derive visible nav items, selected route, labels, icons, badges, safe-bottom inset, overflow diagnostics, and route-change intents from an immutable route model without reading DOM state, browser globals, clocks, or mutating application data.

#### Scenario: Bottom navigation projects visible routes
r[mobile_bottom_navigation.projection_model.scenario]
- GIVEN a route set includes visible tabs with icons, labels, notification badges, a selected route, and a bottom safe-area inset
- WHEN the projection is computed
- THEN it returns deterministic display state, layout data, accessibility metadata, and typed intents without requiring a Dioxus runtime.

#### Scenario: Bottom navigation rejects malformed routes
r[mobile_bottom_navigation.projection_model.validation]
- GIVEN the route set is empty, route identifiers are duplicated, the selected route is missing, a hidden route is selected, or a label cannot fit the available width
- WHEN the projection is computed
- THEN it returns a deterministic diagnostic, hidden affordance, clamp, or no-op intent and leaves accepted application state unchanged.

### Requirement: Bottom navigation component shell
r[mobile_bottom_navigation.component_shell] The system SHALL provide a Meteorite shell for `BottomNavigation` / `MobileTabBar` that renders projection output, uses theme tokens and CSS custom properties, preserves accessibility semantics, and emits typed intents rather than directly mutating application state.

#### Scenario: Bottom navigation shell emits route intents
r[mobile_bottom_navigation.component_shell.scenario]
- GIVEN a valid projection for `BottomNavigation` / `MobileTabBar` and callbacks supplied by the application shell
- WHEN the component renders and the user activates a route
- THEN the component renders the expected visual state, exposes accessible labels and roles, and emits the expected typed intent to the caller.

#### Scenario: Bottom navigation shell fails safely
r[mobile_bottom_navigation.component_shell.validation]
- GIVEN disabled state, stale interaction data, malformed props, unsupported platform input, or a viewport too small for the requested layout
- WHEN the shell renders
- THEN it renders a safe fallback or diagnostic, suppresses unsupported intents, and does not panic or mutate caller-owned state.

### Requirement: Bottom navigation showcase evidence
r[mobile_bottom_navigation.showcase_evidence] The system SHOULD include `met-showcase` coverage for `BottomNavigation` / `MobileTabBar` demonstrating ready, active, disabled, invalid, tiny-viewport, and accessibility states using the same projection data as tests.

#### Scenario: Bottom navigation showcase demonstrates behavior
r[mobile_bottom_navigation.showcase_evidence.scenario]
- GIVEN the Meteorite showcase opens the mobile UI section
- WHEN the bottom navigation example is inspected
- THEN the showcase visibly demonstrates the mobile behavior, emitted intents, and safe diagnostics with enough evidence for future renderer comparisons.

### Requirement: Bottom sheet projection model
r[mobile_bottom_sheet.projection_model] The system MUST provide pure renderer-neutral projection helpers for `BottomSheet` that derive sheet detents, current detent, drag progress, scrim visibility, panel bounds, scroll handoff state, dismissal affordances, and typed drag/dismiss intents from pure geometry and pointer inputs without reading DOM state, browser globals, clocks, or mutating application data.

#### Scenario: Bottom sheet projects detents
r[mobile_bottom_sheet.projection_model.scenario]
- GIVEN a modal sheet opens with configured collapsed, intermediate, and expanded detents while the user drags between detents
- WHEN the projection is computed
- THEN it returns deterministic display state, layout data, accessibility metadata, and typed intents without requiring a Dioxus runtime.

#### Scenario: Bottom sheet rejects malformed detents
r[mobile_bottom_sheet.projection_model.validation]
- GIVEN detents are unordered, outside the viewport, duplicated, incompatible with content minimums, paired with a stale pointer capture, or applied to a tiny viewport
- WHEN the projection is computed
- THEN it returns a deterministic diagnostic, hidden affordance, clamp, or no-op intent and leaves accepted application state unchanged.

### Requirement: Bottom sheet component shell
r[mobile_bottom_sheet.component_shell] The system SHALL provide a Meteorite shell for `BottomSheet` that renders projection output, uses theme tokens and CSS custom properties, preserves accessibility semantics, and emits typed intents rather than directly mutating application state.

#### Scenario: Bottom sheet shell emits typed intents
r[mobile_bottom_sheet.component_shell.scenario]
- GIVEN a valid projection for `BottomSheet` and callbacks supplied by the application shell
- WHEN the component renders and the user drags or dismisses
- THEN the component renders the expected visual state, exposes accessible labels and roles, and emits the expected typed intent to the caller.

#### Scenario: Bottom sheet shell fails safely
r[mobile_bottom_sheet.component_shell.validation]
- GIVEN disabled state, stale interaction data, malformed props, unsupported platform input, or a viewport too small for the requested layout
- WHEN the shell renders
- THEN it renders a safe fallback or diagnostic, suppresses unsupported intents, and does not panic or mutate caller-owned state.

### Requirement: Bottom sheet showcase evidence
r[mobile_bottom_sheet.showcase_evidence] The system SHOULD include `met-showcase` coverage for `BottomSheet` demonstrating ready, active, disabled, invalid, tiny-viewport, and accessibility states using the same projection data as tests.

#### Scenario: Bottom sheet showcase demonstrates behavior
r[mobile_bottom_sheet.showcase_evidence.scenario]
- GIVEN the Meteorite showcase opens the mobile UI section
- WHEN the bottom sheet example is inspected
- THEN the showcase visibly demonstrates the mobile behavior, emitted intents, and safe diagnostics with enough evidence for future renderer comparisons.

### Requirement: FAB speed dial projection model
r[mobile_fab_speed_dial.projection_model] The system MUST provide pure renderer-neutral projection helpers for `FloatingActionButton` and `SpeedDial` that derive FAB anchor, safe-area offsets, visibility, disabled state, expanded speed-dial actions, collision avoidance, labels, and typed primary/secondary action intents from pure layout inputs without reading DOM state, browser globals, clocks, or mutating application data.

#### Scenario: FAB speed dial projects safe placement
r[mobile_fab_speed_dial.projection_model.scenario]
- GIVEN a primary create action is anchored above bottom navigation and expands into secondary actions without overlapping the safe area
- WHEN the projection is computed
- THEN it returns deterministic display state, layout data, accessibility metadata, and typed intents without requiring a Dioxus runtime.

#### Scenario: FAB speed dial rejects invalid placement
r[mobile_fab_speed_dial.projection_model.validation]
- GIVEN the primary action is disabled, secondary action identifiers are duplicated, the expanded state has no visible actions, the anchor is offscreen, or a bottom sheet occupies the requested position
- WHEN the projection is computed
- THEN it returns a deterministic diagnostic, hidden affordance, clamp, or no-op intent and leaves accepted application state unchanged.

### Requirement: FAB speed dial component shell
r[mobile_fab_speed_dial.component_shell] The system SHALL provide a Meteorite shell for `FloatingActionButton` and `SpeedDial` that renders projection output, uses theme tokens and CSS custom properties, preserves accessibility semantics, and emits typed intents rather than directly mutating application state.

#### Scenario: FAB speed dial shell emits typed intents
r[mobile_fab_speed_dial.component_shell.scenario]
- GIVEN a valid projection for `FloatingActionButton` and `SpeedDial` and callbacks supplied by the application shell
- WHEN the component renders and the user activates primary or secondary actions
- THEN the component renders the expected visual state, exposes accessible labels and roles, and emits the expected typed intent to the caller.

#### Scenario: FAB speed dial shell fails safely
r[mobile_fab_speed_dial.component_shell.validation]
- GIVEN disabled state, stale interaction data, malformed props, unsupported platform input, or a viewport too small for the requested layout
- WHEN the shell renders
- THEN it renders a safe fallback or diagnostic, suppresses unsupported intents, and does not panic or mutate caller-owned state.

### Requirement: FAB speed dial showcase evidence
r[mobile_fab_speed_dial.showcase_evidence] The system SHOULD include `met-showcase` coverage for `FloatingActionButton` and `SpeedDial` demonstrating ready, active, disabled, invalid, tiny-viewport, and accessibility states using the same projection data as tests.

#### Scenario: FAB speed dial showcase demonstrates behavior
r[mobile_fab_speed_dial.showcase_evidence.scenario]
- GIVEN the Meteorite showcase opens the mobile UI section
- WHEN the FAB speed dial example is inspected
- THEN the showcase visibly demonstrates the mobile behavior, emitted intents, and safe diagnostics with enough evidence for future renderer comparisons.

### Requirement: Pull to refresh projection model
r[mobile_pull_to_refresh.projection_model] The system MUST provide pure renderer-neutral projection helpers for `PullToRefresh` that derive refresh phase, pull distance, configured arm threshold, progress ratio, scroll-at-start eligibility, nested-scroll handoff, refresh-in-flight state, and typed refresh/cancel intents from pure gesture inputs without reading DOM state, browser globals, clocks, or mutating application data.

#### Scenario: Pull to refresh projects armed gesture
r[mobile_pull_to_refresh.projection_model.scenario]
- GIVEN a scroll container is at its start edge and the user drags past the configured refresh threshold before release
- WHEN the projection is computed
- THEN it returns deterministic display state, layout data, accessibility metadata, and typed intents without requiring a Dioxus runtime.

#### Scenario: Pull to refresh rejects unsupported gestures
r[mobile_pull_to_refresh.projection_model.validation]
- GIVEN refresh is disabled, the nested scroller is not at its start edge, a non-primary pointer drags, a refresh is already in flight, or the gesture is canceled before arming
- WHEN the projection is computed
- THEN it returns a deterministic diagnostic, hidden affordance, clamp, or no-op intent and leaves accepted application state unchanged.

### Requirement: Pull to refresh component shell
r[mobile_pull_to_refresh.component_shell] The system SHALL provide a Meteorite shell for `PullToRefresh` that renders projection output, uses theme tokens and CSS custom properties, preserves accessibility semantics, and emits typed intents rather than directly mutating application state.

#### Scenario: Pull to refresh shell emits typed intents
r[mobile_pull_to_refresh.component_shell.scenario]
- GIVEN a valid projection for `PullToRefresh` and callbacks supplied by the application shell
- WHEN the component renders and the user releases an armed gesture
- THEN the component renders the expected visual state, exposes accessible labels and roles, and emits the expected typed intent to the caller.

#### Scenario: Pull to refresh shell fails safely
r[mobile_pull_to_refresh.component_shell.validation]
- GIVEN disabled state, stale interaction data, malformed props, unsupported platform input, or a viewport too small for the requested layout
- WHEN the shell renders
- THEN it renders a safe fallback or diagnostic, suppresses unsupported intents, and does not panic or mutate caller-owned state.

### Requirement: Pull to refresh showcase evidence
r[mobile_pull_to_refresh.showcase_evidence] The system SHOULD include `met-showcase` coverage for `PullToRefresh` demonstrating ready, active, disabled, invalid, tiny-viewport, and accessibility states using the same projection data as tests.

#### Scenario: Pull to refresh showcase demonstrates behavior
r[mobile_pull_to_refresh.showcase_evidence.scenario]
- GIVEN the Meteorite showcase opens the mobile UI section
- WHEN the pull to refresh example is inspected
- THEN the showcase visibly demonstrates the mobile behavior, emitted intents, and safe diagnostics with enough evidence for future renderer comparisons.

### Requirement: Safe area projection model
r[mobile_safe_area.projection_model] The system MUST provide pure renderer-neutral projection helpers for `SafeArea` and `KeyboardAvoidingView` that combine viewport bounds, configured safe-area insets, keyboard occlusion, requested protected edges, and avoidance mode into deterministic content bounds, padding variables, and diagnostics without reading DOM state, browser globals, clocks, or mutating application data.

#### Scenario: Safe area projects keyboard avoidance
r[mobile_safe_area.projection_model.scenario]
- GIVEN a mobile viewport has top and bottom safe insets and the virtual keyboard opens while a focused form field remains visible
- WHEN the projection is computed
- THEN it returns deterministic display state, layout data, accessibility metadata, and typed intents without requiring a Dioxus runtime.

#### Scenario: Safe area rejects malformed geometry
r[mobile_safe_area.projection_model.validation]
- GIVEN safe-area inputs are negative, inverted, larger than the viewport, disabled for requested edges, or paired with a zero-sized viewport
- WHEN the projection is computed
- THEN it returns a deterministic diagnostic, hidden affordance, clamp, or no-op intent and leaves accepted application state unchanged.

### Requirement: Safe area component shell
r[mobile_safe_area.component_shell] The system SHALL provide a Meteorite shell for `SafeArea` and `KeyboardAvoidingView` that renders projection output, uses theme tokens and CSS custom properties, preserves accessibility semantics, and emits typed intents rather than directly mutating application state.

#### Scenario: Safe area shell exposes projected bounds
r[mobile_safe_area.component_shell.scenario]
- GIVEN a valid projection for `SafeArea` and `KeyboardAvoidingView` and callbacks supplied by the application shell
- WHEN the component renders
- THEN the component renders the expected visual state, exposes accessible labels and roles, and emits the expected typed intent to the caller.

#### Scenario: Safe area shell fails safely
r[mobile_safe_area.component_shell.validation]
- GIVEN disabled state, stale interaction data, malformed props, unsupported platform input, or a viewport too small for the requested layout
- WHEN the shell renders
- THEN it renders a safe fallback or diagnostic, suppresses unsupported intents, and does not panic or mutate caller-owned state.

### Requirement: Safe area showcase evidence
r[mobile_safe_area.showcase_evidence] The system SHOULD include `met-showcase` coverage for `SafeArea` and `KeyboardAvoidingView` demonstrating ready, active, disabled, invalid, tiny-viewport, and accessibility states using the same projection data as tests.

#### Scenario: Safe area showcase demonstrates behavior
r[mobile_safe_area.showcase_evidence.scenario]
- GIVEN the Meteorite showcase opens the mobile UI section
- WHEN the safe area example is inspected
- THEN the showcase visibly demonstrates the mobile behavior, emitted intents, and safe diagnostics with enough evidence for future renderer comparisons.

### Requirement: Search bar projection model
r[mobile_search_bar.projection_model] The system MUST provide pure renderer-neutral projection helpers for `MobileSearchBar` that derive query text, normalized query, focus state, clear/cancel visibility, suggestion groups, recent-query rows, keyboard avoidance, stale-result diagnostics, and typed submit/select/cancel intents from pure search state without reading DOM state, browser globals, clocks, or mutating application data.

#### Scenario: Search bar projects query workflow
r[mobile_search_bar.projection_model.scenario]
- GIVEN the user focuses search, types a query, receives suggestions for that query, selects one suggestion, and then cancels back to the previous route
- WHEN the projection is computed
- THEN it returns deterministic display state, layout data, accessibility metadata, and typed intents without requiring a Dioxus runtime.

#### Scenario: Search bar rejects stale or invalid search state
r[mobile_search_bar.projection_model.validation]
- GIVEN suggestions belong to an older query, result identifiers are duplicated, the query violates configured length or character policy, empty submit is disallowed, or the keyboard covers the suggestion list
- WHEN the projection is computed
- THEN it returns a deterministic diagnostic, hidden affordance, clamp, or no-op intent and leaves accepted application state unchanged.

### Requirement: Search bar component shell
r[mobile_search_bar.component_shell] The system SHALL provide a Meteorite shell for `MobileSearchBar` that renders projection output, uses theme tokens and CSS custom properties, preserves accessibility semantics, and emits typed intents rather than directly mutating application state.

#### Scenario: Search bar shell emits typed intents
r[mobile_search_bar.component_shell.scenario]
- GIVEN a valid projection for `MobileSearchBar` and callbacks supplied by the application shell
- WHEN the component renders and the user submits, selects, or cancels
- THEN the component renders the expected visual state, exposes accessible labels and roles, and emits the expected typed intent to the caller.

#### Scenario: Search bar shell fails safely
r[mobile_search_bar.component_shell.validation]
- GIVEN disabled state, stale interaction data, malformed props, unsupported platform input, or a viewport too small for the requested layout
- WHEN the shell renders
- THEN it renders a safe fallback or diagnostic, suppresses unsupported intents, and does not panic or mutate caller-owned state.

### Requirement: Search bar showcase evidence
r[mobile_search_bar.showcase_evidence] The system SHOULD include `met-showcase` coverage for `MobileSearchBar` demonstrating ready, active, disabled, invalid, tiny-viewport, and accessibility states using the same projection data as tests.

#### Scenario: Search bar showcase demonstrates behavior
r[mobile_search_bar.showcase_evidence.scenario]
- GIVEN the Meteorite showcase opens the mobile UI section
- WHEN the search bar example is inspected
- THEN the showcase visibly demonstrates the mobile behavior, emitted intents, and safe diagnostics with enough evidence for future renderer comparisons.

### Requirement: Segmented controls and filter chips projection model
r[mobile_segmented_filter_chips.projection_model] The system MUST provide pure renderer-neutral projection helpers for `SegmentedControl` and `FilterChips` that derive segment/chip items, selected identifiers, disabled reasons, single-select versus multi-select mode, wrap/overflow state, counts/badges, and typed selection intents from immutable option data without reading DOM state, browser globals, clocks, or mutating application data.

#### Scenario: Segmented controls and filter chips project selections
r[mobile_segmented_filter_chips.projection_model.scenario]
- GIVEN a segmented control selects one view mode while filter chips toggle multiple active filters with badges and disabled choices
- WHEN the projection is computed
- THEN it returns deterministic display state, layout data, accessibility metadata, and typed intents without requiring a Dioxus runtime.

#### Scenario: Segmented controls and filter chips reject malformed selections
r[mobile_segmented_filter_chips.projection_model.validation]
- GIVEN option identifiers are duplicated, a required selection is cleared, a selected identifier is missing, a disabled option is toggled, or the chip row cannot fit without configured overflow behavior
- WHEN the projection is computed
- THEN it returns a deterministic diagnostic, hidden affordance, clamp, or no-op intent and leaves accepted application state unchanged.

### Requirement: Segmented controls and filter chips component shell
r[mobile_segmented_filter_chips.component_shell] The system SHALL provide a Meteorite shell for `SegmentedControl` and `FilterChips` that renders projection output, uses theme tokens and CSS custom properties, preserves accessibility semantics, and emits typed intents rather than directly mutating application state.

#### Scenario: Segmented controls and filter chips shells emit typed intents
r[mobile_segmented_filter_chips.component_shell.scenario]
- GIVEN a valid projection for `SegmentedControl` and `FilterChips` and callbacks supplied by the application shell
- WHEN the component renders and the user selects or toggles an item
- THEN the component renders the expected visual state, exposes accessible labels and roles, and emits the expected typed intent to the caller.

#### Scenario: Segmented controls and filter chips shells fail safely
r[mobile_segmented_filter_chips.component_shell.validation]
- GIVEN disabled state, stale interaction data, malformed props, unsupported platform input, or a viewport too small for the requested layout
- WHEN the shell renders
- THEN it renders a safe fallback or diagnostic, suppresses unsupported intents, and does not panic or mutate caller-owned state.

### Requirement: Segmented controls and filter chips showcase evidence
r[mobile_segmented_filter_chips.showcase_evidence] The system SHOULD include `met-showcase` coverage for `SegmentedControl` and `FilterChips` demonstrating ready, active, disabled, invalid, tiny-viewport, and accessibility states using the same projection data as tests.

#### Scenario: Segmented controls and filter chips showcase demonstrates behavior
r[mobile_segmented_filter_chips.showcase_evidence.scenario]
- GIVEN the Meteorite showcase opens the mobile UI section
- WHEN the segmented controls and filter chips examples are inspected
- THEN the showcase visibly demonstrates the mobile behavior, emitted intents, and safe diagnostics with enough evidence for future renderer comparisons.

### Requirement: Swipeable list item projection model
r[mobile_swipeable_list_item.projection_model] The system MUST provide pure renderer-neutral projection helpers for `SwipeableListItem` / `SwipeActions` that derive swipe phase, active pointer, travel distance, revealed side, action reveal widths, commit threshold state, cancel state, and typed action intents from pointer events and row configuration without reading DOM state, browser globals, clocks, or mutating application data.

#### Scenario: Swipeable list item projects committed swipe
r[mobile_swipeable_list_item.projection_model.scenario]
- GIVEN a list row has leading and trailing actions and the user swipes far enough to reveal then commit one trailing action
- WHEN the projection is computed
- THEN it returns deterministic display state, layout data, accessibility metadata, and typed intents without requiring a Dioxus runtime.

#### Scenario: Swipeable list item rejects malformed swipe state
r[mobile_swipeable_list_item.projection_model.validation]
- GIVEN the row is disabled, pointer capture is stale, the swipe reverses direction without actions on that side, travel exceeds configured bounds, or an action disappears before commit
- WHEN the projection is computed
- THEN it returns a deterministic diagnostic, hidden affordance, clamp, or no-op intent and leaves accepted application state unchanged.

### Requirement: Swipeable list item component shell
r[mobile_swipeable_list_item.component_shell] The system SHALL provide a Meteorite shell for `SwipeableListItem` / `SwipeActions` that renders projection output, uses theme tokens and CSS custom properties, preserves accessibility semantics, and emits typed intents rather than directly mutating application state.

#### Scenario: Swipeable list item shell emits typed intents
r[mobile_swipeable_list_item.component_shell.scenario]
- GIVEN a valid projection for `SwipeableListItem` / `SwipeActions` and callbacks supplied by the application shell
- WHEN the component renders and the user commits a swipe action
- THEN the component renders the expected visual state, exposes accessible labels and roles, and emits the expected typed intent to the caller.

#### Scenario: Swipeable list item shell fails safely
r[mobile_swipeable_list_item.component_shell.validation]
- GIVEN disabled state, stale interaction data, malformed props, unsupported platform input, or a viewport too small for the requested layout
- WHEN the shell renders
- THEN it renders a safe fallback or diagnostic, suppresses unsupported intents, and does not panic or mutate caller-owned state.

### Requirement: Swipeable list item showcase evidence
r[mobile_swipeable_list_item.showcase_evidence] The system SHOULD include `met-showcase` coverage for `SwipeableListItem` / `SwipeActions` demonstrating ready, active, disabled, invalid, tiny-viewport, and accessibility states using the same projection data as tests.

#### Scenario: Swipeable list item showcase demonstrates behavior
r[mobile_swipeable_list_item.showcase_evidence.scenario]
- GIVEN the Meteorite showcase opens the mobile UI section
- WHEN the swipeable list item example is inspected
- THEN the showcase visibly demonstrates the mobile behavior, emitted intents, and safe diagnostics with enough evidence for future renderer comparisons.
