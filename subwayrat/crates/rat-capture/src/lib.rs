//! Quick capture overlay: transient popup for fast note/task entry.

use std::borrow::Cow;

use rat_chrome::{OverlayAnchor, OverlayModel, OverlaySize, OverlayStyle, render_overlay_frame};
use rat_editor::Editor;
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::StatefulWidget;

const DEFAULT_CAPTURE_WIDTH_RATIO: f32 = 0.6;
const DEFAULT_CAPTURE_HEIGHT_RATIO: f32 = 0.5;
const TEMPLATE_SELECT_TITLE: &str = " Select Template ";
const CAPTURE_TITLE: &str = " Capture ";
const TITLE_LABEL: &str = "Title:";
const BODY_LABEL: &str = "Body:";
const INPUT_LEADING_SPACE: &str = " ";
const TEMPLATE_ROW_PREFIX: &str = "  ";
const TEMPLATE_ICON_SUFFIX: &str = " ";
const TITLE_LABEL_ROW: u16 = 0;
const TITLE_INPUT_ROW: u16 = 1;
const BODY_LABEL_ROW: u16 = 3;
const BODY_FIRST_ROW: u16 = 4;

// ── Types ────────────────────────────────────────────────────────────────────

#[derive(Debug, Clone)]
pub struct CaptureTemplate {
    pub name: String,
    pub icon: Option<char>,
    pub target_file: Option<String>,
    pub target_heading: Option<String>,
    pub initial_content: Option<String>,
    pub include_body: bool,
}

impl CaptureTemplate {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            icon: None,
            target_file: None,
            target_heading: None,
            initial_content: None,
            include_body: true,
        }
    }
}

#[derive(Debug, Clone)]
pub struct CaptureResult {
    pub template: CaptureTemplate,
    pub title: String,
    pub body: Option<String>,
    pub timestamp_epoch_secs: u64,
}

// ── State ────────────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    Closed,
    TemplateSelect,
    Editing,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EditFocus {
    Title,
    Body,
}

pub struct CaptureState {
    pub phase: Phase,
    pub templates: Vec<CaptureTemplate>,
    pub template_idx: usize,
    pub title: String,
    pub body_editor: Editor,
    pub edit_focus: EditFocus,
    result: Option<CaptureResult>,
}

impl CaptureState {
    pub fn new() -> Self {
        Self {
            phase: Phase::Closed,
            templates: Vec::new(),
            template_idx: 0,
            title: String::new(),
            body_editor: Editor::new(),
            edit_focus: EditFocus::Title,
            result: None,
        }
    }

    pub fn open(&mut self, templates: Vec<CaptureTemplate>) {
        self.templates = templates;
        self.template_idx = 0;
        self.title.clear();
        self.body_editor.clear();
        self.edit_focus = EditFocus::Title;
        self.result = None;
        if self.templates.len() == 1 {
            self.phase = Phase::Editing;
        } else {
            self.phase = Phase::TemplateSelect;
        }
    }

    pub fn is_open(&self) -> bool {
        self.phase != Phase::Closed
    }

    pub fn take_result(&mut self) -> Option<CaptureResult> {
        self.result.take()
    }

    fn selected_template(&self) -> Option<&CaptureTemplate> {
        self.templates.get(self.template_idx)
    }

    fn body_enabled(&self) -> bool {
        self.selected_template()
            .is_some_and(|template| template.include_body)
    }
}

impl Default for CaptureState {
    fn default() -> Self {
        Self::new()
    }
}

// ── Actions ──────────────────────────────────────────────────────────────────

#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    SelectNext,
    SelectPrev,
    ConfirmTemplate,
    Cancel,
    TitleChar(char),
    TitleBackspace,
    BodyChar(char),
    BodyBackspace,
    FocusNext,
    Confirm,
}

