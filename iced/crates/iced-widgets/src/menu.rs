//! Iced adapter for the shared headless menu behavior.
//!
//! [`IcedMenuAdapter`] owns one accepted [`MenuModel`]. Keyboard input arrives
//! as a shared [`LogicalKeystroke`]; pointer input arrives as typed
//! [`IcedMenuEvent`] values published by the elements of
//! [`IcedMenuAdapter::view`], plus the backdrop press that only the
//! application's overlay layer can detect. An activation is only an
//! [`OverlayIntent::MenuActivation`] proposal carrying the catalog generation
//! that produced it: the application resolves the current payload and attaches
//! authorization before anything executes.
//!
//! Shared menu messages carry no generation, so stale input is rejected by
//! identity: the shared reducer accepts a target only in the level it is
//! currently showing, and a press built for an earlier level, a removed item,
//! or a disabled item is an invalid target. A press applies a pointer focus
//! first and the activation second, and a rejected focus is returned instead of
//! activating, so such a press can never activate whichever item was focused.
//! `FocusRequest` and `FocusReturn` intents are returned to the caller: Iced
//! buttons are not keyboard-focusable widgets, so the adapter draws the focused
//! item from the projection and executes no focus. Native events, geometry, and
//! focus handles never enter the shared model, and the adapter recomputes no
//! shared meaning: traversal, eligibility, hierarchy, dismissal, and
//! diagnostics all come from Ratcore.

use iced::alignment::Vertical;
use iced::widget::{button, column, container, row, space, text};
use iced::{Element, Length, Point, Theme};
use ratcore::action_registry::{LogicalKey, LogicalKeystroke};
use ratcore::headless_components::{
    CoreTenFamily, DismissalReason, FocusTargetId, MenuActionId, MenuCatalog, MenuItemDescriptor,
    MenuItemId, MenuItemKind, MenuMessage, MenuModel, MenuPolicy, MenuProjection, MenuSemanticRole,
    MenuTransition, OverlayDiagnostic, OverlayDisposition, OverlayGeneration, OverlayIntent,
    project_menu, update_menu,
};

use crate::look::{ControlLook, ControlState};
use crate::mounted_family::{
    MountedFamilyIcedResult, MountedIcedRun, closed_facts, finish_receipt,
};
use crate::theme::IcedThemeProjection;

const ITEM_HEIGHT: f32 = 28.0;
const SEPARATOR_HEIGHT: f32 = 9.0;
const SEPARATOR_PADDING: f32 = 4.0;
const MENU_WIDTH: f32 = 200.0;
const TEXT_PADDING: f32 = 8.0;
const SUBMENU_MARK_WIDTH: f32 = 24.0;
const BACK_LABEL: &str = "< Back";
const SUBMENU_MARK: &str = ">";

/// Events produced by the elements of [`IcedMenuAdapter::view`], plus the backdrop press.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IcedMenuEvent {
    /// A visible, enabled item was pressed with the primary button.
    ItemPressed(MenuItemId),
    /// The back row of an open submenu was pressed.
    BackPressed,
    /// A press landed outside the menu. Only the application's overlay layer can detect it.
    Backdrop,
}

/// Iced-lifetime-owned adapter around accepted Ratcore menu behavior.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IcedMenuAdapter {
    model: MenuModel,
}

impl IcedMenuAdapter {
    /// Validates and constructs a closed menu without storing native events or geometry.
    ///
    /// # Errors
    ///
    /// Returns the shared diagnostic for a malformed catalog.
    pub fn new(catalog: MenuCatalog, policy: MenuPolicy) -> Result<Self, OverlayDiagnostic> {
        MenuModel::try_new(catalog, policy).map(|model| Self { model })
    }

    /// Returns the accepted shared model.
    #[must_use]
    pub const fn model(&self) -> &MenuModel {
        &self.model
    }

    /// Returns the shared immutable projection consumed by the Iced view.
    #[must_use]
    pub fn projection(&self) -> MenuProjection {
        project_menu(&self.model)
    }

    /// Applies one shared message and keeps the accepted model it returns.
    fn apply(&mut self, message: MenuMessage) -> MenuTransition {
        let transition = update_menu(&self.model, message);
        self.model = transition.model.clone();
        transition
    }

    /// Opens the menu, remembering the trigger that should receive focus on dismissal.
    #[must_use]
    pub fn open(&mut self, trigger: Option<FocusTargetId>) -> MenuTransition {
        self.apply(MenuMessage::Open { trigger })
    }

    /// Dismisses the menu with an explicit reason.
    #[must_use]
    pub fn dismiss(&mut self, reason: DismissalReason) -> MenuTransition {
        self.apply(MenuMessage::Dismiss(reason))
    }

    /// Normalizes and applies one logical keystroke.
    ///
    /// Returns `None` when the keystroke is not a menu key, so the caller can
    /// route it elsewhere.
    #[must_use]
    pub fn handle_keystroke(&mut self, stroke: &LogicalKeystroke) -> Option<MenuTransition> {
        let message = normalize_menu_keystroke(stroke)?;
        Some(self.apply(message))
    }

