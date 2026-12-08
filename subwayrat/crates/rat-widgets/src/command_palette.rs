//! Terminal command palette adapter over the shared renderer-neutral model.
//!
//! Physical keys are normalized here; filtering, active-row repair, navigation,
//! activation, cancellation, and diagnostics stay in `ratcore::command_palette`.

use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Clear, Paragraph};
use ratcore::action_registry::ActionId;
use ratcore::command_palette::{
    CommandPaletteCandidate, CommandPaletteDiagnostic, CommandPaletteDirection,
    CommandPaletteMessage, CommandPaletteModel, CommandPaletteNavigationPolicy,
    CommandPaletteOutput, CommandPaletteTransition, reduce_command_palette,
};

use crate::theme::WidgetTheme;

const PALETTE_HORIZONTAL_MARGIN: u16 = 4;
const PALETTE_MAX_WIDTH: u16 = 72;
const PALETTE_MAX_HEIGHT: u16 = 16;
const PALETTE_TITLE: &str = " Commands ";
const ACTIVE_MARKER: &str = "› ";
const INACTIVE_MARKER: &str = "  ";
const DISABLED_SUFFIX: &str = "  (disabled)";

/// Physical terminal keys the adapter understands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TerminalPaletteKey {
    /// One committed character appended to the query.
    Character(char),
    /// Remove the final character from the query.
    Backspace,
    /// Move to the previous match.
    Up,
    /// Move to the next match.
    Down,
    /// Activate the active match.
    Enter,
    /// Cancel and close without selecting.
    Escape,
}

/// Accepted effect the caller must apply.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TerminalPaletteOutcome {
    /// Invoke the selected action through application infrastructure.
    Selected(ActionId),
    /// Close the palette without selecting.
    Closed,
}

/// Thin terminal adapter over the shared command palette model.
pub struct TerminalCommandPalette {
    model: CommandPaletteModel,
    outcome: Option<TerminalPaletteOutcome>,
}

impl TerminalCommandPalette {
    /// Builds a palette and reports malformed or duplicate initial candidates.
    #[must_use]
    pub fn build(
        candidates: Vec<CommandPaletteCandidate>,
        navigation_policy: CommandPaletteNavigationPolicy,
        open: bool,
    ) -> (Self, Vec<CommandPaletteDiagnostic>) {
        let build = CommandPaletteModel::build(candidates, navigation_policy, open);
        (
            Self {
                model: build.model,
                outcome: None,
            },
            build.diagnostics,
        )
    }

    /// Returns the accepted shared palette model.
    #[must_use]
    pub fn model(&self) -> &CommandPaletteModel {
        &self.model
    }

    /// Returns the effect accepted by the last key, if any.
    #[must_use]
    pub fn outcome(&self) -> Option<&TerminalPaletteOutcome> {
        self.outcome.as_ref()
    }

    /// Takes the effect accepted by the last key.
    pub fn take_outcome(&mut self) -> Option<TerminalPaletteOutcome> {
        self.outcome.take()
    }

    /// Applies one physical key through the shared reducer.
    ///
    /// Returns `None` when the palette is closed and the key is ignored, or
    /// when the key maps to no message. A rejected transition is returned with
    /// its stable diagnostic and the accepted model unchanged.
    pub fn handle_key(
        &mut self,
        key: TerminalPaletteKey,
    ) -> Option<CommandPaletteTransition> {
        if !self.model.is_open() {
            return None;
        }
        let message = match key {
            TerminalPaletteKey::Character(character) => {
                let mut query = self.model.query().to_string();
                query.push(character);
                CommandPaletteMessage::ReplaceQuery(query)
            }
            TerminalPaletteKey::Backspace => {
                let mut query = self.model.query().to_string();
                query.pop();
                CommandPaletteMessage::ReplaceQuery(query)
            }
            TerminalPaletteKey::Up => {
                CommandPaletteMessage::Move(CommandPaletteDirection::Previous)
            }
            TerminalPaletteKey::Down => CommandPaletteMessage::Move(CommandPaletteDirection::Next),
            TerminalPaletteKey::Enter => CommandPaletteMessage::Activate,
            TerminalPaletteKey::Escape => CommandPaletteMessage::Cancel,
        };
        let transition = reduce_command_palette(&self.model, message);
        if transition.accepted {
            self.model = transition.model.clone();
            self.outcome = transition.output.as_ref().map(|output| match output {
                CommandPaletteOutput::Select(action) => {
                    TerminalPaletteOutcome::Selected(action.clone())
                }
                CommandPaletteOutput::Close => TerminalPaletteOutcome::Closed,
            });
        }
        Some(transition)
    }

    /// Renders the accepted projection inside the caller's area.
    pub fn render(&self, frame: &mut Frame, area: Rect, theme: &WidgetTheme) {
        let Some(outer) = palette_area(area) else {
            return;
        };
        frame.render_widget(Clear, outer);
        let block = Block::default()
            .borders(Borders::ALL)
            .border_style(Style::default().fg(theme.border_focused))
            .title(PALETTE_TITLE);
        let inner = block.inner(outer);
        frame.render_widget(block, outer);
        if inner.width == 0 || inner.height == 0 {
            return;
        }
        let query_area = Rect::new(inner.x, inner.y, inner.width, 1);
        frame.render_widget(
            Paragraph::new(Line::from(vec![
                Span::styled("> ", Style::default().fg(theme.primary)),
                Span::styled(
                    self.model.query().to_string(),
                    Style::default().fg(theme.text),
                ),
            ])),
            query_area,
        );
        if inner.height < 2 {
            return;
        }
        let rows_area = Rect::new(
            inner.x,
            inner.y.saturating_add(1),
            inner.width,
            inner.height.saturating_sub(1),
        );
        frame.render_widget(Paragraph::new(self.rows(theme)), rows_area);
    }

