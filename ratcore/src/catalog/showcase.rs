use super::*;

const FIXTURE_DIALOG_BASIC: &str = "dialog.basic";
const FIXTURE_CHROME_SHELL: &str = "chrome.shell";
const FIXTURE_KNOWLEDGE_WORKFLOW: &str = "knowledge.workflow";
const FIXTURE_THEME_TOKENS: &str = "theme.tokens";
const FAMILY_DIALOG: &str = "dialog";
const FAMILY_CHROME: &str = "chrome";
const FAMILY_KNOWLEDGE: &str = "knowledge";
const FAMILY_THEME: &str = "theme";
const DOC_DIALOG_BASIC: &str = "docs/generated/components/dialog-basic.md";
const DOC_CHROME_SHELL: &str = "docs/generated/components/chrome-shell.md";
const DOC_KNOWLEDGE_WORKFLOW: &str = "docs/knowledge-app-kit-showcase.md";
const DOC_THEME_TOKENS: &str = "docs/theme-token-previews.md";
const REASON_METEORITE_KNOWLEDGE_PENDING: &str = "Meteorite graph/agenda panels pending";
const STATUS_SHARED: &str = "shared";
const STATUS_TUI_ONLY: &str = "tui-only";
const STATUS_METEORITE_ONLY: &str = "meteorite-only";
const STATUS_UNSUPPORTED: &str = "unsupported";
const STATUS_SUPPORTED: &str = "supported";
const STATUS_EVIDENCE_COMPLETE: &str = "complete";
const STATUS_EVIDENCE_MISSING: &str = "missing";
const STATUS_EVIDENCE_UNSUPPORTED: &str = "unsupported";

/// Display-ready parity summary row shared by showcase renderers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FixtureParitySummaryRow {
    /// Fixture ID.
    pub fixture_id: String,
    /// Component family.
    pub family: String,
    /// Subwayrat support and evidence text.
    pub subwayrat: String,
    /// Meteorite support and evidence text.
    pub meteorite: String,
    /// Generated documentation target.
    pub documentation_target: String,
    /// Overall parity status.
    pub status: String,
}

/// Display-ready parity summary and diagnostics.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FixtureParitySummary {
    /// Rows sorted by fixture ID.
    pub rows: Vec<FixtureParitySummaryRow>,
    /// Deterministic validation diagnostics.
    pub issues: Vec<FixtureIssue>,
}

impl FixtureParitySummary {
    /// Returns true when the summary has no diagnostics.
    #[must_use]
    pub fn is_valid(&self) -> bool {
        self.issues.is_empty()
    }
}

/// Builds the built-in showcase fixtures used by parity showcase surfaces.
#[must_use]
pub fn built_in_showcase_fixtures() -> Vec<ShowcaseFixture> {
    vec![
        shared_fixture(FIXTURE_DIALOG_BASIC, FAMILY_DIALOG, "Basic dialog"),
        shared_fixture(FIXTURE_CHROME_SHELL, FAMILY_CHROME, "Chrome shell"),
        ShowcaseFixture::new(
            FIXTURE_KNOWLEDGE_WORKFLOW,
            FAMILY_KNOWLEDGE,
            "Knowledge workflow",
        )
        .with_state(FixtureState::new("capture", "Capture and backlinks"))
        .with_control(FixtureControl::new("search", "Search knowledge graph"))
        .with_renderer(RendererSupport::supported(ShowcaseRenderer::Subwayrat))
        .with_renderer(RendererSupport::unsupported(
            ShowcaseRenderer::Meteorite,
            REASON_METEORITE_KNOWLEDGE_PENDING,
        )),
        shared_fixture(FIXTURE_THEME_TOKENS, FAMILY_THEME, "Theme tokens"),
    ]
}

/// Builds the built-in fixture parity rows used by showcase surfaces.
#[must_use]
pub fn built_in_fixture_parity_rows() -> Vec<FixtureParityRow> {
    vec![
        shared_parity_row(FIXTURE_DIALOG_BASIC, FAMILY_DIALOG, DOC_DIALOG_BASIC),
        FixtureParityRow::new(FIXTURE_CHROME_SHELL, FAMILY_CHROME, DOC_CHROME_SHELL)
            .with_renderer(FixtureParityRenderer::supported(
                ShowcaseRenderer::Subwayrat,
                FixtureParityEvidenceStatus::Missing,
            ))
            .with_renderer(FixtureParityRenderer::supported(
                ShowcaseRenderer::Meteorite,
                FixtureParityEvidenceStatus::Missing,
            )),
        FixtureParityRow::new(
            FIXTURE_KNOWLEDGE_WORKFLOW,
            FAMILY_KNOWLEDGE,
            DOC_KNOWLEDGE_WORKFLOW,
        )
        .with_renderer(FixtureParityRenderer::supported(
            ShowcaseRenderer::Subwayrat,
            FixtureParityEvidenceStatus::Complete,
        ))
        .with_renderer(FixtureParityRenderer::unsupported(
            ShowcaseRenderer::Meteorite,
            REASON_METEORITE_KNOWLEDGE_PENDING,
        )),
        shared_parity_row(FIXTURE_THEME_TOKENS, FAMILY_THEME, DOC_THEME_TOKENS),
    ]
}

