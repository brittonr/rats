# Workspace Validation Specification Delta

## Purpose

Adds a workspace validation profile or documented evidence row for full mouse support.

## Requirements

### Requirement: Full mouse support validation profile
r[workspace_validation.full_mouse_support_profile] The system SHOULD expose a repository-owned validation profile or documented validation row for full mouse support that covers shared pointer tests, renderer adapter tests, docking drag/resize tests, replay fixtures, Subwayrat web smoke, terminal/native smoke where practical, Meteorite adapter/component checks, diagnostics, and Cairn gates.

#### Scenario: Validation profile separates unsupported backend capability from failure
r[workspace_validation.full_mouse_support_profile.scenario]
- GIVEN a full mouse support validation run encounters a terminal or browser backend capability that is unavailable in the current environment
- WHEN validation records the result
- THEN it distinguishes unavailable backend capability, repository test failure, unsupported surface, and complete support with explicit evidence and next action fields.
