fn two_family_row() -> super::super::Row {
    super::super::Row::new(
        "renderer.scope.probe",
        "renderer",
        "ratcore",
        "keep the probe isolated",
    )
    .with_renderer(
        super::super::Support::new("subwayrat", "complete").with_evidence("terminal evidence"),
    )
    .with_renderer(
        super::super::Support::new("meteorite", "complete").with_evidence("DOM evidence"),
    )
}

fn iced_complete() -> super::super::FamilySupport {
    super::super::FamilySupport::new("iced", "complete").with_evidence("iced-showcase evidence")
}

fn two_family_scope() -> crate::targeting_core::RendererRequirementScope {
    crate::targeting_core::RendererRequirementScope::new(
        "renderer.two-family",
        crate::targeting_core::RendererSubjectKind::Family,
        crate::targeting_core::RendererScopeCompletion::Maintained,
    )
    .with_member(crate::targeting_core::RendererSubject::Family(
        crate::targeting_core::RendererFamilyId::new("subwayrat"),
    ))
    .with_member(crate::targeting_core::RendererSubject::Family(
        crate::targeting_core::RendererFamilyId::new("meteorite"),
    ))
}

#[test]
fn the_default_scope_requires_an_iced_cell_after_the_existing_two() {
    let missing = super::super::validate(&[two_family_row()]);
    let issue = missing
        .issues
        .iter()
        .find(|issue| issue.code == super::super::IssueCode::MissingRendererLabel)
        .expect("a missing Iced cell is reported");
    assert_eq!(issue.feature_id, "renderer.scope.probe");
    assert_eq!(issue.subject, "iced");

    let complete = super::super::validate(&[two_family_row().with_renderer_cell(iced_complete())]);
    assert!(complete.is_valid(), "issues: {:?}", complete.issues);
}

#[test]
fn a_complete_iced_cell_needs_evidence() {
    let row =
        two_family_row().with_renderer_cell(super::super::FamilySupport::new("iced", "complete"));
    let outcome = super::super::validate(&[row]);
    let issue = outcome
        .issues
        .iter()
        .find(|issue| issue.code == super::super::IssueCode::MissingEvidence)
        .expect("a complete Iced cell without evidence is rejected");
    assert_eq!(issue.feature_id, "renderer.scope.probe");
    assert_eq!(issue.subject, "iced");
}

#[test]
fn an_unsupported_iced_cell_needs_a_reason() {
    let row = two_family_row()
        .with_renderer_cell(super::super::FamilySupport::new("iced", "unsupported"));
    let outcome = super::super::validate(&[row]);
    let issue = outcome
        .issues
        .iter()
        .find(|issue| issue.code == super::super::IssueCode::MissingReason)
        .expect("an unsupported Iced cell without a reason is rejected");
    assert_eq!(issue.subject, "iced");

    let reasoned = two_family_row().with_renderer_cell(
        super::super::FamilySupport::new("iced", "unsupported").with_reason("no Iced adapter yet"),
    );
    assert!(super::super::validate(&[reasoned]).is_valid());
}

#[test]
fn a_missing_evidence_or_reason_is_reported_once_per_cell() {
    let unevidenced =
        two_family_row().with_renderer_cell(super::super::FamilySupport::new("iced", "complete"));
    let unreasoned = two_family_row()
        .with_renderer_cell(super::super::FamilySupport::new("iced", "unsupported"));
    let unevidenced_family = two_family_row_without_evidence();

    for (row, code, subject) in [
        (
            unevidenced,
            super::super::IssueCode::MissingEvidence,
            "iced",
        ),
        (unreasoned, super::super::IssueCode::MissingReason, "iced"),
        (
            unevidenced_family,
            super::super::IssueCode::MissingEvidence,
            "subwayrat",
        ),
    ] {
        let outcome = super::super::validate(&[row]);
        let reported = outcome
            .issues
            .iter()
            .filter(|issue| issue.code == code && issue.subject == subject)
            .count();
        assert_eq!(reported, 1, "{code:?} for {subject}: {:?}", outcome.issues);
    }
}