    fn rows(&self, theme: &WidgetTheme) -> Vec<Line<'static>> {
        let active = self.model.active_action_id();
        self.model
            .matches()
            .iter()
            .map(|row| {
                let candidate = &self.model.candidates()[row.candidate_index()];
                let is_active = active == Some(candidate.action_id());
                let marker = if is_active {
                    Span::styled(ACTIVE_MARKER, Style::default().fg(theme.primary))
                } else {
                    Span::raw(INACTIVE_MARKER)
                };
                let label_style = if !candidate.is_enabled() {
                    Style::default().fg(theme.text_disabled)
                } else if is_active {
                    Style::default()
                        .fg(theme.text)
                        .add_modifier(Modifier::BOLD)
                } else {
                    Style::default().fg(theme.text)
                };
                let mut spans = vec![marker, Span::styled(candidate.label().to_string(), label_style)];
                if !candidate.is_enabled() {
                    spans.push(Span::styled(
                        DISABLED_SUFFIX,
                        Style::default().fg(theme.text_disabled),
                    ));
                }
                Line::from(spans)
            })
            .collect()
    }
}

fn palette_area(area: Rect) -> Option<Rect> {
    if area.width == 0 || area.height == 0 {
        return None;
    }
    let width = area
        .width
        .saturating_sub(PALETTE_HORIZONTAL_MARGIN)
        .min(PALETTE_MAX_WIDTH)
        .min(area.width);
    let height = area.height.min(PALETTE_MAX_HEIGHT);
    if width == 0 || height == 0 {
        return None;
    }
    Some(Rect::new(
        area.x.saturating_add(area.width.saturating_sub(width) / 2),
        area.y,
        width,
        height,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use ratatui::Terminal;
    use ratatui::backend::TestBackend;

    const WIDE_VIEWPORT: Rect = Rect::new(0, 0, 80, 24);

    fn candidates() -> Vec<CommandPaletteCandidate> {
        vec![
            CommandPaletteCandidate::enabled("action.open", "Open file"),
            CommandPaletteCandidate::disabled("action.build", "Build project", "build is running"),
            CommandPaletteCandidate::enabled("action.settings", "Open settings"),
        ]
    }

    fn palette() -> TerminalCommandPalette {
        TerminalCommandPalette::build(
            candidates(),
            CommandPaletteNavigationPolicy::Clamp,
            true,
        )
        .0
    }

    #[test]
    fn typing_filters_and_enter_commits_the_active_action() {
        let mut palette = palette();
        for character in "open".chars() {
            let transition = palette
                .handle_key(TerminalPaletteKey::Character(character))
                .expect("open palette accepts characters");
            assert!(transition.accepted);
            assert!(transition.output.is_none());
        }
        assert_eq!(palette.model().query(), "open");
        assert_eq!(palette.model().matches().len(), 2);
        let transition = palette
            .handle_key(TerminalPaletteKey::Enter)
            .expect("enter");
        assert!(transition.accepted);
        assert_eq!(
            transition.output,
            Some(CommandPaletteOutput::Select(ActionId::new(
                "action.open"
            )))
        );
        assert_eq!(
            palette.take_outcome(),
            Some(TerminalPaletteOutcome::Selected(ActionId::new(
                "action.open"
            )))
        );
        assert!(!palette.model().is_open());
    }

    #[test]
    fn a_disabled_activation_is_rejected_and_preserves_the_model() {
        let mut palette = palette();
        for character in "build".chars() {
            let _ = palette.handle_key(TerminalPaletteKey::Character(character));
        }
        let before = palette.model().clone();
        let transition = palette
            .handle_key(TerminalPaletteKey::Enter)
            .expect("enter");
        assert!(!transition.accepted);
        assert_eq!(
            transition.diagnostics[0].code,
            ratcore::command_palette::CommandPaletteDiagnosticCode::DisabledAction
        );
        assert!(transition.output.is_none());
        assert_eq!(palette.model(), &before);
        assert!(palette.outcome().is_none());
    }

    #[test]
    fn escape_closes_without_a_selection() {
        let mut palette = palette();
        let transition = palette
            .handle_key(TerminalPaletteKey::Escape)
            .expect("escape");
        assert!(transition.accepted);
        assert_eq!(
            palette.take_outcome(),
            Some(TerminalPaletteOutcome::Closed)
        );
        assert!(!palette.model().is_open());
        assert!(palette
            .handle_key(TerminalPaletteKey::Character('x'))
            .is_none());
    }

    #[test]
    fn the_projection_paints_every_match_without_local_filtering() {
        let mut palette = palette();
        let _ = palette.handle_key(TerminalPaletteKey::Character('o'));
        let mut terminal = Terminal::new(TestBackend::new(80, 24)).expect("terminal");
        terminal
            .draw(|frame| palette.render(frame, WIDE_VIEWPORT, &WidgetTheme::default()))
            .expect("render");
        let buffer = terminal.backend().buffer().clone();
        let rendered = buffer
            .content()
            .iter()
            .map(ratatui::buffer::Cell::symbol)
            .collect::<String>();
        assert!(rendered.contains("Commands"));
        assert!(rendered.contains("Open file"));
        assert!(rendered.contains("Build project"));
        assert!(rendered.contains("(disabled)"));
    }
}
