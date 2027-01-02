use rat_chrome::{OverlayAnchor, OverlayModel, OverlaySize, OverlayStyle, overlay_frame};
use ratatui::Frame;
use ratatui::layout::{Constraint, Direction, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Paragraph, Wrap};
use rats_verify::showcase_fixtures::{FixtureParitySummary, built_in_fixture_parity_summary};

use crate::App;
use crate::arlan_vault;
use crate::chrome_tab::{CHROME_ACCENT, CHROME_BORDER, CHROME_TEXT};
use crate::effects;

const PARITY_TAB_TITLE: &str = "Fixture Parity";
const PARITY_STATUS_OK: &str = "valid";
const PARITY_STATUS_ISSUES: &str = "diagnostics";

pub(super) fn draw_parity_tab(frame: &mut Frame, area: Rect) {
    let summary = built_in_fixture_parity_summary();
    let mut lines = parity_showcase_lines(&summary);
    lines.extend(arlan_vault::preview_lines());
    let text = lines.join("\n");
    let block = Block::default()
        .title(Span::styled(
            PARITY_TAB_TITLE,
            Style::default()
                .fg(CHROME_ACCENT)
                .add_modifier(Modifier::BOLD),
        ))
        .borders(Borders::ALL)
        .border_style(Style::default().fg(CHROME_BORDER));
    frame.render_widget(
        Paragraph::new(text)
            .block(block)
            .style(Style::default().fg(CHROME_TEXT))
            .wrap(Wrap { trim: false }),
        area,
    );
}

pub(crate) fn parity_showcase_lines(summary: &FixtureParitySummary) -> Vec<String> {
    let mut lines = vec![
        format!(
            "Status: {}",
            if summary.is_valid() {
                PARITY_STATUS_OK
            } else {
                PARITY_STATUS_ISSUES
            }
        ),
        "".to_string(),
        "Fixture parity rows".to_string(),
    ];
    for row in &summary.rows {
        lines.push(format!(
            "• {} [{}] — {}",
            row.fixture_id, row.family, row.status
        ));
        lines.push(format!("  Subwayrat: {}", row.subwayrat));
        lines.push(format!("  Meteorite: {}", row.meteorite));
        lines.push(format!("  Docs: {}", row.documentation_target));
    }
    if !summary.edge_states.is_empty() {
        lines.push("".to_string());
        lines.push("Edge states".to_string());
        for state in &summary.edge_states {
            lines.push(format!(
                "• {} :: {} [{}] — {}",
                state.fixture_id, state.state_id, state.kind, state.label
            ));
            lines.push(format!("  Subwayrat: {}", state.subwayrat));
            lines.push(format!("  Meteorite: {}", state.meteorite));
            lines.push(format!("  Diagnostics: {}", state.diagnostics));
        }
    }
    if !summary.issues.is_empty() || !summary.edge_issues.is_empty() {
        lines.push("".to_string());
        lines.push("Diagnostics".to_string());
        lines.extend(
            summary
                .issues
                .iter()
                .map(|issue| format!("• {:?}: {} — {}", issue.code, issue.subject, issue.message)),
        );
        lines.extend(summary.edge_issues.iter().map(|issue| {
            format!(
                "• edge {:?}: {} / {} — {}",
                issue.code, issue.fixture_id, issue.subject, issue.message
            )
        }));
    }
    lines
}

