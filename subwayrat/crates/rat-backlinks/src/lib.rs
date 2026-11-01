//! Backlinks panel: displays incoming references grouped by file.

use std::collections::HashMap;

use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, StatefulWidget, Widget};

// ── Types ────────────────────────────────────────────────────────────────────

#[derive(Debug, Clone)]
pub struct Backlink {
    pub source_file: String,
    pub source_heading: Option<String>,
    pub source_line: usize,
    pub context_before: String,
    pub context_line: String,
    pub context_after: String,
    pub link_text: String,
}

pub trait BacklinkSource {
    fn backlinks(&self, target_id: &str) -> Vec<Backlink>;
}

impl BacklinkSource for Vec<Backlink> {
    fn backlinks(&self, _target_id: &str) -> Vec<Backlink> {
        self.clone()
    }
}

// ── State ────────────────────────────────────────────────────────────────────

#[derive(Debug, Clone)]
struct FileGroup {
    file: String,
    count: usize,
    collapsed: bool,
    entry_indices: Vec<usize>,
}

/// What the panel's viewport follows while it is drawn.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum ScrollAnchor {
    /// Keep the selected row inside the drawn rows.
    #[default]
    Selection,
    /// Keep the offset a scroll action or the caller set.
    Offset,
    /// Keep the last row at the bottom.
    Bottom,
}

pub struct BacklinksState {
    pub target_id: String,
    pub target_label: String,
    pub backlinks: Vec<Backlink>,
    groups: Vec<FileGroup>,
    pub selected: usize,
    pub scroll_offset: usize,
    /// What the viewport follows; drawing resolves it without changing state.
    pub scroll_anchor: ScrollAnchor,
    pub context_lines: usize,
    /// List rows the host last reported; zero until it reports them.
    viewport_height: usize,
    jump_result: Option<(String, usize)>,
}

impl BacklinksState {
    pub fn new() -> Self {
        Self {
            target_id: String::new(),
            target_label: String::new(),
            backlinks: Vec::new(),
            groups: Vec::new(),
            selected: 0,
            scroll_offset: 0,
            scroll_anchor: ScrollAnchor::Selection,
            context_lines: 1,
            viewport_height: 0,
            jump_result: None,
        }
    }

    pub fn set_target(&mut self, id: &str, label: &str, source: &dyn BacklinkSource) {
        self.target_id = id.to_string();
        self.target_label = label.to_string();
        self.backlinks = source.backlinks(id);
        self.rebuild_groups();
        self.selected = 0;
        self.scroll_offset = 0;
        self.scroll_anchor = ScrollAnchor::Selection;
    }

    pub fn take_jump(&mut self) -> Option<(String, usize)> {
        self.jump_result.take()
    }

    pub fn total_count(&self) -> usize {
        self.backlinks.len()
    }

    /// Records the list rows the host will draw and reconciles the viewport.
    pub fn set_viewport_height(&mut self, viewport_height: usize) {
        self.viewport_height = viewport_height;
        self.reconcile_scroll();
    }

    /// Moves the offset so the current anchor holds inside the reported rows.
    fn reconcile_scroll(&mut self) {
        let rows = self.visible_rows().len();
        let max_offset = rows.saturating_sub(self.viewport_height.max(1));
        let anchored = match self.scroll_anchor {
            ScrollAnchor::Selection => {
                if self.selected < self.scroll_offset {
                    self.selected
                } else if self.viewport_height > 0
                    && self.selected >= self.scroll_offset.saturating_add(self.viewport_height)
                {
                    self.selected.saturating_sub(self.viewport_height - 1)
                } else {
                    self.scroll_offset
                }
            }
            ScrollAnchor::Offset => self.scroll_offset,
            ScrollAnchor::Bottom => max_offset,
        };
        self.scroll_offset = anchored.min(max_offset);
    }

    fn rebuild_groups(&mut self) {
        let mut file_map: HashMap<String, Vec<usize>> = HashMap::new();
        for (i, bl) in self.backlinks.iter().enumerate() {
            file_map.entry(bl.source_file.clone()).or_default().push(i);
        }
        self.groups = file_map
            .into_iter()
            .map(|(file, indices)| FileGroup {
                count: indices.len(),
                file,
                collapsed: false,
                entry_indices: indices,
            })
            .collect();
        self.groups.sort_by(|a, b| a.file.cmp(&b.file));
    }

