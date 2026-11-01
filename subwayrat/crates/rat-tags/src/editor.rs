//! Tag editor widget with completion popup.

#[cfg(test)]
mod tests;

const MAX_POPUP_ITEMS: usize = 64;
const MAX_TAGS: usize = 128;
const TAG_SPANS_PER_CHIP: usize = 2;
const INPUT_SPAN_COUNT: usize = 2;
const POPUP_FIRST_ROW_OFFSET: u16 = 1;
const SELECTED_RED: u8 = 40;
const SELECTED_GREEN: u8 = 40;
const SELECTED_BLUE: u8 = 60;

pub struct State {
    pub tags: Vec<String>,
    pub input: String,
    pub vocabulary: Vec<String>,
    pub popup_items: Vec<String>,
    pub popup_selected: usize,
    pub popup_visible: bool,
}

impl State {
    pub fn new(vocabulary: Vec<String>) -> Self {
        Self {
            tags: Vec::new(),
            input: String::new(),
            vocabulary,
            popup_items: Vec::new(),
            popup_selected: 0,
            popup_visible: false,
        }
    }

    fn update_popup(&mut self) {
        if self.input.is_empty() {
            self.popup_items.clear();
            self.popup_visible = false;
            return;
        }
        let query = self.input.to_lowercase();
        self.popup_items = self
            .vocabulary
            .iter()
            .filter(|value| value.to_lowercase().contains(&query) && !self.tags.contains(value))
            .take(MAX_POPUP_ITEMS)
            .cloned()
            .collect();
        self.popup_visible = !self.popup_items.is_empty();
        self.popup_selected = 0;
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    TypeChar(char),
    Backspace,
    SelectNext,
    SelectPrev,
    AcceptSuggestion,
    AcceptInput,
    RemoveLast,
    Close,
}

pub fn handle_action(state: &mut State, action: Action) {
    match action {
        Action::TypeChar(character) => {
            state.input.push(character);
            state.update_popup();
        }
        Action::Backspace => {
            if state.input.is_empty() {
                state.tags.pop();
            } else {
                state.input.pop();
                state.update_popup();
            }
        }
        Action::SelectNext => {
            if !state.popup_items.is_empty() {
                let last_index = state.popup_items.len().saturating_sub(1);
                state.popup_selected = state.popup_selected.saturating_add(1).min(last_index);
            }
        }
        Action::SelectPrev => {
            state.popup_selected = state.popup_selected.saturating_sub(1);
        }
        Action::AcceptSuggestion => {
            // A popup the user closed keeps its items; accepting from it would add a tag
            // nobody can see.
            if state.popup_visible && can_accept_more_tags(state) {
                if let Some(tag) = state.popup_items.get(state.popup_selected).cloned() {
                    state.tags.push(tag);
                    state.input.clear();
                    state.update_popup();
                }
            }
        }
        Action::AcceptInput => {
            let tag = state.input.trim().to_string();
            if can_accept_more_tags(state)
                && crate::model::is_valid(&tag)
                && !state.tags.contains(&tag)
            {
                state.tags.push(tag);
                state.input.clear();
                state.update_popup();
            }
        }
        Action::RemoveLast => {
            state.tags.pop();
        }
        Action::Close => {
            state.popup_visible = false;
        }
    }
}

fn can_accept_more_tags(state: &State) -> bool {
    state.tags.len() < MAX_TAGS
}

#[derive(Debug, Clone)]
pub struct Style {
    pub tag_chip: ratatui::style::Style,
    pub input: ratatui::style::Style,
    pub popup_normal: ratatui::style::Style,
    pub popup_selected: ratatui::style::Style,
    pub body: ratatui::style::Style,
}

impl Default for Style {
    fn default() -> Self {
        Self {
            tag_chip: ratatui::style::Style::new()
                .fg(ratatui::style::Color::Black)
                .bg(ratatui::style::Color::Cyan),
            input: ratatui::style::Style::new(),
            popup_normal: ratatui::style::Style::new(),
            popup_selected: ratatui::style::Style::new().bg(ratatui::style::Color::Rgb(
                SELECTED_RED,
                SELECTED_GREEN,
                SELECTED_BLUE,
            )),
            body: ratatui::style::Style::new(),
        }
    }
}

pub struct Widget<'a> {
    style: Style,
    block: Option<ratatui::widgets::Block<'a>>,
}

impl<'a> Widget<'a> {
    pub fn new(style: Style) -> Self {
        Self { style, block: None }
    }

    pub fn block(mut self, block: ratatui::widgets::Block<'a>) -> Self {
        self.block = Some(block);
        self
    }
}