pub fn handle_action(state: &mut CaptureState, action: Action) {
    match state.phase {
        Phase::Closed => {}
        Phase::TemplateSelect => match action {
            Action::SelectNext => {
                state.template_idx =
                    (state.template_idx + 1).min(state.templates.len().saturating_sub(1));
            }
            Action::SelectPrev => {
                state.template_idx = state.template_idx.saturating_sub(1);
            }
            Action::ConfirmTemplate | Action::Confirm => {
                if state.selected_template().is_some() {
                    state.phase = Phase::Editing;
                }
            }
            Action::Cancel => {
                state.phase = Phase::Closed;
            }
            _ => {}
        },
        Phase::Editing => match action {
            Action::Cancel => {
                state.phase = Phase::Closed;
            }
            Action::FocusNext => {
                state.edit_focus = if state.body_enabled() {
                    match state.edit_focus {
                        EditFocus::Title => EditFocus::Body,
                        EditFocus::Body => EditFocus::Title,
                    }
                } else {
                    EditFocus::Title
                };
            }
            Action::TitleChar(c) => {
                state.title.push(c);
            }
            Action::TitleBackspace => {
                state.title.pop();
            }
            Action::BodyChar(c) if state.body_enabled() => {
                state.body_editor.insert_char(c);
            }
            Action::BodyBackspace if state.body_enabled() => {
                state.body_editor.delete_back();
            }
            Action::Confirm if !state.title.trim().is_empty() => {
                let Some(tmpl) = state.selected_template().cloned() else {
                    return;
                };
                let body = if tmpl.include_body {
                    let body_text = state.body_editor.content().join("\n");
                    if body_text.trim().is_empty() {
                        None
                    } else {
                        Some(body_text)
                    }
                } else {
                    None
                };
                state.result = Some(CaptureResult {
                    template: tmpl,
                    title: state.title.clone(),
                    body,
                    timestamp_epoch_secs: 0, // caller sets real timestamp
                });
                state.phase = Phase::Closed;
            }
            _ => {}
        },
    }
}

// ── Style ────────────────────────────────────────────────────────────────────

#[derive(Debug, Clone)]
pub struct CaptureStyle {
    pub border: Style,
    pub title_bar: Style,
    pub input: Style,
    pub input_focused: Style,
    pub template_normal: Style,
    pub template_selected: Style,
    pub label: Style,
}

impl Default for CaptureStyle {
    fn default() -> Self {
        Self {
            border: Style::default().fg(Color::Cyan),
            title_bar: Style::default()
                .fg(Color::Cyan)
                .add_modifier(Modifier::BOLD),
            input: Style::default(),
            input_focused: Style::default().add_modifier(Modifier::REVERSED),
            template_normal: Style::default(),
            template_selected: Style::default().bg(Color::Rgb(40, 40, 60)),
            label: Style::default().fg(Color::DarkGray),
        }
    }
}

// ── Widget ───────────────────────────────────────────────────────────────────

pub struct CaptureOverlay {
    style: CaptureStyle,
    /// Fraction of available area to use (0.0-1.0).
    pub width_pct: f32,
    pub height_pct: f32,
}

impl CaptureOverlay {
    pub fn new(style: CaptureStyle) -> Self {
        Self {
            style,
            width_pct: DEFAULT_CAPTURE_WIDTH_RATIO,
            height_pct: DEFAULT_CAPTURE_HEIGHT_RATIO,
        }
    }
}

impl StatefulWidget for CaptureOverlay {
    type State = CaptureState;

    fn render(self, area: Rect, buf: &mut Buffer, state: &mut Self::State) {
        if state.phase == Phase::Closed {
            return;
        }

        let title = capture_overlay_title(state.phase, state.selected_template());
        let model = capture_overlay_model(area, self.width_pct, self.height_pct, title);
        let style = capture_overlay_style(&self.style);
        let layout = render_overlay_frame(buf, area, &model, &style);
        let inner = layout.inner;

        if inner.width == 0 || inner.height == 0 {
            return;
        }

        match state.phase {
            Phase::TemplateSelect => render_template_select(
                buf,
                inner,
                &self.style,
                &state.templates,
                state.template_idx,
            ),
            Phase::Editing => render_editing(buf, inner, &self.style, state),
            Phase::Closed => {}
        }
    }
}

/// The title bar: the template picker's own title, then the chosen template's name while
/// editing (the generic title only when no template is selected).
fn capture_overlay_title(phase: Phase, template: Option<&CaptureTemplate>) -> Cow<'static, str> {
    match phase {
        Phase::TemplateSelect => Cow::Borrowed(TEMPLATE_SELECT_TITLE),
        Phase::Editing => template.map_or(Cow::Borrowed(CAPTURE_TITLE), |template| {
            Cow::Owned(format!(" {} ", template.name))
        }),
        Phase::Closed => Cow::Borrowed(""),
    }
}

