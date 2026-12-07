//! Rendering logic for the leader menu overlay.

use rat_chrome::terminal_text::text_width;
use rat_chrome::{OverlayAnchor, OverlayModel, OverlaySize, OverlayStyle, overlay_frame};
use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::Paragraph;

use ratcore::leaderkey::LeaderAction;

use crate::state::LeaderMenu;

const POPUP_MARGIN: u16 = 4;
const BORDER_COLUMNS: u16 = 2;
const MENU_BODY_PADDING_COLUMNS: u16 = 2;
const MENU_EXTRA_ROWS: u16 = 4;
const LABEL_PREFIX_COLUMNS: u16 = 5;
const SUBMENU_SUFFIX_COLUMNS: u16 = 1;
const MIN_LABEL_WIDTH: u16 = 10;
const ROOT_TITLE: &str = " Space ";
const BREADCRUMB_TITLE_PREFIX: &str = " Space › ";
const BREADCRUMB_TITLE_SUFFIX: &str = " ";
const BREADCRUMB_SEPARATOR: &str = " › ";
const SUBMENU_SUFFIX: &str = "…";
const ROOT_HINT: &str = "esc close";
const SUBMENU_HINT: &str = "esc back";
const HINT_INDENT: &str = "  ";

impl<A> LeaderMenu<A> {
    /// Render the leader menu overlay.
    ///
    /// Draws a centered popup with the current menu level's items.
    /// No-op when the menu is not visible.
    pub fn render(&self, frame: &mut Frame, area: Rect) {
        render_core_menu(&self.inner, frame, area);
    }
}

/// Render a Ratcore leader menu without a platform wrapper.
///
/// This is the same renderer the wrapper uses, so a catalog-backed menu can be
/// drawn without copying it into a second state object.
pub fn render_core_menu<A>(
    menu: &ratcore::leaderkey::LeaderMenu<A>,
    frame: &mut Frame,
    area: Rect,
) {
    if !menu.visible {
        return;
    }

    let Some(current) = menu.current() else {
        return;
    };
    let title = leader_title(menu.breadcrumb());
    let model = leader_overlay_model(area, &title, current);
    let style = leader_overlay_style();
    let layout = overlay_frame(frame, area, &model, &style);

    if layout.inner.height == 0 || layout.inner.width == 0 {
        return;
    }

    let paragraph = Paragraph::new(leader_lines(current, menu.depth()));
    frame.render_widget(paragraph, layout.inner);
}

fn leader_overlay_model<A>(
    area: Rect,
    title: &str,
    current: &ratcore::leaderkey::LeaderMenuDef<A>,
) -> OverlayModel {
    let content_width = leader_content_width(current, title);
    let width = content_width
        .saturating_add(BORDER_COLUMNS)
        .min(area.width.saturating_sub(POPUP_MARGIN));
    let height = usize_to_u16(current.items.len())
        .saturating_add(MENU_EXTRA_ROWS)
        .min(area.height.saturating_sub(POPUP_MARGIN));

    OverlayModel::default()
        .with_anchor(OverlayAnchor::Center)
        .with_width(OverlaySize::Fixed(width))
        .with_height(OverlaySize::Fixed(height))
        .with_clear(true)
        .with_title(title.to_owned())
}

fn leader_overlay_style() -> OverlayStyle {
    OverlayStyle::default()
        .with_border(Style::default().fg(Color::DarkGray))
        .with_title(
            Style::default()
                .fg(Color::Cyan)
                .add_modifier(Modifier::BOLD),
        )
        .with_fill(Style::default())
}

/// Inner width of the popup: wide enough for the widest item, the hint row (the hint depends
/// on the menu depth, so the longer of the two counts) and the title drawn on the border.
fn leader_content_width<A>(current: &ratcore::leaderkey::LeaderMenuDef<A>, title: &str) -> u16 {
    let items_width = current
        .items
        .iter()
        .map(|item| {
            let suffix = if matches!(item.action, LeaderAction::Submenu(_)) {
                SUBMENU_SUFFIX_COLUMNS
            } else {
                0
            };
            LABEL_PREFIX_COLUMNS
                .saturating_add(text_width(&item.label))
                .saturating_add(suffix)
        })
        .max()
        .unwrap_or(MIN_LABEL_WIDTH);
    let hint_width =
        text_width(HINT_INDENT).saturating_add(text_width(ROOT_HINT).max(text_width(SUBMENU_HINT)));
    items_width
        .max(hint_width)
        .saturating_add(MENU_BODY_PADDING_COLUMNS)
        .max(text_width(title))
}

