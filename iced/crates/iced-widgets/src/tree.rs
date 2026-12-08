//! Iced adapter for the shared headless tree interaction behavior.
//!
//! [`IcedTreeAdapter`] owns one accepted [`TreeInteractionState`]. Keyboard
//! input arrives as a shared [`LogicalKeystroke`]; pointer input arrives as
//! typed [`IcedTreeEvent`] values published by the elements of
//! [`IcedTreeAdapter::view`]. A pressed row only *proposes* its selection: the
//! caller validates it, and the tree itself keeps only the active identity and
//! the expansion facts.
//!
//! Every pointer event carries the catalog generation observed when the view
//! was built, so a press delivered after the caller replaced the catalog is
//! rejected by the shared reducer instead of acting on a stale row. A pointer
//! press applies a focus message first and the action second, and a rejected
//! focus is returned instead of acting, so a press on a disabled, hidden, or
//! removed node can never propose whichever node happened to be active.
//! Native events, geometry, and focus execution never enter the shared state,
//! and the adapter recomputes no shared meaning: traversal, expansion,
//! eligibility, repair, and diagnostics all come from Ratcore.

use std::collections::BTreeSet;

use iced::alignment::Vertical;
use iced::widget::{button, column, row, space, text};
use iced::{Element, Length, Point, Theme};
use ratcore::action_registry::{LogicalKey, LogicalKeystroke};
use ratcore::headless_components::{
    CoreTenFamily, TreeCatalog, TreeDiagnostic, TreeIntent, TreeInteractionState, TreeMessage,
    TreeNode, TreeNodeId, TreePolicy, TreeProjection, TreeTransition, TreeTransitionKind,
    project_tree, reduce_tree,
};

use crate::look::{ControlLook, ControlState};
use crate::mounted_family::{
    MountedFamilyIcedResult, MountedIcedRun, closed_facts, finish_receipt,
};
use crate::semantics::{IcedSemanticProjection, project_iced_semantics};
use crate::theme::IcedThemeProjection;

const ROW_HEIGHT: f32 = 28.0;
const INDENT_WIDTH: f32 = 20.0;
const DISCLOSURE_WIDTH: f32 = 24.0;
const VIEW_WIDTH: f32 = 320.0;
const LABEL_PADDING: f32 = 6.0;
/// Room a label keeps at any depth; ratcore admits depth 64, so the indent must saturate.
const MIN_LABEL_WIDTH: f32 = 60.0;
/// Deepest indent that still leaves the disclosure slot and `MIN_LABEL_WIDTH` for the label.
const MAX_INDENT_WIDTH: f32 = VIEW_WIDTH - DISCLOSURE_WIDTH - MIN_LABEL_WIDTH;

/// Pointer events produced by the elements of [`IcedTreeAdapter::view`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IcedTreeEvent {
    /// A visible, enabled row label was pressed with the primary button.
    RowPressed {
        /// The pressed node.
        id: TreeNodeId,
        /// The accepted catalog generation observed when the view was built.
        catalog_generation: u64,
    },
    /// A visible, enabled branch disclosure control was pressed.
    DisclosurePressed {
        /// The branch whose expansion was requested.
        id: TreeNodeId,
        /// The accepted catalog generation observed when the view was built.
        catalog_generation: u64,
    },
}

/// What a key means depends on whether the active row is a leaf or a branch.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TreeBranchState {
    /// The active row has no children, or no row is active.
    Leaf,
    /// The active row has children that are not visible.
    Collapsed,
    /// The active row has children that are visible.
    Expanded,
}

/// Iced-lifetime-owned adapter around accepted Ratcore tree behavior.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IcedTreeAdapter {
    state: TreeInteractionState,
}

impl IcedTreeAdapter {
    /// Validates and constructs an adapter without storing native events or geometry.
    ///
    /// # Errors
    ///
    /// Returns the shared diagnostic for an unknown or leaf expanded identity.
    pub fn new(
        catalog: TreeCatalog,
        expanded: BTreeSet<TreeNodeId>,
        policy: TreePolicy,
    ) -> Result<Self, TreeDiagnostic> {
        TreeInteractionState::new(catalog, expanded, policy).map(|state| Self { state })
    }

    /// Returns the accepted shared state.
    #[must_use]
    pub const fn state(&self) -> &TreeInteractionState {
        &self.state
    }

