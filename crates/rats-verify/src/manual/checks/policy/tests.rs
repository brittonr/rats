const FIXTURE: &str = "dialog.policy";
const PATH: &str = "snapshots/policy.html";
const BYTES: &[u8] = b"policy snapshot";

fn fixtures() -> std::collections::BTreeSet<ratcore::showcase_fixtures::FixtureId> {
    std::collections::BTreeSet::from([ratcore::showcase_fixtures::FixtureId::new(FIXTURE)])
}

#[test]
fn unknown_evidence_adapter_is_rejected() {
    let entry = super::super::super::SnapshotManifestEntry::for_evidence_adapter(
        FIXTURE,
        crate::showcase_renderers::EvidenceAdapterId::new("unknown-adapter"),
        PATH,
        BYTES,
        super::super::super::SnapshotSize::new(1, 1),
    );
    let artifact = super::super::super::SnapshotArtifact::new(PATH, BYTES);
    let outcome = super::super::validate_snapshot_manifest(&[entry], &fixtures(), &[artifact]);
    assert!(!outcome.is_valid());
    assert!(
        outcome
            .issues
            .iter()
            .any(|issue| { issue.code == super::super::SnapshotIssueCode::UnknownEvidenceAdapter })
    );
}

#[test]
fn wrong_target_adapter_cannot_satisfy_family_evidence() {
    let mut registry = crate::showcase_renderers::built_in_renderer_registry();
    registry.evidence_adapters.retain(|adapter| {
        adapter.id == crate::showcase_renderers::EvidenceAdapterId::new("meteorite-dom")
    });
    registry.evidence_adapters[0].target = crate::showcase_renderers::RendererTargetId::new(
        crate::showcase_renderers::TARGET_SUBWAYRAT_TERMINAL,
    );
    let meteorite = crate::showcase_renderers::RendererFamilyId::new(
        crate::showcase_renderers::FAMILY_METEORITE,
    );
    let subwayrat = crate::showcase_renderers::RendererFamilyId::new(
        crate::showcase_renderers::FAMILY_SUBWAYRAT,
    );
    assert!(super::visual_adapter_for_family(&registry, &meteorite).is_none());
    let mapped = super::visual_adapter_for_family(&registry, &subwayrat);
    assert!(mapped.is_some());
    assert_eq!(
        mapped.map(|adapter| adapter.id.as_str()),
        Some("meteorite-dom")
    );
}

#[test]
fn semantic_projection_adapter_cannot_satisfy_visual_snapshot_scope() {
    let registry = crate::showcase_renderers::built_in_renderer_registry().with_evidence_adapter(
        crate::showcase_renderers::EvidenceAdapterDescriptor::new(
            "meteorite-semantic",
            crate::showcase_renderers::TARGET_METEORITE_DOM,
            crate::showcase_renderers::EvidenceRole::SemanticProjection,
            "Meteorite semantic summary",
            crate::showcase_renderers::RendererLifecycle::Maintained,
        ),
    );
    let scope = crate::showcase_renderers::RendererRequirementScope::new(
        "snapshot.semantic.invalid",
        crate::showcase_renderers::RendererSubjectKind::EvidenceAdapter,
        crate::showcase_renderers::RendererScopeCompletion::Maintained,
    )
    .with_member(crate::showcase_renderers::RendererSubject::EvidenceAdapter(
        crate::showcase_renderers::EvidenceAdapterId::new("meteorite-semantic"),
    ));
    let entry = super::super::super::SnapshotManifestEntry::for_evidence_adapter(
        FIXTURE,
        crate::showcase_renderers::EvidenceAdapterId::new("meteorite-semantic"),
        PATH,
        BYTES,
        super::super::super::SnapshotSize::new(1, 1),
    );
    let artifact = super::super::super::SnapshotArtifact::new(PATH, BYTES);
    let outcome = super::super::validate_snapshot_manifest_with_policy(
        &[entry],
        &fixtures(),
        &[artifact],
        &registry,
        &scope,
    );
    assert!(!outcome.is_valid());
    assert!(
        outcome
            .issues
            .iter()
            .any(|issue| issue.code == super::super::SnapshotIssueCode::WrongEvidenceRole)
    );
}
