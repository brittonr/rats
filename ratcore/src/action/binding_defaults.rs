//! Shared application binding defaults and catalog construction.
//!
//! Applications declare their built-in bindings here rather than on action
//! descriptors. The accepted [`BindingCatalogSnapshot`] remains the only
//! runtime binding authority; this module only builds and edits candidates.

use super::binding_core::{
    ActionBinding, ActionBindingSource, ActionBindingSourceKind, ActiveBindingLayer,
    ActiveBindingLayers, BindingCatalogCandidate, BindingCatalogLimits, BindingCatalogSnapshot,
    BindingLayer, BindingLayerKind, KeySequence, KeySequenceDiagnostic, LogicalKeystroke,
    apply_binding_edit, parse_key_sequence,
};
use super::{
    ActionContext, ActionContextId, ActionContextKind, ActionHandlerRegistration, ActionId,
    ActionRegistrySnapshot, ActionRoutingBuild, ActionRoutingCandidate, BindingEditCommand,
    BindingEditOutcome, ResolvedActionBinding,
};

/// Stable identity of the application's built-in default layer.
pub const APPLICATION_DEFAULT_LAYER_ID: &str = "application.defaults";
/// Stable identity of the user-override layer.
pub const USER_BINDING_LAYER_ID: &str = "user.bindings";
/// Stable identity of the transient leader-entry layer.
pub const LEADER_TRANSIENT_LAYER_ID: &str = "transient.leader";
/// Precedence of built-in application defaults.
pub const APPLICATION_DEFAULT_PRECEDENCE: i16 = 0;
/// Precedence of user overrides.
pub const USER_BINDING_PRECEDENCE: i16 = 1_000;
/// Precedence of the transient leader layer.
pub const LEADER_TRANSIENT_PRECEDENCE: i16 = 2_000;
const APPLICATION_CONTEXT_ID: &str = "application.input";
const APPLICATION_HANDLER_PREFIX: &str = "application.handler.";

/// Builds one candidate catalog from built-in defaults.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BindingCatalogBuilder {
    generation: u64,
    layers: Vec<BindingLayer>,
    bindings: Vec<ActionBinding>,
    limits: BindingCatalogLimits,
    next_binding: u64,
}

impl BindingCatalogBuilder {
    /// Creates an empty builder.
    #[must_use]
    pub const fn new(generation: u64) -> Self {
        Self {
            generation,
            layers: Vec::new(),
            bindings: Vec::new(),
            limits: BindingCatalogLimits::default_limits(),
            next_binding: 1,
        }
    }

    /// Returns the candidate catalog generation.
    #[must_use]
    pub const fn generation(&self) -> u64 {
        self.generation
    }

    /// Creates a builder with the built-in application defaults layer.
    #[must_use]
    pub fn application_defaults(generation: u64) -> Self {
        Self::new(generation).with_application_defaults()
    }

    /// Adds the built-in application defaults layer.
    #[must_use]
    pub fn with_application_defaults(mut self) -> Self {
        self.push_layer(BindingLayer::new(
            APPLICATION_DEFAULT_LAYER_ID,
            APPLICATION_DEFAULT_PRECEDENCE,
            BindingLayerKind::Application,
            self.generation,
        ));
        self
    }

    /// Adds the user-override layer.
    #[must_use]
    pub fn with_user_layer(mut self) -> Self {
        self.push_layer(BindingLayer::new(
            USER_BINDING_LAYER_ID,
            USER_BINDING_PRECEDENCE,
            BindingLayerKind::User,
            self.generation,
        ));
        self
    }

    /// Adds the transient leader-entry layer.
    #[must_use]
    pub fn with_leader_layer(mut self) -> Self {
        self.push_layer(leader_transient_layer(self.generation));
        self
    }

    /// Adds one explicit layer.
    #[must_use]
    pub fn with_layer(mut self, layer: BindingLayer) -> Self {
        self.push_layer(layer);
        self
    }

    /// Adds one prebuilt binding.
    #[must_use]
    pub fn with_binding(mut self, binding: ActionBinding) -> Self {
        self.bindings.push(binding);
        self
    }