    /// Returns the shared immutable projection consumed by the Iced view.
    #[must_use]
    pub fn projection(&self) -> TreeProjection {
        project_tree(&self.state)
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
    /// Left and Right depend on the active row, so the adapter classifies it
    /// from the shared projection first. Returns `None` when the keystroke is
    /// not a tree key, so the caller can route it elsewhere.
    #[must_use]
    pub fn handle_keystroke(&mut self, stroke: &LogicalKeystroke) -> Option<TreeTransition> {
        let message = normalize_tree_keystroke(stroke, self.active_branch_state())?;
        Some(reduce_tree(&mut self.state, message))
    }

    fn active_branch_state(&self) -> TreeBranchState {
        self.projection()
            .rows
            .iter()
            .find(|row| row.is_active)
            .map_or(TreeBranchState::Leaf, |row| {
                if !row.has_children {
                    TreeBranchState::Leaf
                } else if row.is_expanded {
                    TreeBranchState::Expanded
                } else {
                    TreeBranchState::Collapsed
                }
            })
    }

    /// Applies one event produced by the elements of [`Self::view`].
    ///
    /// The returned transition is the action's, or the rejected focus when the
    /// press targeted a stale, disabled, hidden, or unknown node.
    #[must_use]
    pub fn handle_event(&mut self, event: IcedTreeEvent) -> TreeTransition {
        match event {
            IcedTreeEvent::RowPressed {
                id,
                catalog_generation,
            } => self.focus_then(id, catalog_generation, TreeMessage::Activate),
            IcedTreeEvent::DisclosurePressed {
                id,
                catalog_generation,
            } => self.focus_then(id, catalog_generation, TreeMessage::Toggle),
        }
    }

    fn focus_then(
        &mut self,
        id: TreeNodeId,
        catalog_generation: u64,
        action: TreeMessage,
    ) -> TreeTransition {
        let focus = reduce_tree(
            &mut self.state,
            TreeMessage::FocusNode {
                id,
                catalog_generation,
            },
        );
        if focus.kind == TreeTransitionKind::Rejected {
            focus
        } else {
            reduce_tree(&mut self.state, action)
        }
    }

    /// Atomically replaces the catalog and expansion facts, then applies the shared repair.
    #[must_use]
    pub fn replace_catalog(
        &mut self,
        catalog: TreeCatalog,
        expanded: BTreeSet<TreeNodeId>,
    ) -> TreeTransition {
        reduce_tree(
            &mut self.state,
            TreeMessage::ReplaceCatalog { catalog, expanded },
        )
    }

    /// Replaces the expansion facts for the catalog generation the caller observed.
    #[must_use]
    pub fn replace_expanded(
        &mut self,
        expanded: BTreeSet<TreeNodeId>,
        catalog_generation: u64,
    ) -> TreeTransition {
        reduce_tree(
            &mut self.state,
            TreeMessage::ReplaceExpanded {
                expanded,
                catalog_generation,
            },
        )
    }

    /// Replaces the interaction policy.
    #[must_use]
    pub fn replace_policy(&mut self, policy: TreePolicy) -> TreeTransition {
        reduce_tree(&mut self.state, TreeMessage::ReplacePolicy(policy))
    }

    /// Builds the visible rows for the current projection.
    ///
    /// Each row indents by its depth, shows a disclosure control only for a
    /// branch, and publishes presses only while it is enabled. Layout is fixed
    /// so each projected row has one predictable cell.
    pub fn view<'a, Message>(
        &self,
        theme: &IcedThemeProjection,
        on_event: impl Fn(IcedTreeEvent) -> Message,
    ) -> Element<'a, Message>
    where
        Message: Clone + 'a,
    {
        let projection = self.projection();
        // The press events are checked against the *catalog* generation. The behaviour
        // generation (`state.generation()`) advances with every accepted transition, so
        // publishing it made every press after the first accepted change stale.
        let catalog_generation = self.state.catalog().generation();
        let mut rows: Vec<Element<'a, Message>> = Vec::with_capacity(projection.rows.len());
        for part in &projection.rows {
            let look = ControlLook::new(
                theme,
                ControlState {
                    focused: part.is_active,
                    disabled: part.is_disabled,
                    ..ControlState::default()
                },
            );
            let indent = row_indent(part.depth);
            let disclosure: Element<'a, Message> = if part.has_children {
                let symbol = if part.is_expanded { "v" } else { ">" };
                button(text(symbol).center())
                    .width(DISCLOSURE_WIDTH)
                    .height(ROW_HEIGHT)
                    .padding(0)
                    .on_press_maybe((!part.is_disabled).then(|| {
                        on_event(IcedTreeEvent::DisclosurePressed {
                            id: part.id.clone(),
                            catalog_generation,
                        })
                    }))
                    .style(move |_: &Theme, status| look.style(status))
                    .into()
            } else {
                space().width(DISCLOSURE_WIDTH).height(ROW_HEIGHT).into()
            };
            let label = button(
                text(part.label.clone())
                    .width(Length::Fill)
                    .height(Length::Fill)
                    .align_y(Vertical::Center),
            )
            .width(Length::Fill)
            .height(ROW_HEIGHT)
            .padding([0.0, LABEL_PADDING])
            .on_press_maybe((!part.is_disabled).then(|| {
                on_event(IcedTreeEvent::RowPressed {
                    id: part.id.clone(),
                    catalog_generation,
                })
            }))
            .style(move |_: &Theme, status| look.style(status));
            rows.push(row![space().width(indent).height(ROW_HEIGHT), disclosure, label].into());
        }
        column(rows).width(VIEW_WIDTH).into()
    }
}

