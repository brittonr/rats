//! Catalog-backed leader menu for terminal applications.
//!
//! The menu is projected from the accepted catalog's transient leader layer and
//! every selection is routed through Ratcore's generation-bound leader
//! dispatch. The adapter owns no application authority: a stale selection
//! returns [`ratcore::action_registry::CatalogLeaderOutcome::Stale`] and no
//! shell message.

use ratatui::Frame;
use ratatui::layout::Rect;

use ratcore::action_registry::{
    ActionRegistrySnapshot, ActionRendererAdapter, ActionRoutingSnapshot, ActiveBindingLayers,
    BindingCatalogSnapshot,
};
pub use ratcore::action_registry::{CatalogLeader, CatalogLeaderError, CatalogLeaderOutcome};
use ratcore::leaderkey::MenuInput;

use crate::render::render_core_menu;

/// A leader menu opened from one accepted catalog and active-layer stack.
pub struct CatalogLeaderMenu {
    inner: CatalogLeader,
}

impl CatalogLeaderMenu {
    /// Projects and opens the transient leader menu.
    ///
    /// # Errors
    ///
    /// Returns missing-layer or activation diagnostics from Ratcore.
    pub fn open(
        catalog: &BindingCatalogSnapshot,
        registry: &ActionRegistrySnapshot,
        active: &ActiveBindingLayers,
    ) -> Result<Self, CatalogLeaderError> {
        Ok(Self {
            inner: CatalogLeader::open(catalog, registry, active)?,
        })
    }

    /// Returns the Ratcore controller.
    #[must_use]
    pub const fn controller(&self) -> &CatalogLeader {
        &self.inner
    }

    /// Handles one menu input and dispatches any selected action.
    pub fn handle_input(
        &mut self,
        input: MenuInput,
        routing: &ActionRoutingSnapshot,
        catalog: &BindingCatalogSnapshot,
        active: &ActiveBindingLayers,
        renderer: ActionRendererAdapter,
    ) -> CatalogLeaderOutcome {
        self.inner
            .handle_input(input, routing, catalog, active, renderer)
    }

    /// Renders the overlay through the shared leader renderer.
    pub fn render(&self, frame: &mut Frame, area: Rect) {
        render_core_menu(self.inner.menu(), frame, area);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ratcore::action_registry::{
        APPLICATION_DEFAULT_LAYER_ID, ActionDescriptor, ActionId, ActionSource, ActiveBindingLayer,
        BindingCatalogBuilder, LEADER_TRANSIENT_LAYER_ID, accept_binding_catalog,
        application_routing_snapshot, build_registry, parse_key_sequence,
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
            .bind(LEADER_TRANSIENT_LAYER_ID, "workspace.open", "o")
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
    fn catalog_menu_opens_on_the_transient_layer_and_selects_an_action_id() {
        let catalog = accepted_catalog(1);
        let active = active(&catalog, 1);
        let routing = routing(1);
        let mut leader =
            CatalogLeaderMenu::open(&catalog, &registry(), &active).expect("leader menu");

        assert!(leader.controller().visible());
        assert!(
            leader
                .controller()
                .active_layers()
                .layers()
                .iter()
                .any(|layer| layer.layer_id.as_str() == LEADER_TRANSIENT_LAYER_ID)
        );

        let outcome = leader.handle_input(
            MenuInput::Char('s'),
            &routing,
            &catalog,
            &active,
            ActionRendererAdapter::Subwayrat,
        );
        assert_eq!(
            outcome.invoked_action().map(ActionId::as_str),
            Some("workspace.save")
        );
        assert!(outcome.dispatch().is_some());
    }

    #[test]
    fn stale_generation_selection_produces_no_shell_message() {
        let catalog = accepted_catalog(1);
        let active = active(&catalog, 1);
        let routing = routing(1);
        let mut leader =
            CatalogLeaderMenu::open(&catalog, &registry(), &active).expect("leader menu");
        let advanced = accepted_catalog(2);
        let mut shell_messages: Vec<ActionId> = Vec::new();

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
            matches!(outcome, CatalogLeaderOutcome::Stale(_)),
            "{outcome:?}"
        );
        assert!(outcome.dispatch().is_none());
    }

    #[test]
    fn an_accepted_catalog_rebinding_is_stale_for_an_open_menu() {
        let catalog = accepted_catalog(1);
        let active = active(&catalog, 1);
        let routing = routing(1);
        let mut leader =
            CatalogLeaderMenu::open(&catalog, &registry(), &active).expect("leader menu");
        let mut authority = ratcore::action_registry::CatalogInput::new(
            vec![ActionDescriptor::new(
                "workspace.save",
                "Save",
                ActionSource::new("test"),
            )],
            BindingCatalogBuilder::application_defaults(1)
                .bind(APPLICATION_DEFAULT_LAYER_ID, "workspace.save", "Ctrl+s")
                .expect("default save binding"),
            1,
            ActionRendererAdapter::Subwayrat,
        )
        .expect("catalog input");
        let binding = authority
            .catalog()
            .bindings()
            .iter()
            .find(|binding| binding.action_id.as_str() == "workspace.save")
            .expect("save binding")
            .id
            .clone();
        let edit = authority.rebind(
            &binding,
            parse_key_sequence("g s").expect("two-stroke sequence"),
        );
        assert!(edit.accepted, "{:?}", edit.diagnostics);

        let outcome = leader.handle_input(
            MenuInput::Char('s'),
            &routing,
            authority.catalog(),
            authority.active(),
            ActionRendererAdapter::Subwayrat,
        );

        assert!(
            matches!(outcome, CatalogLeaderOutcome::Stale(_)),
            "{outcome:?}"
        );
        assert!(outcome.invoked_action().is_none());
    }
}