    /// Adds one binding described by a human-readable stroke label.
    ///
    /// # Errors
    ///
    /// Returns logical-key diagnostics when the label is not a valid stroke.
    pub fn bind(
        mut self,
        layer_id: impl Into<super::BindingLayerId>,
        action_id: impl Into<ActionId>,
        label: &str,
    ) -> Result<Self, Vec<KeySequenceDiagnostic>> {
        let sequence = parse_key_sequence(label).ok_or_else(|| {
            vec![KeySequenceDiagnostic::malformed_label(
                "binding label is not a valid logical key sequence",
            )]
        })?;
        self.push_binding(layer_id, action_id, sequence);
        Ok(self)
    }

    /// Adds one binding described by a complete sequence.
    #[must_use]
    pub fn bind_sequence(
        mut self,
        layer_id: impl Into<super::BindingLayerId>,
        action_id: impl Into<ActionId>,
        sequence: KeySequence,
    ) -> Self {
        self.push_binding(layer_id, action_id, sequence);
        self
    }

    /// Adds one built-in default binding.
    #[must_use]
    pub fn bind_default(self, action_id: impl Into<ActionId>, sequence: KeySequence) -> Self {
        self.bind_sequence(APPLICATION_DEFAULT_LAYER_ID, action_id, sequence)
    }

    /// Returns the completed candidate.
    #[must_use]
    pub fn candidate(self) -> BindingCatalogCandidate {
        BindingCatalogCandidate::new(self.generation, self.layers, self.bindings)
            .with_limits(self.limits)
    }

    fn push_layer(&mut self, layer: BindingLayer) {
        if !self.layers.iter().any(|existing| existing.id == layer.id) {
            self.layers.push(layer);
        }
    }

    fn push_binding(
        &mut self,
        layer_id: impl Into<super::BindingLayerId>,
        action_id: impl Into<ActionId>,
        sequence: KeySequence,
    ) {
        let action_id = action_id.into();
        let binding_id = format!(
            "binding.{:04}.{}",
            self.next_binding,
            action_id.as_str()
        );
        self.next_binding = self.next_binding.saturating_add(1);
        self.bindings.push(ActionBinding::new(
            binding_id,
            action_id,
            sequence,
            layer_id,
            ActionBindingSource::new("application-defaults", ActionBindingSourceKind::Default),
        ));
    }
}

impl BindingCatalogLimits {
    /// Returns the default bounded limits.
    #[must_use]
    pub const fn default_limits() -> Self {
        Self {
            sequence_strokes: 8,
            bindings: 4_096,
            layers: 32,
            active_layers: 16,
            continuations: 64,
        }
    }
}

/// Creates the transient leader-entry layer for one catalog generation.
#[must_use]
pub fn leader_transient_layer(generation: u64) -> BindingLayer {
    BindingLayer::new(
        LEADER_TRANSIENT_LAYER_ID,
        LEADER_TRANSIENT_PRECEDENCE,
        BindingLayerKind::Transient,
        generation,
    )
}

/// Activates the transient leader layer on top of an accepted base stack.
///
/// # Errors
///
/// Returns active-layer diagnostics when the leader layer is absent, stale, or
/// the stack exceeds the configured bound.
pub fn activate_leader_layer(
    catalog: &BindingCatalogSnapshot,
    context_generation: u64,
    mut layers: Vec<ActiveBindingLayer>,
) -> Result<ActiveBindingLayers, Vec<super::BindingCatalogDiagnostic>> {
    let Some(layer) = catalog.layer(&LEADER_TRANSIENT_LAYER_ID.into()) else {
        return catalog.activate(context_generation, layers);
    };
    if !layers
        .iter()
        .any(|active| active.layer_id.as_str() == LEADER_TRANSIENT_LAYER_ID)
    {
        layers.push(ActiveBindingLayer::new(
            LEADER_TRANSIENT_LAYER_ID,
            layer.generation,
        ));
    }
    catalog.activate(context_generation, layers)
}

/// Replaces one default binding with a user two-stroke (or longer) binding.
///
/// The old binding is retained as a disabled replacement record, so the old
/// chord cannot fire once the user binding is accepted.
///
/// # Errors
///
/// Returns the atomic edit outcome; a rejected edit preserves the snapshot.
#[must_use]
pub fn rebind_to_user_layer(
    snapshot: &BindingCatalogSnapshot,
    registry: &ActionRegistrySnapshot,
    binding_id: &super::ActionBindingId,
    sequence: KeySequence,
    next_generation: u64,
) -> BindingEditOutcome {
    let action_id = snapshot
        .binding(binding_id)
        .map(|binding| binding.action_id.clone());
    let replacement = ActionBinding::new(
        format!("user.{}.{}", action_id.as_ref().map_or("unknown", ActionId::as_str), next_generation),
        action_id.unwrap_or_else(|| ActionId::new("unknown")),
        sequence,
        USER_BINDING_LAYER_ID,
        ActionBindingSource::new("user", ActionBindingSourceKind::UserOverride),
    );
    apply_binding_edit(
        snapshot,
        registry,
        &BindingEditCommand::Replace {
            observed_catalog_generation: snapshot.generation(),
            binding_id: binding_id.clone(),
            replacement,
        },
        next_generation,
    )
}