fn two_family_row_without_evidence() -> super::super::Row {
    super::super::Row::new(
        "renderer.scope.probe",
        "renderer",
        "ratcore",
        "keep the probe isolated",
    )
    .with_renderer(super::super::Support::new("subwayrat", "complete"))
    .with_renderer(
        super::super::Support::new("meteorite", "complete").with_evidence("DOM evidence"),
    )
    .with_renderer_cell(iced_complete())
}

#[test]
fn a_partial_or_missing_iced_cell_needs_the_row_to_name_a_next_action() {
    for status in ["partial", "missing"] {
        let planned = super::super::Row::new("renderer.scope.gap", "renderer", "ratcore", "adapt")
            .with_renderer(
                super::super::Support::new("subwayrat", "complete").with_evidence("terminal"),
            )
            .with_renderer(super::super::Support::new("meteorite", "complete").with_evidence("DOM"))
            .with_renderer_cell(
                super::super::FamilySupport::new("iced", status)
                    .with_evidence("partial adapter")
                    .with_reason("adapter in progress"),
            );
        assert!(
            super::super::validate(&[planned.clone()]).is_valid(),
            "{status} with a next action is a visible plan"
        );

        let mut unplanned = planned;
        unplanned.next_action = String::new();
        let outcome = super::super::validate(&[unplanned]);
        assert!(
            outcome.issues.iter().any(|issue| {
                issue.code == super::super::IssueCode::MissingNextAction
                    && issue.feature_id == "renderer.scope.gap"
                    && issue.subject == "iced"
            }),
            "{status} without a next action is rejected: {:?}",
            outcome.issues
        );
    }
}

#[test]
fn an_iced_cell_never_changes_the_subwayrat_or_meteorite_diagnostics() {
    let registry = crate::targeting_core::built_in_renderer_registry();
    let broken = super::super::Row::new("renderer.scope.broken", "renderer", "ratcore", "repair")
        .with_renderer(super::super::Support::new("subwayrat", "complete"))
        .with_renderer(super::super::Support::new("meteorite", "unsupported"));
    let default_scope = crate::targeting_core::built_in_renderer_scope(
        crate::targeting_core::BuiltInRendererScope::GeneralParityFamilies,
    );
    let with_iced = super::super::validate_with_renderer_policy(
        &[broken.clone().with_renderer_cell(iced_complete())],
        &registry,
        &default_scope,
    );
    let without_iced =
        super::super::validate_with_renderer_policy(&[broken], &registry, &two_family_scope());
    let existing = |report: &super::super::Report| {
        report
            .issues
            .iter()
            .filter(|issue| issue.subject != "iced")
            .cloned()
            .collect::<Vec<_>>()
    };

    assert!(
        !existing(&without_iced).is_empty(),
        "the row is really broken"
    );
    assert_eq!(existing(&with_iced), existing(&without_iced));
}

