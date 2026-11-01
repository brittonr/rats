# Scrollable List Render Specification Delta

## Purpose

Defines the borrowed rendering contract for `rat_widgets::ScrollableList` after the compatibility shells are retired.

## ADDED Requirements

### Requirement: Borrowed rendering

r[scrollable_list_render.borrowed] `ScrollableList` MUST render only from a shared reference: `render_ref(&self, frame, area, block)` and `render_themed_ref(&self, frame, area, block, theme)` MUST NOT take `&mut self` or write model, style, or scroll state.

#### Scenario: Drawing leaves the instance unchanged

r[scrollable_list_render.borrowed.scenario]
- GIVEN a `ScrollableList` with a model, a highlight symbol, and styles
- WHEN either render method paints it at two heights, with and without a block
- THEN the model, symbol, and styles MUST be identical afterwards and the selected row MUST be painted in each draw.

### Requirement: Themed rendering does not restyle the instance

r[scrollable_list_render.themed] `render_themed_ref` MUST use the supplied theme for that draw only and MUST leave the instance's styles untouched.

#### Scenario: A themed draw does not change the next draw

r[scrollable_list_render.themed.scenario]
- GIVEN an instance with custom styles and a draw with a different theme
- WHEN the instance is rendered again without a theme
- THEN the second draw MUST use the instance's own styles and the model MUST be unchanged.

### Requirement: No mutable view renderers remain

r[scrollable_list_render.gate] `subwayrat/check-application-runtime-boundaries.sh` MUST reject any `fn render|draw|view` that draws a `Frame`, `Buffer`, or `Rect` from `&mut self`, with no exemption list.

#### Scenario: The gate passes on a tree without mutable view renderers

r[scrollable_list_render.gate.scenario]
- GIVEN the repository after this change
- WHEN the boundary script runs
- THEN it MUST pass without allowlisting any file, and a probe that adds such a method MUST fail it.

### Requirement: Borrowed render documentation

r[scrollable_list_render.docs] `docs/ratatui-reference-widget-impls.md` and the `ScrollableList` module documentation MUST describe the borrowed `render_ref` and `render_themed_ref` entry points and MUST NOT document a mutable render shell.

#### Scenario: Documentation names the borrowed entry points

r[scrollable_list_render.docs.scenario]
- GIVEN the repository after this change
- WHEN the widget documentation is read
- THEN it MUST name `render_ref` and `render_themed_ref` and MUST NOT claim a `&mut self` renderer.