fn capture_overlay_model(
    area: Rect,
    width_ratio: f32,
    height_ratio: f32,
    title: impl Into<String>,
) -> OverlayModel {
    OverlayModel::default()
        .with_anchor(OverlayAnchor::Center)
        .with_width(OverlaySize::Fixed(capture_axis_size(
            area.width,
            width_ratio,
        )))
        .with_height(OverlaySize::Fixed(capture_axis_size(
            area.height,
            height_ratio,
        )))
        .with_clear(true)
        .with_title(title)
}

fn capture_axis_size(available: u16, ratio: f32) -> u16 {
    if !ratio.is_finite() || ratio <= 0.0 {
        return 0;
    }

    let scaled = available as f32 * ratio;
    if scaled >= u16::MAX as f32 {
        u16::MAX
    } else {
        scaled as u16
    }
}

fn capture_overlay_style(style: &CaptureStyle) -> OverlayStyle {
    OverlayStyle::default()
        .with_border(style.border)
        .with_title(style.title_bar)
        .with_fill(Style::default())
}

fn render_template_select(
    buf: &mut Buffer,
    area: Rect,
    style: &CaptureStyle,
    templates: &[CaptureTemplate],
    selected_index: usize,
) {
    let first_visible = if selected_index < templates.len() {
        selected_index
            .saturating_add(1)
            .saturating_sub(usize::from(area.height))
    } else {
        0
    };
    for (row_offset, index) in (first_visible..templates.len())
        .take(usize::from(area.height))
        .enumerate()
    {
        let row = area.y.saturating_add(row_offset as u16);
        let template = &templates[index];
        let is_selected = index == selected_index;
        let row_style = if is_selected {
            style.template_selected
        } else {
            style.template_normal
        };

        if is_selected {
            paint_row(buf, area, row, row_style);
        }

        let line = template_line(template, row_style);
        buf.set_line(area.x, row, &line, area.width);
    }
}

fn render_editing(buf: &mut Buffer, area: Rect, style: &CaptureStyle, state: &CaptureState) {
    let label = Line::from(Span::styled(TITLE_LABEL, style.label));
    write_line_if_visible(buf, area, TITLE_LABEL_ROW, label);

    let title_style = focused_style(
        state.edit_focus == EditFocus::Title,
        style.input,
        style.input_focused,
    );
    let title_line = Line::from(Span::styled(
        format!("{INPUT_LEADING_SPACE}{}", state.title),
        title_style,
    ));
    write_line_if_visible(buf, area, TITLE_INPUT_ROW, title_line);

    if !state.body_enabled() {
        return;
    }

    let body_label = Line::from(Span::styled(BODY_LABEL, style.label));
    write_line_if_visible(buf, area, BODY_LABEL_ROW, body_label);

    let body_style = focused_style(
        state.edit_focus == EditFocus::Body,
        style.input,
        style.input_focused,
    );
    for (index, line) in state.body_editor.content().iter().enumerate() {
        let row_offset = BODY_FIRST_ROW.saturating_add(usize_to_u16_saturating(index));
        let body_line = Line::from(Span::styled(
            format!("{INPUT_LEADING_SPACE}{line}"),
            body_style,
        ));
        write_line_if_visible(buf, area, row_offset, body_line);
    }
}

fn focused_style(is_focused: bool, normal: Style, focused: Style) -> Style {
    if is_focused { focused } else { normal }
}

fn template_line(template: &CaptureTemplate, style: Style) -> Line<'static> {
    let icon = template
        .icon
        .map(|icon| format!("{icon}{TEMPLATE_ICON_SUFFIX}"))
        .unwrap_or_default();
    Line::from(Span::styled(
        format!("{TEMPLATE_ROW_PREFIX}{icon}{}", template.name),
        style,
    ))
}

fn paint_row(buf: &mut Buffer, area: Rect, row: u16, style: Style) {
    for column in area.x..rect_right(area) {
        buf[(column, row)].set_style(style);
    }
}

fn write_line_if_visible(buf: &mut Buffer, area: Rect, row_offset: u16, line: Line<'_>) {
    if area.width == 0 || row_offset >= area.height {
        return;
    }

    let row = area.y.saturating_add(row_offset);
    buf.set_line(area.x, row, &line, area.width);
}

