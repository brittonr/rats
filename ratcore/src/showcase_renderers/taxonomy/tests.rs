fn issue_codes(
    outcome: &super::RendererPolicyReport,
) -> std::collections::BTreeSet<super::RendererPolicyIssueCode> {
    outcome.issues.iter().map(|issue| issue.code).collect()
}

#[test]
fn built_in_registry_and_named_scopes_are_valid_and_ordered() {
    let registry = super::built_in_renderer_registry();
    assert!(super::validate_renderer_registry(&registry).is_valid());
    for scope_name in [
        super::BuiltInRendererScope::GeneralParityFamilies,
        super::BuiltInRendererScope::FixtureParityFamilies,
        super::BuiltInRendererScope::SnapshotVisualAdapters,
        super::BuiltInRendererScope::FullMouseTargets,
        super::BuiltInRendererScope::BrowserTargets,
        super::BuiltInRendererScope::EmbeddedRatzillaTargets,
        super::BuiltInRendererScope::IcedTarget,
        super::BuiltInRendererScope::IcedEvidenceAdapters,
    ] {
        let scope = super::built_in_renderer_scope(scope_name);
        assert!(super::validate_renderer_scope(&registry, &scope).is_valid());
    }
    let general =
        super::built_in_renderer_scope(super::BuiltInRendererScope::GeneralParityFamilies);
    assert_eq!(general.members[0].as_str(), super::FAMILY_SUBWAYRAT);
    assert_eq!(general.members[1].as_str(), super::FAMILY_METEORITE);
    assert_eq!(general.members[2].as_str(), super::FAMILY_ICED);
    assert_eq!(general.members.len(), 3);
    let embedded =
        super::built_in_renderer_scope(super::BuiltInRendererScope::EmbeddedRatzillaTargets);
    assert_eq!(embedded.members.len(), 4);
    assert!(
        !embedded
            .members
            .iter()
            .any(|member| member.as_str() == "iced-native")
    );
}

#[test]
fn equal_text_target_and_adapter_keep_nominal_identity() {
    let registry = super::built_in_renderer_registry();
    let target = super::RendererSubject::Target(super::RendererTargetId::new("meteorite-dom"));
    let adapter =
        super::RendererSubject::EvidenceAdapter(super::EvidenceAdapterId::new("meteorite-dom"));
    assert_eq!(target.as_str(), adapter.as_str());
    assert_ne!(target.kind(), adapter.kind());
    assert!(
        registry
            .target(&super::RendererTargetId::new("meteorite-dom"))
            .is_some()
    );
    assert!(
        registry
            .evidence_adapter(&super::EvidenceAdapterId::new("meteorite-dom"))
            .is_some()
    );
}

#[test]
fn malformed_registry_reports_identity_parent_mapping_and_lifecycle_failures() {
    let registry = super::RendererRegistry::new()
        .with_family(super::RendererFamilyDescriptor::new(
            "",
            "",
            super::RendererLifecycle::Retired,
        ))
        .with_family(super::RendererFamilyDescriptor::new(
            "duplicate",
            "First",
            super::RendererLifecycle::Experimental,
        ))
        .with_family(super::RendererFamilyDescriptor::new(
            "duplicate",
            "Second",
            super::RendererLifecycle::Maintained,
        ))
        .with_target(super::RendererTargetDescriptor::new(
            "orphan",
            "missing-family",
            "Orphan",
            super::RendererLifecycle::Maintained,
        ))
        .with_target(super::RendererTargetDescriptor::new(
            "orphan",
            "duplicate",
            "Duplicate target",
            super::RendererLifecycle::Maintained,
        ))
        .with_evidence_adapter(super::EvidenceAdapterDescriptor::new(
            "visual-a",
            "orphan",
            super::EvidenceRole::VisualSnapshot,
            "Visual A",
            super::RendererLifecycle::Maintained,
        ))
        .with_evidence_adapter(super::EvidenceAdapterDescriptor::new(
            "visual-b",
            "orphan",
            super::EvidenceRole::VisualSnapshot,
            "Visual B",
            super::RendererLifecycle::Maintained,
        ))
        .with_evidence_adapter(super::EvidenceAdapterDescriptor::new(
            "missing-target",
            "unknown-target",
            super::EvidenceRole::RouteSummary,
            "Missing target",
            super::RendererLifecycle::Maintained,
        ));
    let outcome = super::validate_renderer_registry(&registry);
    let codes = issue_codes(&outcome);
    assert!(codes.contains(&super::RendererPolicyIssueCode::EmptyIdentity));
    assert!(codes.contains(&super::RendererPolicyIssueCode::RetiredWithoutReason));
    assert!(codes.contains(&super::RendererPolicyIssueCode::DuplicateFamily));
    assert!(codes.contains(&super::RendererPolicyIssueCode::DuplicateTarget));
    assert!(codes.contains(&super::RendererPolicyIssueCode::UnknownFamily));
    assert!(codes.contains(&super::RendererPolicyIssueCode::UnknownTarget));
    assert!(codes.contains(&super::RendererPolicyIssueCode::DuplicateEvidenceMapping));
    assert!(codes.contains(&super::RendererPolicyIssueCode::LifecycleMismatch));
    assert!(outcome.issues.windows(2).all(|pair| pair[0] <= pair[1]));
}

