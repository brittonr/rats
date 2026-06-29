# Workspace Shell Components Specification Delta

## Purpose

Defines Meteorite UI projection requirements for Herdr-inspired workspace shell components.

## Requirements

### Requirement: Meteorite workspace shell view model
r[workspace_shell_components.meteorite.view_model] The system MUST provide a Meteorite-facing workspace shell view model that is derived from shared shell state and contains only renderable workspace, tab, pane, task status, action, and diagnostic data.

#### Scenario: View model omits imperative handles
r[workspace_shell_components.meteorite.view_model.scenario]
- GIVEN an application supplies shared workspace shell state and application-owned task status adapters
- WHEN the Meteorite adapter builds the component view model
- THEN the view model contains renderable state, typed action targets, and diagnostics without terminal handles, process handles, browser globals, sockets, or filesystem state.

### Requirement: Meteorite status sidebar components
r[workspace_shell_components.meteorite.status_sidebar] The system MUST provide Meteorite components for workspace summaries, tab lists, pane status rows, task status badges, and aggregate status counts.

#### Scenario: Sidebar shows mixed workspace status
r[workspace_shell_components.meteorite.status_sidebar.scenario]
- GIVEN a workspace contains panes with working, blocked, done, idle, and unknown task statuses
- WHEN the Meteorite status sidebar renders the workspace
- THEN it shows each pane status, tab-level rollups, workspace-level rollups, and visible unknown-state indicators.

### Requirement: Mouse-first workspace interactions
r[workspace_shell_components.meteorite.mouse_first_interactions] The system SHALL expose mouse-first callbacks for pane focus, tab selection, context-menu commands, and split-control gestures while leaving command validation and state mutation to the shared shell reducer.

#### Scenario: Click focus emits typed intent
r[workspace_shell_components.meteorite.mouse_first_interactions.scenario]
- GIVEN a user clicks a pane row in the Meteorite workspace sidebar
- WHEN the component handles the click
- THEN it emits a typed focus intent for the target pane and does not mutate shared shell state directly.

### Requirement: Action registry command surfaces
r[workspace_shell_components.meteorite.action_registry_surfaces] The system SHALL render workspace command labels, shortcuts, categories, enabled states, focus policy metadata, and disabled diagnostics from action registry projections.

#### Scenario: Context menu uses shared action metadata
r[workspace_shell_components.meteorite.action_registry_surfaces.scenario]
- GIVEN a pane context menu contains split, close, focus, and open-log commands from the action registry
- WHEN Meteorite renders the context menu
- THEN every item uses the shared action ID, label, shortcut, category, enabled state, focus policy, and disabled diagnostic.

### Requirement: Workspace diagnostic rendering
r[workspace_shell_components.meteorite.diagnostics] The system MUST render missing adapters, stale live IDs, unsupported status providers, restore failures, and disabled actions as visible diagnostics in the workspace shell UI.

#### Scenario: Unsupported provider remains visible
r[workspace_shell_components.meteorite.diagnostics.scenario]
- GIVEN an application does not provide an authoritative status adapter for a pane
- WHEN the workspace shell components render the pane
- THEN the UI shows an unknown or unsupported status diagnostic instead of hiding the pane or guessing status from renderer output.

### Requirement: Meteorite workspace shell showcase
r[workspace_shell_components.meteorite.showcase] The system SHOULD include `met-showcase` coverage for normal and diagnostic workspace shell states using the shared view model.

#### Scenario: Showcase demonstrates normal and edge states
r[workspace_shell_components.meteorite.showcase.scenario]
- GIVEN `met-showcase` includes the workspace shell component demo
- WHEN the showcase renders normal and diagnostic states
- THEN it displays mixed task statuses, focus selection, context-menu action metadata, stale-ID diagnostics, missing-adapter diagnostics, and disabled-action diagnostics.
