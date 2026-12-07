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
        ratcore::renderer_target_policy::EvidenceAdapterId::new("unknown-adapter"),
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
    let mut registry = ratcore::renderer_target_policy::built_in_renderer_registry();
    registry.evidence_adapters.retain(|adapter| {
        adapter.id == ratcore::renderer_target_policy::EvidenceAdapterId::new("meteorite-dom")
    });
    registry.evidence_adapters[0].target = ratcore::renderer_target_policy::RendererTargetId::new(
        ratcore::renderer_target_policy::TARGET_SUBWAYRAT_TERMINAL,
    );
    let meteorite =
        ratcore::renderer_target_policy::RendererFamilyId::new(ratcore::renderer_target_policy::FAMILY_METEORITE);
    let subwayrat =
        ratcore::renderer_target_policy::RendererFamilyId::new(ratcore::renderer_target_policy::FAMILY_SUBWAYRAT);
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
    let registry = ratcore::renderer_target_policy::built_in_renderer_registry().with_evidence_adapter(
        ratcore::renderer_target_policy::EvidenceAdapterDescriptor::new(
            "meteorite-semantic",
            ratcore::renderer_target_policy::TARGET_METEORITE_DOM,
            ratcore::renderer_target_policy::EvidenceRole::SemanticProjection,
            "Meteorite semantic summary",
            ratcore::renderer_target_policy::RendererLifecycle::Maintained,
        ),
    );
    let scope = ratcore::renderer_target_policy::RendererRequirementScope::new(
        "snapshot.semantic.invalid",
        ratcore::renderer_target_policy::RendererSubjectKind::EvidenceAdapter,
        ratcore::renderer_target_policy::RendererScopeCompletion::Maintained,
    )
    .with_member(ratcore::renderer_target_policy::RendererSubject::EvidenceAdapter(
        ratcore::renderer_target_policy::EvidenceAdapterId::new("meteorite-semantic"),
    ));
    let entry = super::super::super::SnapshotManifestEntry::for_evidence_adapter(
        FIXTURE,
        ratcore::renderer_target_policy::EvidenceAdapterId::new("meteorite-semantic"),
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
