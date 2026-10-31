//! Selection list dialog

// r[impl listbox_model.adapters]
// r[verify listbox_model.adapters.scenario]

use rat_chrome::overlay_frame;
use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::style::Style;
use ratatui::text::Span;
use ratatui::widgets::{List, ListItem};
use ratcore::headless_components::{
    LISTBOX_MAX_OPTION_TEXT_BYTES, LISTBOX_MAX_OPTIONS, ListboxBoundaryPolicy, ListboxCatalog,
    ListboxIntent, ListboxMessage, ListboxOption, ListboxPolicy, ListboxProjection, ListboxState,
    project_listbox, reduce_listbox,
};

use crate::popup_chrome::{
    POPUP_MARGIN, centered_overlay_model, clamped_axis, themed_overlay_style, title, usize_to_u16,
};
use crate::theme::WidgetTheme;

const SELECT_LIST_WIDTH: u16 = 40;
const BORDER_ROWS: u16 = 2;
/// What the shared catalog (which rejects empty labels) shows for an empty item.
const EMPTY_ITEM_LABEL: &str = " ";

/// Terminal adapter over the shared renderer-neutral listbox reducer.
pub struct SelectListModel {
    pub items: Vec<String>,
    pub selected: usize,
    /// Compatibility paint/input gate; hiding preserves shared selection.
    pub visible: bool,
    shared: ListboxState,
    /// The items as given at construction, indexed like the catalog options. `items` is a
    /// public compatibility field callers may edit, and the catalog's labels are sanitised,
    /// so `select()` answers from this copy.
    labels: Vec<String>,
}

impl SelectListModel {
    /// Builds the model over `items`.
    ///
    /// Any list is accepted. The shared listbox catalog holds at most `LISTBOX_MAX_OPTIONS`
    /// options, so only the first of those can be selected; it also rejects empty and overlong
    /// labels, so those show as a blank row and a label cut at a character boundary, while
    /// `select()` still returns the item exactly as given.
    pub fn new(items: Vec<String>) -> Self {
        let labels: Vec<String> = items.iter().take(LISTBOX_MAX_OPTIONS).cloned().collect();
        let options = labels
            .iter()
            .enumerate()
            .map(|(index, label)| ListboxOption {
                id: format!("option-{index}").into(),
                label: catalog_label(label),
                is_disabled: false,
                is_hidden: false,
            })
            .collect();
        let catalog = ListboxCatalog::new(1, options).expect("generated listbox catalog is valid");
        let policy = ListboxPolicy {
            boundary: ListboxBoundaryPolicy::Clamp,
            ..ListboxPolicy::default()
        };
        let mut shared =
            ListboxState::new(catalog, None, policy).expect("unselected listbox is valid");
        let _ = reduce_listbox(&mut shared, ListboxMessage::Open);
        Self {
            items,
            selected: 0,
            visible: true,
            shared,
            labels,
        }
    }

    pub fn move_up(&mut self) {
        if !self.visible {
            return;
        }
        focus_selected(&mut self.shared, self.selected);
        let _ = reduce_listbox(&mut self.shared, ListboxMessage::Previous);
        self.sync_selected();
    }

    pub fn move_down(&mut self) {
        if !self.visible {
            return;
        }
        focus_selected(&mut self.shared, self.selected);
        let _ = reduce_listbox(&mut self.shared, ListboxMessage::Next);
        self.sync_selected();
    }

    pub fn select(&self) -> Option<String> {
        if !self.visible {
            return None;
        }
        let mut state = self.with_selected();
        let transition = reduce_listbox(&mut state, ListboxMessage::Activate);
        let proposed = transition
            .intents
            .into_iter()
            .find_map(|intent| match intent {
                ListboxIntent::SelectionProposed(id) => Some(id),
                ListboxIntent::Cancelled | ListboxIntent::Closed => None,
            })?;
        let position = self
            .shared
            .catalog()
            .options()
            .iter()
            .position(|option| option.id == proposed)?;
        self.labels.get(position).cloned()
    }

