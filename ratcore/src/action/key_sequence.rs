//! Renderer-neutral layered key-sequence catalogs, resolution, and editing.
//!
//! Physical keyboard events, clocks, action callbacks, and executors remain in
//! renderer/application shells. This module accepts only logical key values and
//! returns immutable snapshots, deterministic projections, or route receipts.

semantic_string_id! {
    /// Stable identity for one action binding.
    pub struct ActionBindingId;
}

semantic_string_id! {
    /// Stable identity for one binding layer.
    pub struct BindingLayerId;
}

#[path = "key_sequence/adapters.rs"]
mod adapters;
#[path = "key_sequence/catalog.rs"]
mod catalog;
#[path = "key_sequence/dispatch.rs"]
mod dispatch;
#[path = "key_sequence/editing.rs"]
mod editing;
#[path = "key_sequence/introspection.rs"]
mod introspection;
#[path = "key_sequence/logical.rs"]
mod logical;
#[path = "key_sequence/reducer.rs"]
mod reducer;
#[path = "key_sequence/replay.rs"]
mod replay;
#[path = "key_sequence/resolution.rs"]
mod resolution;
#[path = "key_sequence/surfaces.rs"]
mod surfaces;
#[path = "key_sequence/validation.rs"]
mod validation;

pub use adapters::{
    KeyAdapterDiagnostic, KeyAdapterDiagnosticCode, KeyCapabilityStatus, RendererKeyCapabilities,
    RendererKeyInput, normalize_renderer_key_input,
};
pub use catalog::{
    ActionBinding, ActionBindingSource, ActionBindingSourceKind, ActiveBindingLayer,
    ActiveBindingLayers, BindingCatalogBuild, BindingCatalogCandidate, BindingCatalogDiagnostic,
    BindingCatalogDiagnosticCode, BindingCatalogLimits, BindingCatalogSnapshot, BindingLayer,
    BindingLayerKind, ReservedKeySequence, accept_binding_catalog,
    binding_catalog_from_registry_defaults,
};
pub use dispatch::{ResolvedBindingDispatch, dispatch_resolved_binding};
pub use editing::{
    BindingEditCommand, BindingEditOutcome, SequenceCapture, SequenceCaptureDiagnostic,
    SequenceCaptureOutcome, apply_binding_edit,
};
pub use introspection::{
    BindingInspection, BindingInspectionState, DescribeSequenceProjection, RendererBindingSupport,
    describe_key_sequence, where_is_action,
};
pub use logical::{
    KeyModifier, KeySequence, KeySequenceDiagnostic, KeySequenceDiagnosticCode, LogicalKey,
    LogicalKeystroke, parse_key_sequence, parse_logical_stroke,
};
pub use reducer::{
    KeySequenceInput, KeySequenceReducerOutcome, KeySequenceState, KeySequenceTransition,
    reduce_key_sequence,
};
pub use replay::{
    KeySequenceReplay, KeySequenceReplayReceipt, KeySequenceReplayStep, replay_key_sequences,
};
pub use resolution::{
    BindingConsideration, BindingDecision, BindingResolution, BindingResolutionOutcome,
    BindingResolutionProvenance, PendingContinuation, ResolvedActionBinding, resolve_key_sequence,
};
pub use surfaces::{ActionBindingsProjection, BindingCommandViews, project_binding_command_views};

#[cfg(test)]
#[path = "key_sequence/tests.rs"]
mod tests;