pub(super) fn draw_misc_tab(frame: &mut Frame, area: Rect, app: &App) {
    let rows = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(16), Constraint::Min(4)])
        .split(area);

    let crate_block = Block::default()
        .title(Span::styled(
            " subwayrat crates ",
            Style::default()
                .fg(Color::Rgb(100, 149, 237))
                .add_modifier(Modifier::BOLD),
        ))
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Rgb(60, 60, 60)));
    let crate_inner = crate_block.inner(rows[0]);
    frame.render_widget(crate_block, rows[0]);

    let crates_text = vec![
        Line::from(vec![
            Span::styled(
                "rat-widgets     ",
                Style::default()
                    .fg(Color::Rgb(100, 149, 237))
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled(
                "Dialogs, spinner, notifications, tree view, scroll, sliders, tabs",
                Style::default().fg(Color::Rgb(160, 160, 160)),
            ),
        ]),
        Line::from(vec![
            Span::styled(
                "rat-chrome      ",
                Style::default()
                    .fg(Color::Rgb(180, 220, 255))
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled(
                "Overlay placement, backdrop dimming, border/title chrome",
                Style::default().fg(Color::Rgb(160, 160, 160)),
            ),
        ]),
        Line::from(vec![
            Span::styled(
                "rat-editor      ",
                Style::default()
                    .fg(Color::Rgb(144, 238, 144))
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled(
                "Multi-line text editor with history",
                Style::default().fg(Color::Rgb(160, 160, 160)),
            ),
        ]),
        Line::from(vec![
            Span::styled(
                "rat-table       ",
                Style::default()
                    .fg(Color::Rgb(255, 193, 7))
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled(
                "Scrollable data table with auto column sizing",
                Style::default().fg(Color::Rgb(160, 160, 160)),
            ),
        ]),
        Line::from(vec![
            Span::styled(
                "rat-spreadsheet ",
                Style::default()
                    .fg(Color::Rgb(255, 200, 160))
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled(
                "Editable spreadsheet with name box, formula bar, selection status, formulas, and cell navigation",
                Style::default().fg(Color::Rgb(160, 160, 160)),
            ),
        ]),
        Line::from(vec![
            Span::styled(
                "rat-markdown    ",
                Style::default()
                    .fg(Color::Rgb(220, 160, 255))
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled(
                "Markdown to ratatui Spans with syntax highlighting",
                Style::default().fg(Color::Rgb(160, 160, 160)),
            ),
        ]),
        Line::from(vec![
            Span::styled(
                "rat-diff        ",
                Style::default()
                    .fg(Color::Rgb(255, 127, 80))
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled(
                "In-process unified diff viewer",
                Style::default().fg(Color::Rgb(160, 160, 160)),
            ),
        ]),
        Line::from(vec![
            Span::styled(
                "rat-streaming   ",
                Style::default()
                    .fg(Color::Rgb(0, 200, 180))
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled(
                "Streaming output buffer with head/tail truncation",
                Style::default().fg(Color::Rgb(160, 160, 160)),
            ),
        ]),
        Line::from(vec![
            Span::styled(
                "rat-canvas      ",
                Style::default()
                    .fg(Color::Rgb(255, 100, 100))
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled(
                "Infinite canvas viewport with pan/zoom",
                Style::default().fg(Color::Rgb(160, 160, 160)),
            ),
        ]),
        Line::from(vec![
            Span::styled(
                "rat-nodegraph   ",
                Style::default()
                    .fg(Color::Rgb(112, 128, 144))
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled(
                "Node-based graph editor with typed ports and auto-layout",
                Style::default().fg(Color::Rgb(160, 160, 160)),
            ),
        ]),
        Line::from(vec![
            Span::styled(
                "rat-tree        ",
                Style::default()
                    .fg(Color::Rgb(80, 200, 120))
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled(
                "Interactive tree navigation with keymap integration",
                Style::default().fg(Color::Rgb(160, 160, 160)),
            ),
        ]),
        Line::from(vec![
            Span::styled(
                "rat-outline     ",
                Style::default()
                    .fg(Color::Rgb(255, 160, 100))
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled(
                "Folding structured editor with heading hierarchy",
                Style::default().fg(Color::Rgb(160, 160, 160)),
            ),
        ]),
        Line::from(vec![
            Span::styled(
                "rat-agenda      ",
                Style::default()
                    .fg(Color::Rgb(200, 160, 255))
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled(
                "Day/week/month agenda views with filters",
                Style::default().fg(Color::Rgb(160, 160, 160)),
            ),
        ]),
        Line::from(vec![
            Span::styled(
                "rat-datepicker  ",
                Style::default()
                    .fg(Color::Rgb(100, 200, 255))
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled(
                "Calendar grid, time input, repeater input",
                Style::default().fg(Color::Rgb(160, 160, 160)),
            ),
        ]),
        Line::from(vec![
            Span::styled(
                "rat-typst       ",
                Style::default()
                    .fg(Color::Rgb(160, 220, 220))
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled(
                "Typst exporter backend for docs and visual snapshots",
                Style::default().fg(Color::Rgb(160, 160, 160)),
            ),
        ]),
        Line::from(vec![
            Span::styled(
                "Extras tab      ",
                Style::default()
                    .fg(Color::Rgb(80, 80, 80))
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled(
                "fuzzy, backlinks, leaderkey, capture, streaming, nodegraph, diff",
                Style::default().fg(Color::Rgb(100, 100, 100)),
            ),
        ]),
    ];
    frame.render_widget(Paragraph::new(crates_text), crate_inner);

    let lower = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(65), Constraint::Min(28)])
        .split(rows[1]);

    let theme_block = Block::default()
        .title(Span::styled(
            " WidgetTheme Colors ",
            Style::default()
                .fg(Color::Rgb(100, 149, 237))
                .add_modifier(Modifier::BOLD),
        ))
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Rgb(60, 60, 60)));
    let theme_inner = theme_block.inner(lower[0]);
    frame.render_widget(theme_block, lower[0]);

    let swatch = |label: &str, color: Color| -> Vec<Span<'static>> {
        vec![
            Span::styled("██ ", Style::default().fg(color)),
            Span::styled(
                format!("{label:<16}"),
                Style::default().fg(Color::Rgb(180, 180, 180)),
            ),
        ]
    };

    let t = &app.theme;
    let color_lines = vec![
        Line::from(
            [
                swatch("primary", t.primary),
                swatch("secondary", t.secondary),
                swatch("success", t.success),
            ]
            .concat(),
        ),
        Line::from(
            [
                swatch("warning", t.warning),
                swatch("error", t.error),
                swatch("text", t.text),
            ]
            .concat(),
        ),
        Line::from(
            [
                swatch("text_muted", t.text_muted),
                swatch("text_disabled", t.text_disabled),
                swatch("border_focused", t.border_focused),
            ]
            .concat(),
        ),
    ];
    frame.render_widget(Paragraph::new(color_lines), theme_inner);

    let preview_block = Block::default()
        .title(Span::styled(
            " Overlay Preview ",
            Style::default()
                .fg(Color::Rgb(180, 220, 255))
                .add_modifier(Modifier::BOLD),
        ))
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Rgb(60, 60, 60)));
    let preview_inner = preview_block.inner(lower[1]);
    frame.render_widget(preview_block, lower[1]);

    if preview_inner.width == 0 || preview_inner.height == 0 {
        return;
    }

    let preview_background = vec![
        Line::from(vec![
            Span::styled("workspace/", Style::default().fg(Color::Rgb(110, 110, 110))),
            Span::styled(
                "src/main.rs",
                Style::default().fg(Color::Rgb(170, 170, 170)),
            ),
        ]),
        Line::from(vec![
            Span::styled("• ", Style::default().fg(Color::Rgb(144, 238, 144))),
            Span::styled(
                "Search ready",
                Style::default().fg(Color::Rgb(170, 170, 170)),
            ),
        ]),
        Line::from(vec![
            Span::styled("• ", Style::default().fg(Color::Rgb(255, 193, 7))),
            Span::styled(
                "3 draft actions",
                Style::default().fg(Color::Rgb(170, 170, 170)),
            ),
        ]),
        Line::from(vec![
            Span::styled("• ", Style::default().fg(Color::Rgb(220, 53, 69))),
            Span::styled(
                "1 conflict to resolve",
                Style::default().fg(Color::Rgb(170, 170, 170)),
            ),
        ]),
    ];
    frame.render_widget(
        Paragraph::new(preview_background).wrap(Wrap { trim: false }),
        preview_inner,
    );

    let model = OverlayModel::default()
        .with_anchor(OverlayAnchor::Center)
        .with_width(OverlaySize::Percent(88))
        .with_height(OverlaySize::Fixed(7))
        .with_title(" Overlay ")
        .with_backdrop(true)
        .with_clear(true);
    let style = OverlayStyle::default()
        .with_border(Style::default().fg(Color::Rgb(180, 220, 255)))
        .with_title(
            Style::default()
                .fg(Color::Rgb(180, 220, 255))
                .add_modifier(Modifier::BOLD),
        )
        .with_backdrop(Style::default().bg(Color::Rgb(14, 17, 24)))
        .with_fill(
            Style::default()
                .fg(Color::Rgb(220, 220, 220))
                .bg(Color::Rgb(28, 32, 44)),
        );
    let layout = overlay_frame(frame, preview_inner, &model, &style);

    if layout.inner.width == 0 || layout.inner.height == 0 {
        return;
    }

    let effect_line = effects::terminal_effect_demo_frames().first().map_or_else(
        || "effect unavailable".to_string(),
        |frame| {
            format!(
                "{} {} id={} progress={} alpha={} target={} features={} diagnostics={}",
                frame.renderer,
                frame.implementation,
                frame.animation_id,
                frame.progress,
                frame.tachyonfx_alpha,
                frame.target_scope,
                frame.feature_policy,
                frame.diagnostics.len()
            )
        },
    );
    let overlay_body = Paragraph::new(vec![
        Line::from(Span::styled(
            "Centered layout + returned inner rect.",
            Style::default().fg(Color::Rgb(220, 220, 220)),
        )),
        Line::from(vec![
            Span::styled("anchor:", Style::default().fg(Color::Rgb(180, 220, 255))),
            Span::styled(" center  ", Style::default().fg(Color::Rgb(220, 220, 220))),
            Span::styled("size:", Style::default().fg(Color::Rgb(180, 220, 255))),
            Span::styled(" 88% × 7", Style::default().fg(Color::Rgb(220, 220, 220))),
        ]),
        Line::from(Span::styled(
            effect_line,
            Style::default().fg(Color::Rgb(144, 238, 144)),
        )),
    ])
    .wrap(Wrap { trim: true });
    frame.render_widget(overlay_body, layout.inner);
}
