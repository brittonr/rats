//! Iced adapter for the shared headless tabs behavior.
//!
//! [`IcedTabsAdapter`] owns one accepted [`TabsState`]. Keyboard input arrives
//! as a shared [`LogicalKeystroke`] produced by [`crate::input::IcedInputAdapter`];
//! pointer input arrives as a stable [`TabId`] from the elements built by
//! [`IcedTabsAdapter::view`]. Selection stays caller-controlled: a transition
//! may propose a selection, and the caller commits it with
//! [`IcedTabsAdapter::commit_selection`]. Native events, geometry, and focus
//! execution never enter the shared state, and the adapter recomputes no shared
//! meaning: reduction, projection, and semantics all come from Ratcore.

use iced::widget::{Column, Row, button, text};
use iced::{Element, Theme};
use ratcore::action_registry::{LogicalKey, LogicalKeystroke};
use ratcore::headless_components::{
    TabId, TabsActivationPolicy, TabsAdapterReceipt, TabsCatalog, TabsDiagnostic, TabsMessage,
    TabsOrientation, TabsProjection, TabsState, TabsTransition, canonical_tabs_state, project_tabs,
    reduce_tabs, run_tabs_adapter_script,
};

use crate::look::{ControlLook, ControlState};
use crate::semantics::{IcedSemanticProjection, project_iced_semantics};
use crate::theme::IcedThemeProjection;

/// Pointer events produced by the elements of [`IcedTabsAdapter::view`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IcedTabsEvent {
    /// A visible, enabled trigger was activated with the primary button.
    Activate(TabId),
}

/// Iced-lifetime-owned adapter around accepted Ratcore tabs behavior.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IcedTabsAdapter {
    state: TabsState,
}

impl IcedTabsAdapter {
    /// Validates and constructs an adapter without storing native events or geometry.
    ///
    /// # Errors
    ///
    /// Returns shared catalog, selection, and focus diagnostics.
    pub fn new(
        catalog: TabsCatalog,
        selected: TabId,
        focused: TabId,
        orientation: TabsOrientation,
        activation: TabsActivationPolicy,
    ) -> Result<Self, Vec<TabsDiagnostic>> {
        TabsState::new(catalog, selected, focused, orientation, activation)
            .map(|state| Self { state })
    }

    /// Returns the shared immutable projection consumed by the Iced view.
    #[must_use]
    pub fn projection(&self) -> TabsProjection {
        project_tabs(&self.state)
    }

    /// Returns the Iced projection of the shared semantic snapshot.
    ///
    /// It is shared data for the Iced keyboard path and tests, not native accessibility.
    #[must_use]
    pub fn semantics(&self) -> IcedSemanticProjection {
        project_iced_semantics(&self.projection().semantics)
    }

    /// Normalizes and applies one logical keystroke, leaving caller selection controlled.
    ///
    /// Returns `None` when the keystroke is not a tab-traversal key for the
    /// accepted orientation, so the caller can route it elsewhere.
    #[must_use]
    pub fn handle_keystroke(&mut self, stroke: &LogicalKeystroke) -> Option<TabsTransition> {
        let message = normalize_tab_keystroke(self.state.orientation(), stroke)?;
        Some(reduce_tabs(&mut self.state, message))
    }

    /// Applies one event produced by the elements of [`Self::view`].
    #[must_use]
    pub fn handle_event(&mut self, event: IcedTabsEvent) -> TabsTransition {
        match event {
            IcedTabsEvent::Activate(id) => self.handle_primary_pointer(id),
        }
    }

    /// Applies one primary pointer activation after the renderer hit-tested a trigger.
    #[must_use]
    pub fn handle_primary_pointer(&mut self, id: TabId) -> TabsTransition {
        reduce_tabs(&mut self.state, TabsMessage::PointerActivate(id))
    }

    /// Commits a selection after the caller accepts a typed proposal.
    #[must_use]
    pub fn commit_selection(&mut self, id: TabId) -> TabsTransition {
        reduce_tabs(&mut self.state, TabsMessage::CommitSelection(id))
    }

    /// Atomically replaces the shared catalog and applies deterministic repair.
    #[must_use]
    pub fn replace_catalog(&mut self, catalog: TabsCatalog) -> TabsTransition {
        reduce_tabs(&mut self.state, TabsMessage::ReplaceCatalog(catalog))
    }

