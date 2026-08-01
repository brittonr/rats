//! Pure renderer-neutral contextual action routing.
//!
//! Context snapshots and handler registrations contain data only. A route probe
//! selects a typed registration target; application shells remain responsible
//! for mapping that target to local messages and effects.

semantic_string_id! {
    /// Stable identity for a contextual action owner.
    pub struct ActionContextId;
}

semantic_string_id! {
    /// Stable identity for one contextual handler registration.
    pub struct ActionHandlerRegistrationId;
}

semantic_string_id! {
    /// Stable identity for a typed context fact.
    pub struct ActionContextFactId;
}

mod model;
mod predicates;
mod receipts;
mod resolution;
mod surfaces;
mod validation;

pub use model::{
    ActionActivationSurface, ActionContext, ActionContextKind, ActionContextModalBoundary,
    ActionHandlerRegistration, ActionInvocation, ActionInvocationReceipt, ActionPropagation,
    ActionRendererAdapter, ActionRoute, ActionRouteConsideration, ActionRouteDecision,
    ActionRouteOutcome, ActionRouteProbe, ActionRouteProvenance, ActionRoutingBuild,
    ActionRoutingCandidate, ActionRoutingSnapshot, RoutingDiagnostic, RoutingDiagnosticCode,
};
pub use model::{ActionContextFactDefinition, ActionContextFactValue, ActionContextFactValueKind};
pub use predicates::{
    ActionContextPredicate, ActionContextPredicateEvaluation, ActionContextPredicateLimits,
    ActionStatePredicate, evaluate_action_context_predicate,
};
pub use receipts::{
    ActionRouteReplay, ActionRouteReplayReceipt, ActionRouteReplayStep, replay_action_routes,
};
pub use resolution::{invoke_action, probe_action};
pub use surfaces::{ActionRouteView, CommandViews, build_command_views};
pub use validation::accept_action_snapshot;

#[cfg(test)]
#[path = "contextual/tests.rs"]
mod tests;
