//! Iced adapter for the shared headless dialog behavior.
//!
//! [`IcedDialogAdapter`] owns one accepted [`DialogInteractionModel`]. Open
//! state is caller-controlled: the application opens and closes the dialog
//! with [`IcedDialogAdapter::sync_open`], and the shared reducer answers
//! dismissal with ordered `RequestClose` and `FocusReturn` intents rather than
//! closing itself. Keyboard input arrives as a shared [`LogicalKeystroke`];
//! pointer input arrives as typed [`IcedDialogEvent`] values published by the
//! elements of [`IcedDialogAdapter::view`], plus the backdrop press that only
//! the application's modal layer can detect. An activation is only an
//! [`OverlayIntent::DialogActivation`] proposal carrying the catalog generation
//! that produced it.
//!
//! The view draws the panel and nothing else. Blocking the rest of the
//! interface while the dialog is modal belongs to the application's overlay
//! layer, as does executing `FocusRequest` and `FocusReturn`: Iced buttons are
//! not keyboard-focusable widgets, so the focused control is drawn from the
//! projection and the adapter executes no focus.
//!
//! Shared dialog messages carry no generation, so stale input is rejected by
//! identity: a control that is absent or disabled is an invalid target, and a
//! press on a closed dialog is rejected as closed. A press applies a pointer
//! focus first and the activation second, and a rejected focus is returned
//! instead of activating, so such a press can never activate whichever control
//! happened to be focused. The adapter recomputes no shared meaning: traversal,
//! eligibility, dismissal policy, and diagnostics all come from Ratcore.

use iced::alignment::Vertical;
use iced::widget::{button, column, row, space, text};
use iced::{Element, Length, Point, Theme};
use ratcore::action_registry::{KeyModifier, LogicalKey, LogicalKeystroke};
use ratcore::headless_components::{
    CoreTenFamily, DialogActionId, DialogCatalog, DialogControlDescriptor, DialogControlId,
    DialogControlKind, DialogInteractionModel, DialogMessage, DialogPolicy, DialogProjection,
    DialogTransition, FocusTargetId, OverlayDiagnostic, OverlayDisposition, OverlayGeneration,
    OverlayIntent, project_dialog, update_dialog,
};

use crate::look::{ControlLook, ControlState};
use crate::mounted_family::{
    MountedFamilyIcedResult, MountedIcedRun, closed_facts, finish_receipt,
};
use crate::theme::IcedThemeProjection;

const PANEL_WIDTH: f32 = 320.0;
const TITLE_HEIGHT: f32 = 36.0;
const CONTROL_HEIGHT: f32 = 32.0;
const CONTROL_WIDTH: f32 = 80.0;
/// Controls per row: a fifth fixed-width control in one row is laid out zero pixels wide.
const CONTROLS_PER_ROW: usize = 4;
const CLOSE_WIDTH: f32 = 36.0;
const TITLE_PADDING: f32 = 8.0;
const CLOSE_LABEL: &str = "x";

/// Events produced by the elements of [`IcedDialogAdapter::view`], plus the backdrop press.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IcedDialogEvent {
    /// A control was pressed with the primary button.
    ControlPressed(DialogControlId),
    /// The close button was pressed.
    ClosePressed,
    /// A press landed outside the dialog. Only the application's modal layer can detect it.
    Backdrop,
}

/// Iced-lifetime-owned adapter around accepted Ratcore dialog behavior.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IcedDialogAdapter {
    model: DialogInteractionModel,
}

impl IcedDialogAdapter {
    /// Validates and constructs a closed dialog without storing native events or geometry.
    ///
    /// # Errors
    ///
    /// Returns the shared diagnostic for a malformed catalog.
    pub fn new(catalog: DialogCatalog, policy: DialogPolicy) -> Result<Self, OverlayDiagnostic> {
        DialogInteractionModel::try_new(catalog, policy).map(|model| Self { model })
    }

    /// Returns the accepted shared model.
    #[must_use]
    pub const fn model(&self) -> &DialogInteractionModel {
        &self.model
    }

    /// Returns the shared immutable projection consumed by the Iced view.
    #[must_use]
    pub fn projection(&self) -> DialogProjection {
        project_dialog(&self.model)
    }

    /// Applies one shared message and keeps the accepted model it returns.
    fn apply(&mut self, message: DialogMessage) -> DialogTransition {
        let transition = update_dialog(&self.model, message);
        self.model = transition.model.clone();
        transition
    }

    /// Synchronizes the caller-controlled open state, remembering the trigger for focus return.
    #[must_use]
    pub fn sync_open(&mut self, open: bool, trigger: Option<FocusTargetId>) -> DialogTransition {
        self.apply(DialogMessage::SyncOpen { open, trigger })
    }

    /// Activates the default accept control.
    #[must_use]
    pub fn accept(&mut self) -> DialogTransition {
        self.apply(DialogMessage::Accept)
    }

    /// Activates the default cancel control.
    #[must_use]
    pub fn cancel(&mut self) -> DialogTransition {
        self.apply(DialogMessage::Cancel)
    }

    /// Normalizes and applies one logical keystroke.
    ///
    /// Returns `None` when the keystroke is not a dialog key, so the caller can
    /// route it elsewhere.
    #[must_use]
    pub fn handle_keystroke(&mut self, stroke: &LogicalKeystroke) -> Option<DialogTransition> {
        let message = normalize_dialog_keystroke(stroke)?;
        Some(self.apply(message))
    }

