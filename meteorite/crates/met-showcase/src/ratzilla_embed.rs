const PACKAGE_RAT_RATZILLA: &str = "rat-ratzilla";
pub(super) const HOST_ID: &str = "meteorite-ratzilla-host";
const HOST_WIDTH: u32 = 80;
const HOST_HEIGHT: u32 = 24;
const BOUNDARY_LABEL: &str = "Embedded Subwayrat/Ratzilla terminal surface; not native Dioxus reuse";
const INPUT_POLICY: &str = "Ratzilla owns terminal-cell input; Meteorite owns host focus and surrounding controls";
const FEATURE_ID: &str = "meteorite.embedded-ratzilla.chrome-shell";
const FAMILY: &str = "embedding";
const OWNER: &str = "ratcore::subwayrat_web_renderer; rat-ratzilla shell";
const STATUS_COMPLETE: &str = "complete";
const STATUS_PARTIAL: &str = "partial";
const COLUMN_SUBWAYRAT_TERMINAL: &str = "subwayrat-terminal";
const COLUMN_SUBWAYRAT_RATZILLA: &str = "subwayrat-ratzilla";
const COLUMN_METEORITE_RATZILLA: &str = "meteorite-embedded-ratzilla";
const COLUMN_METEORITE_NATIVE_DOM: &str = "meteorite-native-dom";
const EVIDENCE_TERMINAL: &str = "rat-showcase shared fixture";
const EVIDENCE_EMBEDDED: &str =
    "combined Dioxus/Ratzilla exact-browser mount, input, resize, remount, and cleanup receipt";
const EVIDENCE_NATIVE_DOM: &str = "met-showcase labels native DOM parity separately";
const EVIDENCE_INVALID_NATIVE: &str = "embedded Ratzilla receipt only";
const DIAGNOSTICS_COVERAGE: &str = "missing/detached/zero host, stale generation, duplicate mount/grid, unsupported fixture/backend, backend failure, cleanup leak";
const NEXT_NATIVE_DOM: &str =
    "Build native Dioxus projection only from shared data, not from embedded terminal evidence.";
const NATIVE_PENDING_REASON: &str =
    "Native DOM component parity remains separate from embedded Ratzilla terminal rendering.";