    /// Flat list of visible rows: (group_idx, Option<entry_idx>).
    /// None entry_idx = group header.
    fn visible_rows(&self) -> Vec<(usize, Option<usize>)> {
        let mut rows = Vec::new();
        for (gi, group) in self.groups.iter().enumerate() {
            rows.push((gi, None));
            if !group.collapsed {
                for &ei in &group.entry_indices {
                    rows.push((gi, Some(ei)));
                }
            }
        }
        rows
    }
}

impl Default for BacklinksState {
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
    ToggleGroup,
    Jump,
    ScrollUp,
    ScrollDown,
}

pub fn handle_action(state: &mut BacklinksState, action: Action) {
    let rows = state.visible_rows();
    state.scroll_anchor = match action {
        Action::ScrollUp | Action::ScrollDown => ScrollAnchor::Offset,
        _ => ScrollAnchor::Selection,
    };
    match action {
        Action::SelectNext => {
            state.selected = (state.selected + 1).min(rows.len().saturating_sub(1));
        }
        Action::SelectPrev => {
            state.selected = state.selected.saturating_sub(1);
        }
        Action::ToggleGroup => {
            if let Some(&(gi, entry)) = rows.get(state.selected) {
                if entry.is_none() {
                    state.groups[gi].collapsed = !state.groups[gi].collapsed;
                }
            }
        }
        Action::Jump => {
            if let Some(&(_, Some(ei))) = rows.get(state.selected) {
                if let Some(bl) = state.backlinks.get(ei) {
                    state.jump_result = Some((bl.source_file.clone(), bl.source_line));
                }
            }
        }
        Action::ScrollUp => {
            state.scroll_offset = state.scroll_offset.saturating_sub(1);
        }
        Action::ScrollDown => {
            state.scroll_offset = (state.scroll_offset + 1).min(rows.len().saturating_sub(1));
        }
    }
    state.reconcile_scroll();
}

// ── Style ────────────────────────────────────────────────────────────────────

#[derive(Debug, Clone)]
pub struct BacklinksStyle {
    pub file_header: Style,
    pub line_number: Style,
    pub context_dimmed: Style,
    pub link_highlight: Style,
    pub selected: Style,
    pub collapse_indicator: Style,
    pub title: Style,
    pub body: Style,
}

impl Default for BacklinksStyle {
    fn default() -> Self {
        Self {
            file_header: Style::default()
                .fg(Color::Cyan)
                .add_modifier(Modifier::BOLD),
            line_number: Style::default().fg(Color::DarkGray),
            context_dimmed: Style::default().fg(Color::Rgb(100, 100, 100)),
            link_highlight: Style::default()
                .fg(Color::Yellow)
                .add_modifier(Modifier::UNDERLINED),
            selected: Style::default().bg(Color::Rgb(40, 40, 60)),
            collapse_indicator: Style::default().fg(Color::DarkGray),
            title: Style::default()
                .fg(Color::Cyan)
                .add_modifier(Modifier::BOLD),
            body: Style::default(),
        }
    }
}

// ── Widget ───────────────────────────────────────────────────────────────────

pub struct BacklinksPanel<'a> {
    style: BacklinksStyle,
    block: Option<Block<'a>>,
}

impl<'a> BacklinksPanel<'a> {
    pub fn new(style: BacklinksStyle) -> Self {
        Self { style, block: None }
    }
    pub fn block(mut self, block: Block<'a>) -> Self {
        self.block = Some(block);
        self
    }
}

