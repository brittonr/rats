//! Confirmation dialog. The choice row stays visible below a wrapped prompt;
//! if the popup has only one interior row, it shows the choices instead of the prompt.
//! Narrow popups abbreviate both choices, down to the selected initial in one cell.

use rat_chrome::{OverlayAnchor, OverlayModel, OverlaySize, OverlayStyle, overlay_frame};
use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Paragraph, Wrap};

use crate::theme::WidgetTheme;

const CONFIRM_DIALOG_WIDTH: u16 = 40;
const CONFIRM_DIALOG_HEIGHT: u16 = 5;
const DIALOG_HORIZONTAL_MARGIN: u16 = 4;
const CONFIRM_TITLE: &str = " Confirm ";
const CONFIRM_YES_LABEL: &str = "  [Yes] ";
const CONFIRM_NO_LABEL: &str = "  [No] ";
const FULL_CHOICES_WIDTH: usize = CONFIRM_YES_LABEL.len() + CONFIRM_NO_LABEL.len();

pub struct ConfirmDialog {
    pub message: String,
    pub selected: bool, // true = Yes, false = No
    pub visible: bool,
}

impl ConfirmDialog {
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            selected: false,
            visible: true,
        }
    }

    pub fn toggle(&mut self) {
        self.selected = !self.selected;
    }

    pub fn render(&self, frame: &mut Frame, area: Rect) {
        self.render_themed(frame, area, &WidgetTheme::default());
    }

    pub fn render_themed(&self, frame: &mut Frame, area: Rect, theme: &WidgetTheme) {
        if !self.visible {
            return;
        }

        let model = confirm_overlay_model(area);
        let style = confirm_overlay_style(theme);
        let layout = overlay_frame(frame, area, &model, &style);

        if layout.inner.width == 0 || layout.inner.height == 0 {
            return;
        }

        if layout.inner.height > 1 {
            let message_area = Rect {
                height: layout.inner.height - 1,
                ..layout.inner
            };
            frame.render_widget(
                Paragraph::new(self.message.as_str()).wrap(Wrap { trim: true }),
                message_area,
            );
        }
        let button_area = Rect {
            y: layout.inner.bottom().saturating_sub(1),
            height: 1,
            ..layout.inner
        };
        frame.render_widget(
            Paragraph::new(confirm_buttons(self.selected, theme, button_area.width)),
            button_area,
        );
    }
}

fn confirm_overlay_model(area: Rect) -> OverlayModel {
    let width = dialog_axis_size(area.width, CONFIRM_DIALOG_WIDTH, DIALOG_HORIZONTAL_MARGIN);
    let height = dialog_axis_size(area.height, CONFIRM_DIALOG_HEIGHT, 0);

    OverlayModel::default()
        .with_anchor(OverlayAnchor::Center)
        .with_width(OverlaySize::Fixed(width))
        .with_height(OverlaySize::Fixed(height))
        .with_clear(true)
        .with_title(CONFIRM_TITLE)
}

fn confirm_overlay_style(theme: &WidgetTheme) -> OverlayStyle {
    OverlayStyle::default()
        .with_border(Style::default().fg(theme.warning))
        .with_title(Style::default())
        .with_fill(Style::default().bg(theme.background))
}

fn dialog_axis_size(available: u16, preferred: u16, margin: u16) -> u16 {
    preferred.min(available.saturating_sub(margin))
}

fn confirm_buttons(selected: bool, theme: &WidgetTheme, width: u16) -> Line<'static> {
    let (yes_style, no_style) = confirm_button_styles(selected, theme);

    if width == 1 {
        return Line::from(if selected {
            Span::styled("Y", yes_style)
        } else {
            Span::styled("N", no_style)
        });
    }

    let (yes, no) = if usize::from(width) >= FULL_CHOICES_WIDTH {
        (CONFIRM_YES_LABEL, CONFIRM_NO_LABEL)
    } else if width >= 6 {
        ("Yes ", "No")
    } else if width >= 3 {
        ("Y ", "N")
    } else {
        ("Y", "N")
    };
    Line::from(vec![
        Span::styled(yes, yes_style),
        Span::styled(no, no_style),
    ])
}

