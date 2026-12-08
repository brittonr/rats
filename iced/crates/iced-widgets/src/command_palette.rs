//! Iced adapter for the shared headless command-palette behavior.
//!
//! [`IcedCommandPaletteAdapter`] owns one accepted
//! [`CommandPaletteModel`]. Open state stays caller-controlled: the application
//! opens the surface and unmounts it after the adapter reports a selection or a
//! cancellation. Keyboard input arrives as a shared [`LogicalKeystroke`]; query
//! text arrives as [`IcedCommandPaletteEvent::QueryChanged`] from the rendered
//! text field; row presses arrive as [`IcedCommandPaletteEvent::Activate`].
//!
//! The adapter recomputes no shared meaning: filtering, fuzzy scoring, active
//! row repair, navigation policy, disabled-action rejection, diagnostics, and
//! effects all come from [`reduce_command_palette_through_prompt`]. A disabled
//! row publishes nothing from the view, and an activation addressing it is
//! rejected by the shared reducer with the accepted model preserved.

use iced::alignment::Vertical;
use iced::widget::{button, column, container, space, text, text_input};
use iced::{Background, Border, Color, Element, Length, Point, Theme};
use ratcore::action_registry::{ActionId, LogicalKey, LogicalKeystroke};
use ratcore::command_palette::{
    CommandPaletteCandidate, CommandPaletteModel, CommandPaletteNavigationPolicy,
    CommandPaletteOutput,
};
use ratcore::headless_components::CoreTenFamily;
use ratcore::prompt_completion::reduce_command_palette_through_prompt;

use crate::look::{ControlLook, ControlState};
use crate::mounted_family::{
    MountedFamilyIcedResult, MountedIcedRun, closed_facts, finish_receipt,
};
use crate::theme::IcedThemeProjection;

const PANEL_WIDTH: f32 = 320.0;
const QUERY_HEIGHT: f32 = 36.0;
const ROW_HEIGHT: f32 = 30.0;
const TEXT_PADDING: f32 = 8.0;
const QUERY_PLACEHOLDER: &str = "Type a command";
const EMPTY_LABEL: &str = "No results";
const SELECTION_ALPHA: f32 = 0.4;

/// Events produced by the elements of [`IcedCommandPaletteAdapter::view`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IcedCommandPaletteEvent {
    /// The query field text changed.
    QueryChanged(String),
    /// A visible, enabled row was pressed.
    Activate(ActionId),
    /// The rendered surface was cancelled by the application overlay layer.
    Cancel,
}

/// Iced-lifetime-owned adapter around accepted Ratcore command-palette behavior.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IcedCommandPaletteAdapter {
    model: CommandPaletteModel,
}

impl IcedCommandPaletteAdapter {
    /// Builds an adapter from caller-owned candidates and navigation policy.
    #[must_use]
    pub fn new(
        candidates: Vec<CommandPaletteCandidate>,
        navigation_policy: CommandPaletteNavigationPolicy,
        open: bool,
    ) -> Self {
        let built = CommandPaletteModel::build(candidates, navigation_policy, open);
        Self { model: built.model }
    }

    /// Returns the accepted shared model.
    #[must_use]
    pub const fn model(&self) -> &CommandPaletteModel {
        &self.model
    }

    /// Applies one shared message through the prompt-completion bridge.
    fn apply(
        &mut self,
        message: ratcore::command_palette::CommandPaletteMessage,
    ) -> ratcore::command_palette::CommandPaletteTransition {
        let transition = reduce_command_palette_through_prompt(&self.model, message);
        if transition.accepted {
            self.model = transition.model.clone();
        }
        transition
    }

    /// Opens and resets the palette for a new interaction.
    #[must_use]
    pub fn open(&mut self) -> ratcore::command_palette::CommandPaletteTransition {
        self.apply(ratcore::command_palette::CommandPaletteMessage::Open)
    }

    /// Replaces the query text.
    #[must_use]
    pub fn replace_query(
        &mut self,
        query: impl Into<String>,
    ) -> ratcore::command_palette::CommandPaletteTransition {
        self.apply(ratcore::command_palette::CommandPaletteMessage::ReplaceQuery(query.into()))
    }

    /// Cancels and requests that the renderer close the palette.
    #[must_use]
    pub fn cancel(&mut self) -> ratcore::command_palette::CommandPaletteTransition {
        self.apply(ratcore::command_palette::CommandPaletteMessage::Cancel)
    }

