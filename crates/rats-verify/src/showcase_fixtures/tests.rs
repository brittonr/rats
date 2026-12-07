use super::*;

const FIXTURE_ID: &str = "dialog.basic";
const EXPECTED_PARITY_REJECTION_ISSUES: usize = 6;

#[test]
fn valid_shared_fixture_reports_shared_coverage() {
    let fixtures = vec![valid_fixture()];

    let outcome = validate_showcase_fixtures(&fixtures);

    assert!(outcome.is_valid());
    assert_eq!(outcome.coverage[0].kind, FixtureCoverageKind::Shared);
    assert!(outcome.coverage[0].gaps.is_empty());
}

#[test]
fn renderer_projection_returns_supported_fixtures_and_issues() {
    let fixtures = vec![valid_fixture()];

    let (supported, issues) = fixtures_for_renderer(&fixtures, ShowcaseRenderer::Subwayrat);

    assert_eq!(supported.len(), 1);
    assert!(issues.is_empty());
}

#[test]
fn invalid_fixture_reports_duplicate_malformed_and_unsupported() {
    let fixtures = vec![
        valid_fixture(),
        ShowcaseFixture::new(FIXTURE_ID, "unknown", "")
            .with_state(FixtureState::new("", "bad"))
            .with_renderer(RendererSupport::unsupported(
                ShowcaseRenderer::Meteorite,
                "",
            )),
    ];

    let outcome = validate_showcase_fixtures(&fixtures);

    assert_issue(&outcome, FixtureIssueCode::DuplicateFixtureId);
    assert_issue(&outcome, FixtureIssueCode::MalformedFixture);
    assert_issue(&outcome, FixtureIssueCode::UnsupportedFamily);
    assert_issue(&outcome, FixtureIssueCode::InvalidStateData);
    assert_issue(&outcome, FixtureIssueCode::UnsupportedRenderer);
}

#[test]
fn fixture_family_cells_must_follow_scope_order() {
    let fixture = ShowcaseFixture::new("dialog.reordered", "dialog", "Reordered")
        .with_state(FixtureState::new("default", "Default"))
        .with_renderer_cell(FixtureRendererCell::supported("meteorite"))
        .with_renderer_cell(FixtureRendererCell::supported("subwayrat"));
    let outcome = validate_showcase_fixtures(&[fixture]);
    assert!(!outcome.is_valid());
    assert_issue(&outcome, FixtureIssueCode::InvalidRendererCell);
}

#[test]
fn unsupported_fixture_is_reported_in_coverage() {
    let fixture = ShowcaseFixture::new("web.only", "chrome", "Web only")
        .with_state(FixtureState::new("default", "Default"))
        .with_renderer(RendererSupport::unsupported(
            ShowcaseRenderer::Subwayrat,
            "requires browser layout",
        ))
        .with_renderer(RendererSupport::supported(ShowcaseRenderer::Meteorite))
        .with_renderer_cell(FixtureRendererCell::supported(
            crate::targeting_core::FAMILY_ICED,
        ));

    let outcome = validate_showcase_fixtures(&[fixture]);

    assert_eq!(outcome.coverage[0].kind, FixtureCoverageKind::MeteoriteOnly);
    assert_eq!(outcome.coverage[0].gaps.len(), 1);
}

#[test]
fn valid_parity_baseline_names_renderer_evidence() {
    let row = parity_row();

    let outcome = validate_fixture_parity_baseline(&[row], &[valid_fixture()]);

    assert!(outcome.is_valid());
    assert_eq!(outcome.rows[0].fixture_id, FIXTURE_ID);
    assert_eq!(outcome.rows[0].renderers.len(), 2);
}