/// Builds a root-only contextual routing snapshot for application actions.
///
/// Each registered action gets one enabled handler in the application root.
#[must_use]
pub fn application_routing_snapshot(
    generation: u64,
    registry: &ActionRegistrySnapshot,
) -> ActionRoutingBuild {
    let context = ActionContext::root(
        APPLICATION_CONTEXT_ID,
        ActionContextKind::Application,
        generation,
    );
    let registrations = registry
        .actions()
        .iter()
        .map(|action| {
            ActionHandlerRegistration::new(
                format!("{APPLICATION_HANDLER_PREFIX}{}", action.id.as_str()),
                action.id.clone(),
                ActionContextId::new(APPLICATION_CONTEXT_ID),
                generation,
            )
        })
        .collect();
    super::accept_contextual_action_snapshot(
        ActionRoutingCandidate::new(
            generation,
            ActionContextId::new(APPLICATION_CONTEXT_ID),
            vec![context],
            registrations,
        ),
        registry,
        None,
        None,
    )
}

/// One generation-bound leader menu selection.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LeaderCatalogSelection {
    /// Selected action identity.
    pub action_id: ActionId,
    /// Catalog generation observed when the menu opened.
    pub catalog_generation: u64,
    /// Context generation observed when the menu opened.
    pub context_generation: u64,
}

/// Outcome of routing a leader menu selection.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LeaderSelectionOutcome {
    /// Selection resolved through the accepted catalog and contextual route.
    Resolved(super::ResolvedBindingDispatch),
    /// The menu observed an old catalog or context generation.
    Stale(String),
    /// No active binding represents the selected action.
    Unbound,
}

/// Routes one leader selection through the accepted catalog and router.
#[must_use]
pub fn dispatch_leader_selection(
    routing: &super::ActionRoutingSnapshot,
    catalog: &BindingCatalogSnapshot,
    active: &ActiveBindingLayers,
    selection: &LeaderCatalogSelection,
    renderer: super::ActionRendererAdapter,
) -> LeaderSelectionOutcome {
    if selection.catalog_generation != catalog.generation()
        || selection.context_generation != active.context_generation()
    {
        return LeaderSelectionOutcome::Stale(
            "leader selection observes a stale catalog or context generation".to_string(),
        );
    }
    let Some(binding) = active_binding_for_action(catalog, active, &selection.action_id) else {
        return LeaderSelectionOutcome::Unbound;
    };
    leader_dispatch(routing, catalog, active, binding, renderer)
}

fn leader_dispatch(
    routing: &super::ActionRoutingSnapshot,
    catalog: &BindingCatalogSnapshot,
    active: &ActiveBindingLayers,
    binding: &ActionBinding,
    renderer: super::ActionRendererAdapter,
) -> LeaderSelectionOutcome {
    let resolved = ResolvedActionBinding {
        sequence: binding.sequence.clone(),
        binding_id: binding.id.clone(),
        action_id: binding.action_id.clone(),
        layer_id: binding.layer_id.clone(),
        source: binding.source.clone(),
        catalog_generation: catalog.generation(),
        context_generation: active.context_generation(),
    };
    LeaderSelectionOutcome::Resolved(super::dispatch_resolved_binding(
        routing, catalog, active, &resolved, renderer,
    ))
}

fn active_binding_for_action<'a>(
    catalog: &'a BindingCatalogSnapshot,
    active: &ActiveBindingLayers,
    action_id: &ActionId,
) -> Option<&'a ActionBinding> {
    let active_layers = active
        .layers()
        .iter()
        .map(|layer| layer.layer_id.clone())
        .collect::<Vec<_>>();
    let mut candidates = catalog
        .bindings()
        .iter()
        .filter(|binding| &binding.action_id == action_id && binding.enabled)
        .filter(|binding| active_layers.contains(&binding.layer_id))
        .collect::<Vec<_>>();
    candidates.sort_by(|left, right| {
        layer_precedence(catalog, &right.layer_id)
            .cmp(&layer_precedence(catalog, &left.layer_id))
            .then_with(|| left.id.cmp(&right.id))
    });
    candidates.into_iter().next()
}