#[test]
fn an_experimental_family_is_required_only_by_an_explicit_experimental_scope() {
    let registry = crate::targeting_core::built_in_renderer_registry().with_family(
        crate::targeting_core::RendererFamilyDescriptor::new(
            "probe",
            "Probe",
            crate::targeting_core::RendererLifecycle::Experimental,
        ),
    );
    let experimental = crate::targeting_core::RendererRequirementScope::new(
        "renderer.probe",
        crate::targeting_core::RendererSubjectKind::Family,
        crate::targeting_core::RendererScopeCompletion::Experimental,
    )
    .with_member(crate::targeting_core::RendererSubject::Family(
        crate::targeting_core::RendererFamilyId::new("subwayrat"),
    ))
    .with_member(crate::targeting_core::RendererSubject::Family(
        crate::targeting_core::RendererFamilyId::new("meteorite"),
    ))
    .with_member(crate::targeting_core::RendererSubject::Family(
        crate::targeting_core::RendererFamilyId::new("probe"),
    ));
    let row = two_family_row().with_renderer_cell(
        super::super::FamilySupport::new("probe", "unsupported")
            .with_reason("the probe has no runtime evidence"),
    );
    let experimental_outcome =
        super::super::validate_with_renderer_policy(&[row.clone()], &registry, &experimental);
    assert!(
        experimental_outcome.is_valid(),
        "issues: {:?}",
        experimental_outcome.issues
    );

    let default_scope = crate::targeting_core::built_in_renderer_scope(
        crate::targeting_core::BuiltInRendererScope::GeneralParityFamilies,
    );
    let maintained = super::super::validate_with_renderer_policy(&[row], &registry, &default_scope);
    assert!(!maintained.is_valid());
    assert!(
        maintained
            .issues
            .iter()
            .any(|issue| issue.code == super::super::IssueCode::OutOfScopeRenderer)
    );
}

#[test]
fn an_unrelated_native_target_does_not_expand_embedded_ratzilla_columns() {
    let row = embedded_row();
    assert!(super::super::validate_embedded_ratzilla_surface_rows(&[row.clone()]).is_valid());
    let extra = row.with_renderer(
        super::super::Support::new("iced-native", "unsupported")
            .with_reason("unrelated native target"),
    );
    let outcome = super::super::validate_embedded_ratzilla_surface_rows(&[extra]);
    assert!(!outcome.is_valid());
    assert!(
        outcome
            .issues
            .iter()
            .any(|issue| issue.code == super::super::IssueCode::OutOfScopeRenderer)
    );
}

#[test]
fn renderer_rows_reject_missing_duplicate_and_unknown_families() {
    let registry = crate::targeting_core::built_in_renderer_registry();
    let scope = crate::targeting_core::built_in_renderer_scope(
        crate::targeting_core::BuiltInRendererScope::GeneralParityFamilies,
    );
    let row = super::super::Row::new("renderer.scope.invalid", "renderer", "ratcore", "repair")
        .with_renderer(super::super::Support::new("subwayrat", "complete").with_evidence("first"))
        .with_renderer(
            super::super::Support::new("subwayrat", "complete").with_evidence("duplicate"),
        )
        .with_renderer_cell(
            super::super::FamilySupport::new("unknown", "unsupported").with_reason("unknown"),
        );
    let outcome = super::super::validate_with_renderer_policy(&[row], &registry, &scope);
    assert!(!outcome.is_valid());
    assert!(
        outcome
            .issues
            .iter()
            .any(|issue| issue.code == super::super::IssueCode::DuplicateRenderer)
    );
    assert!(
        outcome
            .issues
            .iter()
            .any(|issue| issue.code == super::super::IssueCode::MissingRendererLabel)
    );
    assert!(
        outcome
            .issues
            .iter()
            .any(|issue| issue.code == super::super::IssueCode::UnknownRenderer)
    );
}

fn embedded_row() -> super::super::EmbeddedRatzillaSurfaceRow {
    super::super::EmbeddedRatzillaSurfaceRow::new(
        "embedded.scope.fixed",
        "embedding",
        "ratcore; rat-ratzilla",
        "keep native DOM evidence separate",
    )
    .with_renderer(
        super::super::Support::new("subwayrat-terminal", "complete")
            .with_evidence("terminal evidence"),
    )
    .with_renderer(
        super::super::Support::new("subwayrat-ratzilla", "complete")
            .with_evidence("Ratzilla evidence"),
    )
    .with_renderer(
        super::super::Support::new("meteorite-embedded-ratzilla", "complete")
            .with_evidence("embedded host evidence"),
    )
    .with_renderer(
        super::super::Support::new("meteorite-native-dom", "partial")
            .with_evidence("native DOM gap evidence"),
    )
    .with_diagnostics_coverage("missing host and invalid claim diagnostics")
}