fn usize_to_u16_saturating(value: usize) -> u16 {
    value.min(usize::from(u16::MAX)) as u16
}

fn rect_right(rect: Rect) -> u16 {
    rect.x.saturating_add(rect.width)
}

#[cfg(test)]
mod tests {
    use super::*;

    const VIEWPORT_WIDTH: u16 = 80;
    const VIEWPORT_HEIGHT: u16 = 24;
    const CONSTRAINED_WIDTH: u16 = 18;
    const CONSTRAINED_HEIGHT: u16 = 8;
    const TINY_VIEWPORT_WIDTH: u16 = 1;
    const TINY_VIEWPORT_HEIGHT: u16 = 1;
    const OVERSIZED_RATIO: f32 = 9.0;
    const TEMPLATE_NAME_COLUMN_OFFSET: u16 = 2;
    const TITLE_INPUT_COLUMN_OFFSET: u16 = 1;
    const BACKGROUND_SYMBOL: &str = "x";
    const FIRST_TEMPLATE_NAME: &str = "Note";
    const SECOND_TEMPLATE_NAME: &str = "TODO";
    const THIRD_TEMPLATE_NAME: &str = "Idea";
    const DRAFT_TITLE: &str = "Draft";
    const DRAFT_BODY: &str = "body";

    #[test]
    fn single_template_skips_select() {
        let mut state = CaptureState::new();
        state.open(vec![CaptureTemplate::new(FIRST_TEMPLATE_NAME)]);
        assert_eq!(state.phase, Phase::Editing);
    }

    #[test]
    fn multiple_templates_shows_select() {
        let mut state = CaptureState::new();
        state.open(vec![
            CaptureTemplate::new(FIRST_TEMPLATE_NAME),
            CaptureTemplate::new(SECOND_TEMPLATE_NAME),
        ]);
        assert_eq!(state.phase, Phase::TemplateSelect);
    }

    #[test]
    fn editing_title_bar_shows_the_selected_template_name() {
        let mut state = CaptureState::new();
        state.open(vec![CaptureTemplate::new(FIRST_TEMPLATE_NAME)]);
        let buffer = render_capture(&mut state, viewport(), CaptureStyle::default());
        let outer = capture_layout(viewport(), Phase::Editing).outer;

        let title_bar: String = (outer.x..outer.x + outer.width)
            .map(|column| buffer[(column, outer.y)].symbol())
            .collect();

        assert!(title_bar.contains(FIRST_TEMPLATE_NAME), "{title_bar:?}");
    }

    #[test]
    fn confirm_with_title() {
        let mut state = CaptureState::new();
        state.open(vec![CaptureTemplate::new(FIRST_TEMPLATE_NAME)]);
        handle_action(&mut state, Action::TitleChar('H'));
        handle_action(&mut state, Action::TitleChar('i'));
        handle_action(&mut state, Action::Confirm);
        assert_eq!(state.phase, Phase::Closed);
        let result = state.take_result().unwrap();
        assert_eq!(result.title, "Hi");
    }

    #[test]
    fn title_only_template_never_focuses_or_submits_hidden_body() {
        let mut template = CaptureTemplate::new(FIRST_TEMPLATE_NAME);
        template.include_body = false;
        let mut state = CaptureState::new();
        state.open(vec![template]);
        handle_action(&mut state, Action::TitleChar('N'));
        handle_action(&mut state, Action::FocusNext);
        handle_action(&mut state, Action::BodyChar('x'));
        let buffer = render_capture(&mut state, viewport(), CaptureStyle::default());
        let layout = capture_layout(viewport(), Phase::Editing);
        assert_eq!(
            buffer[(layout.inner.x, layout.inner.y + BODY_LABEL_ROW)].symbol(),
            " "
        );
        assert!(
            buffer[(
                layout.inner.x + TITLE_INPUT_COLUMN_OFFSET,
                layout.inner.y + TITLE_INPUT_ROW
            )]
                .modifier
                .contains(Modifier::REVERSED)
        );
        handle_action(&mut state, Action::Confirm);

        let result = state.take_result().unwrap();
        assert_eq!(result.body, None);
        assert_eq!(state.edit_focus, EditFocus::Title);
    }