fn layer_precedence(catalog: &BindingCatalogSnapshot, layer_id: &super::BindingLayerId) -> i16 {
    catalog
        .layer(layer_id)
        .map_or(i16::MIN, |layer| layer.precedence)
}

/// Returns the neutral label for an accepted sequence.
#[must_use]
pub fn sequence_label(sequence: &KeySequence) -> String {
    sequence.canonical_label()
}

/// Returns the neutral label for one logical stroke.
#[must_use]
pub fn stroke_label(stroke: &LogicalKeystroke) -> String {
    stroke.canonical_label()
}

/// Build failure for a [`CatalogInput`] authority.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CatalogInputBuildError {
    /// The action registry rejected one or more descriptors.
    Registry(Vec<super::ActionRegistryIssue>),
    /// The binding catalog rejected one or more bindings or layers.
    Catalog(Vec<super::BindingCatalogDiagnostic>),
    /// The contextual router rejected the application root snapshot.
    Routing(Vec<super::RoutingDiagnostic>),
}

/// Observable result of one logical stroke through a [`CatalogInput`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CatalogInputOutcome {
    /// A complete binding resolved and passed contextual dispatch.
    Invoked {
        /// Invoked action identity.
        action_id: ActionId,
        /// Binding and contextual-route receipt.
        dispatch: super::ResolvedBindingDispatch,
    },
    /// A valid prefix is waiting for the next stroke.
    Pending(Vec<super::PendingContinuation>),
    /// The catalog or context generations advanced past the input surface.
    Stale(String),
    /// No active binding accepts the stroke.
    Unbound,
    /// Renderer input was unsupported and prior state was preserved.
    Unsupported(String),
    /// Equal precedence made the sequence ambiguous.
    Ambiguous(Vec<super::ActionBindingId>),
    /// Modal or enablement policy blocked the sequence.
    Blocked(String),
}

/// One accepted catalog, active-layer stack, router, and pending sequence.
///
/// This is the shared application input authority: renderers normalize physical
/// input and map [`CatalogInputOutcome`] into their own messages. It stores no
/// callbacks, clocks, executors, or renderer events.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CatalogInput {
    registry: ActionRegistrySnapshot,
    catalog: BindingCatalogSnapshot,
    active: ActiveBindingLayers,
    routing: super::ActionRoutingSnapshot,
    state: super::KeySequenceState,
    generation: u64,
    renderer: super::ActionRendererAdapter,
}

impl CatalogInput {
    /// Builds one application input authority from descriptors and defaults.
    ///
    /// # Errors
    ///
    /// Returns registry, catalog, or routing diagnostics when the supplied
    /// descriptors/defaults do not form an accepted snapshot.
    pub fn new(
        actions: Vec<super::ActionDescriptor>,
        defaults: BindingCatalogBuilder,
        context_generation: u64,
        renderer: super::ActionRendererAdapter,
    ) -> Result<Self, CatalogInputBuildError> {
        let registry_build = super::build_registry(actions);
        if !registry_build.is_valid() {
            return Err(CatalogInputBuildError::Registry(registry_build.issues));
        }
        let registry = registry_build.snapshot;
        let generation = defaults.generation();
        let catalog_build = super::accept_binding_catalog(
            defaults.with_user_layer().candidate(),
            &registry,
            None,
        );
        let catalog = catalog_build
            .snapshot
            .ok_or(CatalogInputBuildError::Catalog(catalog_build.diagnostics))?;
        let active = catalog
            .activate(
                context_generation,
                vec![
                    ActiveBindingLayer::new(APPLICATION_DEFAULT_LAYER_ID, generation),
                    ActiveBindingLayer::new(USER_BINDING_LAYER_ID, generation),
                ],
            )
            .map_err(CatalogInputBuildError::Catalog)?;
        let routing_build = application_routing_snapshot(context_generation, &registry);
        let routing = routing_build
            .snapshot
            .ok_or(CatalogInputBuildError::Routing(routing_build.diagnostics))?;
        Ok(Self {
            registry,
            catalog,
            active,
            routing,
            state: super::KeySequenceState::default(),
            generation,
            renderer,
        })
    }