fn leader_title(breadcrumb: &[String]) -> String {
    if breadcrumb.is_empty() {
        ROOT_TITLE.to_string()
    } else {
        format!(
            "{BREADCRUMB_TITLE_PREFIX}{}{BREADCRUMB_TITLE_SUFFIX}",
            breadcrumb.join(BREADCRUMB_SEPARATOR)
        )
    }
}

fn leader_lines<A>(current: &ratcore::leaderkey::LeaderMenuDef<A>, depth: u64) -> Vec<Line<'_>> {
    let mut lines: Vec<Line> = Vec::new();

    for item in &current.items {
        let is_submenu = matches!(item.action, LeaderAction::Submenu(_));
        let suffix = if is_submenu { SUBMENU_SUFFIX } else { "" };

        lines.push(Line::from(vec![
            Span::raw("  "),
            Span::styled(
                item.key.to_string(),
                Style::default()
                    .fg(Color::Cyan)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::raw("  "),
            Span::styled(
                format!("{}{}", item.label, suffix),
                Style::default().fg(Color::White),
            ),
        ]));
    }

    lines.push(Line::from(""));
    let hint = if depth > 0 { SUBMENU_HINT } else { ROOT_HINT };
    lines.push(Line::from(vec![
        Span::raw(HINT_INDENT),
        Span::styled(hint, Style::default().fg(Color::DarkGray)),
    ]));

    lines
}

fn usize_to_u16(value: usize) -> u16 {
    value.min(usize::from(u16::MAX)) as u16
}

#[cfg(test)]
mod tests {
    use super::*;
    use rat_chrome::compute_overlay_layout;
    use ratatui::Terminal;
    use ratatui::backend::TestBackend;
    use ratatui::buffer::Buffer;
    use ratatui::text::Line;
    use ratcore::leaderkey::{LeaderMenuDef, LeaderMenuItem};

    const VIEWPORT_WIDTH: u16 = 50;
    const VIEWPORT_HEIGHT: u16 = 14;
    const TINY_VIEWPORT_WIDTH: u16 = 1;
    const TINY_VIEWPORT_HEIGHT: u16 = 1;
    const BACKGROUND_CELL: &str = "x";

    #[derive(Clone)]
    enum Action {
        Save,
    }

    #[test]
    fn visible_leader_menu_uses_chrome_and_renders_item() {
        let mut menu = sample_menu();
        menu.open();

        let buffer = render_menu(&menu, viewport());
        let current = menu.current().unwrap();
        let title = leader_title(menu.breadcrumb());
        let layout = leader_layout(viewport(), &title, current);

        assert_eq!(buffer[(layout.outer.x, layout.outer.y)].fg, Color::DarkGray);
        assert_eq!(
            buffer[(layout.inner.x + MENU_BODY_PADDING_COLUMNS, layout.inner.y)].symbol(),
            "s"
        );
    }

    #[test]
    fn hidden_leader_menu_is_noop() {
        let menu = sample_menu();

        let expected = render_background(viewport());
        let actual = render_menu(&menu, viewport());

        assert_eq!(actual, expected);
    }

    #[test]
    fn tiny_leader_menu_area_does_not_panic() {
        let mut menu = sample_menu();
        menu.open();

        let buffer = render_menu(&menu, tiny_viewport());

        assert_eq!(buffer.area.width, TINY_VIEWPORT_WIDTH);
        assert_eq!(buffer.area.height, TINY_VIEWPORT_HEIGHT);
    }

