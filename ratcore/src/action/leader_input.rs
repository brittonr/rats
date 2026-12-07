//! Generation-bound leader menu projected from the transient catalog layer.
//!
//! Pressing the application leader key activates [`LEADER_TRANSIENT_LAYER_ID`]
//! on top of the accepted active stack. The menu items are the leader layer's
//! own bindings, and every selection is routed through
//! [`dispatch_leader_selection`], so a menu that outlives its catalog or
//! context generation produces the shared stale diagnostic instead of a shell
//! message.

use super::binding_core::{
    ActionBinding, ActiveBindingLayers, BindingCatalogDiagnostic, BindingCatalogSnapshot,
    BindingResolutionOutcome, KeySequence, LogicalKeystroke, ResolvedBindingDispatch,
    resolve_key_sequence,
};
use super::binding_defaults::{
    LEADER_TRANSIENT_LAYER_ID, LeaderCatalogSelection, LeaderSelectionOutcome,
    STALE_LEADER_SELECTION, activate_leader_layer, dispatch_leader_selection,
};
use super::{ActionId, ActionRegistrySnapshot, ActionRendererAdapter, ActionRoutingSnapshot};
use crate::leaderkey::{
    Conflict, HiddenSet, LeaderAction, LeaderMenu, LeaderMenuDef, MenuContribution, MenuInput,
    MenuPlacement, PRIORITY_BUILTIN, build_from_items,
};

/// Failure to open a catalog-backed leader menu.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CatalogLeaderError {
    /// The accepted catalog declares no transient leader layer.
    MissingLeaderLayer,
    /// Activating the leader layer on the current stack was rejected.
    Activation(Vec<BindingCatalogDiagnostic>),
}

/// Observable result of one menu input.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CatalogLeaderOutcome {
    /// The menu consumed the input (submenu navigation, dismissal, or close).
    Consumed,
    /// A selected action passed contextual dispatch and produced an invocation.
    Invoked {
        /// Selected action identity.
        action_id: ActionId,
        /// Binding and contextual route receipt.
        dispatch: ResolvedBindingDispatch,
    },
    /// The menu observed an old catalog or context generation.
    Stale(String),
    /// No active binding represents the selected action.
    Unbound,
}

impl CatalogLeaderOutcome {
    /// Returns the invoked action, when dispatch produced a shell message.
    #[must_use]
    pub const fn invoked_action(&self) -> Option<&ActionId> {
        match self {
            Self::Invoked { action_id, .. } => Some(action_id),
            _ => None,
        }
    }

    /// Returns the dispatch receipt, when contextual routing accepted the selection.
    #[must_use]
    pub const fn dispatch(&self) -> Option<&ResolvedBindingDispatch> {
        match self {
            Self::Invoked { dispatch, .. } => Some(dispatch),
            _ => None,
        }
    }
}

/// Leader menu opened from one accepted catalog and active-layer stack.
pub struct CatalogLeader {
    menu: LeaderMenu<ActionId>,
    active: ActiveBindingLayers,
    catalog_generation: u64,
    conflicts: Vec<Conflict>,
    unpresentable: Vec<String>,
}

impl CatalogLeader {
    /// Projects the transient leader layer into an open menu.
    ///
    /// # Errors
    ///
    /// Returns [`CatalogLeaderError::MissingLeaderLayer`] when the catalog does
    /// not declare `transient.leader`, or activation diagnostics when the
    /// current stack cannot accept the layer.
    pub fn open(
        catalog: &BindingCatalogSnapshot,
        registry: &ActionRegistrySnapshot,
        active: &ActiveBindingLayers,
    ) -> Result<Self, CatalogLeaderError> {
        if catalog.layer(&LEADER_TRANSIENT_LAYER_ID.into()).is_none() {
            return Err(CatalogLeaderError::MissingLeaderLayer);
        }
        let leader_active = activate_leader_layer(
            catalog,
            active.context_generation(),
            active.layers().to_vec(),
        )
        .map_err(CatalogLeaderError::Activation)?;
        let mut tree = MenuNode::default();
        let mut unpresentable = Vec::new();
        for binding in catalog.bindings() {
            let Some(stroke_keys) = leader_menu_keys(catalog, registry, &leader_active, binding)
            else {
                continue;
            };
            let Some(keys) = sequence_menu_keys(&stroke_keys) else {
                unpresentable.push(format!(
                    "`{}` ({}) is not representable in the leader menu",
                    binding.sequence.canonical_label(),
                    binding.action_id.as_str()
                ));
                continue;
            };
            let label = registry
                .actions()
                .iter()
                .find(|action| action.id == binding.action_id)
                .map(|action| action.label.clone())
                .unwrap_or_else(|| binding.action_id.as_str().to_string());
            if !tree.insert(&keys, binding.action_id.clone(), label) {
                unpresentable.push(format!(
                    "`{}` ({}) collides with another leader item",
                    binding.sequence.canonical_label(),
                    binding.action_id.as_str()
                ));
            }
        }
        let mut items = Vec::new();
        tree.collect(&MenuPlacement::Root, "", &mut items);
        let (mut menu, conflicts) = build_from_items(items, &HiddenSet::new());
        menu.open();
        Ok(Self {
            menu,
            active: leader_active,
            catalog_generation: catalog.generation(),
            conflicts,
            unpresentable,
        })
    }