    /// Applies one event produced by the elements of [`Self::view`], or the backdrop press.
    ///
    /// A control press returns the activation, or the rejected focus when the
    /// control is absent or disabled, or the dialog is closed.
    #[must_use]
    pub fn handle_event(&mut self, event: IcedDialogEvent) -> DialogTransition {
        match event {
            IcedDialogEvent::ControlPressed(id) => {
                let focus = self.apply(DialogMessage::PointerFocus(id));
                if focus.disposition == OverlayDisposition::Rejected {
                    focus
                } else {
                    self.apply(DialogMessage::Activate)
                }
            }
            IcedDialogEvent::ClosePressed => self.apply(DialogMessage::CloseButton),
            IcedDialogEvent::Backdrop => self.apply(DialogMessage::Backdrop),
        }
    }

    /// Atomically replaces the catalog with a newer generation.
    #[must_use]
    pub fn replace_catalog(&mut self, catalog: DialogCatalog) -> DialogTransition {
        self.apply(DialogMessage::Replace(catalog))
    }

    /// Builds the panel of an open dialog, and nothing while it is closed.
    ///
    /// The title row carries the close button only when the accepted policy
    /// lets a close button dismiss. Controls follow in their shared order,
    /// each [`CONTROL_WIDTH`] wide, and a disabled control publishes nothing.
    ///
    /// Non-claim: this view neither positions or blocks the overlay layer nor
    /// executes `FocusRequest`/`FocusReturn`. Those intents are published to
    /// the caller and executed by the application's overlay layer; Iced
    /// buttons here are not keyboard-focusable widgets.
    pub fn view<'a, Message>(
        &self,
        theme: &IcedThemeProjection,
        on_event: impl Fn(IcedDialogEvent) -> Message,
    ) -> Element<'a, Message>
    where
        Message: Clone + 'a,
    {
        self.panel(theme, None, on_event)
    }

    /// Builds the panel with caller-owned `body` content between the title row and the controls.
    ///
    /// The body is the application's content, so its height is the caller's: it shifts the
    /// controls down by exactly that height and the adapter reserves no space of its own.
    pub fn view_with_body<'a, Message>(
        &self,
        theme: &IcedThemeProjection,
        body: impl Into<Element<'a, Message>>,
        on_event: impl Fn(IcedDialogEvent) -> Message,
    ) -> Element<'a, Message>
    where
        Message: Clone + 'a,
    {
        self.panel(theme, Some(body.into()), on_event)
    }

    fn panel<'a, Message>(
        &self,
        theme: &IcedThemeProjection,
        body: Option<Element<'a, Message>>,
        on_event: impl Fn(IcedDialogEvent) -> Message,
    ) -> Element<'a, Message>
    where
        Message: Clone + 'a,
    {
        let projection = self.projection();
        if !projection.open {
            return space().width(0.0).height(0.0).into();
        }
        let ink = theme.color("text").unwrap_or_default();
        let mut title_row: Vec<Element<'a, Message>> = vec![
            text(projection.title.clone())
                .width(Length::Fill)
                .height(TITLE_HEIGHT)
                .align_y(Vertical::Center)
                .color(ink)
                .into(),
        ];
        if self.model.policy().close_button_dismiss {
            let look = ControlLook::new(theme, ControlState::default());
            title_row.push(
                button(text(CLOSE_LABEL).center())
                    .width(CLOSE_WIDTH)
                    .height(TITLE_HEIGHT)
                    .padding(0)
                    .on_press(on_event(IcedDialogEvent::ClosePressed))
                    .style(move |_: &Theme, status| look.style(status))
                    .into(),
            );
        }
        let mut controls: Vec<Element<'a, Message>> =
            projection
                .controls
                .iter()
                .map(|control| {
                    let look = ControlLook::new(
                        theme,
                        ControlState {
                            focused: control.focused,
                            disabled: !control.enabled,
                            ..ControlState::default()
                        },
                    );
                    Element::from(
                        button(text(control.label.clone()).center())
                            .width(CONTROL_WIDTH)
                            .height(CONTROL_HEIGHT)
                            .padding(TITLE_PADDING / 2.0)
                            .on_press_maybe(control.enabled.then(|| {
                                on_event(IcedDialogEvent::ControlPressed(control.id.clone()))
                            }))
                            .style(move |_: &Theme, status| look.style(status)),
                    )
                })
                .collect();
        let mut parts: Vec<Element<'a, Message>> = vec![row(title_row).into()];
        parts.extend(body);
        // A row narrower than its controls lays the extra ones out zero pixels wide.
        let row_lengths = control_row_lengths(controls.len());
        let mut remaining = controls.drain(..);
        let mut rows: Vec<Element<'a, Message>> = Vec::with_capacity(row_lengths.len());
        for length in row_lengths {
            rows.push(row(remaining.by_ref().take(length)).into());
        }
        parts.push(column(rows).into());
        column(parts).width(PANEL_WIDTH).into()
    }
}

/// How many controls go in each row, so no control lands in a zero-width slot.
fn control_row_lengths(control_count: usize) -> Vec<usize> {
    let mut lengths = Vec::new();
    let mut remaining = control_count;
    while remaining > 0 {
        let take = remaining.min(CONTROLS_PER_ROW);
        lengths.push(take);
        remaining -= take;
    }
    lengths
}

