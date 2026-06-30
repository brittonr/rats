const EXAMPLE_WIDTH: u16 = 48;
const EXAMPLE_HEIGHT: u16 = 8;
const EXPECTED_EXPORT_TEXT: &str = "subwayrat widgets can export to Typst";

pub(crate) fn run() -> Result<(), Box<dyn std::error::Error>> {
    let document = rat_typst::render_to_typst(
        ratatui::layout::Size::new(EXAMPLE_WIDTH, EXAMPLE_HEIGHT),
        |frame| {
            let block = ratatui::widgets::Block::new()
                .title(" rat-typst export ")
                .borders(ratatui::widgets::Borders::ALL)
                .border_style(ratatui::style::Style::new().fg(ratatui::style::Color::Cyan));
            let area = frame.area();
            let inner = block.inner(area);
            frame.render_widget(block, area);
            let lines = vec![
                ratatui::text::Line::from(ratatui::text::Span::styled(
                    EXPECTED_EXPORT_TEXT,
                    ratatui::style::Style::new()
                        .fg(ratatui::style::Color::LightGreen)
                        .add_modifier(ratatui::style::Modifier::BOLD),
                )),
                ratatui::text::Line::from(vec![
                    ratatui::text::Span::styled("underlined", ratatui::style::Modifier::UNDERLINED),
                    ratatui::text::Span::raw(" and "),
                    ratatui::text::Span::styled(
                        "crossed out",
                        ratatui::style::Modifier::CROSSED_OUT,
                    ),
                ]),
            ];
            frame.render_widget(ratatui::widgets::Paragraph::new(lines), inner);
        },
    )?;

    assert!(!document.is_empty());
    assert!(document.contains("#raw(\"s\")"));
    print!("{document}");
    Ok(())
}