    #[test]
    fn a_menu_with_short_labels_is_wide_enough_for_its_hint() {
        let mut menu = menu_with_label("go");
        menu.open();

        let buffer = render_menu(&menu, viewport());

        let text = (0..buffer.area.height)
            .map(|y| {
                (0..buffer.area.width)
                    .map(|x| buffer[(x, y)].symbol())
                    .collect::<String>()
            })
            .collect::<Vec<_>>()
            .join("\n");
        assert!(text.contains("esc close"), "{text}");
    }

    #[test]
    fn the_popup_is_at_least_as_wide_as_its_title() {
        let mut menu = menu_with_label("go");
        menu.open();
        let current = menu.current().unwrap();
        let title = " Space › A rather long submenu name ";

        let width = leader_content_width(current, title);

        assert!(usize::from(width) >= title.chars().count(), "{width}");
    }

    #[test]
    fn a_label_of_wide_characters_is_not_clipped() {
        // Eight characters, sixteen terminal columns.
        let mut menu = menu_with_label("保存文件到磁盘上");
        menu.open();

        let buffer = render_menu(&menu, viewport());

        let text = (0..buffer.area.height)
            .map(|y| {
                (0..buffer.area.width)
                    .map(|x| buffer[(x, y)].symbol())
                    .collect::<String>()
            })
            .collect::<Vec<_>>()
            .join("\n");
        // A wide glyph's second cell is blank in the buffer: compare without blanks.
        let compact: String = text.chars().filter(|c| !c.is_whitespace()).collect();
        assert!(compact.contains("保存文件到磁盘上"), "{text}");
    }

    fn menu_with_label(label: &str) -> LeaderMenu<Action> {
        let root = LeaderMenuDef {
            label: "Leader".into(),
            items: vec![LeaderMenuItem {
                key: 'g',
                label: label.into(),
                action: LeaderAction::Action(Action::Save),
            }],
        };
        let core = ratcore::leaderkey::LeaderMenu::test_from_parts(root, Vec::new());
        LeaderMenu::from_core(core)
    }

    fn sample_menu() -> LeaderMenu<Action> {
        let root = LeaderMenuDef {
            label: "Leader".into(),
            items: vec![LeaderMenuItem {
                key: 's',
                label: "save".into(),
                action: LeaderAction::Action(Action::Save),
            }],
        };
        let core = ratcore::leaderkey::LeaderMenu::test_from_parts(root, Vec::new());
        LeaderMenu::from_core(core)
    }

    fn render_menu(menu: &LeaderMenu<Action>, viewport: Rect) -> Buffer {
        let backend = TestBackend::new(viewport.width.max(1), viewport.height.max(1));
        let mut terminal = Terminal::new(backend).unwrap();
        terminal
            .draw(|frame| {
                let area = frame.area();
                render_test_background(frame, area);
                menu.render(frame, area);
            })
            .unwrap();
        terminal.backend().buffer().clone()
    }

    fn render_background(viewport: Rect) -> Buffer {
        let backend = TestBackend::new(viewport.width.max(1), viewport.height.max(1));
        let mut terminal = Terminal::new(backend).unwrap();
        terminal
            .draw(|frame| {
                let area = frame.area();
                render_test_background(frame, area);
            })
            .unwrap();
        terminal.backend().buffer().clone()
    }

    fn render_test_background(frame: &mut Frame, area: Rect) {
        let line = Line::from(BACKGROUND_CELL.repeat(usize::from(area.width)));
        let rows = vec![line; usize::from(area.height)];
        frame.render_widget(Paragraph::new(rows), area);
    }

    fn leader_layout<A>(
        viewport: Rect,
        title: &str,
        current: &ratcore::leaderkey::LeaderMenuDef<A>,
    ) -> rat_chrome::OverlayLayout {
        compute_overlay_layout(viewport, &leader_overlay_model(viewport, title, current))
    }

    fn viewport() -> Rect {
        Rect::new(0, 0, VIEWPORT_WIDTH, VIEWPORT_HEIGHT)
    }

    fn tiny_viewport() -> Rect {
        Rect::new(0, 0, TINY_VIEWPORT_WIDTH, TINY_VIEWPORT_HEIGHT)
    }
}