fn confirm_button_styles(selected: bool, theme: &WidgetTheme) -> (Style, Style) {
    let yes_style = if selected {
        Style::default()
            .fg(theme.success)
            .add_modifier(Modifier::BOLD)
    } else {
        Style::default().fg(theme.text_disabled)
    };
    let no_style = if !selected {
        Style::default()
            .fg(theme.error)
            .add_modifier(Modifier::BOLD)
    } else {
        Style::default().fg(theme.text_disabled)
    };

    (yes_style, no_style)
}

#[cfg(test)]
mod tests {
    use super::*;
    use rat_chrome::compute_overlay_layout;
    use ratatui::Terminal;
    use ratatui::backend::TestBackend;
    use ratatui::buffer::Buffer;
    use ratatui::style::Color;
    use ratatui::widgets::Paragraph;

    const VIEWPORT_WIDTH: u16 = 60;
    const VIEWPORT_HEIGHT: u16 = 12;
    const TINY_VIEWPORT_WIDTH: u16 = 1;
    const TINY_VIEWPORT_HEIGHT: u16 = 1;
    const BACKGROUND_CELL: &str = "x";
    const CONFIRM_MESSAGE: &str = "Apply changes?";
    const BUTTON_LINE_OFFSET_Y: u16 = 2;
    const YES_LABEL_COLUMN_OFFSET: u16 = 3;
    const NO_LABEL_COLUMN_OFFSET: u16 = 11;

    #[test]
    fn visible_confirm_uses_chrome_frame_and_renders_message() {
        let dialog = ConfirmDialog::new(CONFIRM_MESSAGE);

        let buffer = render_confirm(&dialog, &WidgetTheme::default(), viewport());
        let layout = confirm_layout(viewport());

        assert_eq!(buffer[(layout.outer.x, layout.outer.y)].fg, Color::Yellow);
        assert_eq!(buffer[(layout.inner.x, layout.inner.y)].symbol(), "A");
    }

    #[test]
    fn themed_yes_selection_preserves_success_emphasis() {
        let mut dialog = ConfirmDialog::new(CONFIRM_MESSAGE);
        dialog.toggle();

        let buffer = render_confirm(&dialog, &WidgetTheme::default(), viewport());
        let layout = confirm_layout(viewport());
        let yes_x = layout.inner.x + YES_LABEL_COLUMN_OFFSET;
        let no_x = layout.inner.x + NO_LABEL_COLUMN_OFFSET;
        let button_y = layout.inner.y + BUTTON_LINE_OFFSET_Y;

        assert_eq!(buffer[(yes_x, button_y)].fg, Color::Green);
        assert!(buffer[(yes_x, button_y)].modifier.contains(Modifier::BOLD));
        assert_eq!(buffer[(no_x, button_y)].fg, Color::DarkGray);
    }

    #[test]
    fn wrapped_prompt_keeps_selected_choice_visible_on_bottom_row() {
        let mut dialog = ConfirmDialog::new("explain ".repeat(20));
        let layout = confirm_layout(viewport());
        assert_eq!(layout.inner.height, 3);
        let button_y = layout.inner.y + layout.inner.height - 1;

        let buffer = render_confirm(&dialog, &WidgetTheme::default(), viewport());
        let no = &buffer[(layout.inner.x + NO_LABEL_COLUMN_OFFSET, button_y)];
        assert_eq!(no.symbol(), "N");
        assert_eq!(no.fg, Color::Red);
        assert!(no.modifier.contains(Modifier::BOLD));

        dialog.toggle();
        let buffer = render_confirm(&dialog, &WidgetTheme::default(), viewport());
        let yes = &buffer[(layout.inner.x + YES_LABEL_COLUMN_OFFSET, button_y)];
        assert_eq!(yes.symbol(), "Y");
        assert_eq!(yes.fg, Color::Green);
        assert!(yes.modifier.contains(Modifier::BOLD));
    }

