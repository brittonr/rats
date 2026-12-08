//! Iced adapter for the shared headless listbox behavior.
//!
//! [`IcedListboxAdapter`] owns one accepted [`ListboxState`]: a searchable
//! popup list with a caller-controlled selection. Keyboard input arrives as a
//! shared [`LogicalKeystroke`]; pointer and text input arrive as typed
//! [`IcedListboxEvent`] values published by the elements of
//! [`IcedListboxAdapter::view`]. A pressed option only *proposes* its
//! selection; the caller commits it with [`IcedListboxAdapter::commit_selection`].
//!
//! Unlike the tree and the date picker, shared listbox messages carry no
//! generation, so stale input is rejected by identity instead: an option that
//! is absent, disabled, hidden, or filtered out is an ineligible target. A
//! press applies a focus message first and the action second, and a rejected
//! focus is returned instead of acting, so a press on such an option can never
//! propose whichever option happened to be active. Native events, geometry,
//! and focus execution never enter the shared state, and the adapter
//! recomputes no shared meaning: filtering, ordering, traversal, repair, and
//! diagnostics all come from Ratcore.

use iced::alignment::Vertical;
use iced::widget::{button, column, row, space, text, text_input};
use iced::{Background, Border, Color, Element, Length, Point, Theme};
use ratcore::action_registry::{LogicalKey, LogicalKeystroke};
use ratcore::headless_components::{
    CoreTenFamily, ListboxCatalog, ListboxDiagnostic, ListboxMessage, ListboxOption,
    ListboxOptionId, ListboxPolicy, ListboxProjection, ListboxState, ListboxTransition,
    ListboxTransitionKind, project_listbox, reduce_listbox,
};

use crate::look::{ControlLook, ControlState};
use crate::mounted_family::{
    MountedFamilyIcedResult, MountedIcedRun, closed_facts, finish_receipt,
};
use crate::semantics::{IcedSemanticProjection, project_iced_semantics};
use crate::theme::IcedThemeProjection;

const CONTROL_HEIGHT: f32 = 36.0;
const TOGGLE_WIDTH: f32 = 36.0;
const OPTION_HEIGHT: f32 = 30.0;
const VIEW_WIDTH: f32 = 240.0;
const TEXT_PADDING: f32 = 6.0;
const INPUT_VERTICAL_PADDING: f32 = 7.0;
const SELECTION_ALPHA: f32 = 0.4;
const SEARCH_PLACEHOLDER: &str = "Search";
const EMPTY_LABEL: &str = "No matches";

/// Events produced by the elements of [`IcedListboxAdapter::view`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IcedListboxEvent {
    /// The control was pressed while the popup was closed.
    Open,
    /// The control was pressed while the popup was open.
    Close,
    /// The query text changed.
    QueryChanged(String),
    /// A visible, enabled option was pressed with the primary button.
    OptionPressed(ListboxOptionId),
}

/// Iced-lifetime-owned adapter around accepted Ratcore listbox behavior.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IcedListboxAdapter {
    state: ListboxState,
}

impl IcedListboxAdapter {
    /// Validates and constructs an adapter without storing native events or geometry.
    ///
    /// # Errors
    ///
    /// Returns the shared diagnostic for an unknown or ineligible selection.
    pub fn new(
        catalog: ListboxCatalog,
        selected: Option<ListboxOptionId>,
        policy: ListboxPolicy,
    ) -> Result<Self, ListboxDiagnostic> {
        ListboxState::new(catalog, selected, policy).map(|state| Self { state })
    }

    /// Returns the accepted shared state.
    #[must_use]
    pub const fn state(&self) -> &ListboxState {
        &self.state
    }

    /// Returns the shared immutable projection consumed by the Iced view.
    #[must_use]
    pub fn projection(&self) -> ListboxProjection {
        project_listbox(&self.state)
    }

    /// Returns the Iced projection of the shared semantic snapshot.
    ///
    /// It is shared data for the Iced keyboard path and tests, not native accessibility.
    #[must_use]
    pub fn semantics(&self) -> IcedSemanticProjection {
        project_iced_semantics(&self.projection().semantics)
    }

    /// Normalizes and applies one logical keystroke.
    ///
    /// Returns `None` when the keystroke is not a listbox key, so the caller
    /// can route it elsewhere.
    #[must_use]
    pub fn handle_keystroke(&mut self, stroke: &LogicalKeystroke) -> Option<ListboxTransition> {
        let message = normalize_listbox_keystroke(stroke)?;
        Some(reduce_listbox(&mut self.state, message))
    }

