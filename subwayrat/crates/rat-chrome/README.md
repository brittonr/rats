# rat-chrome

`rat-chrome` provides reusable Ratatui title bars, menus, toolbars, status bars, breadcrumbs, overlays, dialogs, tooltips, and split panes.

The crate owns terminal geometry and rendering only. Applications retain state and effect authority. API documentation is generated from `src/lib.rs`.

`terminal_text::wrap_bounded` keeps leading indentation when it cannot form a nonempty soft-wrapped row, so tooltips and notification titles do not gain a blank row or overrun the width on a following wide grapheme.