/// Builds a display-ready parity summary from rows and fixture metadata.
#[must_use]
pub fn build_fixture_parity_summary(
    rows: &[FixtureParityRow],
    fixtures: &[ShowcaseFixture],
) -> FixtureParitySummary {
    let report = validate_fixture_parity_baseline(rows, fixtures);
    let mut summary_rows = report
        .rows
        .iter()
        .map(summary_row)
        .collect::<Vec<FixtureParitySummaryRow>>();
    summary_rows.sort_by(|left, right| left.fixture_id.cmp(&right.fixture_id));
    FixtureParitySummary {
        rows: summary_rows,
        issues: report.issues,
    }
}

/// Builds the built-in parity summary used by showcase renderers.
#[must_use]
pub fn built_in_fixture_parity_summary() -> FixtureParitySummary {
    build_fixture_parity_summary(
        &built_in_fixture_parity_rows(),
        &built_in_showcase_fixtures(),
    )
}

fn shared_fixture(id: &str, family: &str, title: &str) -> ShowcaseFixture {
    ShowcaseFixture::new(id, family, title)
        .with_state(FixtureState::new("default", "Default"))
        .with_control(FixtureControl::new("inspect", "Inspect fixture evidence"))
        .with_renderer(RendererSupport::supported(ShowcaseRenderer::Subwayrat))
        .with_renderer(RendererSupport::supported(ShowcaseRenderer::Meteorite))
}

fn shared_parity_row(id: &str, family: &str, documentation_target: &str) -> FixtureParityRow {
    FixtureParityRow::new(id, family, documentation_target)
        .with_renderer(FixtureParityRenderer::supported(
            ShowcaseRenderer::Subwayrat,
            FixtureParityEvidenceStatus::Complete,
        ))
        .with_renderer(FixtureParityRenderer::supported(
            ShowcaseRenderer::Meteorite,
            FixtureParityEvidenceStatus::Complete,
        ))
}

fn summary_row(row: &FixtureParityRow) -> FixtureParitySummaryRow {
    FixtureParitySummaryRow {
        fixture_id: row.fixture_id.clone(),
        family: row.family.clone(),
        subwayrat: renderer_summary(row, ShowcaseRenderer::Subwayrat),
        meteorite: renderer_summary(row, ShowcaseRenderer::Meteorite),
        documentation_target: row.documentation_target.clone(),
        status: parity_status(row).to_string(),
    }
}

fn renderer_summary(row: &FixtureParityRow, renderer: ShowcaseRenderer) -> String {
    row.renderers
        .iter()
        .find(|entry| entry.renderer == renderer)
        .map_or_else(
            || "missing".to_string(),
            |entry| {
                if entry.supported {
                    format!("{STATUS_SUPPORTED} ({})", evidence_status(entry.evidence))
                } else {
                    format!(
                        "{STATUS_UNSUPPORTED}: {}",
                        entry
                            .unsupported_reason
                            .as_deref()
                            .unwrap_or("reason missing")
                    )
                }
            },
        )
}

fn parity_status(row: &FixtureParityRow) -> &'static str {
    let subwayrat = renderer_supported(row, ShowcaseRenderer::Subwayrat);
    let meteorite = renderer_supported(row, ShowcaseRenderer::Meteorite);
    match (subwayrat, meteorite) {
        (true, true) => STATUS_SHARED,
        (true, false) => STATUS_TUI_ONLY,
        (false, true) => STATUS_METEORITE_ONLY,
        (false, false) => STATUS_UNSUPPORTED,
    }
}

fn renderer_supported(row: &FixtureParityRow, renderer: ShowcaseRenderer) -> bool {
    row.renderers
        .iter()
        .any(|entry| entry.renderer == renderer && entry.supported)
}

fn evidence_status(status: FixtureParityEvidenceStatus) -> &'static str {
    match status {
        FixtureParityEvidenceStatus::Complete => STATUS_EVIDENCE_COMPLETE,
        FixtureParityEvidenceStatus::Missing => STATUS_EVIDENCE_MISSING,
        FixtureParityEvidenceStatus::Unsupported => STATUS_EVIDENCE_UNSUPPORTED,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
                    && row.subwayrat.contains(STATUS_EVIDENCE_MISSING))
        );
    }

    #[test]
    fn built_in_summary_reports_tui_only_gap_reason() {
        let summary = built_in_fixture_parity_summary();
        let knowledge = summary
            .rows
            .iter()
            .find(|row| row.fixture_id == FIXTURE_KNOWLEDGE_WORKFLOW)
            .expect("knowledge fixture is present");

        assert_eq!(knowledge.status, STATUS_TUI_ONLY);
        assert!(
            knowledge
                .meteorite
                .contains(REASON_METEORITE_KNOWLEDGE_PENDING)
        );
    }

    #[test]
    fn invalid_summary_returns_diagnostics() {
        let invalid_rows = vec![
            FixtureParityRow::new("missing.fixture", FAMILY_DIALOG, "").with_renderer(
                FixtureParityRenderer::unsupported(ShowcaseRenderer::Subwayrat, ""),
            ),
        ];

        let summary = build_fixture_parity_summary(&invalid_rows, &built_in_showcase_fixtures());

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
}