#[test]
fn parity_baseline_rejects_stale_unknown_and_unreasoned_rows() {
    let stale_row = FixtureParityRow::new(FIXTURE_ID, "chrome", "").with_renderer(
        FixtureParityRenderer::supported(
            ShowcaseRenderer::Subwayrat,
            FixtureParityEvidenceStatus::Complete,
        ),
    );
    let unknown_row = FixtureParityRow::new("missing", "dialog", "docs/missing.md")
        .with_renderer(FixtureParityRenderer::unsupported(
            ShowcaseRenderer::Subwayrat,
            "not implemented",
        ))
        .with_renderer(FixtureParityRenderer {
            renderer: ShowcaseRenderer::Meteorite,
            supported: false,
            evidence: FixtureParityEvidenceStatus::Unsupported,
            unsupported_reason: Some(String::new()),
        });

    let outcome = validate_fixture_parity_baseline(
        &[stale_row.clone(), stale_row, unknown_row],
        &[valid_fixture()],
    );

    assert!(!outcome.is_valid());
    assert!(outcome.issues.len() >= EXPECTED_PARITY_REJECTION_ISSUES);
    assert_issue_in(&outcome.issues, FixtureIssueCode::ParityDuplicateRow);
    assert_issue_in(&outcome.issues, FixtureIssueCode::ParityMissingRenderer);
    assert_issue_in(
        &outcome.issues,
        FixtureIssueCode::ParityMissingUnsupportedReason,
    );
    assert_issue_in(&outcome.issues, FixtureIssueCode::ParityUnknownFixture);
    assert_issue_in(&outcome.issues, FixtureIssueCode::ParityStaleCoverage);
    assert_issue_in(
        &outcome.issues,
        FixtureIssueCode::ParityMissingDocumentationTarget,
    );
}

#[test]
fn custom_three_family_scope_keeps_supported_unsupported_and_missing_cells_visible() {
    let registry = crate::targeting_core::built_in_renderer_registry().with_family(
        crate::targeting_core::RendererFamilyDescriptor::new(
            "probe",
            "Probe",
            crate::targeting_core::RendererLifecycle::Experimental,
        ),
    );
    let scope = crate::targeting_core::RendererRequirementScope::new(
        "fixtures.experimental",
        crate::targeting_core::RendererSubjectKind::Family,
        crate::targeting_core::RendererScopeCompletion::Experimental,
    )
    .with_member(crate::targeting_core::RendererSubject::Family(
        ShowcaseRenderer::Subwayrat.family_id(),
    ))
    .with_member(crate::targeting_core::RendererSubject::Family(
        ShowcaseRenderer::Meteorite.family_id(),
    ))
    .with_member(crate::targeting_core::RendererSubject::Family(
        crate::targeting_core::RendererFamilyId::new("probe"),
    ));
    let complete = two_family_fixture().with_renderer_cell(FixtureRendererCell::unsupported(
        "probe",
        "probe has no showcase shell",
    ));
    let accepted = validate_showcase_fixtures_with_policy(&[complete.clone()], &registry, &scope);
    assert!(accepted.is_valid());
    assert_eq!(accepted.coverage[0].cells.len(), 3);
    assert_eq!(accepted.coverage[0].cells[2].family, "probe");
    assert_eq!(accepted.coverage[0].cells[2].supported, Some(false));
    assert!(accepted.coverage[0].cells[2].reason.is_some());
    let row = two_family_parity_row().with_renderer_cell(FixtureParityCell::unsupported(
        "probe",
        "probe has no showcase shell",
    ));
    let summary = build_fixture_parity_summary_with_policy(&[row], &[complete], &registry, &scope);
    assert!(summary.is_valid(), "issues: {:?}", summary.issues);
    assert_eq!(summary.rows[0].renderer_cells.len(), 3);
    assert!(
        summary.rows[0].renderer_cells[2]
            .text
            .contains("unsupported")
    );

    let missing =
        validate_showcase_fixtures_with_policy(&[two_family_fixture()], &registry, &scope);
    assert!(!missing.is_valid());
    assert_issue(&missing, FixtureIssueCode::MissingRendererCell);
    assert_eq!(missing.coverage[0].cells[2].supported, None);
}

