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
    /// Index of the first row drawn; render keeps `selected` inside the viewport.
    pub scroll_offset: usize,
    edit_origin: Option<EditOrigin>,
}

/// What `Action::Cancel` restores for the edit in progress.
#[derive(Debug, Clone)]
enum EditOrigin {
    /// An existing row as it was before its first edit.
    Existing {
        index: usize,
        entry: (String, String),
    },
    /// A row created by `AddProperty`: cancelling removes it and restores the selection.
    Added {
        index: usize,
        previous_selected: usize,
    },
}

impl State {
    pub fn new(properties: Vec<(String, String)>) -> Self {
        Self {
            properties,
            selected: 0,
            edit_mode: EditMode::None,
            scroll_offset: 0,
            edit_origin: None,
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
            state.edit_origin = None;
            state.selected = select_next_index(state);
        }
        Action::SelectPrev => {
            state.edit_mode = EditMode::None;
            state.edit_origin = None;
            state.selected = state.selected.saturating_sub(1);
        }
        Action::EditKey => {
            begin_edit(state, EditMode::Key);
        }
        Action::EditValue => {
            begin_edit(state, EditMode::Value);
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
            let previous_selected = state.selected;
            state.properties.push((String::new(), String::new()));
            state.selected = last_index(state.properties.len());
            state.edit_mode = EditMode::Key;
            state.edit_origin = Some(EditOrigin::Added {
                index: state.selected,
                previous_selected,
            });
        }
        Action::DeleteProperty => {
            if state.properties.is_empty() {
                return;
            }
            // `selected` is public, so a list the caller shortened can leave it past the end.
            if state.selected < state.properties.len() {
                state.properties.remove(state.selected);
            }
            state.selected = select_after_delete(state);
            state.edit_mode = EditMode::None;
            state.edit_origin = None;
        }
        Action::Confirm => {
            state.edit_mode = EditMode::None;
            state.edit_origin = None;
        }
        Action::Cancel => cancel_edit(state),
    }
}

/// Enters `mode` on the selected row, remembering the row as it was unless this edit
/// session already started on it (switching between key and value keeps the original).
fn begin_edit(state: &mut State, mode: EditMode) {
    state.edit_mode = mode;
    let continues_session = match &state.edit_origin {
        Some(EditOrigin::Existing { index, .. } | EditOrigin::Added { index, .. }) => {
            *index == state.selected
        }
        None => false,
    };
    if continues_session {
        return;
    }
    state.edit_origin = state
        .properties
        .get(state.selected)
        .map(|entry| EditOrigin::Existing {
            index: state.selected,
            entry: entry.clone(),
        });
}