    /// Returns the accepted registry.
    #[must_use]
    pub const fn registry(&self) -> &ActionRegistrySnapshot {
        &self.registry
    }

    /// Returns the accepted binding catalog.
    #[must_use]
    pub const fn catalog(&self) -> &BindingCatalogSnapshot {
        &self.catalog
    }

    /// Returns the accepted active layers.
    #[must_use]
    pub const fn active(&self) -> &ActiveBindingLayers {
        &self.active
    }

    /// Returns the accepted application routing snapshot.
    #[must_use]
    pub const fn routing(&self) -> &super::ActionRoutingSnapshot {
        &self.routing
    }

    /// Returns the catalog generation consumed by input.
    #[must_use]
    pub const fn catalog_generation(&self) -> u64 {
        self.catalog.generation()
    }

    /// Returns the context generation consumed by input.
    #[must_use]
    pub const fn context_generation(&self) -> u64 {
        self.active.context_generation()
    }

    /// Returns the renderer provenance used for dispatch receipts.
    #[must_use]
    pub const fn renderer(&self) -> super::ActionRendererAdapter {
        self.renderer
    }

    /// Clears any pending prefix.
    pub fn reset(&mut self) {
        self.state = super::KeySequenceState::default();
    }

    /// Feeds one normalized logical stroke through reduce and contextual dispatch.
    pub fn push_stroke(&mut self, stroke: &LogicalKeystroke) -> CatalogInputOutcome {
        let transition = super::reduce_key_sequence(
            &self.state,
            &super::KeySequenceInput::Stroke {
                stroke: stroke.clone(),
                observed_catalog_generation: self.catalog.generation(),
                observed_context_generation: self.active.context_generation(),
            },
            &self.catalog,
            &self.registry,
            &self.active,
        );
        self.state = transition.state.clone();
        match transition.outcome {
            super::KeySequenceReducerOutcome::Resolved(binding) => {
                let dispatch = super::dispatch_resolved_binding(
                    &self.routing,
                    &self.catalog,
                    &self.active,
                    &binding,
                    self.renderer,
                );
                if dispatch.invocation.is_none() {
                    return CatalogInputOutcome::Stale(
                        dispatch
                            .diagnostic
                            .clone()
                            .unwrap_or_else(|| "binding dispatch observed stale authority".to_string()),
                    );
                }
                CatalogInputOutcome::Invoked {
                    action_id: binding.action_id,
                    dispatch,
                }
            }
            super::KeySequenceReducerOutcome::Pending(continuations) => {
                CatalogInputOutcome::Pending(continuations)
            }
            super::KeySequenceReducerOutcome::Unbound => CatalogInputOutcome::Unbound,
            super::KeySequenceReducerOutcome::Stale(reason) => CatalogInputOutcome::Stale(reason),
            super::KeySequenceReducerOutcome::Unsupported(reason) => {
                CatalogInputOutcome::Unsupported(reason)
            }
            super::KeySequenceReducerOutcome::Ambiguous(ids) => {
                CatalogInputOutcome::Ambiguous(ids)
            }
            super::KeySequenceReducerOutcome::Blocked(reason) => CatalogInputOutcome::Blocked(reason),
            super::KeySequenceReducerOutcome::Cancelled
            | super::KeySequenceReducerOutcome::Expired
            | super::KeySequenceReducerOutcome::Reset => CatalogInputOutcome::Unbound,
        }
    }

    /// Cancels a pending sequence with the observed generations.
    pub fn cancel(&mut self) -> CatalogInputOutcome {
        let transition = super::reduce_key_sequence(
            &self.state,
            &super::KeySequenceInput::Cancel {
                observed_catalog_generation: self.catalog.generation(),
                observed_context_generation: self.active.context_generation(),
            },
            &self.catalog,
            &self.registry,
            &self.active,
        );
        self.state = transition.state.clone();
        match transition.outcome {
            super::KeySequenceReducerOutcome::Stale(reason) => CatalogInputOutcome::Stale(reason),
            _ => CatalogInputOutcome::Unbound,
        }
    }

