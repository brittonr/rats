## Phase 1: Renderer event adapters

- [x] [serial] r[pointer_input_routing.subwayrat_crossterm_adapter] Implement a Subwayrat crossterm adapter for mouse down, up, drag, move, scroll up, scroll down, horizontal scroll when available, buttons, modifiers, coordinates, and unsupported variants.
- [x] [parallel] r[pointer_input_routing.subwayrat_crossterm_adapter.scenario] Add positive and negative adapter tests for supported crossterm events, ignored capabilities, out-of-bounds coordinates, unsupported buttons, and unsupported phases.
- [x] [serial] r[pointer_input_routing.ratzilla_mouse_adapter] Expand the Ratzilla adapter to normalize button down/up, single click, double click, movement, enter, exit, and unidentified events into shared route outcomes or explicit diagnostics.
- [x] [parallel] r[pointer_input_routing.ratzilla_mouse_adapter.scenario] Add Ratzilla adapter tests for click, double click, move/hover, enter/leave, nonprimary buttons, unsupported events, and no mutation on diagnostics.
- [x] [serial] r[pointer_input_routing.meteorite_dom_pointer_adapter] Add Meteorite DOM pointer/mouse/wheel/context-menu adapter helpers that normalize browser events while keeping DOM event lifetimes renderer-owned.
- [x] [parallel] r[pointer_input_routing.meteorite_dom_pointer_adapter.scenario] Add Meteorite adapter tests or component-level tests for click, context menu, hover, wheel, drag, propagation boundaries, and unsupported inputs.

## Phase 2: Hit-map and widget wiring

- [x] [serial] r[pointer_input_routing.renderer_hit_map_wiring] Generate shared hit maps from rendered chrome, tabs, menus, overlays, panel headers, splitters, scroll regions, spreadsheet cells, tree rows, command palette rows, and widget action regions.
- [x] [parallel] r[pointer_input_routing.renderer_hit_map_wiring.scenario] Add positive and negative tests proving topmost enabled targets route correctly while hidden, disabled, stale, modal, pass-through, and out-of-bounds regions fail closed.
- [x] [serial] r[docking_layout.pointer_drag_adapter_wiring] Wire pointer route outcomes into shared docking drag/resize sessions for splitter resize, panel drag, tab reorder, floating panel movement, preview, commit, and cancel.
- [x] [parallel] r[docking_layout.pointer_drag_adapter_wiring.scenario] Add adapter tests proving equivalent Meteorite/Subwayrat drag or resize interactions produce equivalent shared docking intents and diagnostics.

## Phase 3: Ratzilla web profile

- [x] [serial] r[subwayrat_web_renderer.full_mouse_input_adapters] Update the Ratzilla web showcase shell to use shared full mouse adapter outcomes and keep unsupported native-only or backend-missing mouse paths visible.
- [x] [parallel] r[subwayrat_web_renderer.full_mouse_input_adapters.scenario] Extend the web profile or browser smoke tests with supported click, movement, double-click, context/nonprimary, and diagnostic mouse cases.

## Phase 4: Validation

- [x] [serial] [depends:complete-pointer-event-taxonomy] Rebase adapter code on the completed shared pointer taxonomy.
- [x] [serial] [depends:verification] Run focused checks for `ratcore`, `rat-showcase`, `rat-ratzilla`/`subwayrat-web`, selected Meteorite widgets, docking tests, and Cairn validation/gates for `wire-full-mouse-renderer-adapters`.