#[test]
fn a_fixture_without_an_iced_cell_fails_naming_the_fixture_and_family() {
    let outcome = validate_showcase_fixtures(&[two_family_fixture()]);

    let issue = outcome
        .issues
        .iter()
        .find(|issue| issue.code == FixtureIssueCode::MissingRendererCell)
        .expect("a missing renderer cell issue");
    assert_eq!(issue.subject, FIXTURE_ID);
    assert!(issue.message.starts_with("iced:"), "{}", issue.message);
    let mut others = outcome
        .issues
        .iter()
        .filter(|issue| issue.code != FixtureIssueCode::MissingRendererCell)
        .collect::<Vec<_>>();
    assert_eq!(others.len(), 1, "{:?}", outcome.issues);
    let order = others.remove(0);
    assert_eq!(order.code, FixtureIssueCode::InvalidRendererCell);
    assert_eq!(order.subject, FIXTURE_ID);
    assert!(
        order.message.starts_with("renderer-order:"),
        "an incomplete cell list also breaks the ordered scope: {}",
        order.message
    );
}

#[test]
fn an_unsupported_iced_fixture_cell_needs_a_non_blank_reason() {
    for reason in [None, Some(String::new()), Some("  ".to_string())] {
        let mut cell =
            FixtureRendererCell::unsupported(crate::targeting_core::FAMILY_ICED, "placeholder");
        cell.reason = reason.clone();
        let outcome = validate_showcase_fixtures(&[two_family_fixture().with_renderer_cell(cell)]);

        let issue = outcome
            .issues
            .iter()
            .find(|issue| issue.code == FixtureIssueCode::UnsupportedRenderer)
            .unwrap_or_else(|| panic!("reason {reason:?} must be rejected"));
        assert_eq!(issue.subject, FIXTURE_ID);
        assert!(issue.message.starts_with("iced:"), "{}", issue.message);
    }

    let accepted = validate_showcase_fixtures(&[two_family_fixture().with_renderer_cell(
        FixtureRendererCell::unsupported(crate::targeting_core::FAMILY_ICED, "no adapter yet"),
    )]);
    assert!(accepted.is_valid(), "{:?}", accepted.issues);
}

#[test]
fn an_iced_fixture_cell_placed_before_the_existing_families_breaks_scope_order() {
    let fixture = ShowcaseFixture::new("dialog.reordered", "dialog", "Reordered")
        .with_state(FixtureState::new("default", "Default"))
        .with_renderer_cell(FixtureRendererCell::supported(
            crate::targeting_core::FAMILY_ICED,
        ))
        .with_renderer_cell(FixtureRendererCell::supported("subwayrat"))
        .with_renderer_cell(FixtureRendererCell::supported("meteorite"));

    let outcome = validate_showcase_fixtures(&[fixture]);

    let issue = outcome
        .issues
        .iter()
        .find(|issue| issue.code == FixtureIssueCode::InvalidRendererCell)
        .expect("an order issue");
    assert_eq!(issue.subject, "dialog.reordered");
}

#[test]
fn a_parity_row_without_an_iced_cell_fails_naming_the_row_and_family() {
    let outcome = validate_fixture_parity_baseline(&[two_family_parity_row()], &[valid_fixture()]);

    let issue = outcome
        .issues
        .iter()
        .find(|issue| issue.code == FixtureIssueCode::ParityMissingRenderer)
        .expect("a missing parity cell issue");
    assert_eq!(issue.subject, FIXTURE_ID);
    assert!(issue.message.starts_with("iced:"), "{}", issue.message);
}

#[test]
fn an_unsupported_iced_parity_cell_needs_a_reason_and_must_match_the_catalog() {
    let mut cell =
        FixtureParityCell::unsupported(crate::targeting_core::FAMILY_ICED, "placeholder");
    cell.unsupported_reason = None;
    let outcome = validate_fixture_parity_baseline(
        &[two_family_parity_row().with_renderer_cell(cell)],
        &[valid_fixture()],
    );
    let reasonless = outcome
        .issues
        .iter()
        .find(|issue| issue.code == FixtureIssueCode::ParityMissingUnsupportedReason)
        .expect("a missing reason issue");
    assert_eq!(reasonless.subject, FIXTURE_ID);
    assert!(
        reasonless.message.starts_with("iced:"),
        "{}",
        reasonless.message
    );

    // The catalog says Iced supports the fixture, so a row claiming otherwise is stale.
    let stale = validate_fixture_parity_baseline(
        &[
            two_family_parity_row().with_renderer_cell(FixtureParityCell::unsupported(
                crate::targeting_core::FAMILY_ICED,
                "no adapter yet",
            )),
        ],
        &[valid_fixture()],
    );
    assert_issue_in(&stale.issues, FixtureIssueCode::ParityStaleCoverage);
}