    /// Rebinds one accepted default to a user sequence and advances generations.
    ///
    /// # Errors
    ///
    /// Returns the atomic edit outcome; a rejected edit preserves the current
    /// catalog, routing snapshot, active layers, and pending state.
    pub fn rebind(
        &mut self,
        binding_id: &super::ActionBindingId,
        sequence: KeySequence,
    ) -> BindingEditOutcome {
        let next_generation = self.generation.saturating_add(1);
        let outcome = rebind_to_user_layer(
            &self.catalog,
            &self.registry,
            binding_id,
            sequence,
            next_generation,
        );
        if !outcome.accepted {
            return outcome;
        }
        self.generation = next_generation;
        self.catalog = outcome.snapshot.clone();
        let application_generation = self
            .catalog
            .layer(&APPLICATION_DEFAULT_LAYER_ID.into())
            .map_or(next_generation, |layer| layer.generation);
        let user_generation = self
            .catalog
            .layer(&USER_BINDING_LAYER_ID.into())
            .map_or(next_generation, |layer| layer.generation);
        self.active = self
            .catalog
            .activate(
                next_generation,
                vec![
                    ActiveBindingLayer::new(APPLICATION_DEFAULT_LAYER_ID, application_generation),
                    ActiveBindingLayer::new(USER_BINDING_LAYER_ID, user_generation),
                ],
            )
            .expect("replacement catalog retains accepted layers");
        let routing_build = application_routing_snapshot(next_generation, &self.registry);
        self.routing = routing_build
            .snapshot
            .expect("registry actions accepted in the previous routing snapshot");
        self.reset();
        outcome
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::action_registry::{
        ActionDescriptor, ActionRendererAdapter, ActionSource, BindingResolutionOutcome,
        KeySequenceState, KeySequenceInput, build_registry, reduce_key_sequence,
        resolve_key_sequence,
    };

    fn registry() -> ActionRegistrySnapshot {
        build_registry(vec![
            ActionDescriptor::new("workspace.save", "Save", ActionSource::new("test")),
            ActionDescriptor::new("workspace.open", "Open", ActionSource::new("test")),
        ])
        .snapshot
    }

    fn catalog(generation: u64) -> BindingCatalogSnapshot {
        let candidate = BindingCatalogBuilder::application_defaults(generation)
            .with_user_layer()
            .with_leader_layer()
            .bind(
                APPLICATION_DEFAULT_LAYER_ID,
                "workspace.save",
                "Ctrl+s",
            )
            .expect("default save binding")
            .bind(
                APPLICATION_DEFAULT_LAYER_ID,
                "workspace.open",
                "Ctrl+o",
            )
            .expect("default open binding")
            .candidate();
        let build = super::super::accept_binding_catalog(candidate, &registry(), None);
        assert!(build.diagnostics.is_empty(), "{:?}", build.diagnostics);
        build.snapshot.expect("accepted catalog")
    }

    fn active(catalog: &BindingCatalogSnapshot, generation: u64) -> ActiveBindingLayers {
        catalog
            .activate(
                generation,
                vec![
                    ActiveBindingLayer::new(APPLICATION_DEFAULT_LAYER_ID, generation),
                    ActiveBindingLayer::new(USER_BINDING_LAYER_ID, generation),
                ],
            )
            .expect("active layers")
    }

    #[test]
    fn defaults_live_in_the_accepted_catalog_layer() {
        let catalog = catalog(1);
        assert!(catalog.layer(&APPLICATION_DEFAULT_LAYER_ID.into()).is_some());
        assert_eq!(
            catalog
                .bindings()
                .iter()
                .filter(|binding| binding.action_id.as_str() == "workspace.save")
                .count(),
            1
        );
        let active = active(&catalog, 1);
        let save = super::super::parse_key_sequence("Ctrl+s").expect("save sequence");
        let resolution = resolve_key_sequence(&catalog, &registry(), &active, &save);
        assert!(matches!(
            resolution.outcome,
            BindingResolutionOutcome::Resolved(_)
        ));
    }

    #[test]
    fn user_two_stroke_rebinding_makes_the_old_chord_inert() {
        let catalog = catalog(1);
        let save_binding = catalog
            .bindings()
            .iter()
            .find(|binding| binding.action_id.as_str() == "workspace.save")
            .expect("save binding")
            .id
            .clone();
        let sequence = super::super::parse_key_sequence("g s").expect("two-stroke sequence");
        let outcome = rebind_to_user_layer(&catalog, &registry(), &save_binding, sequence, 2);
        assert!(outcome.accepted, "{:?}", outcome.diagnostics);
        let rebound = outcome.snapshot;
        assert_eq!(rebound.generation(), 2);
        let active = catalog
            .activate(
                1,
                vec![
                    ActiveBindingLayer::new(APPLICATION_DEFAULT_LAYER_ID, 1),
                    ActiveBindingLayer::new(USER_BINDING_LAYER_ID, 1),
                ],
            )
            .expect("active layers");
        let old = super::super::parse_key_sequence("Ctrl+s").expect("old sequence");
        let new = super::super::parse_key_sequence("g s").expect("new sequence");
        assert_eq!(
            resolve_key_sequence(&rebound, &registry(), &active, &old).outcome,
            BindingResolutionOutcome::Unbound
        );
        let resolution = resolve_key_sequence(&rebound, &registry(), &active, &new);
        assert!(matches!(
            resolution.outcome,
            BindingResolutionOutcome::Resolved(_)
        ));
        let mut state = KeySequenceState::default();
        let first = reduce_key_sequence(
            &state,
            &KeySequenceInput::Stroke {
                stroke: super::super::parse_logical_stroke("g").expect("g stroke"),
                observed_catalog_generation: 2,
                observed_context_generation: 1,
            },
            &rebound,
            &registry(),
            &active,
        );
        assert!(matches!(
            first.outcome,
            super::super::KeySequenceReducerOutcome::Pending(_)
        ));
        state = first.state;
        let second = reduce_key_sequence(
            &state,
            &KeySequenceInput::Stroke {
                stroke: super::super::parse_logical_stroke("s").expect("s stroke"),
                observed_catalog_generation: 2,
                observed_context_generation: 1,
            },
            &rebound,
            &registry(),
            &active,
        );
        assert!(matches!(
            second.outcome,
            super::super::KeySequenceReducerOutcome::Resolved(_)
        ));
    }

    #[test]
    fn stale_leader_selection_produces_no_invocation() {
        let accepted = catalog(1);
        let routing = application_routing_snapshot(1, &registry());
        let routing = routing.snapshot.expect("accepted routing");
        let active = active(&accepted, 1);
        let selection = LeaderCatalogSelection {
            action_id: "workspace.save".into(),
            catalog_generation: 1,
            context_generation: 1,
        };
        let fresh = dispatch_leader_selection(
            &routing,
            &accepted,
            &active,
            &selection,
            ActionRendererAdapter::Subwayrat,
        );
        let LeaderSelectionOutcome::Resolved(dispatch) = fresh else {
            panic!("fresh leader selection should dispatch");
        };
        assert!(dispatch.invocation.is_some());

        let advanced = catalog(2);
        let stale = dispatch_leader_selection(
            &routing,
            &advanced,
            &active,
            &selection,
            ActionRendererAdapter::Subwayrat,
        );
        assert!(matches!(stale, LeaderSelectionOutcome::Stale(_)));
    }

    #[test]
    fn catalog_input_rebinds_two_strokes_and_the_old_chord_is_inert() {
        let actions = vec![
            ActionDescriptor::new("workspace.save", "Save", ActionSource::new("test")),
            ActionDescriptor::new("workspace.open", "Open", ActionSource::new("test")),
        ];
        let defaults = BindingCatalogBuilder::application_defaults(1)
            .bind(
                APPLICATION_DEFAULT_LAYER_ID,
                "workspace.save",
                "Ctrl+s",
            )
            .expect("save binding");
        let mut input =
            CatalogInput::new(actions, defaults, 1, ActionRendererAdapter::Subwayrat)
                .expect("accepted application input");
        let save_binding = input
            .catalog()
            .bindings()
            .iter()
            .find(|binding| binding.action_id.as_str() == "workspace.save")
            .expect("save binding")
            .id
            .clone();
        let outcome = input.rebind(
            &save_binding,
            super::super::parse_key_sequence("g s").expect("two-stroke sequence"),
        );
        assert!(outcome.accepted, "{:?}", outcome.diagnostics);

        let old = input.push_stroke(&super::super::parse_logical_stroke("s").expect("s"));
        assert_eq!(old, CatalogInputOutcome::Unbound);
        let first = input.push_stroke(&super::super::parse_logical_stroke("g").expect("g"));
        assert!(matches!(first, CatalogInputOutcome::Pending(_)));
        let second = input.push_stroke(&super::super::parse_logical_stroke("s").expect("s"));
        let CatalogInputOutcome::Invoked { action_id, dispatch } = second else {
            panic!("two-stroke sequence should invoke save");
        };
        assert_eq!(action_id.as_str(), "workspace.save");
        assert!(dispatch.invocation.is_some());
    }
}