    #[test]
    fn disabling_body_before_confirmation_discards_hidden_draft() {
        let mut state = CaptureState::new();
        state.open(vec![CaptureTemplate::new(FIRST_TEMPLATE_NAME)]);
        handle_action(&mut state, Action::TitleChar('N'));
        handle_action(&mut state, Action::BodyChar('x'));
        state.templates[0].include_body = false;
        handle_action(&mut state, Action::Confirm);

        assert_eq!(state.take_result().unwrap().body, None);
    }

    #[test]
    fn hidden_body_backspace_preserves_draft_if_body_is_reenabled() {
        let mut state = CaptureState::new();
        state.open(vec![CaptureTemplate::new(FIRST_TEMPLATE_NAME)]);
        handle_action(&mut state, Action::TitleChar('N'));
        handle_action(&mut state, Action::BodyChar('x'));
        state.templates[0].include_body = false;
        handle_action(&mut state, Action::BodyBackspace);
        state.templates[0].include_body = true;
        handle_action(&mut state, Action::Confirm);

        assert_eq!(state.take_result().unwrap().body.as_deref(), Some("x"));
    }

    #[test]
    fn confirm_empty_title_rejected() {
        let mut state = CaptureState::new();
        state.open(vec![CaptureTemplate::new(FIRST_TEMPLATE_NAME)]);
        handle_action(&mut state, Action::Confirm);
        assert_eq!(state.phase, Phase::Editing); // still open
        assert!(state.take_result().is_none());
    }

    #[test]
    fn empty_template_catalog_cannot_confirm_a_capture() {
        let mut state = CaptureState::new();
        state.open(Vec::new());
        handle_action(&mut state, Action::ConfirmTemplate);
        handle_action(&mut state, Action::TitleChar('X'));
        handle_action(&mut state, Action::Confirm);

        assert!(state.take_result().is_none());
        assert_eq!(state.phase, Phase::TemplateSelect);
    }

    #[test]
    fn removed_selected_template_cannot_be_submitted() {
        let mut state = CaptureState::new();
        state.open(vec![CaptureTemplate::new(FIRST_TEMPLATE_NAME)]);
        state.templates.clear();
        handle_action(&mut state, Action::TitleChar('X'));
        handle_action(&mut state, Action::Confirm);

        assert!(state.take_result().is_none());
        assert_eq!(state.phase, Phase::Editing);
    }

    #[test]
    fn cancel_returns_none() {
        let mut state = CaptureState::new();
        state.open(vec![CaptureTemplate::new(FIRST_TEMPLATE_NAME)]);
        handle_action(&mut state, Action::Cancel);
        assert_eq!(state.phase, Phase::Closed);
        assert!(state.take_result().is_none());
    }

    #[test]
    fn template_select_overlay_uses_chrome_and_renders_templates() {
        let mut state = template_select_state();
        let style = CaptureStyle::default();
        let expected_selected_bg = style.template_selected.bg.unwrap();
        let buffer = render_capture(&mut state, viewport(), style);
        let layout = capture_layout(viewport(), Phase::TemplateSelect);

        assert_eq!(buffer[(layout.outer.x, layout.outer.y)].fg, Color::Cyan);
        assert_eq!(
            buffer[(layout.inner.x + TEMPLATE_NAME_COLUMN_OFFSET, layout.inner.y)].symbol(),
            "N"
        );
        assert_eq!(
            buffer[(layout.inner.x, layout.inner.y)].bg,
            expected_selected_bg
        );
    }

    #[test]
    fn editing_overlay_renders_title_and_body_inside_chrome() {
        let mut state = CaptureState::new();
        state.open(vec![CaptureTemplate::new(FIRST_TEMPLATE_NAME)]);
        for character in DRAFT_TITLE.chars() {
            handle_action(&mut state, Action::TitleChar(character));
        }
        for character in DRAFT_BODY.chars() {
            handle_action(&mut state, Action::BodyChar(character));
        }

        let buffer = render_capture(&mut state, viewport(), CaptureStyle::default());
        let layout = capture_layout(viewport(), Phase::Editing);

        assert_eq!(buffer[(layout.inner.x, layout.inner.y)].symbol(), "T");
        assert_eq!(
            buffer[(
                layout.inner.x + TITLE_INPUT_COLUMN_OFFSET,
                layout.inner.y + TITLE_INPUT_ROW
            )]
                .symbol(),
            "D"
        );
        assert_eq!(
            buffer[(
                layout.inner.x + TITLE_INPUT_COLUMN_OFFSET,
                layout.inner.y + BODY_FIRST_ROW
            )]
                .symbol(),
            "b"
        );
    }