    /// Reports whether the overlay is visible.
    #[must_use]
    pub fn visible(&self) -> bool {
        self.menu.visible
    }

    /// Returns the underlying menu for platform renderers.
    #[must_use]
    pub const fn menu(&self) -> &LeaderMenu<ActionId> {
        &self.menu
    }

    /// Returns the catalog generation observed when the menu opened.
    #[must_use]
    pub const fn catalog_generation(&self) -> u64 {
        self.catalog_generation
    }

    /// Returns the accepted active stack, including the transient leader layer.
    #[must_use]
    pub const fn active_layers(&self) -> &ActiveBindingLayers {
        &self.active
    }

    /// Returns the currently displayed menu level.
    #[must_use]
    pub fn current(&self) -> Option<&LeaderMenuDef<ActionId>> {
        self.menu.current()
    }

    /// Returns the breadcrumb trail.
    #[must_use]
    pub fn breadcrumb(&self) -> &[String] {
        self.menu.breadcrumb()
    }

    /// Closes the menu without dispatching anything.
    pub fn close(&mut self) {
        self.menu.close();
    }

    /// Returns the current submenu depth.
    #[must_use]
    pub fn depth(&self) -> u64 {
        self.menu.depth()
    }

    /// Returns conflicts detected while assembling the menu.
    #[must_use]
    pub fn conflicts(&self) -> &[Conflict] {
        &self.conflicts
    }

    /// Returns leader-layer bindings this menu could not present.
    #[must_use]
    pub fn unpresentable(&self) -> &[String] {
        &self.unpresentable
    }

    /// Handles one menu input and dispatches a selected action.
    pub fn handle_input(
        &mut self,
        input: MenuInput,
        routing: &ActionRoutingSnapshot,
        catalog: &BindingCatalogSnapshot,
        active: &ActiveBindingLayers,
        renderer: ActionRendererAdapter,
    ) -> CatalogLeaderOutcome {
        let Some(selected) = self.menu.handle_input(input) else {
            return CatalogLeaderOutcome::Consumed;
        };
        let LeaderAction::Action(action_id) = selected else {
            return CatalogLeaderOutcome::Consumed;
        };
        if self.catalog_generation != catalog.generation()
            || self.active.context_generation() != active.context_generation()
        {
            return CatalogLeaderOutcome::Stale(STALE_LEADER_SELECTION.to_string());
        }
        let selection = LeaderCatalogSelection {
            action_id: action_id.clone(),
            catalog_generation: self.catalog_generation,
            context_generation: self.active.context_generation(),
        };
        match dispatch_leader_selection(routing, catalog, &self.active, &selection, renderer) {
            LeaderSelectionOutcome::Resolved(dispatch) if dispatch.invocation.is_some() => {
                CatalogLeaderOutcome::Invoked {
                    action_id,
                    dispatch,
                }
            }
            LeaderSelectionOutcome::Resolved(dispatch) => CatalogLeaderOutcome::Stale(
                dispatch
                    .diagnostic
                    .unwrap_or_else(|| STALE_LEADER_SELECTION.to_string()),
            ),
            LeaderSelectionOutcome::Stale(reason) => CatalogLeaderOutcome::Stale(reason),
            LeaderSelectionOutcome::Unbound => CatalogLeaderOutcome::Unbound,
        }
    }
}

/// Returns the accepted leader-layer bindings for one catalog entry.
///
/// The binding must belong to the transient leader layer, be enabled, and win
/// resolution while the leader layer is active.
fn leader_menu_keys<'a>(
    catalog: &BindingCatalogSnapshot,
    registry: &ActionRegistrySnapshot,
    leader_active: &ActiveBindingLayers,
    binding: &'a ActionBinding,
) -> Option<&'a KeySequence> {
    if binding.layer_id.as_str() != LEADER_TRANSIENT_LAYER_ID || !binding.enabled {
        return None;
    }
    let resolution = resolve_key_sequence(catalog, registry, leader_active, &binding.sequence);
    let BindingResolutionOutcome::Resolved(winner) = &resolution.outcome else {
        return None;
    };
    (winner.binding_id == binding.id).then_some(&binding.sequence)
}

