//! Pure renderer identity, lifecycle, scope, and evidence policy.

#[path = "taxonomy/checks.rs"]
mod checks;
#[path = "taxonomy/data.rs"]
mod data;
#[path = "taxonomy/model.rs"]
mod model;

pub use checks::{
    RendererPolicyIssue, RendererPolicyIssueCode, RendererPolicyReport, validate_renderer_registry,
    validate_renderer_scope, validate_scoped_renderer_cells,
};
pub use data::{
    ADAPTER_ICED_COMPILE, ADAPTER_ICED_NATIVE_SMOKE, ADAPTER_ICED_REPLAY, ADAPTER_ICED_SEMANTIC,
    ADAPTER_ICED_VISUAL, ADAPTER_METEORITE_DOM, ADAPTER_SUBWAYRAT_TYPST, BuiltInRendererScope,
    FAMILY_ICED, FAMILY_METEORITE, FAMILY_SUBWAYRAT, TARGET_ICED_NATIVE, TARGET_METEORITE_DOM,
    TARGET_METEORITE_EMBEDDED_RATZILLA, TARGET_METEORITE_NATIVE_DOM, TARGET_SUBWAYRAT_RATZILLA,
    TARGET_SUBWAYRAT_TERMINAL, built_in_renderer_registry, built_in_renderer_scope,
};
pub use model::{
    EvidenceAdapterDescriptor, EvidenceAdapterId, EvidenceRole, RendererCellStatus,
    RendererFamilyDescriptor, RendererFamilyId, RendererLifecycle, RendererRegistry,
    RendererRequirementScope, RendererScopeCompletion, RendererScopeId, RendererSubject,
    RendererSubjectKind, RendererTargetDescriptor, RendererTargetId, ScopedRendererCell,
};

#[cfg(test)]
#[path = "taxonomy/tests.rs"]
mod tests;
