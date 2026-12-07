# Canonical Input Authority Specification Delta

## Purpose

Makes one accepted binding catalog the only key-binding authority for maintained applications and retires the legacy compatibility authorities.

## ADDED Requirements

### Requirement: One catalog dispatches every maintained surface

r[canonical_input_authority.single_catalog] `rat-starter`, `rat-showcase`, `met-showcase`, and `iced-showcase` MUST resolve key input only through an accepted `BindingCatalogSnapshot`, `reduce_key_sequence`, and `dispatch_resolved_binding` or `dispatch_workspace_contextual_key_sequence`, and no application action MUST be selected by any other key-to-action table.

#### Scenario: A user rebinding reaches every surface

r[canonical_input_authority.single_catalog.scenario]
- GIVEN a user catalog layer rebinding `workspace.save` to a two-stroke sequence
- WHEN the same logical strokes are replayed in each maintained application
- THEN each MUST invoke `workspace.save` through contextual dispatch, and the old one-chord binding MUST do nothing.

### Requirement: Descriptor shortcuts are retired

r[canonical_input_authority.descriptor_retirement] `ActionShortcut`, `ActionDescriptor::with_shortcut`, the one-shortcut API of `action/keybinding_editor.rs`, and `binding_catalog_from_registry_defaults` MUST be removed after their defaults move into catalog layers, with no alias or re-export.

#### Scenario: A reintroduced descriptor shortcut fails the rail

r[canonical_input_authority.descriptor_retirement.scenario]
- GIVEN a probe that reintroduces a `shortcut` field on `ActionDescriptor`
- WHEN `cargo xtask check backend-neutral-input` runs
- THEN it MUST fail naming the file and the retired authority.

### Requirement: Local key maps do not dispatch application actions

r[canonical_input_authority.local_maps] `rat-keymap::Map` and widget- or showcase-local modes MUST NOT select application actions; each existing local mode MUST become a catalog layer or be deleted, and widget-local navigation MAY remain only for keys that never produce an `ActionId`.

#### Scenario: Tree navigation stays local, tree actions do not

r[canonical_input_authority.local_maps.scenario]
- GIVEN `rat-tree` arrow-key navigation and a tree "rename" action
- WHEN both are pressed in `rat-showcase`
- THEN navigation MUST be handled by the tree reducer without an `ActionId` and rename MUST arrive through catalog resolution and contextual dispatch.

### Requirement: Displayed shortcuts come from projections

r[canonical_input_authority.display_projection] Menu accelerators, command-palette rows, and shortcut help in every stack MUST be derived from `where_is_action`, `describe_key_sequence`, or `project_binding_command_views`, and preformatted shortcut string fields MUST be removed.

#### Scenario: A shadowed binding is not displayed as active

r[canonical_input_authority.display_projection.scenario]
- GIVEN a binding shadowed by a higher-precedence layer
- WHEN the desktop menu and palette project shortcuts
- THEN they MUST show the winning sequence only and mark the shadowed one with its shadow reason if shown at all.

### Requirement: Leader entry is a catalog layer

r[canonical_input_authority.leader_layer] The leader stroke MUST activate a generation-bound transient catalog layer, leader menus MUST emit `ActionId` invocations through contextual dispatch, and stale-generation leader input MUST be rejected with the shared diagnostic.

#### Scenario: A stale leader menu cannot run an action

r[canonical_input_authority.leader_layer.scenario]
- GIVEN an open leader menu whose catalog generation has advanced
- WHEN the user selects an action
- THEN no shell message MUST be produced and the stale-generation diagnostic MUST be returned.

### Requirement: Layered key parity reflects evidence

r[canonical_input_authority.parity] The `action.layered-key-sequences` row MUST become `complete` for a stack only when that stack's maintained application dispatches only through the catalog with checked replay receipts, and MUST otherwise stay `partial` naming the remaining authority.

#### Scenario: Iced completes only after it selects bindings

r[canonical_input_authority.parity.scenario]
- GIVEN Iced normalization through `normalize_renderer_key_input` but `iced-showcase` still dispatching by a local match
- WHEN renderer parity is published
- THEN the Iced cell MUST stay `partial` naming the local match.