    /// Applies one event produced by the elements of [`Self::view`].
    ///
    /// An option press returns the proposal, or the rejected focus when the
    /// option is absent, disabled, hidden, or filtered out.
    #[must_use]
    pub fn handle_event(&mut self, event: IcedListboxEvent) -> ListboxTransition {
        match event {
            IcedListboxEvent::Open => reduce_listbox(&mut self.state, ListboxMessage::Open),
            IcedListboxEvent::Close => reduce_listbox(&mut self.state, ListboxMessage::Close),
            IcedListboxEvent::QueryChanged(query) => {
                reduce_listbox(&mut self.state, ListboxMessage::ReplaceQuery(query))
            }
            IcedListboxEvent::OptionPressed(id) => self.handle_option_press(id),
        }
    }

    fn handle_option_press(&mut self, id: ListboxOptionId) -> ListboxTransition {
        let focus = reduce_listbox(&mut self.state, ListboxMessage::FocusOption(id));
        if focus.kind == ListboxTransitionKind::Rejected {
            focus
        } else {
            reduce_listbox(&mut self.state, ListboxMessage::Activate)
        }
    }

    /// Commits a selection after the caller accepts a typed proposal.
    #[must_use]
    pub fn commit_selection(&mut self, id: ListboxOptionId) -> ListboxTransition {
        reduce_listbox(&mut self.state, ListboxMessage::CommitSelection(id))
    }

    /// Atomically replaces the catalog and the caller-selected identity.
    #[must_use]
    pub fn replace_catalog(
        &mut self,
        catalog: ListboxCatalog,
        selected: Option<ListboxOptionId>,
    ) -> ListboxTransition {
        reduce_listbox(
            &mut self.state,
            ListboxMessage::ReplaceCatalog { catalog, selected },
        )
    }

    /// Replaces the traversal and close policy.
    #[must_use]
    pub fn replace_policy(&mut self, policy: ListboxPolicy) -> ListboxTransition {
        reduce_listbox(&mut self.state, ListboxMessage::ReplacePolicy(policy))
    }

    /// Builds the control and, while the projection shows it, the popup.
    ///
    /// The control holds the query field and one toggle that offers `Open`
    /// while the popup is closed and `Close` while it is open. Options publish
    /// presses only while enabled. Layout is fixed so each projected option has
    /// one predictable cell.
    pub fn view<'a, Message>(
        &self,
        theme: &IcedThemeProjection,
        on_event: impl Fn(IcedListboxEvent) -> Message + 'a,
    ) -> Element<'a, Message>
    where
        Message: Clone + 'a,
    {
        let projection = self.projection();
        let ink = theme.color("text").unwrap_or_default();

        // Everything built from `on_event` by reference comes first; the query
        // field then takes ownership of it for its `'a` input callback.
        let (symbol, toggle_event) = if projection.popup.is_visible {
            ("^", IcedListboxEvent::Close)
        } else {
            ("v", IcedListboxEvent::Open)
        };
        let toggle = {
            let look = ControlLook::new(theme, ControlState::default());
            button(text(symbol).center())
                .width(TOGGLE_WIDTH)
                .height(CONTROL_HEIGHT)
                .padding(0)
                .on_press(on_event(toggle_event))
                .style(move |_: &Theme, status| look.style(status))
        };

        let mut popup: Vec<Element<'a, Message>> = Vec::new();
        if projection.popup.is_visible {
            if projection.show_empty {
                popup.push(
                    text(EMPTY_LABEL)
                        .width(Length::Fill)
                        .height(OPTION_HEIGHT)
                        .align_y(Vertical::Center)
                        .color(theme.color("text-muted").unwrap_or(ink))
                        .into(),
                );
            }
            for part in &projection.options {
                let look = ControlLook::new(
                    theme,
                    ControlState {
                        selected: part.is_selected,
                        focused: part.is_active,
                        disabled: part.is_disabled,
                        ..ControlState::default()
                    },
                );
                popup.push(
                    button(
                        text(part.label.clone())
                            .width(Length::Fill)
                            .height(Length::Fill)
                            .align_y(Vertical::Center),
                    )
                    .width(Length::Fill)
                    .height(OPTION_HEIGHT)
                    .padding([0.0, TEXT_PADDING])
                    .on_press_maybe(
                        (!part.is_disabled)
                            .then(|| on_event(IcedListboxEvent::OptionPressed(part.id.clone()))),
                    )
                    .style(move |_: &Theme, status| look.style(status))
                    .into(),
                );
            }
        }

        let style = input_style(theme);
        let input = text_input(SEARCH_PLACEHOLDER, &projection.control.query)
            .on_input(move |query| on_event(IcedListboxEvent::QueryChanged(query)))
            .width(Length::Fill)
            .padding([INPUT_VERTICAL_PADDING, TEXT_PADDING])
            .style(style);

        let control = row![input, toggle]
            .height(CONTROL_HEIGHT)
            .align_y(Vertical::Center);
        let mut children: Vec<Element<'a, Message>> = vec![control.into()];
        if popup.is_empty() {
            children.push(space().width(VIEW_WIDTH).height(0.0).into());
        } else {
            children.extend(popup);
        }
        column(children).width(VIEW_WIDTH).into()
    }
}

