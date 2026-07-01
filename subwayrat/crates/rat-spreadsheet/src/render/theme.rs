//! Spreadsheet rendering theme defaults.

/// Styling configuration for the spreadsheet widget
#[derive(Debug, Clone)]
pub struct SpreadsheetStyle {
    /// Style for column/row headers
    pub header_style: ratatui::style::Style,
    /// Style for the current cell cursor
    pub cursor_style: ratatui::style::Style,
    /// Style for selected range highlight
    pub selection_style: ratatui::style::Style,
    /// Default cell style
    pub cell_style: ratatui::style::Style,
    /// Style for cell in edit mode
    pub edit_style: ratatui::style::Style,
}

impl Default for SpreadsheetStyle {
    fn default() -> Self {
        Self {
            header_style: colored_style(
                ratatui::style::Color::White,
                ratatui::style::Color::DarkGray,
            )
            .add_modifier(ratatui::style::Modifier::BOLD),
            cursor_style: colored_style(ratatui::style::Color::White, ratatui::style::Color::Blue),
            selection_style: colored_style(
                ratatui::style::Color::Black,
                ratatui::style::Color::Cyan,
            ),
            cell_style: colored_style(ratatui::style::Color::White, ratatui::style::Color::Black),
            edit_style: colored_style(ratatui::style::Color::Black, ratatui::style::Color::Yellow),
        }
    }
}

fn colored_style(
    foreground: ratatui::style::Color,
    background: ratatui::style::Color,
) -> ratatui::style::Style {
    ratatui::style::Style::new().fg(foreground).bg(background)
}