impl StatefulWidget for BacklinksPanel<'_> {
    type State = BacklinksState;

    fn render(self, area: Rect, buf: &mut Buffer, state: &mut Self::State) {
        let title = format!(
            "Backlinks: {} ({})",
            state.target_label,
            state.total_count()
        );
        let block = self.block.unwrap_or_else(|| Block::default()).title(title);
        let inner = block.inner(area);
        block.render(area, buf);

        if inner.width == 0 || inner.height == 0 {
            return;
        }

        let rows = state.visible_rows();
        let visible_height = inner.height as usize;

        // The model owns the offset; this draw resolves its own window from the
        // anchor and never writes either back.
        let scroll_offset = drawn_scroll_offset(state, rows.len(), visible_height);
        let visible_end = rows.len().min(scroll_offset.saturating_add(visible_height));
        let display = &rows[scroll_offset..visible_end];

        for (row_i, &(gi, entry)) in display.iter().enumerate() {
            let y = inner.y + row_i as u16;
            let is_selected = scroll_offset + row_i == state.selected;

            if is_selected {
                for x in inner.x..inner.x + inner.width {
                    buf[(x, y)].set_style(self.style.selected);
                }
            }

            match entry {
                None => {
                    // File group header
                    let group = &state.groups[gi];
                    let indicator = if group.collapsed { "▶" } else { "▼" };
                    let line = Line::from(vec![
                        Span::styled(format!("{} ", indicator), self.style.collapse_indicator),
                        Span::styled(
                            format!("{} ({})", group.file, group.count),
                            self.style.file_header,
                        ),
                    ]);
                    buf.set_line(inner.x, y, &line, inner.width);
                }
                Some(ei) => {
                    if let Some(bl) = state.backlinks.get(ei) {
                        // Context line with link highlighted
                        let line_num =
                            Span::styled(format!("{:4} ", bl.source_line), self.style.line_number);
                        let context = highlight_link(&bl.context_line, &bl.link_text, &self.style);
                        let mut spans = vec![Span::raw("  "), line_num];
                        spans.extend(context);
                        buf.set_line(inner.x, y, &Line::from(spans), inner.width);
                    }
                }
            }
        }
    }
}

/// First row one draw shows, resolved from the anchor without touching the model.
fn drawn_scroll_offset(state: &BacklinksState, row_count: usize, visible_height: usize) -> usize {
    let max_offset = row_count.saturating_sub(visible_height);
    let anchored = match state.scroll_anchor {
        ScrollAnchor::Selection | ScrollAnchor::Offset => state.scroll_offset,
        ScrollAnchor::Bottom => max_offset,
    };
    anchored.min(max_offset)
}

