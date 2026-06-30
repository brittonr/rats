const TEST_WIDTH: u16 = 32;
const TEST_HEIGHT: u16 = 6;
const TEMP_FILE_PREFIX: &str = "rat_typst_cli_compile";
const TYPST_BINARY: &str = "typst";
const TYPST_COMPILE_COMMAND: &str = "compile";
const TYPST_EXTENSION: &str = "typ";
const PDF_EXTENSION: &str = "pdf";
const EXPECTED_TEXT: &str = "rat-typst ok";
const ERROR_FONT_FAMILY: &str = " ";

#[test]
fn generated_typst_compiles_when_available() -> Result<(), Box<dyn std::error::Error>> {
    let document = rat_typst::render_to_typst_with(
        ratatui::layout::Size::new(TEST_WIDTH, TEST_HEIGHT),
        &rat_typst::TypstExportOptions::new(),
        |frame| {
            let block = ratatui::widgets::Block::new()
                .title(" rat-typst ")
                .borders(ratatui::widgets::Borders::ALL)
                .border_style(ratatui::style::Style::new().fg(ratatui::style::Color::Cyan));
            let area = frame.area();
            let inner = block.inner(area);
            frame.render_widget(block, area);
            frame.render_widget(
                ratatui::widgets::Paragraph::new(vec![
                    ratatui::text::Line::from(ratatui::text::Span::styled(
                        EXPECTED_TEXT,
                        ratatui::style::Style::new()
                            .fg(ratatui::style::Color::LightGreen)
                            .add_modifier(ratatui::style::Modifier::BOLD),
                    )),
                    ratatui::text::Line::from(vec![
                        ratatui::text::Span::styled(
                            "underline",
                            ratatui::style::Modifier::UNDERLINED,
                        ),
                        ratatui::text::Span::raw(" + "),
                        ratatui::text::Span::styled(
                            "strike",
                            ratatui::style::Modifier::CROSSED_OUT,
                        ),
                    ]),
                ]),
                inner,
            );
        },
    );
    assert!(document.is_ok());
    let document = document.unwrap_or_default();
    for character in EXPECTED_TEXT.chars() {
        assert!(
            document.contains(&format!("#raw(\"{character}\")")),
            "missing exported character {character:?}",
        );
    }

    let temp_dir = std::env::temp_dir();
    let unique_name = format!("{TEMP_FILE_PREFIX}_{}", std::process::id());
    let input_path = temp_dir.join(format!("{unique_name}.{TYPST_EXTENSION}"));
    let output_path = temp_dir.join(format!("{unique_name}.{PDF_EXTENSION}"));
    std::fs::write(&input_path, document)?;

    let output = std::process::Command::new(TYPST_BINARY)
        .arg(TYPST_COMPILE_COMMAND)
        .arg(&input_path)
        .arg(&output_path)
        .output();

    let output = match output {
        Ok(output) => output,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(Box::new(error)),
    };

    assert!(
        output.status.success(),
        "typst compile failed: {}",
        String::from_utf8_lossy(&output.stderr),
    );
    let output_metadata = std::fs::metadata(&output_path)?;
    assert!(output_metadata.len() > 0);

    std::fs::remove_file(input_path)?;
    std::fs::remove_file(output_path)?;
    Ok(())
}

#[test]
fn invalid_options_fail_before_running_typst() {
    let options = rat_typst::TypstExportOptions::new().with_font_family(ERROR_FONT_FAMILY);

    let document = rat_typst::render_to_typst_with(
        ratatui::layout::Size::new(TEST_WIDTH, TEST_HEIGHT),
        &options,
        |_frame| {},
    );

    assert_eq!(document, Err(rat_typst::TypstExportError::EmptyFontFamily));
}