const DIAGNOSTIC_SEPARATOR: &str = ",";

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Projection {
    pub(super) plan: ratcore::subwayrat_web_renderer::EmbeddedRatzillaMountPlan,
    pub(super) rows: Vec<Row>,
    pub(super) parity_valid: bool,
    pub(super) invalid_native_dom_diagnostics: Vec<String>,
    pub(super) input_policy: String,
    pub(super) boundary_label: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Row {
    pub(super) fixture_id: String,
    pub(super) label: String,
    pub(super) renderer: String,
    pub(super) status: String,
    pub(super) evidence: String,
    pub(super) launch: String,
    pub(super) native_dom_status: String,
}

pub(super) fn projection() -> Projection {
    let fixture_rows = ratzilla_fixture_rows();
    let fixture_id = fixture_rows.first().map_or("chrome.shell", |row| row.fixture_id.as_str());
    let plan = plan_for_fixture(fixture_id);

    let valid_row = valid_parity_row();
    let parity = rats_verify::renderer_parity::validate_embedded_ratzilla_surface_rows(&[valid_row]);
    Projection {
        plan,
        rows: fixture_rows.into_iter().map(row_from_fixture).collect(),
        parity_valid: parity.is_valid(),
        invalid_native_dom_diagnostics: invalid_native_dom_claim_diagnostics(),
        input_policy: INPUT_POLICY.to_string(),
        boundary_label: BOUNDARY_LABEL.to_string(),
    }
}

pub(super) fn plan_for_fixture(fixture_id: &str) -> ratcore::subwayrat_web_renderer::EmbeddedRatzillaMountPlan {
    let fixture_rows = ratzilla_fixture_rows();
    let facts = fixture_rows
        .iter()
        .map(ratcore::subwayrat_web_renderer::EmbeddedRatzillaFixtureFacts::from_browser_fixture_row)
        .collect::<Vec<_>>();
    let descriptor = ratcore::subwayrat_web_renderer::EmbeddedRatzillaMountDescriptor::new(
        HOST_ID,
        fixture_id,
        HOST_WIDTH,
        HOST_HEIGHT,
    );
    ratcore::subwayrat_web_renderer::evaluate_embedded_ratzilla_mount(&descriptor, &facts, &[])
}

pub(super) fn invalid_native_dom_claim_diagnostics() -> Vec<String> {
    let invalid =
        rats_verify::renderer_parity::EmbeddedRatzillaSurfaceRow::new(FEATURE_ID, FAMILY, OWNER, NEXT_NATIVE_DOM)
            .with_renderer(
                rats_verify::renderer_parity::Support::new(COLUMN_SUBWAYRAT_TERMINAL, STATUS_COMPLETE)
                    .with_evidence(EVIDENCE_TERMINAL),
            )
            .with_renderer(
                rats_verify::renderer_parity::Support::new(COLUMN_SUBWAYRAT_RATZILLA, STATUS_COMPLETE)
                    .with_evidence(EVIDENCE_EMBEDDED),
            )
            .with_renderer(
                rats_verify::renderer_parity::Support::new(COLUMN_METEORITE_RATZILLA, STATUS_COMPLETE)
                    .with_evidence(EVIDENCE_EMBEDDED),
            )
            .with_renderer(
                rats_verify::renderer_parity::Support::new(COLUMN_METEORITE_NATIVE_DOM, STATUS_COMPLETE)
                    .with_evidence(EVIDENCE_INVALID_NATIVE),
            )
            .with_diagnostics_coverage(DIAGNOSTICS_COVERAGE);
    let report = rats_verify::renderer_parity::validate_embedded_ratzilla_surface_rows(&[invalid]);
    report.issues.iter().map(|issue| format!("{:?}:{}", issue.code, issue.subject)).collect()
}

fn valid_parity_row() -> rats_verify::renderer_parity::EmbeddedRatzillaSurfaceRow {
    rats_verify::renderer_parity::EmbeddedRatzillaSurfaceRow::new(FEATURE_ID, FAMILY, OWNER, NEXT_NATIVE_DOM)
        .with_renderer(
            rats_verify::renderer_parity::Support::new(COLUMN_SUBWAYRAT_TERMINAL, STATUS_COMPLETE)
                .with_evidence(EVIDENCE_TERMINAL),
        )
        .with_renderer(
            rats_verify::renderer_parity::Support::new(COLUMN_SUBWAYRAT_RATZILLA, STATUS_COMPLETE)
                .with_evidence(EVIDENCE_EMBEDDED),
        )
        .with_renderer(
            rats_verify::renderer_parity::Support::new(COLUMN_METEORITE_RATZILLA, STATUS_COMPLETE)
                .with_evidence(EVIDENCE_EMBEDDED),
        )
        .with_renderer(
            rats_verify::renderer_parity::Support::new(COLUMN_METEORITE_NATIVE_DOM, STATUS_PARTIAL)
                .with_evidence(EVIDENCE_NATIVE_DOM)
                .with_reason(NATIVE_PENDING_REASON),
        )
        .with_diagnostics_coverage(DIAGNOSTICS_COVERAGE)
}

fn ratzilla_fixture_rows() -> Vec<ratcore::showcase_fixtures::BrowserFixtureNavigationRow> {
    let index = ratcore::showcase_fixtures::built_in_browser_showcase_index();
    index
        .entries
        .iter()
        .find(|entry| entry.package_name == PACKAGE_RAT_RATZILLA)
        .map_or_else(Vec::new, |entry| {
            let navigation = ratcore::showcase_fixtures::browser_fixture_navigation_rows(
                entry,
                &ratcore::showcase_fixtures::built_in_fixtures(),
            );
            navigation.rows
        })
}

fn row_from_fixture(row: ratcore::showcase_fixtures::BrowserFixtureNavigationRow) -> Row {
    Row {
        fixture_id: row.fixture_id.to_string(),
        label: row.label,
        renderer: row.renderer_label,
        status: row.support_status,
        evidence: row.evidence_text,
        launch: row.launch_context,
        native_dom_status: STATUS_PARTIAL.to_string(),
    }
}

pub(super) fn diagnostic_summary(diagnostics: &[String]) -> String {
    diagnostics.join(DIAGNOSTIC_SEPARATOR)
}

#[cfg(test)]
mod tests {
    use super::*;

    const FIXTURE_CHROME_SHELL: &str = "chrome.shell";
    const INVALID_RELATIONSHIP: &str = "InvalidStatusRelationship";

    #[test]
    fn projection_mounts_shared_fixture_with_boundary_labels() {
        let projection = projection();

        assert!(projection.plan.is_accepted(), "diagnostics: {:?}", projection.plan.diagnostics);
        assert!(projection.rows.iter().any(|row| row.fixture_id == FIXTURE_CHROME_SHELL));
        assert!(projection.boundary_label.contains("not native Dioxus"));
        assert!(projection.input_policy.contains("Ratzilla owns"));
        assert!(projection.parity_valid);
    }

    #[test]
    fn projection_rejects_embedded_evidence_as_native_dom_completion() {
        let diagnostics = invalid_native_dom_claim_diagnostics();

        assert!(diagnostics.iter().any(|diagnostic| diagnostic.contains(INVALID_RELATIONSHIP)));
        assert!(diagnostic_summary(&diagnostics).contains(INVALID_RELATIONSHIP));
    }
}