#[test]
fn malformed_scope_rejects_empty_duplicate_unknown_wrong_kind_and_retired_members() {
    let registry = super::built_in_renderer_registry().with_family(
        super::RendererFamilyDescriptor::new(
            "retired",
            "Retired",
            super::RendererLifecycle::Retired,
        )
        .with_reason("superseded"),
    );
    let scope = super::RendererRequirementScope::new(
        "scope.invalid",
        super::RendererSubjectKind::Family,
        super::RendererScopeCompletion::Maintained,
    )
    .with_member(super::RendererSubject::Family(
        super::RendererFamilyId::new("retired"),
    ))
    .with_member(super::RendererSubject::Family(
        super::RendererFamilyId::new("missing"),
    ))
    .with_member(super::RendererSubject::Target(
        super::RendererTargetId::new(super::TARGET_METEORITE_DOM),
    ))
    .with_member(super::RendererSubject::Family(
        super::RendererFamilyId::new("missing"),
    ));
    let outcome = super::validate_renderer_scope(&registry, &scope);
    let codes = issue_codes(&outcome);
    assert!(codes.contains(&super::RendererPolicyIssueCode::RetiredScopeMember));
    assert!(codes.contains(&super::RendererPolicyIssueCode::UnknownScopeMember));
    assert!(codes.contains(&super::RendererPolicyIssueCode::WrongScopeMemberKind));
    assert!(codes.contains(&super::RendererPolicyIssueCode::DuplicateScopeMember));

    let empty = super::RendererRequirementScope::new(
        "",
        super::RendererSubjectKind::Target,
        super::RendererScopeCompletion::Maintained,
    );
    assert!(
        issue_codes(&super::validate_renderer_scope(&registry, &empty))
            .contains(&super::RendererPolicyIssueCode::EmptyScope)
    );
}

#[test]
fn scoped_cells_reject_missing_duplicate_out_of_scope_and_incomplete_evidence() {
    let registry =
        super::built_in_renderer_registry().with_family(super::RendererFamilyDescriptor::new(
            "probe",
            "Probe",
            super::RendererLifecycle::Maintained,
        ));
    let scope = super::built_in_renderer_scope(super::BuiltInRendererScope::GeneralParityFamilies);
    let subwayrat =
        super::RendererSubject::Family(super::RendererFamilyId::new(super::FAMILY_SUBWAYRAT));
    let rows = vec![
        super::ScopedRendererCell::new(subwayrat.clone(), super::RendererCellStatus::Complete),
        super::ScopedRendererCell::new(subwayrat, super::RendererCellStatus::Unsupported),
        super::ScopedRendererCell::new(
            super::RendererSubject::Family(super::RendererFamilyId::new("probe")),
            super::RendererCellStatus::Missing,
        ),
    ];
    let outcome = super::validate_scoped_renderer_cells(&registry, &scope, &rows);
    let codes = issue_codes(&outcome);
    assert!(codes.contains(&super::RendererPolicyIssueCode::DuplicateCell));
    assert!(codes.contains(&super::RendererPolicyIssueCode::MissingRequiredCell));
    assert!(codes.contains(&super::RendererPolicyIssueCode::OutOfScopeCell));
    assert!(codes.contains(&super::RendererPolicyIssueCode::MissingEvidence));
    assert!(codes.contains(&super::RendererPolicyIssueCode::MissingUnsupportedReason));
    assert!(codes.contains(&super::RendererPolicyIssueCode::MissingNextAction));
    assert!(codes.contains(&super::RendererPolicyIssueCode::CellOrderMismatch));
}