    /// Builds the tab bar for the current projection: a row for horizontal tabs and a column
    /// for vertical ones, matching the arrow keys that traverse them.
    ///
    /// Hidden triggers are omitted and disabled triggers publish nothing. The
    /// panel content for the selected tab is caller-owned and not drawn here.
    pub fn view<'a, Message>(
        &self,
        theme: &IcedThemeProjection,
        on_event: impl Fn(IcedTabsEvent) -> Message,
    ) -> Element<'a, Message>
    where
        Message: Clone + 'a,
    {
        let projection = self.projection();
        let triggers: Vec<Element<'a, Message>> = projection
            .tabs
            .iter()
            .filter(|trigger| !trigger.is_hidden())
            .map(|trigger| {
                let look = ControlLook::new(
                    theme,
                    ControlState {
                        selected: trigger.is_selected(),
                        focused: trigger.is_focused(),
                        disabled: trigger.is_disabled(),
                        ..ControlState::default()
                    },
                );
                let message = (!trigger.is_disabled())
                    .then(|| on_event(IcedTabsEvent::Activate(trigger.id.clone())));
                button(text(trigger.label.clone()))
                    .padding(theme.padding)
                    .on_press_maybe(message)
                    .style(move |_: &Theme, status| look.style(status))
                    .into()
            })
            .collect();
        match self.state.orientation() {
            TabsOrientation::Horizontal => Row::with_children(triggers).spacing(theme.gap).into(),
            TabsOrientation::Vertical => Column::with_children(triggers).spacing(theme.gap).into(),
        }
    }
}

/// Maps a shared keystroke to a tabs message according to accepted orientation.
///
/// A keystroke carrying any modifier is never a traversal key: modified
/// strokes belong to shortcut routing, not roving focus.
#[must_use]
pub fn normalize_tab_keystroke(
    orientation: TabsOrientation,
    stroke: &LogicalKeystroke,
) -> Option<TabsMessage> {
    if !stroke.modifiers().is_empty() {
        return None;
    }
    match (orientation, stroke.key()) {
        (TabsOrientation::Horizontal, LogicalKey::ArrowLeft)
        | (TabsOrientation::Vertical, LogicalKey::ArrowUp) => Some(TabsMessage::MovePrevious),
        (TabsOrientation::Horizontal, LogicalKey::ArrowRight)
        | (TabsOrientation::Vertical, LogicalKey::ArrowDown) => Some(TabsMessage::MoveNext),
        (_, LogicalKey::Home) => Some(TabsMessage::MoveFirst),
        (_, LogicalKey::End) => Some(TabsMessage::MoveLast),
        (_, LogicalKey::Enter | LogicalKey::Space) => Some(TabsMessage::ActivateFocused),
        _ => None,
    }
}

/// Returns deterministic Iced adapter evidence for cross-renderer comparison.
///
/// Runs the same keyboard, pointer, and invalid-input script as the Subwayrat
/// and Meteorite adapters, so the rendered receipt is byte-identical to theirs.
///
/// # Errors
///
/// Returns shared fixture diagnostics if the canonical fixture drifts.
pub fn iced_tabs_adapter_receipt() -> Result<TabsAdapterReceipt, Vec<TabsDiagnostic>> {
    let mut state = canonical_tabs_state(TabsActivationPolicy::Automatic)?;
    let orientation = state.orientation();
    let mut messages = Vec::new();
    if let Ok(right) = LogicalKeystroke::try_new(LogicalKey::ArrowRight, Vec::new())
        && let Some(message) = normalize_tab_keystroke(orientation, &right)
    {
        messages.push(message);
    }
    messages.push(TabsMessage::PointerActivate(TabId::new("tab.history")));
    messages.push(TabsMessage::PointerActivate(TabId::new("tab.missing")));
    Ok(run_tabs_adapter_script(&mut state, messages))
}

#[cfg(test)]
mod tests {
    use iced::{Color, Event, Point, Size, mouse};
    use ratcore::headless_components::{
        TabDescriptor, TabPanelDescriptor, TabPanelId, TabSlotId, TabsDiagnosticCode,
        TabsTransitionEvent, TabsTransitionKind,
    };

    use super::*;
    use crate::headless::HeadlessSurface;
    use crate::theme::built_in_iced_themes;

    const CHECKED_RECEIPT: &str =
        include_str!("../../../../docs/generated/headless/tabs-adapter-receipt.txt");
    const BAR_WIDTH: u32 = 480;
    const BAR_HEIGHT: u32 = 48;
    const COLUMN_SURFACE: u32 = 240;