    /// Moves the active row according to the model's navigation policy.
    #[must_use]
    pub fn move_active(
        &mut self,
        direction: ratcore::command_palette::CommandPaletteDirection,
    ) -> ratcore::command_palette::CommandPaletteTransition {
        self.apply(ratcore::command_palette::CommandPaletteMessage::Move(
            direction,
        ))
    }

    /// Normalizes and applies one logical keystroke.
    ///
    /// Returns `None` when the keystroke is not a palette key, so the caller can
    /// route it elsewhere. Printable characters belong to the query field.
    #[must_use]
    pub fn handle_keystroke(
        &mut self,
        stroke: &LogicalKeystroke,
    ) -> Option<ratcore::command_palette::CommandPaletteTransition> {
        let message = normalize_command_palette_keystroke(stroke)?;
        Some(self.apply(message))
    }

    /// Applies one event produced by the elements of [`Self::view`].
    #[must_use]
    pub fn handle_event(
        &mut self,
        event: IcedCommandPaletteEvent,
    ) -> ratcore::command_palette::CommandPaletteTransition {
        match event {
            IcedCommandPaletteEvent::QueryChanged(query) => self.replace_query(query),
            IcedCommandPaletteEvent::Activate(action_id) => self
                .apply(ratcore::command_palette::CommandPaletteMessage::ActivateAction(action_id)),
            IcedCommandPaletteEvent::Cancel => self.cancel(),
        }
    }

    /// Builds the query field and the filtered rows, and nothing while closed.
    ///
    /// Disabled rows publish nothing. The view does not highlight matched
    /// characters; it renders the candidate label and exposes the active row as
    /// a selected control. Match-highlight rendering and backdrop dismissal stay
    /// application concerns.
    pub fn view<'a, Message>(
        &self,
        theme: &IcedThemeProjection,
        on_event: impl Fn(IcedCommandPaletteEvent) -> Message + 'a,
    ) -> Element<'a, Message>
    where
        Message: Clone + 'a,
    {
        if !self.model.is_open() {
            return space().width(0.0).height(0.0).into();
        }
        let ink = theme.color("text").unwrap_or_default();
        let muted = theme.color("text-muted").unwrap_or_default();
        let mut rows: Vec<Element<'a, Message>> = Vec::new();
        if self.model.matches().is_empty() {
            rows.push(
                text(EMPTY_LABEL)
                    .width(Length::Fill)
                    .height(ROW_HEIGHT)
                    .align_y(Vertical::Center)
                    .color(muted)
                    .into(),
            );
        }
        for matched in self.model.matches() {
            let candidate = &self.model.candidates()[matched.candidate_index()];
            let active = self.model.active_action_id() == Some(candidate.action_id());
            let look = ControlLook::new(
                theme,
                ControlState {
                    selected: active,
                    focused: active,
                    disabled: !candidate.is_enabled(),
                    ..ControlState::default()
                },
            );
            let message = candidate.is_enabled().then(|| {
                on_event(IcedCommandPaletteEvent::Activate(
                    candidate.action_id().clone(),
                ))
            });
            rows.push(
                button(
                    text(candidate.label().to_string())
                        .width(Length::Fill)
                        .height(Length::Fill)
                        .align_y(Vertical::Center),
                )
                .width(Length::Fill)
                .height(ROW_HEIGHT)
                .padding([0.0, TEXT_PADDING])
                .on_press_maybe(message)
                .style(move |_: &Theme, status| look.style(status))
                .into(),
            );
        }
        let query = text_input(QUERY_PLACEHOLDER, self.model.query())
            .on_input(move |value| on_event(IcedCommandPaletteEvent::QueryChanged(value)))
            .width(Length::Fill)
            .padding([0.0, TEXT_PADDING])
            .style(query_style(theme, ink, muted));
        let query = container(query).width(Length::Fill).height(QUERY_HEIGHT);
        let mut parts: Vec<Element<'a, Message>> = vec![query.into()];
        parts.extend(rows);
        column(parts).width(PANEL_WIDTH).into()
    }
}

