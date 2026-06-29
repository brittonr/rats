//! Key-value property drawer editor widget.

const SELECTED_RED: u8 = 40;
const SELECTED_GREEN: u8 = 40;
const SELECTED_BLUE: u8 = 60;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EditMode {
    None,
    Key,
    Value,
}

pub struct State {
    pub properties: Vec<(String, String)>,
    pub selected: usize,
    pub edit_mode: EditMode,
}

impl State {
    pub fn new(properties: Vec<(String, String)>) -> Self {
        Self {
            properties,
            selected: 0,
            edit_mode: EditMode::None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    SelectNext,
    SelectPrev,
    EditKey,
    EditValue,
    TypeChar(char),
    Backspace,
    AddProperty,
    DeleteProperty,
    Confirm,
    Cancel,
}

pub fn handle_action(state: &mut State, action: Action) {
    match action {
        Action::SelectNext => {
            state.edit_mode = EditMode::None;
            state.selected = select_next_index(state);
        }
        Action::SelectPrev => {
            state.edit_mode = EditMode::None;
            state.selected = state.selected.saturating_sub(1);
        }
        Action::EditKey => {
            state.edit_mode = EditMode::Key;
        }
        Action::EditValue => {
            state.edit_mode = EditMode::Value;
        }
        Action::TypeChar(character) => {
            let edit_mode = state.edit_mode;
            if let Some(entry) = selected_entry_mut(state) {
                match edit_mode {
                    EditMode::Key => entry.0.push(character),
                    EditMode::Value => entry.1.push(character),
                    EditMode::None => {}
                }
            }
        }
        Action::Backspace => {
            let edit_mode = state.edit_mode;
            if let Some(entry) = selected_entry_mut(state) {
                match edit_mode {
                    EditMode::Key => {
                        entry.0.pop();
                    }
                    EditMode::Value => {
                        entry.1.pop();
                    }
                    EditMode::None => {}
                }
            }
        }
        Action::AddProperty => {
            state.properties.push((String::new(), String::new()));
            state.selected = last_index(state.properties.len());
            state.edit_mode = EditMode::Key;
        }
        Action::DeleteProperty => {
            if state.properties.is_empty() {
                return;
            }
            state.properties.remove(state.selected);
            state.selected = select_after_delete(state);
            state.edit_mode = EditMode::None;
        }
        Action::Confirm | Action::Cancel => {
            state.edit_mode = EditMode::None;
        }
    }
}

fn select_next_index(state: &State) -> usize {
    state
        .selected
        .saturating_add(1)
        .min(last_index(state.properties.len()))
}

fn select_after_delete(state: &State) -> usize {
    if state.properties.is_empty() {
        return 0;
    }
    state.selected.min(last_index(state.properties.len()))
}

fn last_index(len: usize) -> usize {
    len.saturating_sub(1)
}

fn selected_entry_mut(state: &mut State) -> Option<&mut (String, String)> {
    state.properties.get_mut(state.selected)
}

#[derive(Debug, Clone)]
pub struct Style {
    pub key: ratatui::style::Style,
    pub value: ratatui::style::Style,
    pub separator: ratatui::style::Style,
    pub selected: ratatui::style::Style,
    pub edit_highlight: ratatui::style::Style,
    pub body: ratatui::style::Style,
}

impl Default for Style {
    fn default() -> Self {
        Self {
            key: ratatui::style::Style::new().fg(ratatui::style::Color::Cyan),
            value: ratatui::style::Style::new(),
            separator: ratatui::style::Style::new().fg(ratatui::style::Color::DarkGray),
            selected: ratatui::style::Style::new().bg(ratatui::style::Color::Rgb(
                SELECTED_RED,
                SELECTED_GREEN,
                SELECTED_BLUE,
            )),
            edit_highlight: ratatui::style::Style::new()
                .add_modifier(ratatui::style::Modifier::REVERSED),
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

        for (index, (y, (key, value))) in visible_entries(inner, state).enumerate() {
            let is_selected = index == state.selected;
            if is_selected {
                render_selected_row(inner, y, buf, self.style.selected);
            }

            let key_style = active_style(is_selected, state.edit_mode, EditMode::Key, &self.style);
            let value_style =
                active_style(is_selected, state.edit_mode, EditMode::Value, &self.style);
            let line = ratatui::text::Line::from(vec![
                ratatui::text::Span::styled(format!("  {key}"), key_style),
                ratatui::text::Span::styled(": ", self.style.separator),
                ratatui::text::Span::styled(value.clone(), value_style),
            ]);
            buf.set_line(inner.x, y, &line, inner.width);
        }
    }
}

fn visible_entries(
    inner: ratatui::layout::Rect,
    state: &State,
) -> impl Iterator<Item = (u16, &(String, String))> {
    (inner.y..rect_bottom(inner)).zip(state.properties.iter())
}

fn render_selected_row(
    inner: ratatui::layout::Rect,
    y: u16,
    buf: &mut ratatui::buffer::Buffer,
    style: ratatui::style::Style,
) {
    for x in inner.x..rect_right(inner) {
        buf[(x, y)].set_style(style);
    }
}

fn active_style(
    selected: bool,
    current: EditMode,
    target: EditMode,
    style: &Style,
) -> ratatui::style::Style {
    if selected && current == target {
        return style.edit_highlight;
    }
    match target {
        EditMode::Key => style.key,
        EditMode::Value => style.value,
        EditMode::None => style.body,
    }
}

fn rect_right(rect: ratatui::layout::Rect) -> u16 {
    rect.x.saturating_add(rect.width)
}

fn rect_bottom(rect: ratatui::layout::Rect) -> u16 {
    rect.y.saturating_add(rect.height)
}

#[cfg(test)]
mod tests {
    use super::*;

    const FIRST_ENTRY_INDEX: usize = 0;
    const SECOND_ENTRY_INDEX: usize = 1;
    const ONE_ENTRY: usize = 1;
    const KEY_ID: &str = "ID";
    const KEY_EFFORT: &str = "EFFORT";
    const VALUE_ABC: &str = "abc";
    const VALUE_EFFORT: &str = "45";

    #[test]
    fn add_and_edit_entry() {
        let mut state = State::new(vec![]);
        handle_action(&mut state, Action::AddProperty);
        assert_eq!(state.properties.len(), ONE_ENTRY);
        assert_eq!(state.edit_mode, EditMode::Key);
        handle_action(&mut state, Action::TypeChar('I'));
        handle_action(&mut state, Action::TypeChar('D'));
        assert_eq!(state.properties[FIRST_ENTRY_INDEX].0, KEY_ID);
    }

    #[test]
    fn delete_entry() {
        let mut state = State::new(vec![
            (KEY_ID.into(), VALUE_ABC.into()),
            (KEY_EFFORT.into(), VALUE_EFFORT.into()),
        ]);
        state.selected = SECOND_ENTRY_INDEX;
        handle_action(&mut state, Action::DeleteProperty);
        assert_eq!(state.properties.len(), ONE_ENTRY);
        assert_eq!(state.properties[FIRST_ENTRY_INDEX].0, KEY_ID);
    }

    #[test]
    fn delete_empty_keeps_state_stable() {
        let mut state = State::new(vec![]);
        handle_action(&mut state, Action::DeleteProperty);
        assert!(state.properties.is_empty());
        assert_eq!(state.selected, FIRST_ENTRY_INDEX);
        assert_eq!(state.edit_mode, EditMode::None);
    }
}