    /// Returns the shared visual and semantic projection used by this adapter.
    pub fn projection(&self) -> ListboxProjection {
        project_listbox(&self.with_selected())
    }

    fn option_count(&self) -> usize {
        self.shared.catalog().options().len()
    }

    /// A copy of the shared state with `selected` applied, for read-only queries.
    fn with_selected(&self) -> ListboxState {
        let mut state = self.shared.clone();
        focus_selected(&mut state, self.selected);
        state
    }

    fn sync_selected(&mut self) {
        if let Some(active) = self.shared.active()
            && let Some(index) = self
                .shared
                .catalog()
                .options()
                .iter()
                .position(|option| option.id == *active)
        {
            self.selected = index;
        }
    }
}

pub struct SelectList {
    pub model: SelectListModel,
    pub title: String,
}

/// Focuses the option `selected` names in `shared`. `selected` is a public compatibility field
/// callers may write (the model spec selects "b" when it is 1), so the shared state follows it;
/// an index past the end means the last option.
fn focus_selected(shared: &mut ListboxState, selected: usize) {
    let count = shared.catalog().options().len();
    if count == 0 {
        return;
    }
    let wanted = shared.catalog().options()[selected.min(count - 1)]
        .id
        .clone();
    if shared.active() != Some(&wanted) {
        let _ = reduce_listbox(shared, ListboxMessage::FocusOption(wanted));
    }
}

/// A label the shared catalog accepts: non-empty and at most `LISTBOX_MAX_OPTION_TEXT_BYTES`
/// bytes, cut at a character boundary.
fn catalog_label(label: &str) -> String {
    if label.is_empty() {
        return EMPTY_ITEM_LABEL.to_string();
    }
    let mut end = label.len().min(LISTBOX_MAX_OPTION_TEXT_BYTES);
    while !label.is_char_boundary(end) {
        end -= 1;
    }
    label[..end].to_string()
}

impl SelectList {
    pub fn new(title: impl Into<String>, items: Vec<String>) -> Self {
        Self {
            model: SelectListModel::new(items),
            title: title.into(),
        }
    }

    pub fn move_up(&mut self) {
        self.model.move_up();
    }

    pub fn move_down(&mut self) {
        self.model.move_down();
    }

    pub fn select(&self) -> Option<String> {
        self.model.select()
    }

    pub fn render(&self, frame: &mut Frame, area: Rect) {
        self.render_themed(frame, area, &WidgetTheme::default());
    }

    pub fn render_themed(&self, frame: &mut Frame, area: Rect, theme: &WidgetTheme) {
        if !self.model.visible {
            return;
        }

        let model = select_overlay_model(area, &self.title, self.model.option_count());
        let style = themed_overlay_style(theme, theme.primary);
        let layout = overlay_frame(frame, area, &model, &style);

        if layout.inner.width == 0 || layout.inner.height == 0 {
            return;
        }

        frame.render_widget(
            select_list_items(&self.model, theme, usize::from(layout.inner.height)),
            layout.inner,
        );
    }
}

fn select_overlay_model(
    area: Rect,
    title_text: &str,
    item_count: usize,
) -> rat_chrome::OverlayModel {
    let width = clamped_axis(area.width, SELECT_LIST_WIDTH, POPUP_MARGIN);
    let preferred_height = usize_to_u16(item_count).saturating_add(BORDER_ROWS);
    let height = clamped_axis(area.height, preferred_height, POPUP_MARGIN);

    centered_overlay_model(width, height, title(title_text))
}

fn select_list_items<'a>(
    model: &'a SelectListModel,
    theme: &WidgetTheme,
    visible_height: usize,
) -> List<'a> {
    let projection = model.projection();
    let first_visible = projection
        .options
        .iter()
        .position(|option| option.is_active)
        .map(|active| active.saturating_add(1).saturating_sub(visible_height))
        .unwrap_or(0);
    let items: Vec<ListItem> = projection
        .options
        .into_iter()
        .skip(first_visible)
        .take(visible_height)
        .map(|option| {
            let style = if option.is_active {
                theme.highlight_style()
            } else {
                Style::default().fg(theme.text)
            };
            ListItem::new(Span::styled(option.label, style))
        })
        .collect();

    List::new(items)
}