    /// Applies one event produced by the elements of [`Self::view`], or the backdrop press.
    ///
    /// An item press returns the activation, or the rejected focus when the
    /// item is not eligible in the level the menu is showing.
    #[must_use]
    pub fn handle_event(&mut self, event: IcedMenuEvent) -> MenuTransition {
        match event {
            IcedMenuEvent::ItemPressed(id) => {
                let focus = self.apply(MenuMessage::PointerFocus(id));
                if focus.disposition == OverlayDisposition::Rejected {
                    focus
                } else {
                    self.apply(MenuMessage::Activate)
                }
            }
            IcedMenuEvent::BackPressed => self.apply(MenuMessage::LeaveSubmenu),
            IcedMenuEvent::Backdrop => self.apply(MenuMessage::Backdrop),
        }
    }

    /// Atomically replaces the catalog with a newer generation.
    #[must_use]
    pub fn replace_catalog(&mut self, catalog: MenuCatalog) -> MenuTransition {
        self.apply(MenuMessage::Replace(catalog))
    }

    /// Builds the current level of an open menu, and nothing while it is closed.
    ///
    /// A submenu level starts with a back row. Separators are inert, disabled
    /// items publish nothing, and every row has one predictable cell: items are
    /// [`ITEM_HEIGHT`] tall and separators [`SEPARATOR_HEIGHT`] tall.
    pub fn view<'a, Message>(
        &self,
        theme: &IcedThemeProjection,
        on_event: impl Fn(IcedMenuEvent) -> Message,
    ) -> Element<'a, Message>
    where
        Message: Clone + 'a,
    {
        let projection = self.projection();
        if !projection.open {
            return space().width(0.0).height(0.0).into();
        }
        let mut rows: Vec<Element<'a, Message>> = Vec::with_capacity(projection.items.len() + 1);
        if !projection.open_path.is_empty() {
            let look = ControlLook::new(theme, ControlState::default());
            rows.push(
                button(
                    text(BACK_LABEL)
                        .width(Length::Fill)
                        .height(Length::Fill)
                        .align_y(Vertical::Center),
                )
                .width(Length::Fill)
                .height(ITEM_HEIGHT)
                .padding([0.0, TEXT_PADDING])
                .on_press(on_event(IcedMenuEvent::BackPressed))
                .style(move |_: &Theme, status| look.style(status))
                .into(),
            );
        }
        let rule = theme.color("text-muted").unwrap_or_default();
        for item in &projection.items {
            if item.role == MenuSemanticRole::Separator {
                rows.push(
                    container(
                        container(space().width(Length::Fill).height(1.0))
                            .style(move |_: &Theme| container::Style::default().background(rule)),
                    )
                    .padding([SEPARATOR_PADDING, 0.0])
                    .width(Length::Fill)
                    .height(SEPARATOR_HEIGHT)
                    .into(),
                );
                continue;
            }
            let look = ControlLook::new(
                theme,
                ControlState {
                    focused: item.focused,
                    disabled: !item.enabled,
                    ..ControlState::default()
                },
            );
            let label = text(item.label.clone())
                .width(Length::Fill)
                .height(Length::Fill)
                .align_y(Vertical::Center);
            let content: Element<'a, Message> = if item.has_popup {
                row![
                    label,
                    text(SUBMENU_MARK)
                        .width(SUBMENU_MARK_WIDTH)
                        .height(Length::Fill)
                        .align_y(Vertical::Center),
                ]
                .into()
            } else {
                label.into()
            };
            rows.push(
                button(content)
                    .width(Length::Fill)
                    .height(ITEM_HEIGHT)
                    .padding([0.0, TEXT_PADDING])
                    .on_press_maybe(
                        item.enabled
                            .then(|| on_event(IcedMenuEvent::ItemPressed(item.id.clone()))),
                    )
                    .style(move |_: &Theme, status| look.style(status))
                    .into(),
            );
        }
        column(rows).width(MENU_WIDTH).into()
    }
}

/// Maps a shared keystroke to a menu message.
///
/// A keystroke carrying any modifier is never a menu key: modified strokes
/// belong to shortcut routing. Enter and Space both activate, as in a standard
/// menu.
#[must_use]
pub fn normalize_menu_keystroke(stroke: &LogicalKeystroke) -> Option<MenuMessage> {
    if !stroke.modifiers().is_empty() {
        return None;
    }
    match stroke.key() {
        LogicalKey::ArrowDown => Some(MenuMessage::Next),
        LogicalKey::ArrowUp => Some(MenuMessage::Previous),
        LogicalKey::Home => Some(MenuMessage::First),
        LogicalKey::End => Some(MenuMessage::Last),
        LogicalKey::ArrowRight => Some(MenuMessage::EnterSubmenu),
        LogicalKey::ArrowLeft => Some(MenuMessage::LeaveSubmenu),
        LogicalKey::Enter | LogicalKey::Space => Some(MenuMessage::Activate),
        LogicalKey::Escape => Some(MenuMessage::Escape),
        _ => None,
    }
}