    #[test]
    fn two_row_popup_shows_message_and_selected_choice() {
        let viewport = Rect::new(0, 0, 25, 4);
        let dialog = ConfirmDialog::new(CONFIRM_MESSAGE);
        let layout = confirm_layout(viewport);
        assert_eq!(layout.inner.height, 2);
        let buffer = render_confirm(&dialog, &WidgetTheme::default(), viewport);

        assert_eq!(buffer[(layout.inner.x, layout.inner.y)].symbol(), "A");
        let no = &buffer[(layout.inner.x + NO_LABEL_COLUMN_OFFSET, layout.inner.y + 1)];
        assert_eq!(no.symbol(), "N");
        assert!(no.modifier.contains(Modifier::BOLD));
    }

    #[test]
    fn compact_choices_keep_selected_action_visible_in_narrow_popups() {
        for (viewport_width, inner_width, no_column) in
            [(7, 1, 0), (8, 2, 1), (9, 3, 2), (12, 6, 4)]
        {
            let viewport = Rect::new(0, 0, viewport_width, 5);
            let layout = confirm_layout(viewport);
            assert_eq!(layout.inner.width, inner_width);
            let button_y = layout.inner.y + layout.inner.height - 1;
            let mut dialog = ConfirmDialog::new(CONFIRM_MESSAGE);

            let buffer = render_confirm(&dialog, &WidgetTheme::default(), viewport);
            let no = &buffer[(layout.inner.x + no_column, button_y)];
            assert_eq!(no.symbol(), "N", "viewport width {viewport_width}");
            assert_eq!(no.fg, Color::Red);
            assert!(no.modifier.contains(Modifier::BOLD));
            if inner_width > 1 {
                assert_eq!(buffer[(layout.inner.x, button_y)].symbol(), "Y");
            }

            dialog.toggle();
            let buffer = render_confirm(&dialog, &WidgetTheme::default(), viewport);
            let yes = &buffer[(layout.inner.x, button_y)];
            assert_eq!(yes.symbol(), "Y", "viewport width {viewport_width}");
            assert_eq!(yes.fg, Color::Green);
            assert!(yes.modifier.contains(Modifier::BOLD));
            if inner_width > 1 {
                assert_eq!(buffer[(layout.inner.x + no_column, button_y)].symbol(), "N");
            }
        }
    }

    #[test]
    fn hidden_confirm_is_noop() {
        let mut dialog = ConfirmDialog::new(CONFIRM_MESSAGE);
        dialog.visible = false;

        let expected = render_background(viewport());
        let actual = render_confirm(&dialog, &WidgetTheme::default(), viewport());

        assert_eq!(actual, expected);
    }

    #[test]
    fn tiny_confirm_area_does_not_panic() {
        let dialog = ConfirmDialog::new(CONFIRM_MESSAGE);

        let buffer = render_confirm(&dialog, &WidgetTheme::default(), tiny_viewport());

        assert_eq!(buffer.area.width, TINY_VIEWPORT_WIDTH);
        assert_eq!(buffer.area.height, TINY_VIEWPORT_HEIGHT);
    }

    fn render_confirm(dialog: &ConfirmDialog, theme: &WidgetTheme, viewport: Rect) -> Buffer {
        let backend = TestBackend::new(viewport.width.max(1), viewport.height.max(1));
        let mut terminal = Terminal::new(backend).unwrap();
        terminal
            .draw(|frame| {
                let area = frame.area();
                render_test_background(frame, area);
                dialog.render_themed(frame, area, theme);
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

    fn confirm_layout(viewport: Rect) -> rat_chrome::OverlayLayout {
        compute_overlay_layout(viewport, &confirm_overlay_model(viewport))
    }

    fn viewport() -> Rect {
        Rect::new(0, 0, VIEWPORT_WIDTH, VIEWPORT_HEIGHT)
    }

    fn tiny_viewport() -> Rect {
        Rect::new(0, 0, TINY_VIEWPORT_WIDTH, TINY_VIEWPORT_HEIGHT)
    }
}