    fn stroke(key: LogicalKey) -> LogicalKeystroke {
        LogicalKeystroke::try_new(key, Vec::new()).expect("unmodified keystroke")
    }

    fn adapter() -> IcedTabsAdapter {
        IcedTabsAdapter {
            state: canonical_tabs_state(TabsActivationPolicy::Automatic).expect("fixture state"),
        }
    }

    fn theme() -> IcedThemeProjection {
        built_in_iced_themes().expect("built-in themes")[0].clone()
    }

    fn catalog(disabled: &str, hidden: &str) -> TabsCatalog {
        let rows = ["overview", "details", "history"];
        TabsCatalog {
            tabs: rows
                .iter()
                .map(|name| TabDescriptor {
                    id: TabId::new(format!("tab.{name}")),
                    panel_id: TabPanelId::new(format!("panel.{name}")),
                    label: name.to_string(),
                    is_disabled: *name == disabled,
                    is_hidden: *name == hidden,
                })
                .collect(),
            panels: rows
                .iter()
                .map(|name| TabPanelDescriptor {
                    id: TabPanelId::new(format!("panel.{name}")),
                    slot_id: TabSlotId::new(format!("slot.{name}")),
                })
                .collect(),
        }
    }

    /// Presses the left button at each x across the bar and returns the distinct
    /// ids the view publishes, in first-seen order.
    fn reachable_by_pointer(adapter: &IcedTabsAdapter) -> Vec<TabId> {
        let theme = theme();
        let mut surface = HeadlessSurface::new(BAR_WIDTH, BAR_HEIGHT, Color::WHITE).unwrap();
        let press = [
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)),
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)),
        ];
        let mut seen: Vec<TabId> = Vec::new();
        for x in (0..BAR_WIDTH).step_by(4) {
            let cursor = mouse::Cursor::Available(Point::new(x as f32, theme.padding + 2.0));
            for message in surface.dispatch(adapter.view(&theme, |event| event), &press, cursor) {
                let IcedTabsEvent::Activate(id) = message;
                if !seen.contains(&id) {
                    seen.push(id);
                }
            }
        }
        seen
    }

    /// Presses the left button at each of `points` on a square surface big enough for a column
    /// of tabs and returns the distinct ids the view publishes, in first-seen order.
    fn reachable_at(adapter: &IcedTabsAdapter, points: impl Iterator<Item = Point>) -> Vec<TabId> {
        let theme = theme();
        let mut surface =
            HeadlessSurface::new(COLUMN_SURFACE, COLUMN_SURFACE, Color::WHITE).unwrap();
        let press = [
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)),
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)),
        ];
        let mut seen: Vec<TabId> = Vec::new();
        for point in points {
            let cursor = mouse::Cursor::Available(point);
            for message in surface.dispatch(adapter.view(&theme, |event| event), &press, cursor) {
                let IcedTabsEvent::Activate(id) = message;
                if !seen.contains(&id) {
                    seen.push(id);
                }
            }
        }
        seen
    }

    #[test]
    fn a_vertical_tab_list_is_laid_out_as_a_column() {
        let vertical = IcedTabsAdapter::new(
            catalog("", ""),
            TabId::new("tab.overview"),
            TabId::new("tab.overview"),
            TabsOrientation::Vertical,
            TabsActivationPolicy::Automatic,
        )
        .expect("vertical fixture");
        let inset = theme().padding + 2.0;
        let steps = || (0..COLUMN_SURFACE).step_by(4).map(|at| at as f32);

        // ArrowDown moves focus to the next tab, so the next tab must be below, not to the right.
        assert_eq!(
            reachable_at(&vertical, steps().map(|y| Point::new(inset, y))),
            [
                TabId::new("tab.overview"),
                TabId::new("tab.details"),
                TabId::new("tab.history")
            ]
        );
        assert_eq!(
            reachable_at(&vertical, steps().map(|x| Point::new(x, inset))),
            [TabId::new("tab.overview")],
            "a column has one tab per row"
        );
    }

    #[test]
    fn replacing_the_catalog_applies_the_shared_repair_and_redraws() {
        let mut adapter = adapter();
        let mut direct = canonical_tabs_state(TabsActivationPolicy::Automatic).expect("fixture");
        let initially_selected = adapter.state.selected().clone();
        assert!(reachable_by_pointer(&adapter).contains(&TabId::new("tab.details")));

        // Hiding a tab redraws without its trigger and matches the shared reducer exactly.
        let hidden = catalog("", "details");
        let through_adapter = adapter.replace_catalog(hidden.clone());
        let through_reducer = reduce_tabs(&mut direct, TabsMessage::ReplaceCatalog(hidden));
        assert_eq!(through_adapter, through_reducer);
        assert_eq!(adapter.state, direct);
        assert!(!reachable_by_pointer(&adapter).contains(&TabId::new("tab.details")));

        // Removing the selected tab and its panel repairs selection exactly as the shared
        // reducer repairs it. Removing the tab alone would leave an orphan panel, which the
        // shared catalog validation rejects.
        let mut without_selected = catalog("", "");
        let removed_panel = without_selected
            .tabs
            .iter()
            .find(|tab| tab.id == initially_selected)
            .expect("the selected tab is in the fixture")
            .panel_id
            .clone();
        without_selected
            .tabs
            .retain(|tab| tab.id != initially_selected);
        without_selected
            .panels
            .retain(|panel| panel.id != removed_panel);
        let through_adapter = adapter.replace_catalog(without_selected.clone());
        let through_reducer =
            reduce_tabs(&mut direct, TabsMessage::ReplaceCatalog(without_selected));
        assert_eq!(through_adapter, through_reducer);
        assert_eq!(
            through_adapter.kind,
            TabsTransitionKind::Accepted,
            "{through_adapter:?}"
        );
        assert_eq!(adapter.state, direct);
        assert_ne!(adapter.state.selected(), &initially_selected);
        assert!(!reachable_by_pointer(&adapter).contains(&initially_selected));

        // An identical catalog is ignored and draws the same bar.
        let settled = adapter.state.clone();
        let identical = adapter.replace_catalog(adapter.state.catalog().clone());
        assert_eq!(identical.kind, TabsTransitionKind::Ignored);
        assert_eq!(adapter.state, settled);
    }

    #[test]
    fn horizontal_and_vertical_keystrokes_normalize_without_native_objects() {
        use TabsOrientation::{Horizontal, Vertical};
        let cases = [
            (
                Horizontal,
                LogicalKey::ArrowRight,
                Some(TabsMessage::MoveNext),
            ),
            (
                Horizontal,
                LogicalKey::ArrowLeft,
                Some(TabsMessage::MovePrevious),
            ),
            (Vertical, LogicalKey::ArrowDown, Some(TabsMessage::MoveNext)),
            (
                Vertical,
                LogicalKey::ArrowUp,
                Some(TabsMessage::MovePrevious),
            ),
            (Horizontal, LogicalKey::ArrowDown, None),
            (Vertical, LogicalKey::ArrowRight, None),
            (Horizontal, LogicalKey::Home, Some(TabsMessage::MoveFirst)),
            (Vertical, LogicalKey::End, Some(TabsMessage::MoveLast)),
            (
                Horizontal,
                LogicalKey::Enter,
                Some(TabsMessage::ActivateFocused),
            ),
            (
                Vertical,
                LogicalKey::Space,
                Some(TabsMessage::ActivateFocused),
            ),
            (Horizontal, LogicalKey::Escape, None),
            (Horizontal, LogicalKey::Character('a'), None),
        ];
        for (orientation, key, expected) in cases {
            assert_eq!(
                normalize_tab_keystroke(orientation, &stroke(key.clone())),
                expected,
                "{orientation:?} {key:?}"
            );
        }
    }

    #[test]
    fn modified_keystrokes_are_not_traversal_keys() {
        use ratcore::action_registry::KeyModifier;
        for modifier in [
            KeyModifier::Control,
            KeyModifier::Alt,
            KeyModifier::Shift,
            KeyModifier::Meta,
        ] {
            let modified =
                LogicalKeystroke::try_new(LogicalKey::ArrowRight, vec![modifier.clone()])
                    .expect("modified keystroke");
            assert_eq!(
                normalize_tab_keystroke(TabsOrientation::Horizontal, &modified),
                None,
                "{modifier:?}"
            );
        }
    }

    #[test]
    fn adapter_keeps_focus_before_caller_controlled_selection() {
        let mut adapter = adapter();
        let transition = adapter
            .handle_keystroke(&stroke(LogicalKey::ArrowRight))
            .expect("horizontal arrow is supported");

        assert!(adapter.projection().tabs[1].is_focused());
        assert!(adapter.projection().tabs[0].is_selected());
        assert!(matches!(
            transition.events.as_slice(),
            [
                TabsTransitionEvent::FocusChanged(_),
                TabsTransitionEvent::SelectionProposed(_)
            ]
        ));

        let committed = adapter.commit_selection(TabId::new("tab.details"));
        assert!(matches!(
            committed.events.as_slice(),
            [TabsTransitionEvent::SelectionCommitted(_)]
        ));
        assert!(adapter.projection().tabs[1].is_selected());
    }

    #[test]
    fn unrelated_keystrokes_are_returned_to_the_caller_and_change_nothing() {
        let mut adapter = adapter();
        let before = adapter.clone();

        assert!(
            adapter
                .handle_keystroke(&stroke(LogicalKey::Escape))
                .is_none()
        );
        assert_eq!(adapter, before);
    }

    #[test]
    fn stale_or_unknown_pointer_targets_return_the_shared_diagnostic_and_preserve_state() {
        let mut adapter = adapter();
        let before = adapter.clone();

        let transition = adapter.handle_primary_pointer(TabId::new("tab.missing"));

        assert_eq!(transition.diagnostics.len(), 1);
        assert_eq!(
            transition.diagnostics[0].code,
            TabsDiagnosticCode::UnknownTarget
        );
        assert_eq!(adapter, before);
    }

    #[test]
    fn the_iced_receipt_is_byte_identical_to_the_checked_adapter_receipt() {
        let receipt = iced_tabs_adapter_receipt().expect("iced receipt");

        assert_eq!(receipt.render(), CHECKED_RECEIPT);
        assert_eq!(receipt.selected.as_str(), "tab.history");
        assert_eq!(
            receipt,
            iced_tabs_adapter_receipt().expect("second receipt")
        );
    }

    #[test]
    fn the_receipt_semantic_identity_matches_the_adapter_projection() {
        let mut adapter = adapter();
        let _ = adapter.handle_keystroke(&stroke(LogicalKey::ArrowRight));
        let _ = adapter.commit_selection(TabId::new("tab.details"));
        let _ = adapter.handle_primary_pointer(TabId::new("tab.history"));
        let _ = adapter.commit_selection(TabId::new("tab.history"));

        assert_eq!(
            ratcore::focus::semantic_snapshot_hash(&adapter.projection().semantics),
            iced_tabs_adapter_receipt()
                .expect("receipt")
                .semantic_identity
        );
    }

    #[test]
    fn every_visible_enabled_trigger_is_reachable_by_pointer() {
        let full = reachable_by_pointer(&adapter());

        assert_eq!(
            full,
            ["tab.overview", "tab.details", "tab.history"].map(TabId::new)
        );
    }

    #[test]
    fn disabled_triggers_publish_nothing_and_hidden_triggers_are_absent() {
        let adapter = IcedTabsAdapter::new(
            catalog("details", "history"),
            TabId::new("tab.overview"),
            TabId::new("tab.overview"),
            TabsOrientation::Horizontal,
            TabsActivationPolicy::Automatic,
        )
        .expect("catalog with disabled and hidden tabs");

        assert_eq!(reachable_by_pointer(&adapter), [TabId::new("tab.overview")]);
    }

    #[test]
    fn the_view_is_deterministic_and_reflects_selection_and_focus() {
        let theme = theme();
        let render = |adapter: &IcedTabsAdapter| {
            HeadlessSurface::new(
                BAR_WIDTH,
                BAR_HEIGHT,
                theme.color("background").unwrap_or_default(),
            )
            .unwrap()
            .render(adapter.view(&theme, |event| event), &Theme::Light)
        };
        let mut adapter = adapter();
        let initial = render(&adapter);
        assert_eq!(initial, render(&adapter));

        let _ = adapter.handle_keystroke(&stroke(LogicalKey::ArrowRight));
        let focus_moved = render(&adapter);
        assert_ne!(
            initial.blake3(),
            focus_moved.blake3(),
            "focus must be visible"
        );

        let _ = adapter.commit_selection(TabId::new("tab.details"));
        assert_ne!(
            focus_moved.blake3(),
            render(&adapter).blake3(),
            "selection must be visible"
        );
        assert_eq!(
            Size::new(initial.width(), initial.height()),
            Size::new(BAR_WIDTH, BAR_HEIGHT)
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
            let _ = adapter.handle_keystroke(&stroke(LogicalKey::ArrowRight));
        }
    }
}