/// Resolves the query field's colors from the checked theme projection.
fn input_style(
    theme: &IcedThemeProjection,
) -> impl Fn(&Theme, text_input::Status) -> text_input::Style + 'static {
    let surface = theme.color("surface").unwrap_or_default();
    let ink = theme.color("text").unwrap_or_default();
    let muted = theme.color("text-muted").unwrap_or_default();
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

/// Maps a shared keystroke to a listbox message.
///
/// A keystroke carrying any modifier is never a listbox key: modified strokes
/// belong to shortcut routing. Space and printable characters are not mapped
/// because they belong to the query field.
#[must_use]
pub fn normalize_listbox_keystroke(stroke: &LogicalKeystroke) -> Option<ListboxMessage> {
    if !stroke.modifiers().is_empty() {
        return None;
    }
    match stroke.key() {
        LogicalKey::ArrowDown => Some(ListboxMessage::Next),
        LogicalKey::ArrowUp => Some(ListboxMessage::Previous),
        LogicalKey::Home => Some(ListboxMessage::First),
        LogicalKey::End => Some(ListboxMessage::Last),
        LogicalKey::Enter => Some(ListboxMessage::Activate),
        LogicalKey::Escape => Some(ListboxMessage::Cancel),
        _ => None,
    }
}

/// Runs the mounted Listbox/Select/Combobox scenario on the offscreen tiny-skia surface.
///
/// The scenario opens the production popup through its rendered toggle, traverses
/// with a keyboard key, presses a rendered option and commits the proposal, then
/// asks the adapter to select a hidden option. The hidden selection must be
/// refused and the accepted frame must remain identical.
///
/// # Errors
///
/// Returns a bounded failure code when the fixture, paint, input, refusal, or
/// receipt admission does not hold.
pub fn iced_mounted_listbox_receipt() -> MountedFamilyIcedResult {
    const FAMILY: CoreTenFamily = CoreTenFamily::ListboxSelectCombobox;
    const RECEIPT_HEIGHT: u32 = 276;
    let facts = closed_facts(FAMILY)?;
    let mut adapter =
        IcedListboxAdapter::new(catalog_for_receipt(), None, ListboxPolicy::default())
            .map_err(|_| "catalog-rejected")?;
    let mut run = MountedIcedRun::new(VIEW_WIDTH as u32, RECEIPT_HEIGHT)?;
    let theme = run.theme().clone();

    let toggle = Point::new(VIEW_WIDTH - TOGGLE_WIDTH / 2.0, CONTROL_HEIGHT / 2.0);
    let toggled = run.press(adapter.view(&theme, |event| event), toggle);
    if toggled != vec![IcedListboxEvent::Open] {
        return Err("open-not-published");
    }
    let opened = adapter.handle_event(IcedListboxEvent::Open);
    if opened.kind != ListboxTransitionKind::Accepted || !adapter.state().is_open() {
        return Err("open-refused");
    }
    let capture = run.render(adapter.view(&theme, |event| event));
    if capture
        .rgba()
        .chunks_exact(4)
        .all(|pixel| pixel == [u8::MAX; 4])
    {
        return Err("blank-mount");
    }
    let paint_hash = capture.blake3();

    let before_traversal = adapter.state().active().cloned();
    let moved = adapter
        .handle_keystroke(&listbox_key(LogicalKey::ArrowDown))
        .ok_or("next-not-consumed")?;
    if moved.kind != ListboxTransitionKind::Accepted
        || adapter.state().active() == before_traversal.as_ref()
        || adapter.state().active().map(ListboxOptionId::as_str) != Some("bravo")
    {
        return Err("traversal");
    }

    let projection = adapter.projection();
    let bravo_index = projection
        .options
        .iter()
        .position(|option| option.id.as_str() == "bravo")
        .ok_or("bravo-row")?;
    let bravo = Point::new(
        VIEW_WIDTH / 2.0,
        CONTROL_HEIGHT + bravo_index as f32 * OPTION_HEIGHT + OPTION_HEIGHT / 2.0,
    );
    let pressed = run.press(adapter.view(&theme, |event| event), bravo);
    let [IcedListboxEvent::OptionPressed(option)] = pressed.as_slice() else {
        return Err("pointer-not-published");
    };
    if option.as_str() != "bravo" {
        return Err("pointer-wrong-target");
    }
    let proposed = adapter.handle_event(IcedListboxEvent::OptionPressed(option.clone()));
    if proposed.kind != ListboxTransitionKind::Accepted {
        return Err("selection-proposed");
    }
    let committed = adapter.commit_selection(option.clone());
    if committed.kind != ListboxTransitionKind::Accepted
        || adapter.state().selected().map(ListboxOptionId::as_str) != Some("bravo")
    {
        return Err("selection-committed");
    }
    let accepted_hash = run.hash(adapter.view(&theme, |event| event));

    let refusal_before_hash = run.hash(adapter.view(&theme, |event| event));
    let refused = adapter.handle_event(IcedListboxEvent::OptionPressed(ListboxOptionId::new(
        "secret",
    )));
    if refused.kind != ListboxTransitionKind::Rejected {
        return Err("hidden-selection-refused");
    }
    let refusal_after_hash = run.hash(adapter.view(&theme, |event| event));
    if refusal_before_hash != refusal_after_hash {
        return Err("refusal-changed-state");
    }
    if adapter.state().selected().map(ListboxOptionId::as_str) != Some("bravo") {
        return Err("selection-preserved");
    }

    finish_receipt(
        FAMILY,
        facts,
        &paint_hash,
        &accepted_hash,
        &refusal_before_hash,
        &refusal_after_hash,
    )
}

