//! Rendering the fuzzy finder.

use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, StatefulWidget, Widget};

use crate::state::FuzzyState;
use crate::types::FuzzySource;

#[derive(Debug, Clone)]
pub struct FuzzyStyle {
    pub prompt: Style,
    pub query: Style,
    pub match_highlight: Style,
    pub selected: Style,
    pub context: Style,
    pub count: Style,
    pub body: Style,
}

impl Default for FuzzyStyle {
    fn default() -> Self {
        Self {
            prompt: Style::default().fg(Color::Cyan),
            query: Style::default().add_modifier(Modifier::BOLD),
            match_highlight: Style::default()
                .fg(Color::Yellow)
                .add_modifier(Modifier::BOLD),
            selected: Style::default().bg(Color::Rgb(40, 40, 60)),
            context: Style::default().fg(Color::DarkGray),
            count: Style::default().fg(Color::DarkGray),
            body: Style::default(),
        }
    }
}

/// The fuzzy finder widget. Requires a `FuzzySource` reference for rendering candidate text.
pub struct FuzzyFinder<'a, S: FuzzySource> {
    source: &'a S,
    style: FuzzyStyle,
    block: Option<Block<'a>>,
}

impl<'a, S: FuzzySource> FuzzyFinder<'a, S> {
    pub fn new(source: &'a S, style: FuzzyStyle) -> Self {
        Self {
            source,
            style,
            block: None,
        }
    }

    pub fn block(mut self, block: Block<'a>) -> Self {
        self.block = Some(block);
        self
    }
}

