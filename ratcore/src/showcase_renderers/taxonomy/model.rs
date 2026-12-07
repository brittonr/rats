#[path = "model/catalog.rs"]
mod catalog;
#[path = "model/identity.rs"]
mod identity;
#[path = "model/requirements.rs"]
mod requirements;

pub use catalog::{
    EvidenceAdapterDescriptor, EvidenceRole, RendererFamilyDescriptor, RendererRegistry,
    RendererTargetDescriptor,
};
pub use identity::{
    EvidenceAdapterId, RendererFamilyId, RendererLifecycle, RendererScopeId, RendererSubject,
    RendererSubjectKind, RendererTargetId,
};
pub use requirements::{
    RendererCellStatus, RendererRequirementScope, RendererScopeCompletion, ScopedRendererCell,
};
