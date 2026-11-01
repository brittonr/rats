## Phase 1: Retract the mutable shells

- [x] [serial] r[scrollable_list_render.borrowed] Replace `render`/`render_themed` with `render_ref`/`render_themed_ref` and delete the `&mut self` methods.
- [x] [parallel] r[scrollable_list_render.borrowed.scenario] Move the crate's render tests to the borrowed calls and assert the instance is unchanged after two heights.
- [x] [serial] r[scrollable_list_render.themed] Make themed rendering use the supplied theme for one draw only.
- [x] [parallel] r[scrollable_list_render.themed.scenario] Test that a themed draw leaves the instance's own styles in charge of the next draw.

## Phase 2: Close the gate

- [x] [serial] r[scrollable_list_render.gate] Delete the `shell_allowlist` exemption from `subwayrat/check-application-runtime-boundaries.sh`.
- [x] [parallel] r[scrollable_list_render.gate.scenario] Run the gate clean and with a planted `fn draw(&mut self, ...)` probe.
- [x] [serial] r[scrollable_list_render.docs] Update `docs/ratatui-reference-widget-impls.md` and the module documentation for the borrowed entry points.