/// Runs the mounted Dialog/Sheet scenario on the offscreen tiny-skia surface.
///
/// The scenario opens the production panel, presses a control through the
/// rendered view, dismisses with Escape, and then retries activation after
/// dismissal. The retried activation must be refused and must leave the
/// accepted frame byte-identical.
///
/// # Errors
///
/// Returns a bounded failure code when the fixture, paint, input, refusal, or
/// receipt admission does not hold.
pub fn iced_mounted_dialog_receipt() -> MountedFamilyIcedResult {
    const FAMILY: CoreTenFamily = CoreTenFamily::DialogSheet;
    let facts = closed_facts(FAMILY)?;
    let mut adapter = IcedDialogAdapter::new(catalog_for_receipt(), DialogPolicy::default())
        .map_err(|_| "catalog-rejected")?;
    let _ = adapter.sync_open(true, Some(FocusTargetId::new("trigger")));
    if !adapter.model().is_open() {
        return Err("open-refused");
    }
    let mut run = MountedIcedRun::new(
        (PANEL_WIDTH + 80.0) as u32,
        (TITLE_HEIGHT + CONTROL_HEIGHT) as u32,
    )?;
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

    let pressed = run.press(
        adapter.view(&theme, |event| event),
        Point::new(
            CONTROL_WIDTH + CONTROL_WIDTH / 2.0,
            TITLE_HEIGHT + CONTROL_HEIGHT / 2.0,
        ),
    );
    let [IcedDialogEvent::ControlPressed(control)] = pressed.as_slice() else {
        return Err("pointer-not-published");
    };
    if control.as_str() != "later" {
        return Err("pointer-wrong-target");
    }
    let activation = adapter.handle_event(IcedDialogEvent::ControlPressed(control.clone()));
    if activation.disposition != OverlayDisposition::Accepted {
        return Err("pointer-refused");
    }
    if adapter.model().focused().map(DialogControlId::as_str) != Some("later") {
        return Err("focus-moved");
    }
    if !activation
        .intents
        .iter()
        .any(|intent| matches!(intent, OverlayIntent::DialogActivation { .. }))
    {
        return Err("activation-committed");
    }

    let dismissed = adapter
        .handle_keystroke(&unmodified(LogicalKey::Escape))
        .ok_or("escape-not-consumed")?;
    if dismissed.disposition != OverlayDisposition::Accepted || adapter.model().is_open() {
        return Err("dismissed");
    }
    if !dismissed
        .intents
        .iter()
        .any(|intent| matches!(intent, OverlayIntent::RequestClose(_)))
    {
        return Err("close-request");
    }
    let accepted_hash = run.hash(adapter.view(&theme, |event| event));

    let refusal_before_hash = run.hash(adapter.view(&theme, |event| event));
    let refused = adapter
        .handle_keystroke(&unmodified(LogicalKey::Enter))
        .ok_or("enter-not-consumed")?;
    if refused.disposition != OverlayDisposition::Rejected {
        return Err("post-dismiss-refused");
    }
    let refusal_after_hash = run.hash(adapter.view(&theme, |event| event));
    if refusal_before_hash != refusal_after_hash {
        return Err("refusal-changed-state");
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

fn unmodified(key: LogicalKey) -> LogicalKeystroke {
    LogicalKeystroke::try_new(key, Vec::new()).expect("unmodified keystroke")
}

/// Dialog fixture used by the mounted receipt; it mirrors the closed test catalog.
fn catalog_for_receipt() -> DialogCatalog {
    let control =
        |value: &str, order: u16, kind: DialogControlKind, enabled: bool| DialogControlDescriptor {
            id: DialogControlId::new(value),
            order,
            label: value.to_string(),
            kind,
            enabled,
        };
    DialogCatalog {
        generation: OverlayGeneration::new(1),
        title: "Delete file".to_string(),
        controls: vec![
            control(
                "cancel",
                1,
                DialogControlKind::Cancel(Some(DialogActionId::new("dialog.cancel"))),
                true,
            ),
            control(
                "later",
                2,
                DialogControlKind::Action {
                    action: DialogActionId::new("dialog.later"),
                    closes: false,
                },
                true,
            ),
            control(
                "delete",
                3,
                DialogControlKind::Accept(DialogActionId::new("dialog.delete")),
                true,
            ),
            control(
                "blocked",
                4,
                DialogControlKind::Action {
                    action: DialogActionId::new("dialog.blocked"),
                    closes: true,
                },
                false,
            ),
        ],
    }
}

/// Maps a shared keystroke to a dialog message.
///
/// A keystroke carrying any modifier is never a dialog key, with one
/// exception: a dialog traps focus, so Shift+Tab is its backward traversal.
/// Enter and Space both activate the focused control.
#[must_use]
pub fn normalize_dialog_keystroke(stroke: &LogicalKeystroke) -> Option<DialogMessage> {
    if stroke.modifiers() == [KeyModifier::Shift] {
        return (stroke.key() == &LogicalKey::Tab).then_some(DialogMessage::Previous);
    }
    if !stroke.modifiers().is_empty() {
        return None;
    }
    match stroke.key() {
        LogicalKey::Tab | LogicalKey::ArrowRight | LogicalKey::ArrowDown => {
            Some(DialogMessage::Next)
        }
        LogicalKey::ArrowLeft | LogicalKey::ArrowUp => Some(DialogMessage::Previous),
        LogicalKey::Home => Some(DialogMessage::First),
        LogicalKey::End => Some(DialogMessage::Last),
        LogicalKey::Enter | LogicalKey::Space => Some(DialogMessage::Activate),
        LogicalKey::Escape => Some(DialogMessage::Escape),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use iced::{Color, Event, Point, mouse};
    use ratcore::headless_components::{
        DialogActionId, DialogControlDescriptor, DialogControlKind, DismissalReason,
        OverlayGeneration, OverlayIntent,
    };

    use super::*;
    use crate::headless::HeadlessSurface;
    use crate::theme::built_in_iced_themes;

    const VIEW_HEIGHT: f32 = TITLE_HEIGHT + CONTROL_HEIGHT;
    /// Wider than the panel, so a panel that stretched to fill its parent would be caught.
    const SURFACE_WIDTH: f32 = PANEL_WIDTH + 80.0;

    fn id(value: &str) -> DialogControlId {
        DialogControlId::new(value)
    }

    fn control(
        value: &str,
        order: u16,
        kind: DialogControlKind,
        enabled: bool,
    ) -> DialogControlDescriptor {
        DialogControlDescriptor {
            id: id(value),
            order,
            label: value.to_string(),
            kind,
            enabled,
        }
    }

    /// cancel, later (an action that keeps the dialog open), delete (accept), and a disabled control.
    fn catalog(generation: u64) -> DialogCatalog {
        DialogCatalog {
            generation: OverlayGeneration::new(generation),
            title: "Delete file".to_string(),
            controls: vec![
                control(
                    "cancel",
                    1,
                    DialogControlKind::Cancel(Some(DialogActionId::new("dialog.cancel"))),
                    true,
                ),
                control(
                    "later",
                    2,
                    DialogControlKind::Action {
                        action: DialogActionId::new("dialog.later"),
                        closes: false,
                    },
                    true,
                ),
                control(
                    "delete",
                    3,
                    DialogControlKind::Accept(DialogActionId::new("dialog.delete")),
                    true,
                ),
                control(
                    "blocked",
                    4,
                    DialogControlKind::Action {
                        action: DialogActionId::new("dialog.blocked"),
                        closes: true,
                    },
                    false,
                ),
            ],
        }
    }

    fn adapter() -> IcedDialogAdapter {
        IcedDialogAdapter::new(catalog(1), DialogPolicy::default()).expect("fixture catalog")
    }

    fn opened() -> IcedDialogAdapter {
        let mut adapter = adapter();
        let _ = adapter.sync_open(true, Some(FocusTargetId::new("trigger")));
        adapter
    }

    fn theme() -> IcedThemeProjection {
        built_in_iced_themes().expect("built-in themes")[0].clone()
    }

    fn stroke(key: LogicalKey) -> LogicalKeystroke {
        LogicalKeystroke::try_new(key, Vec::new()).expect("unmodified keystroke")
    }

    fn surface() -> HeadlessSurface {
        HeadlessSurface::new(SURFACE_WIDTH as u32, VIEW_HEIGHT as u32, Color::WHITE)
            .expect("headless surface")
    }

    fn press_at(
        surface: &mut HeadlessSurface,
        adapter: &IcedDialogAdapter,
        point: Point,
    ) -> Vec<IcedDialogEvent> {
        let press = [
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)),
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)),
        ];
        surface.dispatch(
            adapter.view(&theme(), |event| event),
            &press,
            mouse::Cursor::Available(point),
        )
    }

    fn render_hash(adapter: &IcedDialogAdapter) -> String {
        surface()
            .render(adapter.view(&theme(), |event| event), &Theme::Light)
            .blake3()
    }

    fn has_any_ink(adapter: &IcedDialogAdapter) -> bool {
        let capture = surface().render(adapter.view(&theme(), |event| event), &Theme::Light);
        let white = [u8::MAX; 4];
        (0..capture.height()).any(|y| {
            (0..capture.width()).any(|x| capture.pixel(x, y).is_some_and(|pixel| pixel != white))
        })
    }

    fn control_point(index: usize) -> Point {
        Point::new(
            index as f32 * CONTROL_WIDTH + CONTROL_WIDTH / 2.0,
            TITLE_HEIGHT + CONTROL_HEIGHT / 2.0,
        )
    }

    /// Points just inside the left and right edges of a control's cell, and its center.
    fn control_points(index: usize) -> [Point; 3] {
        let center = control_point(index);
        [
            Point::new(center.x - CONTROL_WIDTH / 2.0 + 2.0, center.y),
            center,
            Point::new(center.x + CONTROL_WIDTH / 2.0 - 2.0, center.y),
        ]
    }

    fn close_point() -> Point {
        Point::new(PANEL_WIDTH - CLOSE_WIDTH / 2.0, TITLE_HEIGHT / 2.0)
    }

    /// Every pixel inside one rectangle of a rendered dialog, row by row.
    fn region(
        adapter: &IcedDialogAdapter,
        left: f32,
        top: f32,
        width: f32,
        height: f32,
    ) -> Vec<[u8; 4]> {
        let capture = surface().render(adapter.view(&theme(), |event| event), &Theme::Light);
        let mut pixels = Vec::new();
        for y in top as u32..(top + height) as u32 {
            for x in left as u32..(left + width) as u32 {
                pixels.push(capture.pixel(x, y).expect("inside the capture"));
            }
        }
        pixels
    }

    fn is_uniform(pixels: &[[u8; 4]]) -> bool {
        pixels.iter().all(|pixel| pixel == &pixels[0])
    }

    fn cell(adapter: &IcedDialogAdapter, index: usize) -> Vec<[u8; 4]> {
        region(
            adapter,
            index as f32 * CONTROL_WIDTH,
            TITLE_HEIGHT,
            CONTROL_WIDTH,
            CONTROL_HEIGHT,
        )
    }

    fn activations(transition: &DialogTransition) -> Vec<&OverlayIntent> {
        transition
            .intents
            .iter()
            .filter(|intent| matches!(intent, OverlayIntent::DialogActivation { .. }))
            .collect()
    }

    #[test]
    fn keystrokes_normalize_to_shared_messages_without_native_objects() {
        let cases = [
            (LogicalKey::Tab, Some(DialogMessage::Next)),
            (LogicalKey::ArrowRight, Some(DialogMessage::Next)),
            (LogicalKey::ArrowDown, Some(DialogMessage::Next)),
            (LogicalKey::ArrowLeft, Some(DialogMessage::Previous)),
            (LogicalKey::ArrowUp, Some(DialogMessage::Previous)),
            (LogicalKey::Home, Some(DialogMessage::First)),
            (LogicalKey::End, Some(DialogMessage::Last)),
            (LogicalKey::Enter, Some(DialogMessage::Activate)),
            (LogicalKey::Space, Some(DialogMessage::Activate)),
            (LogicalKey::Escape, Some(DialogMessage::Escape)),
            (LogicalKey::Backspace, None),
            (LogicalKey::Character('x'), None),
            (LogicalKey::Function(4), None),
        ];
        for (key, expected) in cases {
            assert_eq!(
                normalize_dialog_keystroke(&stroke(key.clone())),
                expected,
                "{key:?}"
            );
        }
    }

    #[test]
    fn shift_tab_is_the_only_modified_dialog_key() {
        let shift_tab = LogicalKeystroke::try_new(LogicalKey::Tab, vec![KeyModifier::Shift])
            .expect("shift+tab");
        assert_eq!(
            normalize_dialog_keystroke(&shift_tab),
            Some(DialogMessage::Previous)
        );

        for modifier in [KeyModifier::Control, KeyModifier::Alt, KeyModifier::Shift] {
            for key in [LogicalKey::ArrowDown, LogicalKey::Enter, LogicalKey::Escape] {
                let modified = LogicalKeystroke::try_new(key.clone(), vec![modifier.clone()])
                    .expect("modified keystroke");
                assert_eq!(
                    normalize_dialog_keystroke(&modified),
                    None,
                    "{modifier:?}+{key:?}"
                );
                let mut adapter = opened();
                let before = adapter.clone();
                assert!(adapter.handle_keystroke(&modified).is_none());
                assert_eq!(adapter, before);
            }
        }
        let ctrl_tab = LogicalKeystroke::try_new(LogicalKey::Tab, vec![KeyModifier::Control])
            .expect("ctrl+tab");
        assert_eq!(
            normalize_dialog_keystroke(&ctrl_tab),
            None,
            "Ctrl+Tab is shortcut routing"
        );
        let two = LogicalKeystroke::try_new(
            LogicalKey::Tab,
            vec![KeyModifier::Shift, KeyModifier::Control],
        )
        .expect("ctrl+shift+tab");
        assert_eq!(normalize_dialog_keystroke(&two), None);
    }

    #[test]
    fn keystrokes_and_events_apply_exactly_what_the_shared_reducer_applies() {
        let mut adapter = adapter();
        let mut direct =
            DialogInteractionModel::try_new(catalog(1), DialogPolicy::default()).expect("fixture");
        let trigger = Some(FocusTargetId::new("trigger"));
        let opened = adapter.sync_open(true, trigger.clone());
        let through_reducer = update_dialog(
            &direct,
            DialogMessage::SyncOpen {
                open: true,
                trigger,
            },
        );
        direct = through_reducer.model.clone();
        assert_eq!(opened, through_reducer);

        let keys = [
            (LogicalKey::Tab, DialogMessage::Next),
            (LogicalKey::Tab, DialogMessage::Next),
            (LogicalKey::End, DialogMessage::Last), // skips the disabled control
            (LogicalKey::Home, DialogMessage::First),
            (LogicalKey::ArrowLeft, DialogMessage::Previous), // wraps
            (LogicalKey::Enter, DialogMessage::Activate),
        ];
        for (key, message) in keys {
            let through_adapter = adapter.handle_keystroke(&stroke(key.clone()));
            let through_reducer = update_dialog(&direct, message);
            direct = through_reducer.model.clone();
            assert_eq!(through_adapter, Some(through_reducer), "{key:?}");
            assert_eq!(adapter.model(), &direct, "{key:?}");
        }

        // Reopen for the events; the focused control may have closed the dialog.
        let _ = adapter.sync_open(true, None);
        direct = update_dialog(
            &direct,
            DialogMessage::SyncOpen {
                open: true,
                trigger: None,
            },
        )
        .model;
        let events = [
            (
                IcedDialogEvent::ControlPressed(id("later")),
                vec![
                    DialogMessage::PointerFocus(id("later")),
                    DialogMessage::Activate,
                ],
            ),
            (
                IcedDialogEvent::ClosePressed,
                vec![DialogMessage::CloseButton],
            ),
        ];
        for (event, messages) in events {
            let through_adapter = adapter.handle_event(event.clone());
            let mut last = None;
            for message in messages {
                let transition = update_dialog(&direct, message);
                direct = transition.model.clone();
                last = Some(transition);
            }
            let through_reducer = last.expect("each event maps to at least one message");
            assert_eq!(through_adapter, through_reducer, "{event:?}");
            assert_eq!(adapter.model(), &direct, "{event:?}");
        }
    }

    #[test]
    fn opening_is_caller_controlled_and_focuses_the_first_enabled_control() {
        let mut adapter = adapter();
        assert!(!adapter.model().is_open());
        let opened = adapter.sync_open(true, Some(FocusTargetId::new("trigger")));
        assert_eq!(opened.disposition, OverlayDisposition::Accepted);
        assert!(adapter.model().is_open());
        assert_eq!(adapter.model().focused(), Some(&id("cancel")));
        assert!(
            opened
                .intents
                .contains(&OverlayIntent::FocusRequest(FocusTargetId::new(
                    "dialog:cancel"
                ))),
            "the caller is asked to focus it: {opened:?}"
        );

        let repeated = adapter.sync_open(true, Some(FocusTargetId::new("trigger")));
        assert_eq!(repeated.disposition, OverlayDisposition::Ignored);
    }

    #[test]
    fn a_control_press_proposes_the_action_with_its_generation_and_closes_by_kind() {
        // An accept control proposes and requests a close with focus return.
        let mut adapter = opened();
        let accepted = adapter.handle_event(IcedDialogEvent::ControlPressed(id("delete")));
        assert_eq!(
            activations(&accepted),
            vec![&OverlayIntent::DialogActivation {
                generation: OverlayGeneration::new(1),
                control: id("delete"),
                action: DialogActionId::new("dialog.delete"),
            }]
        );
        assert!(
            accepted
                .intents
                .contains(&OverlayIntent::Dismissed(DismissalReason::Accept))
        );
        assert!(
            accepted
                .intents
                .contains(&OverlayIntent::FocusReturn(FocusTargetId::new("trigger")))
        );
        assert!(!adapter.model().is_open());

        // An action that does not close leaves the dialog open and proposes only the action.
        let mut adapter = opened();
        let later = adapter.handle_event(IcedDialogEvent::ControlPressed(id("later")));
        assert_eq!(activations(&later).len(), 1);
        assert!(
            !later
                .intents
                .iter()
                .any(|intent| matches!(intent, OverlayIntent::Dismissed(_))),
            "{later:?}"
        );
        assert!(adapter.model().is_open());
    }

    #[test]
    fn a_press_on_a_disabled_or_unknown_control_is_rejected_and_never_activates_the_focused_one() {
        let mut adapter = opened();
        assert_eq!(adapter.model().focused(), Some(&id("cancel")));
        let before = adapter.clone();
        for target in ["blocked", "ghost"] {
            let outcome = adapter.handle_event(IcedDialogEvent::ControlPressed(id(target)));
            assert_eq!(
                outcome.disposition,
                OverlayDisposition::Rejected,
                "{target}"
            );
            assert!(activations(&outcome).is_empty(), "{target}: {outcome:?}");
            assert_eq!(
                outcome.diagnostics,
                [OverlayDiagnostic::InvalidTarget],
                "{target}"
            );
            assert_eq!(adapter, before, "{target}");
        }
    }

    #[test]
    fn a_closed_dialog_draws_and_publishes_nothing_and_rejects_every_press() {
        let mut surface = surface();
        let closed = adapter();
        assert!(!has_any_ink(&closed), "a closed dialog draws nothing");
        assert!(press_at(&mut surface, &closed, control_point(0)).is_empty());

        let mut adapter = closed;
        let before = adapter.clone();
        let outcome = adapter.handle_event(IcedDialogEvent::ControlPressed(id("delete")));
        assert_eq!(outcome.disposition, OverlayDisposition::Rejected);
        assert_eq!(outcome.diagnostics, [OverlayDiagnostic::Closed]);
        assert_eq!(adapter, before);
    }

    #[test]
    fn every_enabled_control_is_reachable_and_nothing_else_publishes() {
        let adapter = opened();
        let mut surface = surface();
        let controls = adapter.projection().controls;
        assert_eq!(controls.len(), 4);
        let (mut enabled, mut disabled) = (0, 0);
        for (index, part) in controls.iter().enumerate() {
            if part.enabled {
                enabled += 1;
            } else {
                disabled += 1;
            }
            for point in control_points(index) {
                let published = press_at(&mut surface, &adapter, point);
                if part.enabled {
                    assert_eq!(
                        published,
                        vec![IcedDialogEvent::ControlPressed(part.id.clone())],
                        "{} at {point:?}",
                        part.id.as_str()
                    );
                } else {
                    assert!(
                        published.is_empty(),
                        "disabled {} at {point:?}",
                        part.id.as_str()
                    );
                }
            }
        }
        assert_eq!((enabled, disabled), (3, 1));
        assert_eq!(
            press_at(&mut surface, &adapter, close_point()),
            vec![IcedDialogEvent::ClosePressed]
        );
    }

    #[test]
    fn the_close_button_exists_only_when_the_policy_lets_it_dismiss() {
        let mut surface = surface();
        let without = DialogPolicy {
            close_button_dismiss: false,
            ..DialogPolicy::default()
        };
        let mut adapter = IcedDialogAdapter::new(catalog(1), without).expect("fixture");
        let _ = adapter.sync_open(true, None);
        assert!(
            press_at(&mut surface, &adapter, close_point()).is_empty(),
            "no close button is drawn"
        );

        // Delivered anyway, the shared policy ignores it and preserves state.
        let before = adapter.clone();
        let ignored = adapter.handle_event(IcedDialogEvent::ClosePressed);
        assert_eq!(ignored.disposition, OverlayDisposition::Ignored);
        assert_eq!(adapter, before);

        let mut with = opened();
        let dismissed = with.handle_event(IcedDialogEvent::ClosePressed);
        assert!(
            dismissed
                .intents
                .contains(&OverlayIntent::Dismissed(DismissalReason::CloseButton))
        );
    }

    #[test]
    fn escape_and_backdrop_follow_the_shared_policy() {
        // Defaults: Escape dismisses, the backdrop does not.
        let mut adapter = opened();
        let backdrop = adapter.handle_event(IcedDialogEvent::Backdrop);
        assert_eq!(backdrop.disposition, OverlayDisposition::Ignored);
        assert!(adapter.model().is_open());
        let escaped = adapter
            .handle_keystroke(&stroke(LogicalKey::Escape))
            .expect("escape is a dialog key");
        assert!(
            escaped
                .intents
                .contains(&OverlayIntent::Dismissed(DismissalReason::Escape))
        );

        // A policy that allows the backdrop and forbids Escape reverses both.
        let policy = DialogPolicy {
            escape_dismiss: false,
            backdrop_dismiss: true,
            ..DialogPolicy::default()
        };
        let mut adapter = IcedDialogAdapter::new(catalog(1), policy).expect("fixture");
        let _ = adapter.sync_open(true, None);
        assert_eq!(
            adapter
                .handle_keystroke(&stroke(LogicalKey::Escape))
                .map(|t| t.disposition),
            Some(OverlayDisposition::Ignored)
        );
        assert!(adapter.model().is_open());
        assert!(
            adapter
                .handle_event(IcedDialogEvent::Backdrop)
                .intents
                .contains(&OverlayIntent::Dismissed(DismissalReason::Backdrop))
        );
        assert_eq!(adapter.model().policy(), policy);
    }

    #[test]
    fn focus_intents_are_published_but_never_executed_by_the_adapter() {
        let trigger = FocusTargetId::new("dialog.trigger");
        let mut dialog = adapter();
        let opened = dialog.sync_open(true, Some(trigger.clone()));
        assert!(
            opened
                .intents
                .contains(&OverlayIntent::FocusRequest(FocusTargetId::new(
                    "dialog:cancel"
                ))),
            "opening must request focus as an intent: {opened:?}"
        );
        assert_eq!(dialog.model().focused(), Some(&id("cancel")));

        let escaped = dialog
            .handle_keystroke(&stroke(LogicalKey::Escape))
            .expect("escape is a dialog key");
        assert!(
            escaped
                .intents
                .contains(&OverlayIntent::FocusReturn(trigger.clone())),
            "the adapter must publish the recorded trigger, not execute focus: {escaped:?}"
        );
        assert!(!dialog.projection().open);

        // The intent is data only. A replay that never touches a renderer
        // produces the same intent, so nothing here claims executed focus.
        let mut replay = adapter();
        let _ = replay.sync_open(true, Some(trigger.clone()));
        let replayed = replay
            .handle_keystroke(&stroke(LogicalKey::Escape))
            .expect("escape is a dialog key");
        assert!(
            replayed
                .intents
                .contains(&OverlayIntent::FocusReturn(trigger))
        );
    }

    #[test]
    fn accept_and_cancel_activate_their_default_controls() {
        let mut adapter = opened();
        let cancelled = adapter.cancel();
        assert!(
            cancelled
                .intents
                .contains(&OverlayIntent::Dismissed(DismissalReason::Cancel))
        );
        let mut adapter = opened();
        let accepted = adapter.accept();
        assert_eq!(activations(&accepted).len(), 1);
        assert!(
            accepted
                .intents
                .contains(&OverlayIntent::Dismissed(DismissalReason::Accept))
        );
    }

    #[test]
    fn replacement_requires_a_newer_generation_and_activations_carry_it() {
        let mut adapter = opened();
        let before = adapter.clone();
        for stale in [catalog(1), catalog(0)] {
            let outcome = adapter.replace_catalog(stale);
            assert_eq!(outcome.disposition, OverlayDisposition::Rejected);
            assert_eq!(outcome.diagnostics, [OverlayDiagnostic::StaleGeneration]);
            assert_eq!(adapter, before);
        }
        let replaced = adapter.replace_catalog(catalog(2));
        assert_eq!(replaced.disposition, OverlayDisposition::Accepted);
        let pressed = adapter.handle_event(IcedDialogEvent::ControlPressed(id("delete")));
        assert!(
            matches!(
                activations(&pressed)[0],
                OverlayIntent::DialogActivation { generation, .. } if *generation == OverlayGeneration::new(2)
            ),
            "{pressed:?}"
        );
    }

    #[test]
    fn malformed_catalogs_return_the_shared_diagnostic() {
        let mut duplicate = catalog(1);
        duplicate.controls.push(control(
            "cancel",
            9,
            DialogControlKind::Action {
                action: DialogActionId::new("dialog.other"),
                closes: true,
            },
            true,
        ));
        assert_eq!(
            IcedDialogAdapter::new(duplicate, DialogPolicy::default()).expect_err("duplicate id"),
            OverlayDiagnostic::DuplicateIdentity
        );
        let mut same_order = catalog(1);
        same_order.controls[1].order = 1;
        assert_eq!(
            IcedDialogAdapter::new(same_order, DialogPolicy::default())
                .expect_err("duplicate order"),
            OverlayDiagnostic::InvalidOrder
        );
        let mut same_action = catalog(1);
        same_action.controls[1].kind = DialogControlKind::Action {
            action: DialogActionId::new("dialog.delete"),
            closes: false,
        };
        assert_eq!(
            IcedDialogAdapter::new(same_action, DialogPolicy::default())
                .expect_err("duplicate action"),
            OverlayDiagnostic::DuplicateAction
        );
    }

    #[test]
    fn the_view_is_deterministic_and_reflects_focus_and_the_close_button() {
        let mut adapter = opened();
        let base = render_hash(&adapter);
        assert!(has_any_ink(&adapter), "an open dialog draws");
        assert_eq!(base, render_hash(&adapter), "rendering is deterministic");

        let _ = adapter.handle_keystroke(&stroke(LogicalKey::Tab));
        assert_ne!(
            base,
            render_hash(&adapter),
            "the focus ring follows the focused control"
        );

        let without = DialogPolicy {
            close_button_dismiss: false,
            ..DialogPolicy::default()
        };
        let mut no_close = IcedDialogAdapter::new(catalog(1), without).expect("fixture");
        let _ = no_close.sync_open(true, Some(FocusTargetId::new("trigger")));
        assert_ne!(
            base,
            render_hash(&no_close),
            "the close button is part of the picture"
        );
    }

    #[test]
    fn the_title_the_close_mark_and_every_label_are_drawn() {
        let mut adapter = opened();
        let title_area = |adapter: &IcedDialogAdapter| {
            region(adapter, 0.0, 0.0, PANEL_WIDTH - CLOSE_WIDTH, TITLE_HEIGHT)
        };
        let before = title_area(&adapter);
        assert!(!is_uniform(&before), "the title has ink");
        let close = region(
            &adapter,
            PANEL_WIDTH - CLOSE_WIDTH,
            0.0,
            CLOSE_WIDTH,
            TITLE_HEIGHT,
        );
        assert!(!is_uniform(&close), "the close button draws its mark");
        for index in 0..4 {
            // The first cell is focused, so its ring is ink; the rest need a drawn label.
            assert!(
                !is_uniform(&cell(&adapter, index)),
                "control {index} draws a label"
            );
        }

        let mut retitled = catalog(2);
        retitled.title = "Remove".to_string();
        assert_eq!(
            adapter.replace_catalog(retitled).disposition,
            OverlayDisposition::Accepted
        );
        assert_ne!(
            before,
            title_area(&adapter),
            "a different title draws differently"
        );
    }

    #[test]
    fn a_disabled_control_draws_differently_from_an_enabled_one_in_its_own_cell_only() {
        let disabled = opened();
        let mut enabled_catalog = catalog(1);
        enabled_catalog.controls[3].enabled = true;
        let mut enabled =
            IcedDialogAdapter::new(enabled_catalog, DialogPolicy::default()).expect("fixture");
        let _ = enabled.sync_open(true, Some(FocusTargetId::new("trigger")));
        assert_ne!(
            cell(&disabled, 3),
            cell(&enabled, 3),
            "the disabled look differs from the enabled one"
        );
        for index in 0..3 {
            assert_eq!(
                cell(&disabled, index),
                cell(&enabled, index),
                "cell {index} is untouched"
            );
        }
    }

    #[test]
    fn a_caller_body_sits_between_the_title_and_the_controls_and_shifts_them_by_its_height() {
        const BODY_HEIGHT: f32 = 40.0;
        let adapter = opened();
        let mut surface = HeadlessSurface::new(
            SURFACE_WIDTH as u32,
            (VIEW_HEIGHT + BODY_HEIGHT) as u32,
            Color::WHITE,
        )
        .expect("headless surface");
        let press = [
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)),
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)),
        ];
        let mut publish_at = |point: Point| -> Vec<IcedDialogEvent> {
            let body: Element<'_, IcedDialogEvent> =
                space().width(Length::Fill).height(BODY_HEIGHT).into();
            surface.dispatch(
                adapter.view_with_body(&theme(), body, |event| event),
                &press,
                mouse::Cursor::Available(point),
            )
        };
        let shifted = |index: usize| {
            let point = control_point(index);
            Point::new(point.x, point.y + BODY_HEIGHT)
        };

        assert_eq!(
            publish_at(shifted(2)),
            vec![IcedDialogEvent::ControlPressed(id("delete"))],
            "controls move down by exactly the body height"
        );
        assert!(
            publish_at(shifted(3)).is_empty(),
            "a disabled control still publishes nothing"
        );
        assert!(
            publish_at(control_point(2)).is_empty(),
            "the old control position is now body content"
        );
        assert_eq!(
            publish_at(close_point()),
            vec![IcedDialogEvent::ClosePressed],
            "the title row stays above the body"
        );

        // A closed dialog draws nothing, body included.
        let closed = IcedDialogAdapter::new(catalog(1), DialogPolicy::default()).expect("fixture");
        let capture = surface.render(
            closed.view_with_body(&theme(), text("body"), |event: IcedDialogEvent| event),
            &Theme::Light,
        );
        let white = Some([u8::MAX; 4]);
        assert!(
            (0..capture.height())
                .all(|y| (0..capture.width()).all(|x| capture.pixel(x, y) == white)),
            "a closed dialog draws neither its panel nor its body"
        );
    }

    #[test]
    fn controls_wrap_into_rows_the_panel_can_hold() {
        assert_eq!(control_row_lengths(0), Vec::<usize>::new());
        assert_eq!(control_row_lengths(3), vec![3]);
        assert_eq!(control_row_lengths(4), vec![4]);
        // A fifth control in the same row would be laid out zero pixels wide.
        assert_eq!(control_row_lengths(5), vec![4, 1]);
        assert_eq!(control_row_lengths(9), vec![4, 4, 1]);
    }

    #[test]
    fn a_row_of_controls_fits_the_panel() {
        let row_width = CONTROLS_PER_ROW as f32 * CONTROL_WIDTH;

        assert!(
            row_width <= PANEL_WIDTH,
            "a full control row is {row_width} wide in a {PANEL_WIDTH} panel"
        );
    }

    #[test]
    fn a_fifth_control_lands_in_a_second_row_and_still_presses() {
        let controls = (1..=5)
            .map(|order| {
                control(
                    &format!("c{order}"),
                    order,
                    DialogControlKind::Action {
                        action: DialogActionId::new(format!("dialog.c{order}")),
                        closes: false,
                    },
                    true,
                )
            })
            .collect();
        let five = DialogCatalog {
            generation: OverlayGeneration::new(1),
            title: "Five controls".to_string(),
            controls,
        };
        let mut adapter = IcedDialogAdapter::new(five, DialogPolicy::default()).expect("fixture");
        let _ = adapter.sync_open(true, None);
        let mut surface = HeadlessSurface::new(
            PANEL_WIDTH as u32,
            (VIEW_HEIGHT + CONTROL_HEIGHT) as u32,
            Color::WHITE,
        )
        .expect("surface");

        // The second row starts one control height below the first.
        let second_row = Point::new(
            CONTROL_WIDTH / 2.0,
            TITLE_HEIGHT + CONTROL_HEIGHT + CONTROL_HEIGHT / 2.0,
        );
        let published = press_at(&mut surface, &adapter, second_row);

        assert_eq!(
            published,
            vec![IcedDialogEvent::ControlPressed(id("c5"))],
            "the fifth control is laid out and pressable in its own row"
        );
    }
}

#[cfg(test)]
mod target_size_tests {
    use super::*;

    #[test]
    fn dialog_controls_meet_the_wcag_minimum_target() {
        assert!(CONTROL_HEIGHT >= 24.0, "control height {CONTROL_HEIGHT}");
        assert!(CONTROL_WIDTH >= 24.0, "control width {CONTROL_WIDTH}");
    }
}