/// Runs the mounted Menu/ContextMenu/Popover scenario on the offscreen tiny-skia surface.
///
/// The scenario opens the production menu, enters a submenu through its rendered
/// row, proves a disabled row publishes nothing and preserves the frame, returns
/// with the drawn back row, skips the disabled root item with keyboard traversal,
/// and activates an enabled action.
///
/// # Errors
///
/// Returns a bounded failure code when the fixture, paint, input, refusal, or
/// receipt admission does not hold.
pub fn iced_mounted_menu_receipt() -> MountedFamilyIcedResult {
    const FAMILY: CoreTenFamily = CoreTenFamily::MenuContextMenuPopover;
    let facts = closed_facts(FAMILY)?;
    let mut adapter = IcedMenuAdapter::new(catalog_for_receipt(), MenuPolicy::default())
        .map_err(|_| "catalog-rejected")?;
    let _ = adapter.open(Some(FocusTargetId::new("trigger")));
    if !adapter.projection().open {
        return Err("open-refused");
    }
    let mut run = MountedIcedRun::new(MENU_WIDTH as u32, 200)?;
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

    let share_point = Point::new(
        MENU_WIDTH / 2.0,
        row_center(&adapter.projection(), 2, false).ok_or("share-row")?,
    );
    let pressed = run.press(adapter.view(&theme, |event| event), share_point);
    let [IcedMenuEvent::ItemPressed(share)] = pressed.as_slice() else {
        return Err("pointer-not-published");
    };
    if share.as_str() != "share" {
        return Err("pointer-wrong-target");
    }
    let entered = adapter.handle_event(IcedMenuEvent::ItemPressed(share.clone()));
    let projection = adapter.projection();
    let open_path = projection
        .open_path
        .iter()
        .map(MenuItemId::as_str)
        .collect::<Vec<_>>();
    if entered.disposition != OverlayDisposition::Accepted || open_path != ["share"] {
        return Err("submenu-entered");
    }

    let refusal_before_hash = run.hash(adapter.view(&theme, |event| event));
    let disabled_point = Point::new(
        MENU_WIDTH / 2.0,
        row_center(&adapter.projection(), 1, true).ok_or("disabled-row")?,
    );
    let refused = run.press(adapter.view(&theme, |event| event), disabled_point);
    if !refused.is_empty() {
        return Err("disabled-focus-refused");
    }
    let refusal_after_hash = run.hash(adapter.view(&theme, |event| event));
    if refusal_before_hash != refusal_after_hash {
        return Err("refusal-changed-state");
    }

    let back_point = Point::new(MENU_WIDTH / 2.0, ITEM_HEIGHT / 2.0);
    let backed = run.press(adapter.view(&theme, |event| event), back_point);
    if backed != vec![IcedMenuEvent::BackPressed] {
        return Err("back-not-published");
    }
    let _ = adapter.handle_event(IcedMenuEvent::BackPressed);
    if !adapter.projection().open_path.is_empty() {
        return Err("submenu-not-left");
    }
    let moved = adapter
        .handle_keystroke(&menu_key(LogicalKey::ArrowDown))
        .ok_or("next-not-consumed")?;
    if moved.disposition != OverlayDisposition::Accepted {
        return Err("disabled-skipped");
    }
    if adapter
        .projection()
        .focused
        .as_ref()
        .map(MenuItemId::as_str)
        != Some("quit")
    {
        return Err("disabled-skipped");
    }
    let activated = adapter
        .handle_keystroke(&menu_key(LogicalKey::Enter))
        .ok_or("enter-not-consumed")?;
    if activated.disposition != OverlayDisposition::Accepted
        || !activated.intents.iter().any(|intent| {
            matches!(
                intent,
                OverlayIntent::MenuActivation { action, .. }
                    if action.as_str() == "file.quit"
            )
        })
    {
        return Err("activation-committed");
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

/// Vertical center of one drawn row, including the back row of an open submenu.
fn row_center(projection: &MenuProjection, item_index: usize, submenu: bool) -> Option<f32> {
    let mut top = if submenu { ITEM_HEIGHT } else { 0.0 };
    for (index, item) in projection.items.iter().enumerate() {
        let height = if item.role == MenuSemanticRole::Separator {
            SEPARATOR_HEIGHT
        } else {
            ITEM_HEIGHT
        };
        if index == item_index {
            return Some(top + height / 2.0);
        }
        top += height;
    }
    None
}

fn menu_key(key: LogicalKey) -> LogicalKeystroke {
    LogicalKeystroke::try_new(key, Vec::new()).expect("unmodified keystroke")
}

/// Menu fixture used by the mounted receipt; it mirrors the closed test catalog.
fn catalog_for_receipt() -> MenuCatalog {
    let item =
        |value: &str, parent: Option<&str>, order: u16, kind: MenuItemKind, enabled: bool| {
            MenuItemDescriptor {
                id: MenuItemId::new(value),
                parent: parent.map(MenuItemId::new),
                order,
                label: value.to_string(),
                kind,
                enabled,
            }
        };
    MenuCatalog {
        generation: OverlayGeneration::new(1),
        items: vec![
            item(
                "open",
                None,
                1,
                MenuItemKind::Action(MenuActionId::new("file.open")),
                true,
            ),
            item("rule", None, 2, MenuItemKind::Separator, false),
            item("share", None, 3, MenuItemKind::Submenu, true),
            item(
                "mail",
                Some("share"),
                1,
                MenuItemKind::Action(MenuActionId::new("share.mail")),
                true,
            ),
            item(
                "copy",
                Some("share"),
                2,
                MenuItemKind::Action(MenuActionId::new("share.copy")),
                false,
            ),
            item(
                "disabled",
                None,
                4,
                MenuItemKind::Action(MenuActionId::new("file.disabled")),
                false,
            ),
            item(
                "quit",
                None,
                5,
                MenuItemKind::Action(MenuActionId::new("file.quit")),
                true,
            ),
        ],
    }
}

#[cfg(test)]
mod tests {
    use iced::{Color, Event, Point, mouse};
    use ratcore::action_registry::KeyModifier;
    use ratcore::headless_components::{
        MenuActionId, MenuItemDescriptor, MenuItemKind, OverlayGeneration, OverlayIntent,
    };

    use super::*;
    use crate::headless::HeadlessSurface;
    use crate::theme::built_in_iced_themes;

    const MAX_ROWS: f32 = 10.0;
    const VIEW_HEIGHT: f32 = ITEM_HEIGHT * MAX_ROWS;
    /// Wider than the menu, so a menu that stretched to fill its parent would be caught.
    const SURFACE_WIDTH: f32 = MENU_WIDTH + 80.0;

    fn id(value: &str) -> MenuItemId {
        MenuItemId::new(value)
    }

    fn item(
        value: &str,
        parent: Option<&str>,
        order: u16,
        kind: MenuItemKind,
        enabled: bool,
    ) -> MenuItemDescriptor {
        MenuItemDescriptor {
            id: id(value),
            parent: parent.map(id),
            order,
            label: value.to_string(),
            kind,
            enabled,
        }
    }

    fn action(name: &str) -> MenuItemKind {
        MenuItemKind::Action(MenuActionId::new(name))
    }

    /// open, rule (a separator, which the shared validation requires to be disabled), share
    /// (a submenu of mail and a disabled copy), a disabled item, and quit.
    fn catalog(generation: u64) -> MenuCatalog {
        MenuCatalog {
            generation: OverlayGeneration::new(generation),
            items: vec![
                item("open", None, 1, action("file.open"), true),
                item("rule", None, 2, MenuItemKind::Separator, false),
                item("share", None, 3, MenuItemKind::Submenu, true),
                item("mail", Some("share"), 1, action("share.mail"), true),
                item("copy", Some("share"), 2, action("share.copy"), false),
                item("disabled", None, 4, action("file.disabled"), false),
                item("quit", None, 5, action("file.quit"), true),
            ],
        }
    }

    fn adapter() -> IcedMenuAdapter {
        IcedMenuAdapter::new(catalog(1), MenuPolicy::default()).expect("fixture catalog")
    }

    fn opened() -> IcedMenuAdapter {
        let mut adapter = adapter();
        let _ = adapter.open(Some(FocusTargetId::new("trigger")));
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
        adapter: &IcedMenuAdapter,
        point: Point,
    ) -> Vec<IcedMenuEvent> {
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

    fn render_hash(adapter: &IcedMenuAdapter) -> String {
        surface()
            .render(adapter.view(&theme(), |event| event), &Theme::Light)
            .blake3()
    }

    fn has_any_ink(adapter: &IcedMenuAdapter) -> bool {
        let capture = surface().render(adapter.view(&theme(), |event| event), &Theme::Light);
        let white = [u8::MAX; 4];
        (0..capture.height()).any(|y| {
            (0..capture.width()).any(|x| capture.pixel(x, y).is_some_and(|pixel| pixel != white))
        })
    }

    /// Vertical center of every drawn row, in drawing order, with its role.
    /// A submenu level starts with the back row, which is not a projected item.
    fn row_centers(adapter: &IcedMenuAdapter) -> Vec<(f32, Option<MenuSemanticRole>)> {
        let projection = adapter.projection();
        let mut centers = Vec::new();
        let mut top = 0.0;
        if !projection.open_path.is_empty() {
            centers.push((top + ITEM_HEIGHT / 2.0, None));
            top += ITEM_HEIGHT;
        }
        for item in &projection.items {
            let height = if item.role == MenuSemanticRole::Separator {
                SEPARATOR_HEIGHT
            } else {
                ITEM_HEIGHT
            };
            centers.push((top + height / 2.0, Some(item.role)));
            top += height;
        }
        centers
    }

    fn row_point(adapter: &IcedMenuAdapter, index: usize) -> Point {
        Point::new(MENU_WIDTH / 2.0, row_centers(adapter)[index].0)
    }

    /// A point just inside the top-left corner of a row, its center, and a point just inside
    /// its bottom-right corner, so a row that is taller or wider than drawn is caught.
    fn row_points(adapter: &IcedMenuAdapter, index: usize) -> [Point; 3] {
        let center = row_point(adapter, index);
        let top = row_top(adapter, index);
        let bottom = 2.0 * center.y - top;
        [
            Point::new(2.0, top + 2.0),
            center,
            Point::new(MENU_WIDTH - 2.0, bottom - 2.0),
        ]
    }

    /// Top edge of one drawn row, derived from the same heights the view uses.
    fn row_top(adapter: &IcedMenuAdapter, index: usize) -> f32 {
        let (center, role) = row_centers(adapter)[index];
        let height = if role == Some(MenuSemanticRole::Separator) {
            SEPARATOR_HEIGHT
        } else {
            ITEM_HEIGHT
        };
        center - height / 2.0
    }

    /// Every pixel inside one rectangle of a rendered open menu, row by row.
    fn region(
        adapter: &IcedMenuAdapter,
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

    fn activations(transition: &MenuTransition) -> Vec<&OverlayIntent> {
        transition
            .intents
            .iter()
            .filter(|intent| matches!(intent, OverlayIntent::MenuActivation { .. }))
            .collect()
    }

    #[test]
    fn keystrokes_normalize_to_shared_messages_without_native_objects() {
        let cases = [
            (LogicalKey::ArrowDown, Some(MenuMessage::Next)),
            (LogicalKey::ArrowUp, Some(MenuMessage::Previous)),
            (LogicalKey::Home, Some(MenuMessage::First)),
            (LogicalKey::End, Some(MenuMessage::Last)),
            (LogicalKey::ArrowRight, Some(MenuMessage::EnterSubmenu)),
            (LogicalKey::ArrowLeft, Some(MenuMessage::LeaveSubmenu)),
            (LogicalKey::Enter, Some(MenuMessage::Activate)),
            (LogicalKey::Space, Some(MenuMessage::Activate)),
            (LogicalKey::Escape, Some(MenuMessage::Escape)),
            (LogicalKey::Tab, None),
            (LogicalKey::Backspace, None),
            (LogicalKey::Character('x'), None),
            (LogicalKey::Function(10), None),
        ];
        for (key, expected) in cases {
            assert_eq!(
                normalize_menu_keystroke(&stroke(key.clone())),
                expected,
                "{key:?}"
            );
        }
    }

    #[test]
    fn modified_keystrokes_are_not_menu_keys() {
        for modifier in [KeyModifier::Control, KeyModifier::Alt, KeyModifier::Shift] {
            for key in [LogicalKey::ArrowDown, LogicalKey::Enter, LogicalKey::Escape] {
                let modified = LogicalKeystroke::try_new(key.clone(), vec![modifier.clone()])
                    .expect("modified keystroke");
                assert_eq!(
                    normalize_menu_keystroke(&modified),
                    None,
                    "{modifier:?}+{key:?}"
                );
                let mut adapter = opened();
                let before = adapter.clone();
                assert!(adapter.handle_keystroke(&modified).is_none());
                assert_eq!(adapter, before);
            }
        }
    }

    #[test]
    fn keystrokes_and_events_apply_exactly_what_the_shared_reducer_applies() {
        let mut adapter = adapter();
        let mut direct = MenuModel::try_new(catalog(1), MenuPolicy::default()).expect("fixture");
        let trigger = Some(FocusTargetId::new("trigger"));

        let through_adapter = adapter.open(trigger.clone());
        let through_reducer = update_menu(&direct, MenuMessage::Open { trigger });
        direct = through_reducer.model.clone();
        assert_eq!(through_adapter, through_reducer);

        let keys = [
            (LogicalKey::ArrowDown, MenuMessage::Next),
            (LogicalKey::ArrowDown, MenuMessage::Next), // skips the separator
            (LogicalKey::ArrowRight, MenuMessage::EnterSubmenu),
            (LogicalKey::ArrowDown, MenuMessage::Next), // skips the disabled child
            (LogicalKey::ArrowLeft, MenuMessage::LeaveSubmenu),
            (LogicalKey::End, MenuMessage::Last),
            (LogicalKey::Home, MenuMessage::First),
            (LogicalKey::Enter, MenuMessage::Activate),
        ];
        for (key, message) in keys {
            let through_adapter = adapter.handle_keystroke(&stroke(key.clone()));
            let through_reducer = update_menu(&direct, message);
            direct = through_reducer.model.clone();
            assert_eq!(through_adapter, Some(through_reducer), "{key:?}");
            assert_eq!(adapter.model(), &direct, "{key:?}");
        }

        // The default policy dismissed the menu on activation, so reopen for the events.
        let _ = adapter.open(None);
        direct = update_menu(&direct, MenuMessage::Open { trigger: None }).model;
        let events = [
            (
                IcedMenuEvent::ItemPressed(id("share")),
                vec![
                    MenuMessage::PointerFocus(id("share")),
                    MenuMessage::Activate,
                ],
            ),
            (IcedMenuEvent::BackPressed, vec![MenuMessage::LeaveSubmenu]),
            (IcedMenuEvent::Backdrop, vec![MenuMessage::Backdrop]),
        ];
        for (event, messages) in events {
            let through_adapter = adapter.handle_event(event.clone());
            let mut last = None;
            for message in messages {
                let transition = update_menu(&direct, message);
                direct = transition.model.clone();
                last = Some(transition);
            }
            let through_reducer = last.expect("each event maps to at least one message");
            assert_eq!(through_adapter, through_reducer, "{event:?}");
            assert_eq!(adapter.model(), &direct, "{event:?}");
        }
    }

    #[test]
    fn an_item_press_proposes_the_action_with_its_generation_and_dismisses_by_policy() {
        let mut adapter = opened();
        let pressed = adapter.handle_event(IcedMenuEvent::ItemPressed(id("quit")));
        assert_eq!(pressed.disposition, OverlayDisposition::Accepted);
        assert_eq!(
            activations(&pressed),
            vec![&OverlayIntent::MenuActivation {
                generation: OverlayGeneration::new(1),
                item: id("quit"),
                action: MenuActionId::new("file.quit"),
            }]
        );
        assert!(
            pressed
                .intents
                .contains(&OverlayIntent::Dismissed(DismissalReason::Activation))
        );
        assert!(
            pressed
                .intents
                .contains(&OverlayIntent::FocusReturn(FocusTargetId::new("trigger"))),
            "the caller is told where focus returns: {pressed:?}"
        );
        assert!(!adapter.model().is_open());
    }

    #[test]
    fn a_submenu_press_enters_it_and_the_back_row_returns() {
        let mut adapter = opened();
        let entered = adapter.handle_event(IcedMenuEvent::ItemPressed(id("share")));
        assert_eq!(entered.disposition, OverlayDisposition::Accepted);
        assert!(
            activations(&entered).is_empty(),
            "entering a submenu activates nothing"
        );
        assert_eq!(adapter.model().open_path(), [id("share")]);
        let level = adapter
            .projection()
            .items
            .iter()
            .map(|item| item.id.as_str().to_string())
            .collect::<Vec<_>>();
        assert_eq!(level, ["mail", "copy"]);

        let back = adapter.handle_event(IcedMenuEvent::BackPressed);
        assert_eq!(back.disposition, OverlayDisposition::Accepted);
        assert!(adapter.model().open_path().is_empty());
        assert_eq!(adapter.model().focused(), Some(&id("share")));
    }

    #[test]
    fn a_press_on_an_ineligible_item_is_rejected_and_never_activates_the_focused_one() {
        let mut adapter = opened();
        assert_eq!(adapter.model().focused(), Some(&id("open")));
        let before = adapter.clone();
        // `disabled` and `rule` are ineligible, `mail` belongs to a level not shown, `ghost` is absent.
        for target in ["disabled", "rule", "mail", "ghost"] {
            let outcome = adapter.handle_event(IcedMenuEvent::ItemPressed(id(target)));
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
    fn a_press_built_for_the_root_level_is_stale_once_a_submenu_is_open() {
        let mut adapter = opened();
        let stale = IcedMenuEvent::ItemPressed(id("quit"));
        let _ = adapter.handle_event(IcedMenuEvent::ItemPressed(id("share")));
        let inside = adapter.clone();
        let outcome = adapter.handle_event(stale);
        assert_eq!(outcome.disposition, OverlayDisposition::Rejected);
        assert!(activations(&outcome).is_empty());
        assert_eq!(adapter, inside);
    }

    #[test]
    fn a_closed_menu_draws_and_publishes_nothing_and_rejects_every_event() {
        let mut surface = surface();
        let closed = adapter();
        assert!(!has_any_ink(&closed), "a closed menu draws nothing");
        assert!(press_at(&mut surface, &closed, Point::new(10.0, 10.0)).is_empty());

        let mut adapter = closed;
        let before = adapter.clone();
        let outcome = adapter.handle_event(IcedMenuEvent::ItemPressed(id("open")));
        assert_eq!(outcome.disposition, OverlayDisposition::Rejected);
        assert_eq!(outcome.diagnostics, [OverlayDiagnostic::Closed]);
        assert_eq!(adapter, before);
    }

    #[test]
    fn every_enabled_item_is_reachable_and_nothing_else_publishes() {
        let adapter = opened();
        let mut surface = surface();
        let projection = adapter.projection();
        let (mut enabled, mut inert) = (0, 0);
        for (index, part) in projection.items.iter().enumerate() {
            let is_inert = part.role == MenuSemanticRole::Separator || !part.enabled;
            if is_inert {
                inert += 1;
            } else {
                enabled += 1;
            }
            for point in row_points(&adapter, index) {
                let published = press_at(&mut surface, &adapter, point);
                if is_inert {
                    assert!(
                        published.is_empty(),
                        "inert {} at {point:?}",
                        part.id.as_str()
                    );
                } else {
                    assert_eq!(
                        published,
                        vec![IcedMenuEvent::ItemPressed(part.id.clone())],
                        "{} at {point:?}",
                        part.id.as_str()
                    );
                }
            }
        }
        assert_eq!(
            (enabled, inert),
            (3, 2),
            "open, share, quit; the rule and `disabled`"
        );
        let beside = Point::new(MENU_WIDTH + 2.0, row_point(&adapter, 0).y);
        assert!(
            press_at(&mut surface, &adapter, beside).is_empty(),
            "the menu is exactly as wide as it is drawn"
        );
    }

    #[test]
    fn the_back_row_appears_only_inside_a_submenu_and_publishes_back() {
        let mut adapter = opened();
        let mut surface = surface();
        assert!(row_centers(&adapter).iter().all(|(_, role)| role.is_some()));
        let _ = adapter.handle_event(IcedMenuEvent::ItemPressed(id("share")));
        let centers = row_centers(&adapter);
        assert_eq!(centers[0].1, None, "the first row is the back row");
        for point in row_points(&adapter, 0) {
            assert_eq!(
                press_at(&mut surface, &adapter, point),
                vec![IcedMenuEvent::BackPressed],
                "the back row at {point:?}"
            );
        }
        for point in row_points(&adapter, 1) {
            assert_eq!(
                press_at(&mut surface, &adapter, point),
                vec![IcedMenuEvent::ItemPressed(id("mail"))],
                "`mail` at {point:?}"
            );
        }
        for point in row_points(&adapter, 2) {
            assert!(
                press_at(&mut surface, &adapter, point).is_empty(),
                "the disabled child is inert at {point:?}"
            );
        }
        let back = region(&adapter, 0.0, row_top(&adapter, 0), MENU_WIDTH, ITEM_HEIGHT);
        assert!(!is_uniform(&back), "the back row draws its label");
    }

    #[test]
    fn an_explicit_dismissal_carries_its_reason_and_returns_focus_to_the_trigger() {
        for reason in [
            DismissalReason::Accept,
            DismissalReason::Cancel,
            DismissalReason::Backdrop,
            DismissalReason::CloseButton,
            DismissalReason::Activation,
        ] {
            let mut adapter = opened();
            let dismissed = adapter.dismiss(reason);
            assert!(
                dismissed
                    .intents
                    .contains(&OverlayIntent::Dismissed(reason)),
                "{reason:?}: {dismissed:?}"
            );
            assert!(
                dismissed
                    .intents
                    .contains(&OverlayIntent::FocusReturn(FocusTargetId::new("trigger"))),
                "{reason:?}: {dismissed:?}"
            );
            assert!(!adapter.model().is_open(), "{reason:?}");
        }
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
        let pressed = adapter.handle_event(IcedMenuEvent::ItemPressed(id("quit")));
        assert!(
            matches!(
                activations(&pressed)[0],
                OverlayIntent::MenuActivation { generation, .. } if *generation == OverlayGeneration::new(2)
            ),
            "{pressed:?}"
        );
    }

    #[test]
    fn malformed_catalogs_return_the_shared_diagnostic() {
        let mut duplicate = catalog(1);
        duplicate
            .items
            .push(item("open", None, 9, action("file.other"), true));
        assert_eq!(
            IcedMenuAdapter::new(duplicate, MenuPolicy::default()).expect_err("duplicate id"),
            OverlayDiagnostic::DuplicateIdentity
        );
        let mut orphan = catalog(1);
        orphan
            .items
            .push(item("lost", Some("ghost"), 1, action("file.lost"), true));
        assert_eq!(
            IcedMenuAdapter::new(orphan, MenuPolicy::default()).expect_err("missing parent"),
            OverlayDiagnostic::InvalidParent
        );
    }

    #[test]
    fn policy_decides_dismissal_and_the_adapter_only_forwards_input() {
        let keep_open = MenuPolicy {
            dismiss_on_activation: false,
            dismiss_on_escape: false,
            dismiss_on_backdrop: false,
        };
        let mut adapter = IcedMenuAdapter::new(catalog(1), keep_open).expect("fixture");
        assert_eq!(adapter.model().policy(), keep_open);
        let _ = adapter.open(None);
        let pressed = adapter.handle_event(IcedMenuEvent::ItemPressed(id("quit")));
        assert_eq!(activations(&pressed).len(), 1);
        assert!(
            adapter.model().is_open(),
            "activation does not dismiss under this policy"
        );
        assert_eq!(
            adapter
                .handle_keystroke(&stroke(LogicalKey::Escape))
                .map(|t| t.disposition),
            Some(OverlayDisposition::Ignored)
        );
        assert_eq!(
            adapter.handle_event(IcedMenuEvent::Backdrop).disposition,
            OverlayDisposition::Ignored
        );
        assert!(adapter.model().is_open());

        // The default policy dismisses on both.
        let mut default_policy = opened();
        let escaped = default_policy.handle_keystroke(&stroke(LogicalKey::Escape));
        assert_eq!(
            escaped.map(|t| t.disposition),
            Some(OverlayDisposition::Accepted)
        );
        assert!(!default_policy.model().is_open());
        let mut backdrop = opened();
        assert!(
            backdrop
                .handle_event(IcedMenuEvent::Backdrop)
                .intents
                .contains(&OverlayIntent::Dismissed(DismissalReason::Backdrop))
        );
    }

    #[test]
    fn the_view_is_deterministic_and_reflects_focus_and_the_open_level() {
        let mut adapter = opened();
        let base = render_hash(&adapter);
        assert!(has_any_ink(&adapter), "an open menu draws");
        assert_eq!(base, render_hash(&adapter), "rendering is deterministic");

        let _ = adapter.handle_keystroke(&stroke(LogicalKey::ArrowDown));
        assert_ne!(
            base,
            render_hash(&adapter),
            "the focus ring follows the focused item"
        );

        let before_level = render_hash(&adapter);
        let _ = adapter.handle_keystroke(&stroke(LogicalKey::ArrowRight));
        assert_ne!(
            before_level,
            render_hash(&adapter),
            "a submenu draws its own level"
        );
    }

    #[test]
    fn a_submenu_row_draws_its_mark_and_every_row_draws_its_label() {
        let adapter = opened();
        let mark_left = MENU_WIDTH - SUBMENU_MARK_WIDTH - TEXT_PADDING;
        let mark = |index: usize| {
            region(
                &adapter,
                mark_left,
                row_top(&adapter, index),
                SUBMENU_MARK_WIDTH,
                ITEM_HEIGHT,
            )
        };
        // Rows: 0 open, 1 rule, 2 share (a submenu), 3 disabled, 4 quit.
        assert!(!is_uniform(&mark(2)), "`share` draws the submenu mark");
        for plain in [3, 4] {
            assert!(is_uniform(&mark(plain)), "row {plain} has no submenu mark");
        }
        for labelled in [2, 3, 4] {
            let label = region(
                &adapter,
                0.0,
                row_top(&adapter, labelled),
                mark_left,
                ITEM_HEIGHT,
            );
            assert!(!is_uniform(&label), "row {labelled} draws its label");
        }
    }

    #[test]
    fn a_separator_draws_a_one_pixel_rule_inside_its_padding() {
        let adapter = opened();
        let capture = surface().render(adapter.view(&theme(), |event| event), &Theme::Light);
        let white = Some([u8::MAX; 4]);
        let x = MENU_WIDTH as u32 / 2;
        let line = (row_top(&adapter, 1) + SEPARATOR_PADDING) as u32;
        assert_ne!(capture.pixel(x, line), white, "the rule is ink");
        assert_eq!(
            capture.pixel(x, line - 1),
            white,
            "padding above the rule is empty"
        );
        assert_eq!(
            capture.pixel(x, line + 1),
            white,
            "padding below the rule is empty"
        );
    }

    #[test]
    fn a_disabled_item_draws_differently_from_an_enabled_one_in_its_own_row_only() {
        let disabled = opened();
        let mut enabled_catalog = catalog(1);
        enabled_catalog
            .items
            .iter_mut()
            .find(|part| part.id == id("disabled"))
            .expect("fixture item")
            .enabled = true;
        let mut enabled =
            IcedMenuAdapter::new(enabled_catalog, MenuPolicy::default()).expect("fixture");
        let _ = enabled.open(Some(FocusTargetId::new("trigger")));
        let row = |adapter: &IcedMenuAdapter, index: usize| {
            region(
                adapter,
                0.0,
                row_top(adapter, index),
                MENU_WIDTH,
                ITEM_HEIGHT,
            )
        };
        assert_ne!(
            row(&disabled, 3),
            row(&enabled, 3),
            "the disabled look differs from the enabled one"
        );
        for index in [0, 2, 4] {
            assert_eq!(
                row(&disabled, index),
                row(&enabled, index),
                "row {index} is untouched"
            );
        }
    }
}

#[cfg(test)]
mod target_size_tests {
    use super::*;

    #[test]
    fn menu_items_meet_the_wcag_minimum_target() {
        assert!(ITEM_HEIGHT >= 24.0, "item height {ITEM_HEIGHT}");
        assert!(
            SUBMENU_MARK_WIDTH >= 24.0,
            "submenu mark width {SUBMENU_MARK_WIDTH}"
        );
    }
}