#[test]
fn iced_is_maintained_and_named_by_the_maintained_scopes_in_order() {
    let registry = super::built_in_renderer_registry();
    let family = registry
        .family(&super::RendererFamilyId::new(super::FAMILY_ICED))
        .expect("the Iced family is registered");
    assert_eq!(family.lifecycle, super::RendererLifecycle::Maintained);
    let target = registry
        .target(&super::RendererTargetId::new(super::TARGET_ICED_NATIVE))
        .expect("the Iced target is registered");
    assert_eq!(target.lifecycle, super::RendererLifecycle::Maintained);
    assert_eq!(target.family.as_str(), super::FAMILY_ICED);

    let adapters = [
        (super::ADAPTER_ICED_COMPILE, super::EvidenceRole::Compile),
        (super::ADAPTER_ICED_REPLAY, super::EvidenceRole::PureReplay),
        (
            super::ADAPTER_ICED_SEMANTIC,
            super::EvidenceRole::SemanticProjection,
        ),
        (
            super::ADAPTER_ICED_NATIVE_SMOKE,
            super::EvidenceRole::NativeRenderSmoke,
        ),
        (
            super::ADAPTER_ICED_VISUAL,
            super::EvidenceRole::VisualSnapshot,
        ),
    ];
    for (id, role) in adapters {
        let adapter = registry
            .evidence_adapter(&super::EvidenceAdapterId::new(id))
            .unwrap_or_else(|| panic!("{id} is registered"));
        assert_eq!(
            adapter.lifecycle,
            super::RendererLifecycle::Maintained,
            "{id}"
        );
        assert_eq!(adapter.role, role, "{id} keeps its own role");
        assert_eq!(adapter.target.as_str(), super::TARGET_ICED_NATIVE, "{id}");
    }

    let target_scope = super::built_in_renderer_scope(super::BuiltInRendererScope::IcedTarget);
    assert_eq!(target_scope.id, "iced.target");
    assert_eq!(
        target_scope.completion,
        super::RendererScopeCompletion::Maintained
    );
    assert_eq!(
        target_scope
            .members
            .iter()
            .map(super::RendererSubject::as_str)
            .collect::<Vec<_>>(),
        [super::TARGET_ICED_NATIVE]
    );
    let evidence_scope =
        super::built_in_renderer_scope(super::BuiltInRendererScope::IcedEvidenceAdapters);
    assert_eq!(evidence_scope.id, "iced.evidence");
    assert_eq!(
        evidence_scope.completion,
        super::RendererScopeCompletion::Maintained
    );
    assert_eq!(
        evidence_scope
            .members
            .iter()
            .map(super::RendererSubject::as_str)
            .collect::<Vec<_>>(),
        adapters.map(|(id, _)| id)
    );

    for (name, scope) in [
        (
            "renderer-parity.default",
            super::BuiltInRendererScope::GeneralParityFamilies,
        ),
        (
            "showcase-fixtures.default",
            super::BuiltInRendererScope::FixtureParityFamilies,
        ),
    ] {
        let scope = super::built_in_renderer_scope(scope);
        assert_eq!(scope.id, name);
        assert_eq!(
            scope
                .members
                .iter()
                .map(super::RendererSubject::as_str)
                .collect::<Vec<_>>(),
            [
                super::FAMILY_SUBWAYRAT,
                super::FAMILY_METEORITE,
                super::FAMILY_ICED
            ],
            "{name} requires Iced after the two existing families"
        );
    }
}