impl ratatui::widgets::StatefulWidget for Widget<'_> {
    type State = State;

    fn render(
        self,
        area: ratatui::layout::Rect,
        buf: &mut ratatui::buffer::Buffer,
        state: &mut Self::State,
    ) {
        let inner = if let Some(block) = &self.block {
            let inner = block.inner(area);
            ratatui::widgets::Widget::render(block.clone(), area, buf);
            inner
        } else {
            area
        };
        if inner.height == 0 {
            return;
        }

        let spans = tag_line_spans(state, self.style.tag_chip, self.style.input, inner.width);
        buf.set_line(
            inner.x,
            inner.y,
            &ratatui::text::Line::from(spans),
            inner.width,
        );

        if state.popup_visible {
            render_popup(inner, buf, state, &self.style);
        }
    }
}

fn tag_line_spans(
    state: &State,
    chip_style: ratatui::style::Style,
    input_style: ratatui::style::Style,
    width: u16,
) -> Vec<ratatui::text::Span<'static>> {
    debug_assert!(state.tags.len() <= MAX_TAGS);
    let input_span = ratatui::text::Span::styled(state.input.clone(), input_style);
    let cursor_span = ratatui::text::Span::styled("▎", input_style);
    // The input and its cursor are where the user is editing: reserve them before the chips so a
    // long chip cannot push the typed text and cursor off the row.
    let mut remaining =
        usize::from(width).saturating_sub(input_span.width().saturating_add(cursor_span.width()));
    let span_slots = state
        .tags
        .len()
        .saturating_mul(TAG_SPANS_PER_CHIP)
        .saturating_add(INPUT_SPAN_COUNT);
    let mut spans = Vec::with_capacity(span_slots);
    for tag in &state.tags {
        let chip = ratatui::text::Span::styled(format!(" {tag} "), chip_style);
        let separator = ratatui::text::Span::raw(" ");
        let chip_width = chip.width().saturating_add(separator.width());
        if chip_width > remaining {
            break;
        }
        remaining = remaining.saturating_sub(chip_width);
        spans.push(chip);
        spans.push(separator);
    }
    spans.push(input_span);
    spans.push(cursor_span);
    spans
}

fn render_popup(
    inner: ratatui::layout::Rect,
    buf: &mut ratatui::buffer::Buffer,
    state: &State,
    style: &Style,
) {
    debug_assert!(inner.width <= buf.area.width);
    debug_assert!(state.popup_selected < state.popup_items.len());
    let bottom = rect_bottom(inner);
    let visible = usize::from(inner.height.saturating_sub(POPUP_FIRST_ROW_OFFSET));
    let start = popup_start(state.popup_selected, visible, state.popup_items.len());
    for (slot, index) in (start..state.popup_items.len()).take(visible).enumerate() {
        let item = &state.popup_items[index];
        let popup_row_slot = match u16::try_from(slot) {
            Ok(value) => value,
            Err(_) => break,
        };
        let y = inner
            .y
            .saturating_add(POPUP_FIRST_ROW_OFFSET)
            .saturating_add(popup_row_slot);
        if y >= bottom {
            break;
        }
        let is_selected = index == state.popup_selected;
        let item_style = if is_selected {
            style.popup_selected
        } else {
            style.popup_normal
        };
        if is_selected {
            for x in inner.x..rect_right(inner) {
                buf[(x, y)].set_style(item_style);
            }
        }
        buf.set_line(
            inner.x,
            y,
            &ratatui::text::Line::from(ratatui::text::Span::styled(
                format!("  {}", item),
                item_style,
            )),
            inner.width,
        );
    }
}

/// First popup item to draw, so the selected one is among the `visible` rows.
fn popup_start(selected: usize, visible: usize, item_count: usize) -> usize {
    if visible == 0 {
        return 0;
    }
    let first = selected.saturating_sub(visible.saturating_sub(1));
    first.min(item_count.saturating_sub(visible))
}

fn rect_right(rect: ratatui::layout::Rect) -> u16 {
    rect.x.saturating_add(rect.width)
}

fn rect_bottom(rect: ratatui::layout::Rect) -> u16 {
    rect.y.saturating_add(rect.height)
}

#[cfg(test)]
mod render_purity {
    use super::*;

    #[test]
    fn rendering_does_not_mutate_tag_editor_state() {
        let mut state = State::new(vec!["work".to_string(), "home".to_string()]);
        let _ = handle_action(&mut state, Action::TypeChar('w'));
        let before = (
            state.tags.clone(),
            state.input.clone(),
            state.vocabulary.clone(),
            state.popup_items.clone(),
            state.popup_selected,
            state.popup_visible,
        );

        for (width, height) in [(40u16, 3u16), (40, 12)] {
            let area = ratatui::layout::Rect::new(0, 0, width, height);
            let mut buffer = ratatui::buffer::Buffer::empty(area);
            ratatui::widgets::StatefulWidget::render(
                Widget::new(Style::default()),
                area,
                &mut buffer,
                &mut state,
            );
        }

        assert_eq!(
            (
                state.tags.clone(),
                state.input.clone(),
                state.vocabulary.clone(),
                state.popup_items.clone(),
                state.popup_selected,
                state.popup_visible,
            ),
            before,
            "rendering wrote tag editor state"
        );
    }
}