#[cfg(test)]
mod tests {
    use super::*;
    use rat_chrome::compute_overlay_layout;
    use ratatui::Terminal;
    use ratatui::backend::TestBackend;
    use ratatui::buffer::Buffer;
    use ratatui::style::{Color, Modifier};
    use ratatui::text::Line;
    use ratatui::widgets::Paragraph;

    const VIEWPORT_WIDTH: u16 = 60;
    const VIEWPORT_HEIGHT: u16 = 12;
    const TINY_VIEWPORT_WIDTH: u16 = 1;
    const TINY_VIEWPORT_HEIGHT: u16 = 1;
    const BACKGROUND_CELL: &str = "x";
    const TITLE: &str = "Choose";
    const FIRST_ITEM: &str = "Alpha";
    const SECOND_ITEM: &str = "Beta";

    #[test]
    fn visible_select_list_uses_chrome_and_highlights_selection() {
        let mut list = sample_list();
        list.move_down();

        let buffer = render_select_list(&list, viewport());
        let layout = select_layout(viewport(), &list);
        let selected_y = layout.inner.y + u16::try_from(list.model.selected).unwrap();

        assert_eq!(buffer[(layout.outer.x, layout.outer.y)].fg, Color::Blue);
        assert_eq!(buffer[(layout.inner.x, selected_y)].symbol(), "B");
        assert!(
            buffer[(layout.inner.x, selected_y)]
                .modifier
                .contains(Modifier::BOLD)
        );
    }

    #[test]
    fn selected_option_stays_visible_when_popup_has_one_item_row() {
        let viewport = Rect::new(0, 0, 20, 7);
        let mut list = SelectList::new(
            TITLE,
            ["Alpha", "Beta", "Gamma", "Delta"]
                .into_iter()
                .map(str::to_string)
                .collect(),
        );
        let inner = select_layout(viewport, &list).inner;
        assert_eq!(inner.height, 1);

        for _ in 0..3 {
            list.move_down();
        }
        assert_eq!(list.select().as_deref(), Some("Delta"));
        let buffer = render_select_list(&list, viewport);
        let selected = &buffer[(inner.x, inner.y)];
        assert_eq!(selected.symbol(), "D");
        assert!(selected.modifier.contains(Modifier::BOLD));

        list.move_up();
        assert_eq!(list.select().as_deref(), Some("Gamma"));
        let buffer = render_select_list(&list, viewport);
        let selected = &buffer[(inner.x, inner.y)];
        assert_eq!(selected.symbol(), "G");
        assert!(selected.modifier.contains(Modifier::BOLD));
    }

    #[test]
    fn a_selected_index_written_to_the_model_is_honoured() {
        let mut list = SelectList::new(
            TITLE,
            ["a", "b", "c"].into_iter().map(str::to_string).collect(),
        );

        // The select-list-model spec: items ["a", "b", "c"] and `selected` 1 select "b".
        list.model.selected = 1;
        assert_eq!(list.select().as_deref(), Some("b"));

        let buffer = render_select_list(&list, viewport());
        let inner = select_layout(viewport(), &list).inner;
        assert!(
            buffer[(inner.x, inner.y + 1)]
                .modifier
                .contains(Modifier::BOLD)
        );

        // Navigation continues from the written index, and a stale one clamps to the last item.
        list.move_down();
        assert_eq!(list.model.selected, 2);
        assert_eq!(list.select().as_deref(), Some("c"));
        list.model.selected = 99;
        assert_eq!(list.select().as_deref(), Some("c"));
        list.move_up();
        assert_eq!(list.select().as_deref(), Some("b"));
    }

