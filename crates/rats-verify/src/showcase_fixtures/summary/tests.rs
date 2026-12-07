use super::*;

const FIXTURE_DIALOG_BASIC: &str = "dialog.basic";
const FIXTURE_CHROME_SHELL: &str = "chrome.shell";
const FIXTURE_KNOWLEDGE_WORKFLOW: &str = "knowledge.workflow";
const FAMILY_DIALOG: &str = "dialog";

#[test]
fn arlan_vault_catalog_projects_all_visible_fixtures() {
    let fixtures = built_in_arlan_vault_fixtures();
    assert_eq!(fixtures.len(), 39);
    assert!(fixtures.iter().all(|fixture| fixture.states.len() == 6));
    assert!(fixtures.iter().all(|fixture| {
        fixture
            .states
            .iter()
            .any(|state| state.id.as_str() == "missing-resource")
            && fixture
                .states
                .iter()
                .any(|state| state.id.as_str() == "capability-denied")
            && fixture
                .states
                .iter()
                .any(|state| state.id.as_str() == "malformed-oversized")
            && fixture
                .states
                .iter()
                .any(|state| state.id.as_str() == "unsupported-renderer")
    }));
    assert!(validate_showcase_fixtures(&fixtures).is_valid());
    let rows = built_in_arlan_vault_parity_rows();
    assert_eq!(rows.len(), 39);
    assert!(validate_fixture_parity_baseline(&rows, &fixtures).is_valid());
}

#[test]
fn built_in_summary_contains_shared_rows_and_evidence() {
    let summary = built_in_fixture_parity_summary();

    assert!(summary.is_valid());
    assert!(
        summary
            .rows
            .iter()
            .any(|row| row.fixture_id == FIXTURE_DIALOG_BASIC
                && row.status == STATUS_SHARED
                && row.subwayrat.contains(STATUS_EVIDENCE_COMPLETE)
                && row.meteorite.contains(STATUS_EVIDENCE_COMPLETE))
    );
    assert!(
        summary
            .rows
            .iter()
            .any(|row| row.fixture_id == FIXTURE_CHROME_SHELL
                && row.subwayrat.contains(STATUS_EVIDENCE_COMPLETE)
                && row.meteorite.contains(STATUS_EVIDENCE_COMPLETE))
    );
}

#[test]
fn built_in_summary_reports_knowledge_as_shared() {
    let summary = built_in_fixture_parity_summary();
    let knowledge = summary
        .rows
        .iter()
        .find(|row| row.fixture_id == FIXTURE_KNOWLEDGE_WORKFLOW)
        .expect("knowledge fixture is present");

    assert_eq!(knowledge.status, STATUS_SHARED);
    assert!(knowledge.subwayrat.contains(STATUS_EVIDENCE_COMPLETE));
    assert!(knowledge.meteorite.contains(STATUS_EVIDENCE_COMPLETE));
}

#[test]
fn invalid_summary_returns_diagnostics() {
    let invalid_rows = vec![
        FixtureParityRow::new("missing.fixture", FAMILY_DIALOG, "").with_renderer(
            FixtureParityRenderer::unsupported(ShowcaseRenderer::Subwayrat, ""),
        ),
    ];

    let summary = build_fixture_parity_summary(&invalid_rows, &built_in_fixtures());

    assert!(!summary.is_valid());
    assert!(
        summary
            .rows
            .iter()
            .any(|row| row.fixture_id == "missing.fixture")
    );
    assert!(
        summary
            .issues
            .iter()
            .any(|issue| issue.code == FixtureIssueCode::ParityUnknownFixture)
    );
    assert!(
        summary
            .issues
            .iter()
            .any(|issue| issue.code == FixtureIssueCode::ParityMissingRenderer)
    );
    assert!(
        summary
            .issues
            .iter()
            .any(|issue| issue.code == FixtureIssueCode::ParityMissingUnsupportedReason)
    );
}