    #[test]
    fn closed_overlay_is_noop() {
        let mut state = CaptureState::new();
        let area = viewport();
        let expected = background_buffer(area);
        let mut actual = expected.clone();

        StatefulWidget::render(
            CaptureOverlay::new(CaptureStyle::default()),
            area,
            &mut actual,
            &mut state,
        );

        assert_eq!(actual, expected);
    }

    #[test]
    fn empty_template_list_renders_chrome_without_content() {
        let mut state = CaptureState::new();
        state.open(Vec::new());

        let buffer = render_capture(&mut state, viewport(), CaptureStyle::default());
        let layout = capture_layout(viewport(), Phase::TemplateSelect);

        assert_eq!(buffer[(layout.outer.x, layout.outer.y)].fg, Color::Cyan);
        assert_eq!(buffer[(layout.inner.x, layout.inner.y)].symbol(), " ");
    }

    #[test]
    fn themed_capture_overlay_applies_custom_chrome_and_selection() {
        let custom_selected_bg = Color::Blue;
        let style = CaptureStyle {
            border: Style::default().fg(Color::Green),
            title_bar: Style::default().fg(Color::Green),
            template_selected: Style::default().bg(custom_selected_bg),
            ..CaptureStyle::default()
        };
        let mut state = template_select_state();

        let buffer = render_capture(&mut state, viewport(), style);
        let layout = capture_layout(viewport(), Phase::TemplateSelect);

        assert_eq!(buffer[(layout.outer.x, layout.outer.y)].fg, Color::Green);
        assert_eq!(
            buffer[(layout.inner.x, layout.inner.y)].bg,
            custom_selected_bg
        );
    }

    #[test]
    fn constrained_overlay_clamps_to_viewport() {
        let area = Rect::new(0, 0, CONSTRAINED_WIDTH, CONSTRAINED_HEIGHT);
        let model = capture_overlay_model(area, OVERSIZED_RATIO, OVERSIZED_RATIO, CAPTURE_TITLE);
        let layout = rat_chrome::compute_overlay_layout(area, &model);

        assert_eq!(layout.outer, area);
    }

    #[test]
    fn tiny_viewport_does_not_panic() {
        let mut state = CaptureState::new();
        state.open(vec![CaptureTemplate::new(FIRST_TEMPLATE_NAME)]);
        let area = tiny_viewport();

        let buffer = render_capture(&mut state, area, CaptureStyle::default());

        assert_eq!(buffer.area, area);
    }

    #[test]
    fn overflowing_template_rows_are_clipped() {
        let mut state = CaptureState::new();
        state.open(vec![
            CaptureTemplate::new(FIRST_TEMPLATE_NAME),
            CaptureTemplate::new(SECOND_TEMPLATE_NAME),
            CaptureTemplate::new(THIRD_TEMPLATE_NAME),
        ]);
        let area = Rect::new(0, 0, CONSTRAINED_WIDTH, CONSTRAINED_HEIGHT);
        let layout = capture_layout(area, Phase::TemplateSelect);

        let buffer = render_capture(&mut state, area, CaptureStyle::default());

        assert_eq!(
            buffer[(layout.inner.x + TEMPLATE_NAME_COLUMN_OFFSET, layout.inner.y)].symbol(),
            "N"
        );
        assert!(layout.inner.height < state.templates.len() as u16);
    }