fn sequence_menu_keys(sequence: &KeySequence) -> Option<Vec<char>> {
    sequence.strokes().iter().map(menu_key_for_stroke).collect()
}

fn menu_key_for_stroke(stroke: &LogicalKeystroke) -> Option<char> {
    match (stroke.key(), stroke.modifiers()) {
        (super::binding_core::LogicalKey::Character(value), []) => Some(*value),
        (
            super::binding_core::LogicalKey::Character(value),
            [super::binding_core::KeyModifier::Shift],
        ) => Some(crate::leaderkey::shifted_character(*value)),
        _ => None,
    }
}

#[derive(Default)]
struct MenuNode {
    children: std::collections::BTreeMap<char, MenuNode>,
    leaf: Option<(ActionId, String)>,
}

impl MenuNode {
    fn insert(&mut self, keys: &[char], action_id: ActionId, label: String) -> bool {
        let Some((key, rest)) = keys.split_first() else {
            return false;
        };
        let child = self.children.entry(*key).or_default();
        if rest.is_empty() {
            if child.leaf.is_some() || !child.children.is_empty() {
                return false;
            }
            child.leaf = Some((action_id, label));
            return true;
        }
        if child.leaf.is_some() {
            return false;
        }
        child.insert(rest, action_id, label)
    }

    fn collect(
        &self,
        placement: &MenuPlacement,
        prefix: &str,
        items: &mut Vec<MenuContribution<ActionId>>,
    ) {
        for (key, child) in &self.children {
            if child.children.is_empty() {
                if let Some((action_id, label)) = &child.leaf {
                    items.push(contribution(
                        *key,
                        label.clone(),
                        LeaderAction::Action(action_id.clone()),
                        placement.clone(),
                    ));
                }
                continue;
            }
            let name = if prefix.is_empty() {
                key.to_string()
            } else {
                format!("{prefix} {key}")
            };
            items.push(contribution(
                *key,
                key.to_string(),
                LeaderAction::Submenu(name.clone()),
                placement.clone(),
            ));
            child.collect(&MenuPlacement::Submenu(name.clone()), &name, items);
        }
    }
}