    #[test]
    fn legacy_items_edits_cannot_rebind_or_hide_projected_selection() {
        let mut list = SelectList::new(TITLE, vec!["Safe".into(), "Other".into()]);
        let inner = select_layout(viewport(), &list).inner;
        assert_eq!(list.select().as_deref(), Some("Safe"));

        list.model.items[0] = "Wrong".into();
        assert_eq!(list.select().as_deref(), Some("Safe"));

        list.model.items.clear();
        assert_eq!(list.select().as_deref(), Some("Safe"));
        let buffer = render_select_list(&list, viewport());
        let selected = &buffer[(inner.x, inner.y)];
        assert_eq!(selected.symbol(), "S");
        assert!(selected.modifier.contains(Modifier::BOLD));
    }

    #[test]
    fn hidden_select_list_is_noop() {
        let mut list = sample_list();
        list.model.visible = false;

        let expected = render_background(viewport());
        let actual = render_select_list(&list, viewport());

        assert_eq!(actual, expected);
    }

    #[test]
    fn empty_and_overlong_items_can_be_listed_and_selected_unchanged() {
        let long = "x".repeat(300);
        let mut list = SelectList::new(TITLE, vec!["ok".to_string(), String::new(), long.clone()]);
        // Rendering must not panic either.
        let _ = render_select_list(&list, viewport());

        list.move_down();
        assert_eq!(list.select().as_deref(), Some(""));
        list.move_down();
        assert_eq!(list.select().as_deref(), Some(long.as_str()));
    }

    #[test]
    fn more_items_than_the_shared_catalog_holds_do_not_panic() {
        let items: Vec<String> = (0..600).map(|index| index.to_string()).collect();
        let mut list = SelectList::new(TITLE, items);
        let _ = render_select_list(&list, viewport());

        assert_eq!(list.select().as_deref(), Some("0"));
        for _ in 0..700 {
            list.move_down();
        }
        // Navigation stops at the last item the shared catalog can hold.
        assert_eq!(list.select().as_deref(), Some("511"));
    }

    #[test]
    fn hidden_select_list_rejects_activation_and_navigation_until_shown() {
        let mut list = sample_list();
        list.move_down();
        assert_eq!(list.select().as_deref(), Some(SECOND_ITEM));

        list.model.visible = false;
        assert_eq!(list.select(), None);
        list.move_up();
        assert_eq!(list.model.selected, 1);
        list.move_down();
        assert_eq!(list.model.selected, 1);

        list.model.visible = true;
        assert_eq!(list.select().as_deref(), Some(SECOND_ITEM));
    }

    #[test]
    fn tiny_select_list_area_does_not_panic() {
        let list = sample_list();

        let buffer = render_select_list(&list, tiny_viewport());

        assert_eq!(buffer.area.width, TINY_VIEWPORT_WIDTH);
        assert_eq!(buffer.area.height, TINY_VIEWPORT_HEIGHT);
    }

    fn sample_list() -> SelectList {
        SelectList::new(TITLE, vec![FIRST_ITEM.to_string(), SECOND_ITEM.to_string()])
    }

    fn render_select_list(list: &SelectList, viewport: Rect) -> Buffer {
        let backend = TestBackend::new(viewport.width.max(1), viewport.height.max(1));
        let mut terminal = Terminal::new(backend).unwrap();
        terminal
            .draw(|frame| {
                let area = frame.area();
                render_test_background(frame, area);
                list.render(frame, area);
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

    fn select_layout(viewport: Rect, list: &SelectList) -> rat_chrome::OverlayLayout {
        compute_overlay_layout(
            viewport,
            &select_overlay_model(viewport, &list.title, list.model.option_count()),
        )
    }

    fn viewport() -> Rect {
        Rect::new(0, 0, VIEWPORT_WIDTH, VIEWPORT_HEIGHT)
    }

    fn tiny_viewport() -> Rect {
        Rect::new(0, 0, TINY_VIEWPORT_WIDTH, TINY_VIEWPORT_HEIGHT)
    }
}