/// Maps a shared keystroke to a palette message.
///
/// A keystroke carrying any modifier is never a palette key: modified strokes
/// belong to shortcut routing. Printable characters are not mapped because they
/// belong to the query field.
#[must_use]
pub fn normalize_command_palette_keystroke(
    stroke: &LogicalKeystroke,
) -> Option<ratcore::command_palette::CommandPaletteMessage> {
    use ratcore::command_palette::{CommandPaletteDirection, CommandPaletteMessage};
    if !stroke.modifiers().is_empty() {
        return None;
    }
    match stroke.key() {
        LogicalKey::ArrowDown => Some(CommandPaletteMessage::Move(CommandPaletteDirection::Next)),
        LogicalKey::ArrowUp => Some(CommandPaletteMessage::Move(
            CommandPaletteDirection::Previous,
        )),
        LogicalKey::Enter => Some(CommandPaletteMessage::Activate),
        LogicalKey::Escape => Some(CommandPaletteMessage::Cancel),
        _ => None,
    }
}

fn query_style(
    theme: &IcedThemeProjection,
    ink: Color,
    muted: Color,
) -> impl Fn(&Theme, text_input::Status) -> text_input::Style + 'static {
    let surface = theme.color("surface").unwrap_or_default();
    let focus = theme.interactions.focused;
    let selection = Color {
        a: SELECTION_ALPHA,
        ..theme.interactions.selected
    };
    let width = theme.focus_width;
    move |_: &Theme, status: text_input::Status| text_input::Style {
        background: Background::Color(surface),
        border: Border {
            color: match status {
                text_input::Status::Focused { .. } => focus,
                text_input::Status::Active
                | text_input::Status::Hovered
                | text_input::Status::Disabled => Color::TRANSPARENT,
            },
            width,
            radius: 0.0.into(),
        },
        icon: ink,
        placeholder: muted,
        value: ink,
        selection,
    }
}

/// Runs the mounted CommandPalette scenario on the offscreen tiny-skia surface.
///
/// The scenario paints the production palette, filters with a query, clears the
/// query, presses a disabled row that publishes nothing and preserves the frame,
/// moves with a keyboard key, activates an enabled row, and finishes with the
/// palette closed.
///
/// # Errors
///
/// Returns a bounded failure code when the fixture, paint, input, refusal, or
/// receipt admission does not hold.
pub fn iced_mounted_command_palette_receipt() -> MountedFamilyIcedResult {
    const FAMILY: CoreTenFamily = CoreTenFamily::CommandPalette;
    const RECEIPT_HEIGHT: u32 = 132;
    let facts = closed_facts(FAMILY)?;
    let mut adapter = IcedCommandPaletteAdapter::new(
        vec![
            CommandPaletteCandidate::enabled("file.open", "Open file"),
            CommandPaletteCandidate::enabled("file.close", "Close file"),
            CommandPaletteCandidate::disabled("edit.undo", "Undo", "nothing to undo"),
        ],
        CommandPaletteNavigationPolicy::Wrap,
        true,
    );
    let mut run = MountedIcedRun::new(PANEL_WIDTH as u32, RECEIPT_HEIGHT)?;
    let theme = run.theme().clone();
    let capture = run.render(adapter.view(&theme, |event| event));
    if capture
        .rgba()
        .chunks_exact(4)
        .all(|pixel| pixel == [u8::MAX; 4])
    {
        return Err("blank-mount");
    }
    let paint_hash = capture.blake3();

    let filtered = adapter.replace_query("open");
    if !filtered.accepted
        || adapter.model().query() != "open"
        || adapter.model().matches().len() != 1
    {
        return Err("query-filtered");
    }
    let cleared = adapter.replace_query("");
    if !cleared.accepted || adapter.model().matches().len() != 3 {
        return Err("query-cleared");
    }

    let disabled_index = adapter
        .model()
        .matches()
        .iter()
        .position(|row| {
            adapter.model().candidates()[row.candidate_index()]
                .action_id()
                .as_str()
                == "edit.undo"
        })
        .ok_or("disabled-row")?;
    let disabled_point = Point::new(
        PANEL_WIDTH / 2.0,
        QUERY_HEIGHT + disabled_index as f32 * ROW_HEIGHT + ROW_HEIGHT / 2.0,
    );
    let refusal_before_hash = run.hash(adapter.view(&theme, |event| event));
    let refused = run.press(adapter.view(&theme, |event| event), disabled_point);
    if !refused.is_empty() {
        return Err("disabled-activation-refused");
    }
    let refusal_after_hash = run.hash(adapter.view(&theme, |event| event));
    if refusal_before_hash != refusal_after_hash {
        return Err("refusal-changed-state");
    }

    let before_row = adapter.model().active_action_id().cloned();
    let moved = adapter
        .handle_keystroke(&palette_key(LogicalKey::ArrowDown))
        .ok_or("next-not-consumed")?;
    if !moved.accepted || adapter.model().active_action_id() == before_row.as_ref() {
        return Err("selection-moved");
    }
    let active = adapter
        .model()
        .active_action_id()
        .cloned()
        .ok_or("active-row")?;
    let active_index = adapter
        .model()
        .matches()
        .iter()
        .position(|row| adapter.model().candidates()[row.candidate_index()].action_id() == &active)
        .ok_or("active-index")?;
    let active_point = Point::new(
        PANEL_WIDTH / 2.0,
        QUERY_HEIGHT + active_index as f32 * ROW_HEIGHT + ROW_HEIGHT / 2.0,
    );
    let pressed = run.press(adapter.view(&theme, |event| event), active_point);
    let [IcedCommandPaletteEvent::Activate(action)] = pressed.as_slice() else {
        return Err("activation-not-published");
    };
    if action != &active {
        return Err("activation-wrong-target");
    }
    let activated = adapter.handle_event(IcedCommandPaletteEvent::Activate(action.clone()));
    if !activated.accepted || activated.output != Some(CommandPaletteOutput::Select(action.clone()))
    {
        return Err("activation-committed");
    }
    if adapter.model().is_open() {
        return Err("closed");
    }
    let accepted_hash = run.hash(adapter.view(&theme, |event| event));

    finish_receipt(
        FAMILY,
        facts,
        &paint_hash,
        &accepted_hash,
        &refusal_before_hash,
        &refusal_after_hash,
    )
}