fn contribution(
    key: char,
    label: String,
    action: LeaderAction<ActionId>,
    placement: MenuPlacement,
) -> MenuContribution<ActionId> {
    MenuContribution {
        key,
        label,
        action,
        placement,
        priority: PRIORITY_BUILTIN,
        source: "catalog.leader".to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::action_registry::{
        APPLICATION_DEFAULT_LAYER_ID, ActionDescriptor, ActionSource, ActiveBindingLayer,
        BindingCatalogBuilder, accept_binding_catalog, application_routing_snapshot,
        build_registry,
    };

    fn registry() -> ActionRegistrySnapshot {
        build_registry(vec![
            ActionDescriptor::new("workspace.save", "Save", ActionSource::new("test")),
            ActionDescriptor::new("workspace.open", "Open", ActionSource::new("test")),
        ])
        .snapshot
    }

    fn accepted_catalog(generation: u64) -> BindingCatalogSnapshot {
        let candidate = BindingCatalogBuilder::application_defaults(generation)
            .with_user_layer()
            .with_leader_layer()
            .bind(APPLICATION_DEFAULT_LAYER_ID, "workspace.save", "Ctrl+s")
            .expect("default save binding")
            .bind(LEADER_TRANSIENT_LAYER_ID, "workspace.save", "s")
            .expect("leader save binding")
            .bind(LEADER_TRANSIENT_LAYER_ID, "workspace.open", "g o")
            .expect("leader open binding")
            .candidate();
        let build = accept_binding_catalog(candidate, &registry(), None);
        assert!(build.diagnostics.is_empty(), "{:?}", build.diagnostics);
        build.snapshot.expect("accepted catalog")
    }

    fn active(catalog: &BindingCatalogSnapshot, generation: u64) -> ActiveBindingLayers {
        catalog
            .activate(
                generation,
                vec![ActiveBindingLayer::new(
                    APPLICATION_DEFAULT_LAYER_ID,
                    generation,
                )],
            )
            .expect("active layers")
    }

    fn routing(generation: u64) -> ActionRoutingSnapshot {
        application_routing_snapshot(generation, &registry())
            .snapshot
            .expect("accepted routing")
    }

    #[test]
    fn opening_activates_the_transient_leader_layer_and_projects_items() {
        let catalog = accepted_catalog(1);
        let active = active(&catalog, 1);
        let leader = CatalogLeader::open(&catalog, &registry(), &active).expect("leader menu");

        let layers = leader.active_layers().layers();
        assert!(
            layers
                .iter()
                .any(|layer| layer.layer_id.as_str() == LEADER_TRANSIENT_LAYER_ID),
            "{layers:?}"
        );
        assert!(leader.visible());
        let keys = leader
            .current()
            .expect("open root")
            .items
            .iter()
            .map(|item| item.key)
            .collect::<Vec<_>>();
        assert_eq!(keys, vec!['g', 's']);
        assert!(leader.conflicts().is_empty());
        assert!(leader.unpresentable().is_empty());
    }

    #[test]
    fn selection_dispatches_an_action_id_through_contextual_routing() {
        let catalog = accepted_catalog(1);
        let active = active(&catalog, 1);
        let routing = routing(1);
        let mut leader = CatalogLeader::open(&catalog, &registry(), &active).expect("leader menu");

        let outcome = leader.handle_input(
            MenuInput::Char('s'),
            &routing,
            &catalog,
            &active,
            ActionRendererAdapter::Subwayrat,
        );

        let CatalogLeaderOutcome::Invoked {
            action_id,
            dispatch,
        } = &outcome
        else {
            panic!("expected invocation, got {outcome:?}");
        };
        assert_eq!(action_id.as_str(), "workspace.save");
        assert!(dispatch.invocation.is_some());
        assert!(!leader.visible());
    }

    #[test]
    fn multi_stroke_leader_binding_navigates_a_submenu_before_dispatch() {
        let catalog = accepted_catalog(1);
        let active = active(&catalog, 1);
        let routing = routing(1);
        let mut leader = CatalogLeader::open(&catalog, &registry(), &active).expect("leader menu");

        let opened = leader.handle_input(
            MenuInput::Char('g'),
            &routing,
            &catalog,
            &active,
            ActionRendererAdapter::Subwayrat,
        );
        assert_eq!(opened, CatalogLeaderOutcome::Consumed);
        assert!(leader.visible());
        assert_eq!(leader.breadcrumb(), ["g"]);

        let selected = leader.handle_input(
            MenuInput::Char('o'),
            &routing,
            &catalog,
            &active,
            ActionRendererAdapter::Subwayrat,
        );
        assert!(matches!(
            selected.invoked_action().map(ActionId::as_str),
            Some("workspace.open")
        ));
    }

    #[test]
    fn stale_generation_selection_produces_no_shell_message() {
        let catalog = accepted_catalog(1);
        let active = active(&catalog, 1);
        let routing = routing(1);
        let mut leader = CatalogLeader::open(&catalog, &registry(), &active).expect("leader menu");

        let advanced = accepted_catalog(2);
        let mut shell_messages = Vec::new();
        let outcome = leader.handle_input(
            MenuInput::Char('s'),
            &routing,
            &advanced,
            &active,
            ActionRendererAdapter::Subwayrat,
        );
        if let Some(action_id) = outcome.invoked_action() {
            shell_messages.push(action_id.clone());
        }

        assert!(shell_messages.is_empty(), "{shell_messages:?}");
        assert!(
            matches!(&outcome, CatalogLeaderOutcome::Stale(reason) if reason == STALE_LEADER_SELECTION),
            "{outcome:?}"
        );
        assert!(outcome.dispatch().is_none());
    }

    #[test]
    fn missing_leader_layer_fails_closed() {
        let candidate = BindingCatalogBuilder::application_defaults(1)
            .bind(APPLICATION_DEFAULT_LAYER_ID, "workspace.save", "Ctrl+s")
            .expect("default save binding")
            .candidate();
        let build = accept_binding_catalog(candidate, &registry(), None);
        let catalog = build.snapshot.expect("accepted catalog");
        let active = active(&catalog, 1);

        assert_eq!(
            CatalogLeader::open(&catalog, &registry(), &active).err(),
            Some(CatalogLeaderError::MissingLeaderLayer)
        );
    }

    #[test]
    fn a_non_character_leader_binding_is_reported_not_silently_dropped() {
        let candidate = BindingCatalogBuilder::application_defaults(1)
            .with_leader_layer()
            .bind(LEADER_TRANSIENT_LAYER_ID, "workspace.open", "Ctrl+o")
            .expect("leader control binding")
            .candidate();
        let build = accept_binding_catalog(candidate, &registry(), None);
        let catalog = build.snapshot.expect("accepted catalog");
        let active = active(&catalog, 1);
        let leader = CatalogLeader::open(&catalog, &registry(), &active).expect("leader menu");

        assert!(
            leader
                .unpresentable()
                .iter()
                .any(|entry| entry.contains("Ctrl+o")),
            "{:?}",
            leader.unpresentable()
        );
        assert!(leader.current().expect("open root").items.is_empty());
    }
}