#[test]
fn only_the_iced_visual_adapter_joins_the_visual_snapshot_scope() {
    let visual =
        super::built_in_renderer_scope(super::BuiltInRendererScope::SnapshotVisualAdapters);
    assert_eq!(visual.id, "snapshot-docs.visual");
    assert_eq!(
        visual
            .members
            .iter()
            .map(super::RendererSubject::as_str)
            .collect::<Vec<_>>(),
        [
            super::ADAPTER_SUBWAYRAT_TYPST,
            super::ADAPTER_METEORITE_DOM,
            super::ADAPTER_ICED_VISUAL
        ]
    );
    for other in [
        super::ADAPTER_ICED_COMPILE,
        super::ADAPTER_ICED_REPLAY,
        super::ADAPTER_ICED_SEMANTIC,
        super::ADAPTER_ICED_NATIVE_SMOKE,
    ] {
        assert!(
            visual.members.iter().all(|member| member.as_str() != other),
            "{other} cannot satisfy the visual role"
        );
    }
}

/// A registry with one experimental family, target, and visual adapter next to the built-ins.
fn registry_with_experimental_probe() -> super::RendererRegistry {
    super::built_in_renderer_registry()
        .with_family(super::RendererFamilyDescriptor::new(
            "probe",
            "Probe",
            super::RendererLifecycle::Experimental,
        ))
        .with_target(super::RendererTargetDescriptor::new(
            "probe-native",
            "probe",
            "Probe native",
            super::RendererLifecycle::Experimental,
        ))
        .with_evidence_adapter(super::EvidenceAdapterDescriptor::new(
            "probe-visual",
            "probe-native",
            super::EvidenceRole::VisualSnapshot,
            "Probe snapshot",
            super::RendererLifecycle::Experimental,
        ))
}

#[test]
fn an_experimental_target_stays_isolated_to_an_explicit_experimental_scope() {
    let registry = registry_with_experimental_probe();
    let member = || super::RendererSubject::Target(super::RendererTargetId::new("probe-native"));
    let experimental = super::RendererRequirementScope::new(
        "probe.target",
        super::RendererSubjectKind::Target,
        super::RendererScopeCompletion::Experimental,
    )
    .with_member(member());
    let maintained = super::RendererRequirementScope::new(
        "global.invalid",
        super::RendererSubjectKind::Target,
        super::RendererScopeCompletion::Maintained,
    )
    .with_member(member());
    assert!(super::validate_renderer_scope(&registry, &experimental).is_valid());
    assert!(
        issue_codes(&super::validate_renderer_scope(&registry, &maintained))
            .contains(&super::RendererPolicyIssueCode::ExperimentalInMaintainedScope)
    );
    let embedded =
        super::built_in_renderer_scope(super::BuiltInRendererScope::EmbeddedRatzillaTargets);
    assert_eq!(embedded.members.len(), 4);
    assert!(
        embedded
            .members
            .iter()
            .all(|member| member.as_str() != "probe-native"),
        "registering an experimental target never edits a built-in scope"
    );
}

#[test]
fn an_experimental_adapter_cannot_join_a_maintained_visual_scope() {
    let registry = registry_with_experimental_probe();
    let scope = super::RendererRequirementScope::new(
        "snapshot-docs.invalid",
        super::RendererSubjectKind::EvidenceAdapter,
        super::RendererScopeCompletion::Maintained,
    )
    .with_member(super::RendererSubject::EvidenceAdapter(
        super::EvidenceAdapterId::new("probe-visual"),
    ));
    assert!(
        issue_codes(&super::validate_renderer_scope(&registry, &scope))
            .contains(&super::RendererPolicyIssueCode::ExperimentalInMaintainedScope)
    );
}