fn highlight_link(line: &str, link_text: &str, style: &BacklinksStyle) -> Vec<Span<'static>> {
    if let Some(pos) = line.find(link_text) {
        vec![
            Span::styled(line[..pos].to_string(), style.body),
            Span::styled(link_text.to_string(), style.link_highlight),
            Span::styled(line[pos + link_text.len()..].to_string(), style.body),
        ]
    } else {
        vec![Span::styled(line.to_string(), style.body)]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_backlinks() -> Vec<Backlink> {
        vec![
            Backlink {
                source_file: "notes.org".into(),
                source_heading: Some("Meeting".into()),
                source_line: 42,
                context_before: "previous".into(),
                context_line: "see [[Ship docs]] for details".into(),
                context_after: "next line".into(),
                link_text: "Ship docs".into(),
            },
            Backlink {
                source_file: "notes.org".into(),
                source_heading: None,
                source_line: 88,
                context_before: "".into(),
                context_line: "related to [[Ship docs]]".into(),
                context_after: "".into(),
                link_text: "Ship docs".into(),
            },
            Backlink {
                source_file: "projects.org".into(),
                source_heading: None,
                source_line: 10,
                context_before: "".into(),
                context_line: "depends on [[Ship docs]]".into(),
                context_after: "".into(),
                link_text: "Ship docs".into(),
            },
        ]
    }

    #[test]
    fn groups_by_file() {
        let bls = sample_backlinks();
        let mut state = BacklinksState::new();
        state.set_target("id-1", "Ship docs", &bls);
        assert_eq!(state.groups.len(), 2); // notes.org, projects.org
    }

    #[test]
    fn collapse_expand() {
        let bls = sample_backlinks();
        let mut state = BacklinksState::new();
        state.set_target("id-1", "Ship docs", &bls);

        let rows_before = state.visible_rows().len();
        // Select first group header, toggle collapse
        state.selected = 0;
        handle_action(&mut state, Action::ToggleGroup);
        let rows_after = state.visible_rows().len();
        assert!(
            rows_after < rows_before,
            "collapsing should reduce visible rows"
        );
    }

    #[test]
    fn jump_on_entry() {
        let bls = sample_backlinks();
        let mut state = BacklinksState::new();
        state.set_target("id-1", "Ship docs", &bls);

        // Navigate to first entry (row 1 = first entry under first group)
        state.selected = 1;
        handle_action(&mut state, Action::Jump);
        let (file, line) = state.take_jump().unwrap();
        assert_eq!(file, "notes.org");
        assert_eq!(line, 42);
    }

    /// Reports the three list rows a 4-row buffer leaves under the title, then draws them.
    fn render_three_rows(state: &mut BacklinksState) {
        state.set_viewport_height(3);
        let area = Rect::new(0, 0, 40, 4);
        let mut buf = Buffer::empty(area);
        BacklinksPanel::new(BacklinksStyle::default()).render(area, &mut buf, state);
    }

    #[test]
    fn scroll_actions_move_the_viewport_instead_of_snapping_back_to_the_selection() {
        let bls = sample_backlinks();
        let mut state = BacklinksState::new();
        state.set_target("id-1", "Ship docs", &bls);
        render_three_rows(&mut state);

        handle_action(&mut state, Action::ScrollDown);
        render_three_rows(&mut state);
        assert_eq!(state.scroll_offset, 1);

        handle_action(&mut state, Action::ScrollUp);
        render_three_rows(&mut state);
        assert_eq!(state.scroll_offset, 0);
    }

    #[test]
    fn scrolling_stops_at_the_last_row_and_selection_moves_bring_it_back() {
        let bls = sample_backlinks();
        let mut state = BacklinksState::new();
        state.set_target("id-1", "Ship docs", &bls);

        for _ in 0..20 {
            handle_action(&mut state, Action::ScrollDown);
        }
        render_three_rows(&mut state);
        // Five rows in a three-row viewport: the last row sits at the bottom.
        assert_eq!(state.scroll_offset, 2);

        handle_action(&mut state, Action::SelectNext);
        render_three_rows(&mut state);
        let visible = state.scroll_offset..state.scroll_offset + 3;
        assert!(
            visible.contains(&state.selected),
            "{visible:?} hides {}",
            state.selected
        );
    }

    #[test]
    fn a_pinned_offset_survives_a_tall_render() {
        let bls = sample_backlinks();
        let mut state = BacklinksState::new();
        state.set_target("id-1", "Ship docs", &bls);
        state.set_viewport_height(3);
        for _ in 0..20 {
            handle_action(&mut state, Action::ScrollDown);
        }
        assert_eq!(state.scroll_anchor, ScrollAnchor::Offset);
        assert_eq!(state.scroll_offset, 2);

        // Five rows fit this viewport: only the drawn window may clamp.
        let area = Rect::new(0, 0, 40, 6);
        let mut buf = Buffer::empty(area);
        BacklinksPanel::new(BacklinksStyle::default()).render(area, &mut buf, &mut state);

        assert_eq!(
            state.scroll_offset, 2,
            "a tall render must not move the pinned offset"
        );
        let first_row: String = (0..40).map(|x| buf[(x, 1)].symbol()).collect();
        assert!(
            first_row.contains("notes.org"),
            "tall draw starts at the first row: {first_row:?}"
        );
        assert_eq!(state.scroll_anchor, ScrollAnchor::Offset);
    }

    #[test]
    fn a_bottom_anchor_draws_the_last_page_without_moving_the_model() {
        let bls = sample_backlinks();
        let mut state = BacklinksState::new();
        state.set_target("id-1", "Ship docs", &bls);
        state.scroll_anchor = ScrollAnchor::Bottom;

        let area = Rect::new(0, 0, 40, 4);
        let mut buf = Buffer::empty(area);
        BacklinksPanel::new(BacklinksStyle::default()).render(area, &mut buf, &mut state);

        // Five rows in a three-row window: the last page starts at row 2.
        let first_row: String = (0..40).map(|x| buf[(x, 1)].symbol()).collect();
        let last_row: String = (0..40).map(|x| buf[(x, 3)].symbol()).collect();
        assert!(
            first_row.contains("related to [[Ship docs]]"),
            "bottom anchor starts at the last page: {first_row:?}"
        );
        assert!(
            last_row.contains("depends on [[Ship docs]]"),
            "the last row sits at the bottom: {last_row:?}"
        );
        assert_eq!(state.scroll_offset, 0, "drawing must not move the offset");
    }
}