fn listbox_key(key: LogicalKey) -> LogicalKeystroke {
    LogicalKeystroke::try_new(key, Vec::new()).expect("unmodified keystroke")
}

/// Listbox fixture used by the mounted receipt; it mirrors the closed test catalog.
fn catalog_for_receipt() -> ListboxCatalog {
    let option = |value: &str, label: &str, is_disabled: bool, is_hidden: bool| ListboxOption {
        id: ListboxOptionId::new(value),
        label: label.to_string(),
        is_disabled,
        is_hidden,
    };
    ListboxCatalog::new(
        1,
        vec![
            option("alpha", "Alpha", false, false),
            option("beta", "Beta", true, false),
            option("bravo", "Bravo", false, false),
            option("secret", "Secret", false, true),
            option("gamma", "Gamma", false, false),
        ],
    )
    .expect("fixture catalog")
}

#[cfg(test)]
mod tests {
    use iced::keyboard::{self, Modifiers, key};
    use iced::{Event, Point, mouse};
    use ratcore::action_registry::KeyModifier;
    use ratcore::headless_components::{
        ListboxActivationPolicy, ListboxBoundaryPolicy, ListboxDiagnosticCode, ListboxEvent,
        ListboxIntent, ListboxMatchPolicy, ListboxOption, ListboxQueryClosePolicy,
    };

    use super::*;
    use crate::headless::HeadlessSurface;
    use crate::theme::built_in_iced_themes;

    const MAX_OPTIONS_SHOWN: f32 = 8.0;
    const VIEW_HEIGHT: f32 = CONTROL_HEIGHT + OPTION_HEIGHT * MAX_OPTIONS_SHOWN;

    fn id(value: &str) -> ListboxOptionId {
        ListboxOptionId::new(value)
    }

    fn option(value: &str, label: &str, disabled: bool, hidden: bool) -> ListboxOption {
        ListboxOption {
            id: id(value),
            label: label.to_string(),
            is_disabled: disabled,
            is_hidden: hidden,
        }
    }

    /// alpha, beta (disabled), bravo, secret (hidden), gamma.
    fn catalog(generation: u64) -> ListboxCatalog {
        ListboxCatalog::new(
            generation,
            vec![
                option("alpha", "Alpha", false, false),
                option("beta", "Beta", true, false),
                option("bravo", "Bravo", false, false),
                option("secret", "Secret", false, true),
                option("gamma", "Gamma", false, false),
            ],
        )
        .expect("fixture catalog")
    }

    fn adapter() -> IcedListboxAdapter {
        IcedListboxAdapter::new(catalog(1), None, ListboxPolicy::default()).expect("fixture state")
    }

    fn opened() -> IcedListboxAdapter {
        let mut adapter = adapter();
        let _ = adapter.handle_event(IcedListboxEvent::Open);
        adapter
    }

    fn theme() -> IcedThemeProjection {
        built_in_iced_themes().expect("built-in themes")[0].clone()
    }