/// Left indent of a row, saturated so every depth keeps a label that can be pressed.
fn row_indent(depth: usize) -> f32 {
    let indent = f32::from(u16::try_from(depth).unwrap_or(u16::MAX)) * INDENT_WIDTH;
    indent.min(MAX_INDENT_WIDTH)
}

/// Maps a shared keystroke to a tree message for the active row's branch state.
///
/// A keystroke carrying any modifier is never a tree key: modified strokes
/// belong to shortcut routing. Right on a leaf is not consumed, so the caller
/// can route it elsewhere.
#[must_use]
pub fn normalize_tree_keystroke(
    stroke: &LogicalKeystroke,
    branch: TreeBranchState,
) -> Option<TreeMessage> {
    if !stroke.modifiers().is_empty() {
        return None;
    }
    match (stroke.key(), branch) {
        (LogicalKey::ArrowDown, _) => Some(TreeMessage::Next),
        (LogicalKey::ArrowUp, _) => Some(TreeMessage::Previous),
        (LogicalKey::Home, _) => Some(TreeMessage::First),
        (LogicalKey::End, _) => Some(TreeMessage::Last),
        (LogicalKey::ArrowRight, TreeBranchState::Expanded) => Some(TreeMessage::FirstChild),
        (LogicalKey::ArrowRight, TreeBranchState::Collapsed) => Some(TreeMessage::Expand),
        (LogicalKey::ArrowRight, TreeBranchState::Leaf) => None,
        (LogicalKey::ArrowLeft, TreeBranchState::Expanded) => Some(TreeMessage::Collapse),
        (LogicalKey::ArrowLeft, TreeBranchState::Collapsed | TreeBranchState::Leaf) => {
            Some(TreeMessage::Parent)
        }
        (LogicalKey::Enter, _) => Some(TreeMessage::Activate),
        (LogicalKey::Escape, _) => Some(TreeMessage::Cancel),
        (LogicalKey::Space, _) => Some(TreeMessage::Toggle),
        (LogicalKey::Character(value), _) => Some(TreeMessage::Typeahead(*value)),
        _ => None,
    }
}

/// Runs the mounted Tree scenario on the offscreen tiny-skia surface.
///
/// The scenario expands a root and a child through drawn disclosure controls,
/// moves with a keyboard key, presses a leaf row to propose selection, and then
/// asks a leaf to expand. The leaf expansion is not consumed and must leave the
/// accepted frame byte-identical.
///
/// # Errors
///
/// Returns a bounded failure code when the fixture, paint, input, refusal, or
/// receipt admission does not hold.
pub fn iced_mounted_tree_receipt() -> MountedFamilyIcedResult {
    const FAMILY: CoreTenFamily = CoreTenFamily::Tree;
    const RECEIPT_HEIGHT: u32 = 224;
    let facts = closed_facts(FAMILY)?;
    let mut adapter = IcedTreeAdapter::new(
        catalog_for_receipt(),
        BTreeSet::new(),
        TreePolicy::default(),
    )
    .map_err(|_| "catalog-rejected")?;
    let mut run = MountedIcedRun::new(VIEW_WIDTH as u32, RECEIPT_HEIGHT)?;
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

    let docs_point = tree_point(&adapter, "docs", true).ok_or("docs-disclosure")?;
    let opened_root = run.press(adapter.view(&theme, |event| event), docs_point);
    let [
        IcedTreeEvent::DisclosurePressed {
            id,
            catalog_generation,
        },
    ] = opened_root.as_slice()
    else {
        return Err("disclosure-not-published");
    };
    if id.as_str() != "docs" {
        return Err("disclosure-wrong-target");
    }
    let root = adapter.handle_event(IcedTreeEvent::DisclosurePressed {
        id: id.clone(),
        catalog_generation: *catalog_generation,
    });
    if root.kind != TreeTransitionKind::Accepted
        || !adapter
            .state()
            .expanded()
            .contains(&TreeNodeId::new("docs"))
        || !has_row(&adapter.projection(), "guide")
    {
        return Err("root-expanded");
    }

    let api_point = tree_point(&adapter, "api", true).ok_or("api-disclosure")?;
    let opened_child = run.press(adapter.view(&theme, |event| event), api_point);
    let [
        IcedTreeEvent::DisclosurePressed {
            id,
            catalog_generation,
        },
    ] = opened_child.as_slice()
    else {
        return Err("disclosure-not-published");
    };
    if id.as_str() != "api" {
        return Err("disclosure-wrong-target");
    }
    let child = adapter.handle_event(IcedTreeEvent::DisclosurePressed {
        id: id.clone(),
        catalog_generation: *catalog_generation,
    });
    if child.kind != TreeTransitionKind::Accepted
        || !adapter.state().expanded().contains(&TreeNodeId::new("api"))
        || !has_row(&adapter.projection(), "core")
    {
        return Err("child-expanded");
    }

    let before_traversal = adapter.state().active().cloned();
    let moved = adapter
        .handle_keystroke(&tree_key(LogicalKey::ArrowDown))
        .ok_or("next-not-consumed")?;
    if moved.kind != TreeTransitionKind::Accepted
        || adapter.state().active() == before_traversal.as_ref()
    {
        return Err("traversal");
    }

    let core_point = tree_point(&adapter, "core", false).ok_or("core-row")?;
    let pressed = run.press(adapter.view(&theme, |event| event), core_point);
    let [
        IcedTreeEvent::RowPressed {
            id,
            catalog_generation,
        },
    ] = pressed.as_slice()
    else {
        return Err("row-not-published");
    };
    if id.as_str() != "core" {
        return Err("row-wrong-target");
    }
    let proposed = adapter.handle_event(IcedTreeEvent::RowPressed {
        id: id.clone(),
        catalog_generation: *catalog_generation,
    });
    if proposed.kind != TreeTransitionKind::Accepted
        || !proposed
            .intents
            .iter()
            .any(|intent| matches!(intent, TreeIntent::SelectionProposed(node) if node.as_str() == "core"))
    {
        return Err("selection-proposed");
    }

    let refusal_before_hash = run.hash(adapter.view(&theme, |event| event));
    if adapter
        .handle_keystroke(&tree_key(LogicalKey::ArrowRight))
        .is_some()
    {
        return Err("leaf-expand-refused");
    }
    let refusal_after_hash = run.hash(adapter.view(&theme, |event| event));
    if refusal_before_hash != refusal_after_hash {
        return Err("refusal-changed-state");
    }
    let accepted_hash = refusal_after_hash.clone();

    finish_receipt(
        FAMILY,
        facts,
        &paint_hash,
        &accepted_hash,
        &refusal_before_hash,
        &refusal_after_hash,
    )
}