fn palette_key(key: LogicalKey) -> LogicalKeystroke {
    LogicalKeystroke::try_new(key, Vec::new()).expect("unmodified keystroke")
}

#[cfg(test)]
mod tests {
    use ratcore::command_palette::{
        CommandPaletteDiagnosticCode, CommandPaletteDirection, CommandPaletteMessage,
    };

    use super::*;

    fn adapter() -> IcedCommandPaletteAdapter {
        IcedCommandPaletteAdapter::new(
            vec![
                CommandPaletteCandidate::enabled("file.open", "Open file"),
                CommandPaletteCandidate::disabled("edit.undo", "Undo", "nothing to undo"),
            ],
            CommandPaletteNavigationPolicy::Wrap,
            true,
        )
    }

    #[test]
    fn keystrokes_normalize_to_shared_messages() {
        let cases = [
            (
                LogicalKey::ArrowDown,
                Some(CommandPaletteMessage::Move(CommandPaletteDirection::Next)),
            ),
            (
                LogicalKey::ArrowUp,
                Some(CommandPaletteMessage::Move(
                    CommandPaletteDirection::Previous,
                )),
            ),
            (LogicalKey::Enter, Some(CommandPaletteMessage::Activate)),
            (LogicalKey::Escape, Some(CommandPaletteMessage::Cancel)),
            (LogicalKey::Character('a'), None),
            (LogicalKey::Tab, None),
        ];
        for (key, expected) in cases {
            assert_eq!(
                normalize_command_palette_keystroke(&palette_key(key.clone())),
                expected,
                "{key:?}"
            );
        }
    }

    #[test]
    fn a_disabled_activation_is_rejected_and_preserves_the_accepted_model() {
        let mut adapter = adapter();
        let before = adapter.model().clone();
        let transition = adapter.handle_event(IcedCommandPaletteEvent::Activate(ActionId::new(
            "edit.undo",
        )));
        assert!(!transition.accepted);
        assert!(transition.output.is_none());
        assert_eq!(
            transition.diagnostics[0].code,
            CommandPaletteDiagnosticCode::DisabledAction
        );
        assert_eq!(adapter.model(), &before);
    }

    #[test]
    fn a_query_change_filters_and_reports_no_matches_for_an_absent_action() {
        let mut adapter = adapter();
        let filtered = adapter.replace_query("open");
        assert!(filtered.accepted);
        assert_eq!(adapter.model().matches().len(), 1);
        let missing = adapter.handle_event(IcedCommandPaletteEvent::Activate(ActionId::new(
            "file.missing",
        )));
        assert!(!missing.accepted);
        assert_eq!(
            missing.diagnostics[0].code,
            CommandPaletteDiagnosticCode::UnknownAction
        );
    }
}
