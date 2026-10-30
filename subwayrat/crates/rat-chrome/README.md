# rat-chrome

`rat-chrome` provides reusable Ratatui title bars, menus, toolbars, status bars, breadcrumbs, overlays, dialogs, tooltips, and split panes.

The crate owns terminal geometry and rendering only. Applications retain state and effect authority. API documentation is generated from `src/lib.rs`.

`terminal_text::wrap_bounded` keeps leading indentation when it cannot form a nonempty soft-wrapped row, so tooltips and notification titles do not gain a blank row or overrun the width on a following wide grapheme. Overflowing runs of separator spaces are dropped without adding rows; explicit newlines still create their own rows.

When a viewport leaves room for tooltip content, tooltips wrap to the smaller of their configured content width and the viewport width after border cells. Text that fits on additional rows is not truncated merely because the popup is narrower than its configured maximum.

For maintenance, run `cargo test -p rat-chrome` and `cargo clippy -p rat-chrome --all-targets --no-deps -- -D warnings`. The all-targets gate checks test code as well as the library; `cargo test -p rat-widgets` exercises a downstream renderer consumer.