/// Point inside one drawn row: its disclosure control or its label.
fn tree_point(adapter: &IcedTreeAdapter, id: &str, disclosure: bool) -> Option<Point> {
    let projection = adapter.projection();
    let index = projection
        .rows
        .iter()
        .position(|row| row.id.as_str() == id)?;
    let depth = projection.rows[index].depth;
    let x = if disclosure {
        row_indent(depth) + DISCLOSURE_WIDTH / 2.0
    } else {
        row_indent(depth) + DISCLOSURE_WIDTH + LABEL_PADDING * 2.0
    };
    Some(Point::new(x, index as f32 * ROW_HEIGHT + ROW_HEIGHT / 2.0))
}

fn has_row(projection: &TreeProjection, id: &str) -> bool {
    projection.rows.iter().any(|row| row.id.as_str() == id)
}

fn tree_key(key: LogicalKey) -> LogicalKeystroke {
    LogicalKeystroke::try_new(key, Vec::new()).expect("unmodified keystroke")
}

/// Tree fixture used by the mounted receipt; it mirrors the closed test catalog.
fn catalog_for_receipt() -> TreeCatalog {
    let node = |value: &str, parent: Option<&str>, disabled: bool| TreeNode {
        id: TreeNodeId::new(value),
        parent: parent.map(TreeNodeId::new),
        label: value.to_string(),
        is_disabled: disabled,
    };
    TreeCatalog::new(
        1,
        vec![
            node("docs", None, false),
            node("guide", Some("docs"), false),
            node("api", Some("docs"), false),
            node("core", Some("api"), false),
            node("draft", Some("docs"), true),
            node("notes", None, false),
        ],
    )
    .expect("fixture catalog")
}

#[cfg(test)]
mod tests {
    use iced::{Color, Event, Point, mouse};
    use ratcore::action_registry::KeyModifier;
    use ratcore::headless_components::{TreeDiagnosticCode, TreeEvent, TreeIntent, TreeNode};

    use super::*;
    use crate::headless::HeadlessSurface;
    use crate::theme::built_in_iced_themes;

    const MAX_ROWS: f32 = 8.0;
    const VIEW_HEIGHT: f32 = ROW_HEIGHT * MAX_ROWS;

    fn id(value: &str) -> TreeNodeId {
        TreeNodeId::new(value)
    }

    fn node(value: &str, parent: Option<&str>, disabled: bool) -> TreeNode {
        TreeNode {
            id: id(value),
            parent: parent.map(id),
            label: value.to_string(),
            is_disabled: disabled,
        }
    }