impl<S: FuzzySource> StatefulWidget for FuzzyFinder<'_, S> {
    type State = FuzzyState;

    fn render(self, area: Rect, buf: &mut Buffer, state: &mut Self::State) {
        let inner = if let Some(block) = &self.block {
            let inner = block.inner(area);
            block.clone().render(area, buf);
            inner
        } else {
            area
        };
        if inner.width < 5 || inner.height < 2 {
            return;
        }

        let candidates = self.source.candidates();

        // Input line
        let prompt_line = Line::from(vec![
            Span::styled("> ", self.style.prompt),
            Span::styled(state.query.as_str(), self.style.query),
        ]);
        let prompt_width = prompt_line.width();
        buf.set_line(inner.x, inner.y, &prompt_line, inner.width);

        // Count
        let total = candidates.len();
        let filtered = state.results.len();
        let count_str = format!("{}/{}", filtered, total);
        // Keep one cell between the input and the complete count.
        if prompt_width.saturating_add(count_str.len()) < usize::from(inner.width) {
            let count_width = count_str.len() as u16;
            let count_x = inner.x + inner.width - count_width;
            buf.set_line(
                count_x,
                inner.y,
                &Line::from(Span::styled(count_str, self.style.count)),
                count_width,
            );
        }

        // Result list
        let list_height = (inner.height - 1) as usize;
        // The model owns the offset; drawing clamps its own read of it.
        let scroll_offset = state.scroll_offset.min(state.results.len());
        let visible_end = state
            .results
            .len()
            .min(scroll_offset.saturating_add(list_height));
        let visible = &state.results[scroll_offset..visible_end];
        for (row, scored) in visible.iter().enumerate() {
            let y = inner.y + 1 + row as u16;
            let is_selected = scroll_offset + row == state.selected;

            if is_selected {
                for x in inner.x..inner.x + inner.width {
                    buf[(x, y)].set_style(self.style.selected);
                }
            }

            if let Some(candidate) = candidates.get(scored.index.get()) {
                // Icon
                let mut spans: Vec<Span<'static>> = Vec::new();
                if let Some(icon) = candidate.icon {
                    spans.push(Span::styled(format!("{} ", icon), self.style.body));
                }

                // Text with match highlights
                let text_chars: Vec<char> = candidate.text.chars().collect();
                let mut chunk = String::new();
                let mut in_match = false;
                for (ci, &ch) in text_chars.iter().enumerate() {
                    let is_match = scored.positions.iter().any(|p| p.get() == ci);
                    if is_match != in_match {
                        if !chunk.is_empty() {
                            let sty = if in_match {
                                self.style.match_highlight
                            } else {
                                self.style.body
                            };
                            spans.push(Span::styled(std::mem::take(&mut chunk), sty));
                        }
                        in_match = is_match;
                    }
                    chunk.push(ch);
                }
                if !chunk.is_empty() {
                    let sty = if in_match {
                        self.style.match_highlight
                    } else {
                        self.style.body
                    };
                    spans.push(Span::styled(chunk, sty));
                }

                // Context
                if let Some(ref ctx) = candidate.context {
                    spans.push(Span::styled(format!("  {}", ctx), self.style.context));
                }

                buf.set_line(inner.x, y, &Line::from(spans), inner.width);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use ratatui::Terminal;
    use ratatui::backend::TestBackend;

    use super::{FuzzyFinder, FuzzyStyle};
    use crate::action::{Action, handle_action};
    use crate::state::FuzzyState;
    use crate::types::FuzzyCandidate;

    fn numbered_source(count: usize) -> Vec<FuzzyCandidate> {
        (0..count)
            .map(|index| FuzzyCandidate {
                id: format!("id-{index}"),
                text: format!("Item {index}"),
                context: None,
                icon: None,
            })
            .collect()
    }

    fn draw(source: &Vec<FuzzyCandidate>, state: &mut FuzzyState, width: u16, height: u16) {
        let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
        terminal
            .draw(|frame| {
                frame.render_stateful_widget(
                    FuzzyFinder::new(source, FuzzyStyle::default()),
                    frame.area(),
                    state,
                );
            })
            .unwrap();
    }

    #[test]
    fn drawing_a_short_list_never_scrolls_the_model() {
        let source = numbered_source(100);
        let mut state = FuzzyState::new();
        handle_action(&mut state, Action::Open, &source);
        for _ in 0..5 {
            handle_action(&mut state, Action::SelectNext, &source);
        }
        assert_eq!(state.selected, 5);
        assert_eq!(state.scroll_offset, 0);

        for height in [4u16, 6] {
            draw(&source, &mut state, 20, height);
            assert_eq!(
                (
                    state.query.clone(),
                    state.selected,
                    state.scroll_offset,
                    state.open,
                ),
                (String::new(), 5, 0, true),
                "a {height}-row draw must not scroll the model"
            );
        }
    }

    #[test]
    fn a_reported_viewport_scrolls_the_active_row_into_the_drawn_list() {
        let source = numbered_source(100);
        let mut state = FuzzyState::new();
        handle_action(&mut state, Action::Open, &source);
        state.set_viewport_height(3);
        for _ in 0..5 {
            handle_action(&mut state, Action::SelectNext, &source);
        }
        assert_eq!(state.selected, 5);
        assert_eq!(
            state.scroll_offset, 3,
            "the action path must keep row 5 inside three rows"
        );

        draw(&source, &mut state, 20, 4);
        assert_eq!(state.scroll_offset, 3, "drawing must not move the offset");

        let mut terminal = Terminal::new(TestBackend::new(20, 4)).unwrap();
        terminal
            .draw(|frame| {
                frame.render_stateful_widget(
                    FuzzyFinder::new(&source, FuzzyStyle::default()),
                    frame.area(),
                    &mut state,
                );
            })
            .unwrap();
        let buffer = terminal.backend().buffer();
        let selected_bg = FuzzyStyle::default()
            .selected
            .bg
            .expect("the default active row is filled");
        let highlighted: Vec<u16> = (0..4)
            .filter(|&y| buffer.cell((0, y)).unwrap().bg == selected_bg)
            .collect();
        assert_eq!(highlighted, vec![3], "the active row is the last list row");
        let last_row: String = (0..20)
            .map(|x| buffer.cell((x, 3)).unwrap().symbol())
            .collect();
        assert!(last_row.contains("Item 5"), "last row: {last_row:?}");
    }

    #[test]
    fn count_wider_than_viewport_keeps_prompt_and_results() {
        let source: Vec<FuzzyCandidate> = (0..100)
            .map(|index| FuzzyCandidate {
                id: format!("id-{index}"),
                text: format!("Item {index}"),
                context: None,
                icon: None,
            })
            .collect();
        let mut state = FuzzyState::new();
        handle_action(&mut state, Action::Open, &source);
        assert_eq!(state.result_count(), 100);

        let mut terminal = Terminal::new(TestBackend::new(5, 3)).unwrap();
        terminal
            .draw(|frame| {
                frame.render_stateful_widget(
                    FuzzyFinder::new(&source, FuzzyStyle::default()),
                    frame.area(),
                    &mut state,
                );
            })
            .unwrap();
        let buffer = terminal.backend().buffer();
        assert_eq!(buffer.cell((0, 0)).unwrap().symbol(), ">");
        assert_eq!(buffer.cell((1, 0)).unwrap().symbol(), " ");
        assert_eq!(buffer.cell((0, 1)).unwrap().symbol(), "I");
    }

    #[test]
    fn fitting_count_does_not_overwrite_a_longer_query() {
        let source: Vec<FuzzyCandidate> = (0..100)
            .map(|index| FuzzyCandidate {
                id: format!("id-{index}"),
                text: format!("alpha {index}"),
                context: None,
                icon: None,
            })
            .collect();
        let mut state = FuzzyState::new();
        handle_action(&mut state, Action::Open, &source);
        for character in "alpha".chars() {
            handle_action(&mut state, Action::TypeChar(character), &source);
        }
        assert_eq!(state.result_count(), 100);

        for (width, count_fits_beside_query) in [(12, false), (16, true)] {
            let mut terminal = Terminal::new(TestBackend::new(width, 3)).unwrap();
            terminal
                .draw(|frame| {
                    frame.render_stateful_widget(
                        FuzzyFinder::new(&source, FuzzyStyle::default()),
                        frame.area(),
                        &mut state,
                    );
                })
                .unwrap();
            let buffer = terminal.backend().buffer();
            assert_eq!(buffer.cell((0, 0)).unwrap().symbol(), ">");
            assert_eq!(buffer.cell((2, 0)).unwrap().symbol(), "a");
            assert_eq!(buffer.cell((5, 0)).unwrap().symbol(), "h");
            assert_eq!(buffer.cell((6, 0)).unwrap().symbol(), "a");
            assert_eq!(buffer.cell((0, 1)).unwrap().symbol(), "a");
            if count_fits_beside_query {
                assert_eq!(buffer.cell((9, 0)).unwrap().symbol(), "1");
                assert_eq!(buffer.cell((15, 0)).unwrap().symbol(), "0");
            } else {
                assert_eq!(buffer.cell((9, 0)).unwrap().symbol(), " ");
            }
        }
    }

    #[test]
    fn unicode_query_reserves_terminal_cells_not_utf8_bytes_for_count() {
        let source: Vec<FuzzyCandidate> = (0..100)
            .map(|index| FuzzyCandidate {
                id: format!("id-{index}"),
                text: format!("界 {index}"),
                context: None,
                icon: None,
            })
            .collect();
        let mut state = FuzzyState::new();
        handle_action(&mut state, Action::Open, &source);
        handle_action(&mut state, Action::TypeChar('界'), &source);
        assert_eq!(state.result_count(), 100);

        for (width, count_fits) in [(11, false), (12, true)] {
            let mut terminal = Terminal::new(TestBackend::new(width, 3)).unwrap();
            terminal
                .draw(|frame| {
                    frame.render_stateful_widget(
                        FuzzyFinder::new(&source, FuzzyStyle::default()),
                        frame.area(),
                        &mut state,
                    );
                })
                .unwrap();
            let buffer = terminal.backend().buffer();
            assert_eq!(buffer.cell((2, 0)).unwrap().symbol(), "界");
            assert_eq!(buffer.cell((0, 1)).unwrap().symbol(), "界");
            if count_fits {
                assert_eq!(buffer.cell((5, 0)).unwrap().symbol(), "1");
                assert_eq!(buffer.cell((11, 0)).unwrap().symbol(), "0");
            } else {
                assert_eq!(buffer.cell((5, 0)).unwrap().symbol(), " ");
            }
        }
    }

    #[test]
    fn a_refused_candidate_update_never_leaves_the_selection_past_the_rows() {
        let candidate = |id: String, text: String| FuzzyCandidate {
            id,
            text,
            context: None,
            icon: None,
        };
        let source: Vec<FuzzyCandidate> = (0..30)
            .map(|index| candidate(format!("a{index}"), format!("Item {index}")))
            .collect();
        let mut state = FuzzyState::new();
        handle_action(&mut state, Action::Open, &source);
        for _ in 0..20 {
            handle_action(&mut state, Action::SelectNext, &source);
        }
        assert_eq!(state.selected, 20);

        // A replacement the shared reducer refuses (an empty text is not a valid candidate)
        // that also drops the selected row from the supplied source.
        let mut replacement: Vec<FuzzyCandidate> = source[..10].to_vec();
        replacement.push(candidate("blank".to_string(), String::new()));
        state.update_results(&replacement);
        assert!(
            state.selected < state.results.len().max(1),
            "selected {} past {} rows",
            state.selected,
            state.results.len()
        );

        // Rendering must not slice past the rows.
        let mut terminal = Terminal::new(TestBackend::new(20, 5)).unwrap();
        terminal
            .draw(|frame| {
                frame.render_stateful_widget(
                    FuzzyFinder::new(&replacement, FuzzyStyle::default()),
                    frame.area(),
                    &mut state,
                );
            })
            .unwrap();
    }
}
