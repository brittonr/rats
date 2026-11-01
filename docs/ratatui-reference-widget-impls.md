# Ratatui reference widget implementations

This document records evidence for `r[ratatui_integration.reference_widget_impls]`. New and touched Subwayrat widgets should implement Ratatui `Widget` or `StatefulWidget` for references when rendering can reuse immutable configuration and external state without consuming the widget.

## Rule

- Prefer `Widget for &Type` or `StatefulWidget for &Type` when the widget owns immutable configuration and state is supplied separately.
- Keep existing `render(&mut Frame, ...)` methods as compatibility shells unless a separate Cairn change approves an API removal.
- Keep projection and line/model construction pure; keep `Frame` and `Buffer` calls in thin rendering shells.
- Return deterministic no-ops for zero-area buffers, hidden widgets, disabled states, stale selections, or unsupported overlay compositions.

## First adopted slice

| Widget | Reference impl | Compatibility shell | Positive evidence | Negative evidence |
| --- | --- | --- | --- | --- |
| `rat_widgets::Loader` | `StatefulWidget for &Loader<'_>` with `SpinnerState` supplied externally. | Existing `Loader::render` and `Loader::render_themed` still render through `Frame`. | `reference_stateful_widget_renders_repeatedly` renders the same loader reference into two buffers without reconstruction or state loss. | `reference_stateful_widget_noops_on_zero_area` renders into a zero-area buffer without panicking or writing stale content. |
| `rat_widgets::ScrollableList` | `Widget for ListView<'_>` borrowing `&ScrollableListModel` and resolving the anchor offset per draw. | `render_ref` and `render_themed_ref` take `&self`, build a `ListView`, and never write the model or the instance styles; the mutable shells are gone. | `repeated_renders_at_varying_heights_never_change_the_model` renders one model into 4-, 12- and 4-row buffers with the model unchanged and the selected row painted each time; `a_themed_draw_does_not_restyle_the_instance` proves a themed draw leaves later draws untouched. | `list_view_noops_on_zero_area` renders a zero-area view without touching the buffer. |

## Deferred candidates

| Candidate | Decision | Reason |
| --- | --- | --- |
| overlay/dialog composition widgets | compatibility shell first | Some widgets depend on overlay focus or backend-owned composition; reference impls should follow a pure projection split. |
| app-shell showcase tabs | not reusable widgets | The showcase owns terminal lifecycle and should call reference impls rather than become one. |

Focused commands:

```bash
nix develop ./ratcore -c cargo test -p rat-widgets loader
./tools/check-workspace.sh rat-showcase
./tools/check-workspace.sh quality
```