    /// docs (branch) / guide, api (branch) / core, draft (disabled); then notes (leaf).
    fn catalog(generation: u64) -> TreeCatalog {
        TreeCatalog::new(
            generation,
            vec![
                node("docs", None, false),
                node("guide", Some("docs"), false),
                node("api", Some("docs"), false),
                node("core", Some("api"), false),
                node("draft", Some("docs"), true),
                node("notes", None, false),
            ],
        )
        .expect("fixture catalog")
    }

    fn expanded(ids: &[&str]) -> BTreeSet<TreeNodeId> {
        ids.iter().map(|value| id(value)).collect()
    }

    fn adapter() -> IcedTreeAdapter {
        IcedTreeAdapter::new(catalog(1), expanded(&["docs"]), TreePolicy::default())
            .expect("fixture state")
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

    fn press_at(
        surface: &mut HeadlessSurface,
        adapter: &IcedTreeAdapter,
        point: Point,
    ) -> Vec<IcedTreeEvent> {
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

    fn render_hash(adapter: &IcedTreeAdapter) -> String {
        surface()
            .render(adapter.view(&theme(), |event| event), &Theme::Light)
            .blake3()
    }

    fn row_y(index: usize) -> f32 {
        index as f32 * ROW_HEIGHT + ROW_HEIGHT / 2.0
    }

    fn disclosure_point(index: usize, depth: usize) -> Point {
        Point::new(row_indent(depth) + DISCLOSURE_WIDTH / 2.0, row_y(index))
    }

    fn label_point(index: usize, depth: usize) -> Point {
        Point::new(
            row_indent(depth) + DISCLOSURE_WIDTH + LABEL_PADDING * 2.0,
            row_y(index),
        )
    }

    fn visible_ids(adapter: &IcedTreeAdapter) -> Vec<String> {
        adapter
            .projection()
            .rows
            .iter()
            .map(|row| row.id.as_str().to_string())
            .collect()
    }

    #[test]
    fn keystrokes_normalize_by_the_active_rows_branch_state() {
        use TreeBranchState::{Collapsed, Expanded, Leaf};
        let any_state = [Leaf, Collapsed, Expanded];
        for state in any_state {
            for (key, expected) in [
                (LogicalKey::ArrowDown, Some(TreeMessage::Next)),
                (LogicalKey::ArrowUp, Some(TreeMessage::Previous)),
                (LogicalKey::Home, Some(TreeMessage::First)),
                (LogicalKey::End, Some(TreeMessage::Last)),
                (LogicalKey::Enter, Some(TreeMessage::Activate)),
                (LogicalKey::Escape, Some(TreeMessage::Cancel)),
                (LogicalKey::Space, Some(TreeMessage::Toggle)),
                (LogicalKey::Tab, None),
                (LogicalKey::PageDown, None),
                (
                    LogicalKey::Character('x'),
                    Some(TreeMessage::Typeahead('x')),
                ),
                (LogicalKey::Function(3), None),
            ] {
                assert_eq!(
                    normalize_tree_keystroke(&stroke(key.clone()), state),
                    expected,
                    "{key:?} on {state:?}"
                );
            }
        }
        let right = stroke(LogicalKey::ArrowRight);
        let left = stroke(LogicalKey::ArrowLeft);
        assert_eq!(normalize_tree_keystroke(&right, Leaf), None);
        assert_eq!(
            normalize_tree_keystroke(&right, Collapsed),
            Some(TreeMessage::Expand)
        );
        assert_eq!(
            normalize_tree_keystroke(&right, Expanded),
            Some(TreeMessage::FirstChild)
        );
        assert_eq!(
            normalize_tree_keystroke(&left, Leaf),
            Some(TreeMessage::Parent)
        );
        assert_eq!(
            normalize_tree_keystroke(&left, Collapsed),
            Some(TreeMessage::Parent)
        );
        assert_eq!(
            normalize_tree_keystroke(&left, Expanded),
            Some(TreeMessage::Collapse)
        );
    }

    #[test]
    fn modified_keystrokes_are_not_tree_keys() {
        for modifier in [KeyModifier::Control, KeyModifier::Alt, KeyModifier::Shift] {
            for key in [
                LogicalKey::ArrowDown,
                LogicalKey::ArrowRight,
                LogicalKey::Enter,
            ] {
                let modified = LogicalKeystroke::try_new(key.clone(), vec![modifier.clone()])
                    .expect("modified keystroke");
                assert_eq!(
                    normalize_tree_keystroke(&modified, TreeBranchState::Collapsed),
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
    fn keystrokes_walk_the_tree_exactly_as_the_shared_reducer_does() {
        // The fixture starts on the expanded `docs` branch.
        let mut adapter = adapter();
        let mut direct =
            TreeInteractionState::new(catalog(1), expanded(&["docs"]), TreePolicy::default())
                .unwrap();
        let script = [
            (LogicalKey::ArrowRight, TreeMessage::FirstChild), // docs is expanded: into guide
            (LogicalKey::ArrowDown, TreeMessage::Next),        // api (collapsed branch)
            (LogicalKey::ArrowRight, TreeMessage::Expand),     // expand api
            (LogicalKey::ArrowRight, TreeMessage::FirstChild), // into core
            (LogicalKey::ArrowLeft, TreeMessage::Parent),      // core is a leaf: back to api
            (LogicalKey::ArrowLeft, TreeMessage::Collapse),    // api is expanded: collapse it
            (LogicalKey::ArrowLeft, TreeMessage::Parent),      // api is collapsed: up to docs
            (LogicalKey::End, TreeMessage::Last),
            (LogicalKey::Home, TreeMessage::First),
            (LogicalKey::Space, TreeMessage::Toggle),
            (LogicalKey::Enter, TreeMessage::Activate),
            (LogicalKey::Escape, TreeMessage::Cancel),
        ];
        for (key, message) in script {
            let through_adapter = adapter.handle_keystroke(&stroke(key.clone()));
            let through_reducer = reduce_tree(&mut direct, message);
            assert_eq!(through_adapter, Some(through_reducer), "{key:?}");
            assert_eq!(adapter.state(), &direct, "{key:?}");
        }
    }

    #[test]
    fn pointer_presses_apply_exactly_what_the_shared_reducer_applies() {
        let mut adapter = adapter();
        let mut direct =
            TreeInteractionState::new(catalog(1), expanded(&["docs"]), TreePolicy::default())
                .unwrap();
        let generation = direct.catalog().generation();
        let script = [
            (
                IcedTreeEvent::RowPressed {
                    id: id("guide"),
                    catalog_generation: generation,
                },
                vec![
                    TreeMessage::FocusNode {
                        id: id("guide"),
                        catalog_generation: generation,
                    },
                    TreeMessage::Activate,
                ],
            ),
            (
                IcedTreeEvent::DisclosurePressed {
                    id: id("api"),
                    catalog_generation: generation,
                },
                vec![
                    TreeMessage::FocusNode {
                        id: id("api"),
                        catalog_generation: generation,
                    },
                    TreeMessage::Toggle,
                ],
            ),
        ];
        for (event, messages) in script {
            let through_adapter = adapter.handle_event(event.clone());
            let mut last = None;
            for message in messages {
                last = Some(reduce_tree(&mut direct, message));
            }
            let through_reducer = last.expect("each event maps to at least one message");
            assert_eq!(through_adapter, through_reducer, "{event:?}");
            assert_eq!(adapter.state(), &direct, "{event:?}");
        }
    }

    #[test]
    fn a_row_press_proposes_selection_and_moves_only_the_active_identity() {
        let mut adapter = adapter();
        let generation = adapter.state().catalog().generation();
        let expansion_before = adapter.state().expanded().clone();
        let pressed = adapter.handle_event(IcedTreeEvent::RowPressed {
            id: id("guide"),
            catalog_generation: generation,
        });
        assert_eq!(pressed.kind, TreeTransitionKind::Accepted);
        assert_eq!(
            pressed.intents,
            vec![TreeIntent::SelectionProposed(id("guide"))]
        );
        assert_eq!(adapter.state().active(), Some(&id("guide")));
        assert_eq!(adapter.state().expanded(), &expansion_before);
    }

    #[test]
    fn a_disclosure_press_toggles_expansion_and_the_redraw_adds_the_children() {
        let mut adapter = adapter();
        let generation = adapter.state().catalog().generation();
        assert_eq!(
            visible_ids(&adapter),
            ["docs", "guide", "api", "draft", "notes"]
        );

        let opened = adapter.handle_event(IcedTreeEvent::DisclosurePressed {
            id: id("api"),
            catalog_generation: generation,
        });
        assert_eq!(opened.kind, TreeTransitionKind::Accepted);
        assert!(opened.events.contains(&TreeEvent::ExpansionChanged));
        assert_eq!(
            visible_ids(&adapter),
            ["docs", "guide", "api", "core", "draft", "notes"]
        );

        let closed = adapter.handle_event(IcedTreeEvent::DisclosurePressed {
            id: id("api"),
            catalog_generation: generation,
        });
        assert_eq!(closed.kind, TreeTransitionKind::Accepted);
        assert_eq!(
            visible_ids(&adapter),
            ["docs", "guide", "api", "draft", "notes"]
        );
    }

    #[test]
    fn every_enabled_row_and_branch_is_reachable_and_nothing_else_publishes() {
        let adapter = adapter();
        let generation = adapter.state().catalog().generation();
        let mut surface = surface();
        let rows = adapter.projection().rows;
        assert_eq!(rows.len(), 5, "docs, guide, api, draft, notes");
        let (mut labels, mut disclosures, mut inert) = (0, 0, 0);
        for (index, part) in rows.iter().enumerate() {
            let label = press_at(&mut surface, &adapter, label_point(index, part.depth));
            let disclosure = press_at(&mut surface, &adapter, disclosure_point(index, part.depth));
            if part.is_disabled {
                inert += 1;
                assert!(label.is_empty(), "disabled label {}", part.id.as_str());
                assert!(
                    disclosure.is_empty(),
                    "disabled disclosure {}",
                    part.id.as_str()
                );
                continue;
            }
            labels += 1;
            assert_eq!(
                label,
                vec![IcedTreeEvent::RowPressed {
                    id: part.id.clone(),
                    catalog_generation: generation,
                }],
                "label {}",
                part.id.as_str()
            );
            if part.has_children {
                disclosures += 1;
                assert_eq!(
                    disclosure,
                    vec![IcedTreeEvent::DisclosurePressed {
                        id: part.id.clone(),
                        catalog_generation: generation,
                    }],
                    "disclosure {}",
                    part.id.as_str()
                );
            } else {
                assert!(
                    disclosure.is_empty(),
                    "leaf {} has no disclosure",
                    part.id.as_str()
                );
            }
        }
        assert_eq!((labels, disclosures, inert), (4, 2, 1));
    }

    #[test]
    fn presses_from_a_rebuilt_view_stay_current_after_the_state_has_advanced() {
        let mut adapter = adapter();
        // An accepted keystroke advances the behaviour generation, but not the catalog's.
        assert!(
            adapter
                .handle_keystroke(&stroke(LogicalKey::ArrowDown))
                .is_some()
        );

        // The view is rebuilt from the advanced state and the user presses the "api" label.
        let mut surface = surface();
        let published = press_at(&mut surface, &adapter, label_point(2, 1));
        assert_eq!(published.len(), 1, "{published:?}");
        let transition = adapter.handle_event(published[0].clone());

        assert_eq!(
            transition.kind,
            TreeTransitionKind::Accepted,
            "{transition:?}"
        );
        assert_eq!(adapter.state().active(), Some(&id("api")));
    }

    #[test]
    fn a_press_built_for_an_older_catalog_is_rejected_and_preserves_state() {
        let mut adapter = adapter();
        let stale_generation = adapter.state().catalog().generation();
        let replaced = adapter.replace_catalog(catalog(2), expanded(&["docs"]));
        assert_eq!(replaced.kind, TreeTransitionKind::Accepted);
        let before = adapter.clone();

        for event in [
            IcedTreeEvent::RowPressed {
                id: id("guide"),
                catalog_generation: stale_generation,
            },
            IcedTreeEvent::DisclosurePressed {
                id: id("api"),
                catalog_generation: stale_generation,
            },
        ] {
            let outcome = adapter.handle_event(event.clone());
            assert_eq!(outcome.kind, TreeTransitionKind::Rejected, "{event:?}");
            assert!(
                outcome.intents.is_empty(),
                "a stale press proposes nothing: {event:?}"
            );
            assert_eq!(
                outcome.diagnostics[0].code,
                TreeDiagnosticCode::StaleGeneration,
                "{event:?}"
            );
            assert_eq!(adapter, before, "{event:?}");
        }
    }

    #[test]
    fn a_press_on_a_disabled_hidden_or_unknown_node_is_rejected_and_never_proposes_the_active_node()
    {
        let mut adapter = adapter();
        let generation = adapter.state().catalog().generation();
        assert_eq!(adapter.state().active(), Some(&id("docs")));
        let before = adapter.clone();
        // `core` is hidden under the collapsed `api`; `draft` is disabled; `ghost` is absent.
        for target in ["draft", "core", "ghost"] {
            for event in [
                IcedTreeEvent::RowPressed {
                    id: id(target),
                    catalog_generation: generation,
                },
                IcedTreeEvent::DisclosurePressed {
                    id: id(target),
                    catalog_generation: generation,
                },
            ] {
                let outcome = adapter.handle_event(event.clone());
                assert_eq!(outcome.kind, TreeTransitionKind::Rejected, "{event:?}");
                assert!(outcome.intents.is_empty(), "{event:?}");
                assert_eq!(
                    outcome.diagnostics[0].code,
                    TreeDiagnosticCode::IneligibleTarget,
                    "{event:?}"
                );
                assert_eq!(adapter, before, "{event:?}");
            }
        }
    }

    #[test]
    fn malformed_expansion_and_replacements_return_the_shared_diagnostic() {
        for bad in [expanded(&["ghost"]), expanded(&["notes"])] {
            let error = IcedTreeAdapter::new(catalog(1), bad, TreePolicy::default())
                .expect_err("an unknown or leaf identity cannot be expanded");
            assert_eq!(error.code, TreeDiagnosticCode::InvalidExpansion);
        }

        let mut adapter = adapter();
        let before = adapter.clone();
        let stale = adapter.replace_expanded(expanded(&["docs", "api"]), 99);
        assert_eq!(stale.kind, TreeTransitionKind::Rejected);
        assert_eq!(
            stale.diagnostics[0].code,
            TreeDiagnosticCode::StaleGeneration
        );
        let catalog_generation = adapter.state().catalog().generation();
        let invalid = adapter.replace_expanded(expanded(&["notes"]), catalog_generation);
        assert_eq!(invalid.kind, TreeTransitionKind::Rejected);
        assert_eq!(
            invalid.diagnostics[0].code,
            TreeDiagnosticCode::InvalidExpansion
        );
        assert_eq!(adapter, before);

        let accepted = adapter.replace_expanded(expanded(&["docs", "api"]), catalog_generation);
        assert_eq!(accepted.kind, TreeTransitionKind::Accepted);
        assert!(adapter.state().expanded().contains(&id("api")));
    }

    #[test]
    fn replacing_the_catalog_repairs_the_active_identity_as_the_shared_reducer_does() {
        let mut adapter = adapter();
        let mut direct =
            TreeInteractionState::new(catalog(1), expanded(&["docs"]), TreePolicy::default())
                .unwrap();
        let _ = adapter.handle_keystroke(&stroke(LogicalKey::ArrowDown)); // onto `guide`
        let _ = reduce_tree(&mut direct, TreeMessage::Next);
        assert_eq!(adapter.state().active(), Some(&id("guide")));

        let smaller = TreeCatalog::new(
            2,
            vec![
                node("docs", None, false),
                node("api", Some("docs"), false),
                node("core", Some("api"), false),
                node("notes", None, false),
            ],
        )
        .expect("smaller catalog");
        let through_adapter = adapter.replace_catalog(smaller.clone(), expanded(&["docs"]));
        let through_reducer = reduce_tree(
            &mut direct,
            TreeMessage::ReplaceCatalog {
                catalog: smaller,
                expanded: expanded(&["docs"]),
            },
        );
        assert_eq!(through_adapter, through_reducer);
        assert_eq!(through_adapter.kind, TreeTransitionKind::Accepted);
        assert_eq!(adapter.state(), &direct);
        assert_eq!(
            adapter.state().active(),
            Some(&id("docs")),
            "the default repair policy falls back to the nearest eligible ancestor"
        );
    }

    #[test]
    fn the_view_is_deterministic_and_reflects_active_and_expansion() {
        let mut adapter = adapter();
        let base = render_hash(&adapter);
        assert_eq!(base, render_hash(&adapter), "rendering is deterministic");

        let _ = adapter.handle_keystroke(&stroke(LogicalKey::ArrowDown));
        let moved = render_hash(&adapter);
        assert_ne!(base, moved, "the focus ring follows the active row");

        let _ = adapter.handle_keystroke(&stroke(LogicalKey::ArrowDown)); // onto `api`
        let _ = adapter.handle_keystroke(&stroke(LogicalKey::ArrowRight)); // expand it
        assert_ne!(
            moved,
            render_hash(&adapter),
            "expansion adds rows and flips the disclosure"
        );
    }

    #[test]
    fn policy_changes_reach_the_shared_reducer() {
        use ratcore::headless_components::{TreeBoundaryPolicy, TreeRepairPolicy};
        let mut adapter = adapter();
        let policy = TreePolicy {
            boundary: TreeBoundaryPolicy::Wrap,
            repair: TreeRepairPolicy::FirstEligible,
        };
        let changed = adapter.replace_policy(policy);
        assert_eq!(changed.kind, TreeTransitionKind::Accepted);
        assert_eq!(adapter.state().policy(), policy);
        let unchanged = adapter.replace_policy(policy);
        assert_eq!(unchanged.kind, TreeTransitionKind::Ignored);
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

    #[test]
    fn a_deep_row_keeps_a_label_wide_enough_to_press() {
        // A chain d0 -> .. -> d15: valid, since ratcore admits depth 64.
        let mut nodes = vec![node("d0", None, false)];
        nodes.extend((1..=15).map(|depth| {
            node(
                &format!("d{depth}"),
                Some(&format!("d{}", depth - 1)),
                false,
            )
        }));
        let catalog = TreeCatalog::new(1, nodes).expect("chain catalog");
        let expanded: BTreeSet<TreeNodeId> =
            (0..15).map(|depth| id(&format!("d{depth}"))).collect();
        let adapter =
            IcedTreeAdapter::new(catalog, expanded, TreePolicy::default()).expect("state");
        let mut surface =
            HeadlessSurface::new(VIEW_WIDTH as u32, (ROW_HEIGHT * 16.0) as u32, Color::WHITE)
                .expect("surface");

        // The deepest row's label: without a clamped indent it would be laid out zero wide.
        let published = press_at(&mut surface, &adapter, label_point(15, 15));

        assert_eq!(
            published,
            vec![IcedTreeEvent::RowPressed {
                id: id("d15"),
                catalog_generation: 1,
            }],
            "the depth-15 label is laid out and pressable"
        );
    }
}