    fn stroke(key: LogicalKey) -> LogicalKeystroke {
        LogicalKeystroke::try_new(key, Vec::new()).expect("unmodified keystroke")
    }

    fn surface() -> HeadlessSurface {
        HeadlessSurface::new(VIEW_WIDTH as u32, VIEW_HEIGHT as u32, Color::WHITE)
            .expect("headless surface")
    }

    fn click(point: Point) -> [Event; 2] {
        let _ = point;
        [
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)),
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)),
        ]
    }

    fn press_at(
        surface: &mut HeadlessSurface,
        adapter: &IcedListboxAdapter,
        point: Point,
    ) -> Vec<IcedListboxEvent> {
        surface.dispatch(
            adapter.view(&theme(), |event| event),
            &click(point),
            mouse::Cursor::Available(point),
        )
    }

    /// Focuses the query field with a click, then types one character into it.
    fn type_character(
        surface: &mut HeadlessSurface,
        adapter: &IcedListboxAdapter,
        character: &str,
    ) -> Vec<IcedListboxEvent> {
        let field = input_point();
        let mut events = click(field).to_vec();
        events.push(Event::Keyboard(keyboard::Event::KeyPressed {
            key: keyboard::Key::Character(character.into()),
            modified_key: keyboard::Key::Character(character.into()),
            physical_key: key::Physical::Unidentified(key::NativeCode::Unidentified),
            location: keyboard::Location::Standard,
            modifiers: Modifiers::empty(),
            text: Some(character.into()),
            repeat: false,
        }));
        surface.dispatch(
            adapter.view(&theme(), |event| event),
            &events,
            mouse::Cursor::Available(field),
        )
    }

    fn render_hash(adapter: &IcedListboxAdapter) -> String {
        surface()
            .render(adapter.view(&theme(), |event| event), &Theme::Light)
            .blake3()
    }

    /// Whether any pixel below the control row differs from the white surface.
    fn has_ink_below_the_control(adapter: &IcedListboxAdapter) -> bool {
        let capture = surface().render(adapter.view(&theme(), |event| event), &Theme::Light);
        let white = [u8::MAX; 4];
        (CONTROL_HEIGHT as u32..capture.height()).any(|y| {
            (0..capture.width()).any(|x| capture.pixel(x, y).is_some_and(|pixel| pixel != white))
        })
    }

    fn input_point() -> Point {
        Point::new((VIEW_WIDTH - TOGGLE_WIDTH) / 2.0, CONTROL_HEIGHT / 2.0)
    }

    fn toggle_point() -> Point {
        Point::new(VIEW_WIDTH - TOGGLE_WIDTH / 2.0, CONTROL_HEIGHT / 2.0)
    }

    fn option_point(index: usize) -> Point {
        Point::new(
            VIEW_WIDTH / 2.0,
            CONTROL_HEIGHT + index as f32 * OPTION_HEIGHT + OPTION_HEIGHT / 2.0,
        )
    }

    #[test]
    fn keystrokes_normalize_to_shared_messages_without_native_objects() {
        let cases = [
            (LogicalKey::ArrowDown, Some(ListboxMessage::Next)),
            (LogicalKey::ArrowUp, Some(ListboxMessage::Previous)),
            (LogicalKey::Home, Some(ListboxMessage::First)),
            (LogicalKey::End, Some(ListboxMessage::Last)),
            (LogicalKey::Enter, Some(ListboxMessage::Activate)),
            (LogicalKey::Escape, Some(ListboxMessage::Cancel)),
            (LogicalKey::Space, None),
            (LogicalKey::Tab, None),
            (LogicalKey::Character('a'), None),
            (LogicalKey::ArrowLeft, None),
            (LogicalKey::Function(1), None),
        ];
        for (key, expected) in cases {
            assert_eq!(
                normalize_listbox_keystroke(&stroke(key.clone())),
                expected,
                "{key:?}"
            );
        }
    }

    #[test]
    fn modified_keystrokes_are_not_listbox_keys() {
        for modifier in [KeyModifier::Control, KeyModifier::Alt, KeyModifier::Shift] {
            for key in [LogicalKey::ArrowDown, LogicalKey::Enter, LogicalKey::Escape] {
                let modified = LogicalKeystroke::try_new(key.clone(), vec![modifier.clone()])
                    .expect("modified keystroke");
                assert_eq!(
                    normalize_listbox_keystroke(&modified),
                    None,
                    "{modifier:?}+{key:?}"
                );
                let mut adapter = adapter();
                let before = adapter.clone();
                assert!(adapter.handle_keystroke(&modified).is_none());
                assert_eq!(adapter, before);
            }
        }
    }

    #[test]
    fn keystrokes_and_events_apply_exactly_what_the_shared_reducer_applies() {
        let mut adapter = adapter();
        let mut direct =
            ListboxState::new(catalog(1), None, ListboxPolicy::default()).expect("fixture");
        let keys = [
            (LogicalKey::ArrowDown, ListboxMessage::Next), // opens the closed popup
            (LogicalKey::ArrowDown, ListboxMessage::Next), // skips the disabled option
            (LogicalKey::ArrowUp, ListboxMessage::Previous),
            (LogicalKey::End, ListboxMessage::Last),
            (LogicalKey::Home, ListboxMessage::First),
            (LogicalKey::Enter, ListboxMessage::Activate),
            (LogicalKey::Escape, ListboxMessage::Cancel),
        ];
        for (key, message) in keys {
            let through_adapter = adapter.handle_keystroke(&stroke(key.clone()));
            let through_reducer = reduce_listbox(&mut direct, message);
            assert_eq!(through_adapter, Some(through_reducer), "{key:?}");
            assert_eq!(adapter.state(), &direct, "{key:?}");
        }

        let events = [
            (IcedListboxEvent::Open, vec![ListboxMessage::Open]),
            (
                IcedListboxEvent::QueryChanged("br".to_string()),
                vec![ListboxMessage::ReplaceQuery("br".to_string())],
            ),
            (
                IcedListboxEvent::OptionPressed(id("bravo")),
                vec![
                    ListboxMessage::FocusOption(id("bravo")),
                    ListboxMessage::Activate,
                ],
            ),
            (IcedListboxEvent::Close, vec![ListboxMessage::Close]),
        ];
        for (event, messages) in events {
            let through_adapter = adapter.handle_event(event.clone());
            let mut last = None;
            for message in messages {
                last = Some(reduce_listbox(&mut direct, message));
            }
            let through_reducer = last.expect("each event maps to at least one message");
            assert_eq!(through_adapter, through_reducer, "{event:?}");
            assert_eq!(adapter.state(), &direct, "{event:?}");
        }
    }

    #[test]
    fn an_option_press_proposes_and_selection_waits_for_the_caller_commit() {
        let mut adapter = opened();
        let pressed = adapter.handle_event(IcedListboxEvent::OptionPressed(id("bravo")));
        assert_eq!(pressed.kind, ListboxTransitionKind::Accepted);
        assert!(
            pressed
                .intents
                .contains(&ListboxIntent::SelectionProposed(id("bravo"))),
            "{pressed:?}"
        );
        assert_eq!(
            adapter.state().selected(),
            None,
            "the caller has not committed"
        );

        let committed = adapter.commit_selection(id("bravo"));
        assert!(
            committed
                .events
                .contains(&ListboxEvent::SelectionCommitted(id("bravo")))
        );
        assert_eq!(adapter.state().selected(), Some(&id("bravo")));
    }

    #[test]
    fn a_press_on_an_ineligible_option_is_rejected_and_never_proposes_the_active_one() {
        let mut adapter = opened();
        let active_before = adapter.state().active().cloned();
        assert_eq!(active_before, Some(id("alpha")));
        let before = adapter.clone();
        // `beta` is disabled, `secret` is hidden, `ghost` is absent.
        for target in ["beta", "secret", "ghost"] {
            let outcome = adapter.handle_event(IcedListboxEvent::OptionPressed(id(target)));
            assert_eq!(outcome.kind, ListboxTransitionKind::Rejected, "{target}");
            assert!(outcome.intents.is_empty(), "{target}: {outcome:?}");
            assert_eq!(
                outcome.diagnostics[0].code,
                ListboxDiagnosticCode::IneligibleTarget,
                "{target}"
            );
            assert_eq!(adapter, before, "{target}");
        }

        // An option filtered out by the query is ineligible too.
        let _ = adapter.handle_event(IcedListboxEvent::QueryChanged("gam".to_string()));
        let filtered = adapter.clone();
        let outcome = adapter.handle_event(IcedListboxEvent::OptionPressed(id("alpha")));
        assert_eq!(outcome.kind, ListboxTransitionKind::Rejected);
        assert_eq!(
            outcome.diagnostics[0].code,
            ListboxDiagnosticCode::IneligibleTarget
        );
        assert_eq!(adapter, filtered);
    }

    #[test]
    fn the_control_toggles_and_options_publish_only_while_the_popup_is_open() {
        let mut surface = surface();
        let closed = adapter();
        assert_eq!(
            press_at(&mut surface, &closed, toggle_point()),
            vec![IcedListboxEvent::Open]
        );
        assert!(
            press_at(&mut surface, &closed, option_point(0)).is_empty(),
            "a closed popup draws no options"
        );

        let open = opened();
        assert_eq!(
            press_at(&mut surface, &open, toggle_point()),
            vec![IcedListboxEvent::Close]
        );
    }

    #[test]
    fn every_enabled_option_is_reachable_and_nothing_else_publishes() {
        let adapter = opened();
        let mut surface = surface();
        let options = adapter.projection().options;
        // alpha, beta (disabled), bravo, gamma; the hidden option is not projected.
        assert_eq!(options.len(), 4);
        let (mut enabled, mut disabled) = (0, 0);
        for (index, part) in options.iter().enumerate() {
            let published = press_at(&mut surface, &adapter, option_point(index));
            if part.is_disabled {
                disabled += 1;
                assert!(published.is_empty(), "disabled {}", part.id.as_str());
            } else {
                enabled += 1;
                assert_eq!(
                    published,
                    vec![IcedListboxEvent::OptionPressed(part.id.clone())],
                    "{}",
                    part.id.as_str()
                );
            }
        }
        assert_eq!((enabled, disabled), (3, 1));
        assert!(
            press_at(&mut surface, &adapter, option_point(options.len())).is_empty(),
            "below the last option there is nothing to press"
        );
    }

    #[test]
    fn typing_into_the_field_publishes_the_query_and_the_shared_filter_narrows_the_popup() {
        let mut surface = surface();
        let mut adapter = adapter();
        let published = type_character(&mut surface, &adapter, "b");
        assert_eq!(
            published,
            vec![IcedListboxEvent::QueryChanged("b".to_string())]
        );

        let outcome = adapter.handle_event(published[0].clone());
        assert_eq!(outcome.kind, ListboxTransitionKind::Accepted);
        assert!(
            outcome.events.contains(&ListboxEvent::Opened),
            "typing opens a closed popup: {outcome:?}"
        );
        let labels = adapter
            .projection()
            .options
            .iter()
            .map(|part| part.label.clone())
            .collect::<Vec<_>>();
        assert_eq!(
            labels,
            ["Beta", "Bravo"],
            "the shared filter, not the adapter, narrows"
        );

        // The rebuilt field starts from the accepted query, so the next key extends it.
        let next = type_character(&mut surface, &adapter, "r");
        assert_eq!(next, vec![IcedListboxEvent::QueryChanged("br".to_string())]);
    }

    #[test]
    fn a_query_with_no_match_draws_the_empty_row_and_publishes_nothing() {
        let mut surface = surface();
        assert!(
            !has_ink_below_the_control(&adapter()),
            "a closed popup draws nothing under the control"
        );
        let mut open = opened();
        let with_options = render_hash(&open);
        assert!(has_ink_below_the_control(&open), "the options are drawn");

        let _ = open.handle_event(IcedListboxEvent::QueryChanged("zzz".to_string()));
        assert!(open.projection().show_empty);
        assert!(open.projection().options.is_empty());
        assert!(press_at(&mut surface, &open, option_point(0)).is_empty());
        assert_ne!(with_options, render_hash(&open));
        assert!(
            has_ink_below_the_control(&open),
            "with no options left, only the empty row can draw under the control"
        );
    }

    #[test]
    fn malformed_construction_and_replacement_return_the_shared_diagnostic() {
        for (selected, code) in [
            ("ghost", ListboxDiagnosticCode::UnknownSelection),
            ("beta", ListboxDiagnosticCode::IneligibleSelection),
            ("secret", ListboxDiagnosticCode::IneligibleSelection),
        ] {
            let error =
                IcedListboxAdapter::new(catalog(1), Some(id(selected)), ListboxPolicy::default())
                    .expect_err("an unknown or ineligible selection is rejected");
            assert_eq!(error.code, code, "{selected}");
        }

        let mut adapter = opened();
        let before = adapter.clone();
        let stale = adapter.replace_catalog(catalog(1), None);
        assert_eq!(stale.kind, ListboxTransitionKind::Rejected);
        assert_eq!(
            stale.diagnostics[0].code,
            ListboxDiagnosticCode::StaleGeneration
        );
        let bad_selection = adapter.replace_catalog(catalog(2), Some(id("ghost")));
        assert_eq!(bad_selection.kind, ListboxTransitionKind::Rejected);
        assert_eq!(adapter, before);
    }

    #[test]
    fn replacing_the_catalog_repairs_active_and_selected_as_the_shared_reducer_does() {
        let mut adapter = opened();
        let mut direct =
            ListboxState::new(catalog(1), None, ListboxPolicy::default()).expect("fixture");
        let _ = reduce_listbox(&mut direct, ListboxMessage::Open);
        let _ = adapter.handle_keystroke(&stroke(LogicalKey::End));
        let _ = reduce_listbox(&mut direct, ListboxMessage::Last);
        assert_eq!(adapter.state().active(), Some(&id("gamma")));

        let smaller = ListboxCatalog::new(
            2,
            vec![
                option("alpha", "Alpha", false, false),
                option("bravo", "Bravo", false, false),
            ],
        )
        .expect("smaller catalog");
        let through_adapter = adapter.replace_catalog(smaller.clone(), Some(id("bravo")));
        let through_reducer = reduce_listbox(
            &mut direct,
            ListboxMessage::ReplaceCatalog {
                catalog: smaller,
                selected: Some(id("bravo")),
            },
        );
        assert_eq!(through_adapter, through_reducer);
        assert_eq!(through_adapter.kind, ListboxTransitionKind::Accepted);
        assert_eq!(adapter.state(), &direct);
        assert_eq!(adapter.state().selected(), Some(&id("bravo")));
        assert_ne!(
            adapter.state().active(),
            Some(&id("gamma")),
            "the removed option is repaired"
        );
    }

    #[test]
    fn policy_changes_reach_the_shared_reducer() {
        let mut adapter = opened();
        let policy = ListboxPolicy {
            boundary: ListboxBoundaryPolicy::Clamp,
            matching: ListboxMatchPolicy::CatalogOrder,
            query_close: ListboxQueryClosePolicy::Preserve,
            activation: ListboxActivationPolicy::KeepOpen,
        };
        let changed = adapter.replace_policy(policy);
        assert_eq!(changed.kind, ListboxTransitionKind::Accepted);
        assert_eq!(adapter.state().policy(), policy);
        let pressed = adapter.handle_event(IcedListboxEvent::OptionPressed(id("bravo")));
        assert!(
            !pressed.intents.contains(&ListboxIntent::Closed),
            "KeepOpen keeps the popup open after a proposal: {pressed:?}"
        );
        assert!(adapter.state().is_open());
        assert_eq!(
            adapter.replace_policy(policy).kind,
            ListboxTransitionKind::Ignored
        );
    }

    #[test]
    fn the_view_is_deterministic_and_reflects_open_active_selected_and_query() {
        let mut adapter = adapter();
        let closed = render_hash(&adapter);
        assert_eq!(closed, render_hash(&adapter), "rendering is deterministic");

        let _ = adapter.handle_event(IcedListboxEvent::Open);
        let open = render_hash(&adapter);
        assert_ne!(closed, open, "the popup appears");

        let _ = adapter.handle_keystroke(&stroke(LogicalKey::ArrowDown));
        let moved = render_hash(&adapter);
        assert_ne!(open, moved, "the focus ring follows the active option");

        let _ = adapter.commit_selection(id("bravo"));
        let selected = render_hash(&adapter);
        assert_ne!(moved, selected, "the selected option is filled");

        let _ = adapter.handle_event(IcedListboxEvent::QueryChanged("gam".to_string()));
        assert_ne!(
            selected,
            render_hash(&adapter),
            "the query is drawn and narrows the list"
        );
    }

    #[test]
    fn the_shared_semantic_snapshot_projects_every_node_by_identity_in_every_state() {
        let mut adapter = adapter();
        for step in 0..2 {
            let shared = adapter.projection().semantics;
            let projected = adapter.semantics();
            assert!(!shared.nodes.is_empty(), "step {step}");
            assert!(
                projected.issues.is_empty(),
                "step {step}: {:?}",
                projected.issues
            );
            assert_eq!(
                projected.nodes,
                ratcore::focus::project_semantic_summary(
                    &shared,
                    ratcore::focus::SemanticRendererTarget::IcedNative
                )
                .nodes,
                "step {step}: the adapter projects its own current snapshot"
            );
            assert_eq!(projected.limitation, crate::semantics::LIMITATION);
            let _ = adapter.handle_keystroke(&stroke(LogicalKey::ArrowDown));
        }
    }
}

#[cfg(test)]
mod target_size_tests {
    use super::*;

    #[test]
    fn listbox_controls_meet_the_wcag_minimum_target() {
        assert!(CONTROL_HEIGHT >= 24.0, "control height {CONTROL_HEIGHT}");
        assert!(TOGGLE_WIDTH >= 24.0, "toggle width {TOGGLE_WIDTH}");
        assert!(OPTION_HEIGHT >= 24.0, "option height {OPTION_HEIGHT}");
    }
}