    #[test]
    fn selected_template_remains_visible_when_list_exceeds_viewport() {
        let mut state = CaptureState::new();
        state.open(vec![
            CaptureTemplate::new(FIRST_TEMPLATE_NAME),
            CaptureTemplate::new(SECOND_TEMPLATE_NAME),
            CaptureTemplate::new(THIRD_TEMPLATE_NAME),
            CaptureTemplate::new("Finish"),
        ]);
        let area = Rect::new(0, 0, CONSTRAINED_WIDTH, CONSTRAINED_HEIGHT);
        let layout = capture_layout(area, Phase::TemplateSelect);
        assert!(layout.inner.height > 0);
        assert!(usize::from(layout.inner.height) < state.templates.len());
        for _ in 1..state.templates.len() {
            handle_action(&mut state, Action::SelectNext);
        }

        let style = CaptureStyle::default();
        let selected_bg = style.template_selected.bg;
        let buffer = render_capture(&mut state, area, style);
        let selected_row = (layout.inner.y..rect_bottom(layout.inner))
            .find(|&row| {
                buffer[(layout.inner.x + TEMPLATE_NAME_COLUMN_OFFSET, row)].symbol() == "F"
            })
            .expect("selected final template must be visible");
        assert_eq!(
            buffer[(layout.inner.x + TEMPLATE_NAME_COLUMN_OFFSET, selected_row)].bg,
            selected_bg.unwrap()
        );

        handle_action(&mut state, Action::SelectPrev);
        let buffer = render_capture(&mut state, area, CaptureStyle::default());
        let selected_row = (layout.inner.y..rect_bottom(layout.inner))
            .find(|&row| {
                buffer[(layout.inner.x + TEMPLATE_NAME_COLUMN_OFFSET, row)].symbol() == "I"
            })
            .expect("previous template must remain visible");
        assert_eq!(
            buffer[(layout.inner.x + TEMPLATE_NAME_COLUMN_OFFSET, selected_row)].bg,
            selected_bg.unwrap()
        );
        handle_action(&mut state, Action::ConfirmTemplate);
        handle_action(&mut state, Action::TitleChar('X'));
        handle_action(&mut state, Action::Confirm);
        assert_eq!(
            state.take_result().unwrap().template.name,
            THIRD_TEMPLATE_NAME
        );
    }

    fn template_select_state() -> CaptureState {
        let mut state = CaptureState::new();
        state.open(vec![
            CaptureTemplate::new(FIRST_TEMPLATE_NAME),
            CaptureTemplate::new(SECOND_TEMPLATE_NAME),
        ]);
        state
    }

    fn render_capture(state: &mut CaptureState, area: Rect, style: CaptureStyle) -> Buffer {
        let mut buffer = background_buffer(area);
        StatefulWidget::render(CaptureOverlay::new(style), area, &mut buffer, state);
        buffer
    }

    #[test]
    fn rendering_does_not_mutate_capture_state() {
        let mut state = template_select_state();
        let before = (
            state.phase,
            state.template_idx,
            state.title.clone(),
            state.edit_focus,
            state.templates.len(),
            state.body_editor.content().to_vec(),
        );

        for (width, height) in [
            (VIEWPORT_WIDTH, VIEWPORT_HEIGHT),
            (CONSTRAINED_WIDTH, CONSTRAINED_HEIGHT),
        ] {
            let _ = render_capture(
                &mut state,
                Rect::new(0, 0, width, height),
                CaptureStyle::default(),
            );
        }

        assert_eq!(
            (
                state.phase,
                state.template_idx,
                state.title.clone(),
                state.edit_focus,
                state.templates.len(),
                state.body_editor.content().to_vec(),
            ),
            before,
            "rendering wrote capture state"
        );
    }

    fn background_buffer(area: Rect) -> Buffer {
        let mut buffer = Buffer::empty(area);
        for row in area.y..rect_bottom(area) {
            for column in area.x..rect_right(area) {
                buffer[(column, row)].set_symbol(BACKGROUND_SYMBOL);
            }
        }
        buffer
    }

    fn capture_layout(area: Rect, phase: Phase) -> rat_chrome::OverlayLayout {
        rat_chrome::compute_overlay_layout(
            area,
            &capture_overlay_model(
                area,
                DEFAULT_CAPTURE_WIDTH_RATIO,
                DEFAULT_CAPTURE_HEIGHT_RATIO,
                capture_overlay_title(phase, None),
            ),
        )
    }

    fn viewport() -> Rect {
        Rect::new(0, 0, VIEWPORT_WIDTH, VIEWPORT_HEIGHT)
    }

    fn tiny_viewport() -> Rect {
        Rect::new(0, 0, TINY_VIEWPORT_WIDTH, TINY_VIEWPORT_HEIGHT)
    }

    fn rect_bottom(rect: Rect) -> u16 {
        rect.y.saturating_add(rect.height)
    }
}