#[test]
fn an_iced_cell_never_changes_the_subwayrat_and_meteorite_view() {
    let with_iced = build_fixture_parity_summary(&[parity_row()], &[valid_fixture()]);
    let register = |summary: &FixtureParitySummary| {
        summary
            .rows
            .iter()
            .map(|row| {
                (
                    row.fixture_id.clone(),
                    row.subwayrat.clone(),
                    row.meteorite.clone(),
                    row.status.clone(),
                    row.documentation_target.clone(),
                )
            })
            .collect::<Vec<_>>()
    };
    let registry = crate::targeting_core::built_in_renderer_registry();
    let two_family = crate::targeting_core::RendererRequirementScope::new(
        "fixtures.two-family",
        crate::targeting_core::RendererSubjectKind::Family,
        crate::targeting_core::RendererScopeCompletion::Maintained,
    )
    .with_member(crate::targeting_core::RendererSubject::Family(
        ShowcaseRenderer::Subwayrat.family_id(),
    ))
    .with_member(crate::targeting_core::RendererSubject::Family(
        ShowcaseRenderer::Meteorite.family_id(),
    ));
    let without_iced = build_fixture_parity_summary_with_policy(
        &[two_family_parity_row()],
        &[two_family_fixture()],
        &registry,
        &two_family,
    );

    assert!(with_iced.is_valid(), "{:?}", with_iced.issues);
    assert!(without_iced.is_valid(), "{:?}", without_iced.issues);
    assert_eq!(register(&with_iced), register(&without_iced));
    assert_eq!(with_iced.rows[0].renderer_cells.len(), 3);
    assert_eq!(without_iced.rows[0].renderer_cells.len(), 2);
    assert_eq!(
        valid_fixture().renderers,
        two_family_fixture().renderers,
        "the compatibility renderer view stays the two original families"
    );
}

fn two_family_fixture() -> ShowcaseFixture {
    ShowcaseFixture::new(FIXTURE_ID, "dialog", "Basic dialog")
        .with_state(
            FixtureState::new("default", "Default")
                .with_data(FixtureDatum::new("message", "Hello")),
        )
        .with_control(FixtureControl::new("toggle", "Toggle"))
        .with_renderer(RendererSupport::supported(ShowcaseRenderer::Subwayrat))
        .with_renderer(RendererSupport::supported(ShowcaseRenderer::Meteorite))
}

fn valid_fixture() -> ShowcaseFixture {
    two_family_fixture().with_renderer_cell(FixtureRendererCell::supported(
        crate::targeting_core::FAMILY_ICED,
    ))
}

fn two_family_parity_row() -> FixtureParityRow {
    FixtureParityRow::new(
        FIXTURE_ID,
        "dialog",
        "docs/generated/components/dialog-basic.md",
    )
    .with_renderer(FixtureParityRenderer::supported(
        ShowcaseRenderer::Subwayrat,
        FixtureParityEvidenceStatus::Complete,
    ))
    .with_renderer(FixtureParityRenderer::supported(
        ShowcaseRenderer::Meteorite,
        FixtureParityEvidenceStatus::Complete,
    ))
}

fn parity_row() -> FixtureParityRow {
    two_family_parity_row().with_renderer_cell(FixtureParityCell::supported(
        crate::targeting_core::FAMILY_ICED,
        FixtureParityEvidenceStatus::Complete,
    ))
}

fn assert_issue(report: &FixtureSetReport, code: FixtureIssueCode) {
    assert_issue_in(&report.issues, code);
}

fn assert_issue_in(issues: &[FixtureIssue], code: FixtureIssueCode) {
    assert!(issues.iter().any(|issue| issue.code == code));
}