/// Leaves edit mode and undoes what the edit session changed.
fn cancel_edit(state: &mut State) {
    state.edit_mode = EditMode::None;
    match state.edit_origin.take() {
        Some(EditOrigin::Existing { index, entry }) => {
            if let Some(slot) = state.properties.get_mut(index) {
                *slot = entry;
            }
        }
        Some(EditOrigin::Added {
            index,
            previous_selected,
        }) => {
            if index < state.properties.len() {
                state.properties.remove(index);
            }
            state.selected = previous_selected.min(last_index(state.properties.len()));
        }
        None => {}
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

        keep_selection_visible(state, usize::from(inner.height));
        for (y, index, (key, value)) in visible_entries(inner, state) {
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

/// Scrolls `state.scroll_offset` the least amount that puts `selected` inside a viewport of
/// `height` rows, without leaving blank rows below the last property.
fn keep_selection_visible(state: &mut State, height: usize) {
    state.scroll_offset = state
        .scroll_offset
        .min(state.properties.len().saturating_sub(height));
    if state.selected < state.scroll_offset {
        state.scroll_offset = state.selected;
    } else if state.selected >= state.scroll_offset.saturating_add(height) {
        state.scroll_offset = state.selected + 1 - height;
    }
}

/// Visible rows as (terminal row, property index, entry), starting at `scroll_offset`.
fn visible_entries(
    inner: ratatui::layout::Rect,
    state: &State,
) -> impl Iterator<Item = (u16, usize, &(String, String))> {
    (inner.y..rect_bottom(inner))
        .zip(
            state
                .properties
                .iter()
                .enumerate()
                .skip(state.scroll_offset),
        )
        .map(|(y, (index, entry))| (y, index, entry))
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

    fn effort_entry() -> (String, String) {
        (KEY_EFFORT.into(), VALUE_EFFORT.into())
    }

    #[test]
    fn confirm_keeps_the_edit_and_cancel_discards_it() {
        let mut confirmed = State::new(vec![effort_entry()]);
        handle_action(&mut confirmed, Action::EditValue);
        handle_action(&mut confirmed, Action::TypeChar('6'));
        handle_action(&mut confirmed, Action::Confirm);
        assert_eq!(confirmed.properties[FIRST_ENTRY_INDEX].1, "456");
        assert_eq!(confirmed.edit_mode, EditMode::None);

        let mut cancelled = State::new(vec![effort_entry()]);
        handle_action(&mut cancelled, Action::EditValue);
        handle_action(&mut cancelled, Action::TypeChar('6'));
        handle_action(&mut cancelled, Action::Cancel);
        assert_eq!(cancelled.properties, vec![effort_entry()]);
        assert_eq!(cancelled.edit_mode, EditMode::None);
    }

    #[test]
    fn cancel_restores_both_key_and_value_after_switching_fields() {
        let mut state = State::new(vec![effort_entry()]);
        handle_action(&mut state, Action::EditKey);
        handle_action(&mut state, Action::TypeChar('X'));
        handle_action(&mut state, Action::EditValue);
        handle_action(&mut state, Action::Backspace);
        handle_action(&mut state, Action::Cancel);
        assert_eq!(state.properties, vec![effort_entry()]);
    }

    #[test]
    fn cancelling_a_new_property_removes_it_and_restores_the_selection() {
        let mut state = State::new(vec![(KEY_ID.into(), VALUE_ABC.into()), effort_entry()]);
        state.selected = FIRST_ENTRY_INDEX;
        handle_action(&mut state, Action::AddProperty);
        handle_action(&mut state, Action::TypeChar('K'));
        handle_action(&mut state, Action::Cancel);
        assert_eq!(state.properties.len(), 2);
        assert_eq!(state.selected, FIRST_ENTRY_INDEX);
        assert_eq!(state.edit_mode, EditMode::None);
    }

    #[test]
    fn moving_the_selection_keeps_the_edit_and_a_later_cancel_has_nothing_to_undo() {
        let mut state = State::new(vec![effort_entry(), (KEY_ID.into(), VALUE_ABC.into())]);
        handle_action(&mut state, Action::EditValue);
        handle_action(&mut state, Action::TypeChar('6'));
        handle_action(&mut state, Action::SelectNext);
        handle_action(&mut state, Action::Cancel);
        assert_eq!(state.properties[FIRST_ENTRY_INDEX].1, "456");
    }

    #[test]
    fn deleting_with_a_selection_past_a_shortened_list_does_not_panic() {
        let mut state = State::new(vec![
            (KEY_ID.into(), VALUE_ABC.into()),
            effort_entry(),
            ("A".into(), "b".into()),
        ]);
        state.selected = 2;
        // The caller replaces the public list with a shorter one.
        state.properties.truncate(ONE_ENTRY);

        handle_action(&mut state, Action::DeleteProperty);

        assert_eq!(state.properties.len(), ONE_ENTRY);
        assert_eq!(state.selected, FIRST_ENTRY_INDEX);
    }

    /// Text of terminal row `y` in `buf`.
    fn row_text(buf: &ratatui::buffer::Buffer, y: u16) -> String {
        (0..buf.area.width).map(|x| buf[(x, y)].symbol()).collect()
    }

    #[test]
    fn the_selected_row_is_drawn_even_when_it_is_below_the_viewport() {
        let mut state = State::new(
            (0..5)
                .map(|index| (format!("KEY{index}"), format!("value{index}")))
                .collect(),
        );
        handle_action(&mut state, Action::AddProperty);
        handle_action(&mut state, Action::TypeChar('N'));
        let area = ratatui::layout::Rect::new(0, 0, 24, 3);
        let mut buf = ratatui::buffer::Buffer::empty(area);

        ratatui::widgets::StatefulWidget::render(
            Widget::new(Style::default()),
            area,
            &mut buf,
            &mut state,
        );

        assert!(
            row_text(&buf, 2).starts_with("  N"),
            "{:?}",
            row_text(&buf, 2)
        );
        let highlighted = buf[(0, 2)].style().bg;
        assert_eq!(highlighted, Style::default().selected.bg);
    }
}

#[cfg(test)]
mod render_purity {
    use super::*;

    #[test]
    fn rendering_does_not_mutate_property_editor_state() {
        let mut state = State::new(vec![
            ("theme".to_string(), "dark".to_string()),
            ("size".to_string(), "lg".to_string()),
        ]);
        let _ = handle_action(&mut state, Action::EditKey);
        let before = (
            state.properties.clone(),
            state.selected,
            state.edit_mode,
            state.scroll_offset,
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
                state.properties.clone(),
                state.selected,
                state.edit_mode,
                state.scroll_offset,
            ),
            before,
            "rendering wrote property editor state"
        );
    }
}
