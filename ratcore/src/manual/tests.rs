use super::*;

const FIXTURE: &str = "dialog.basic";
const ARTIFACT_PATH: &str = "snapshots/dialog.typ";
const METEORITE_ARTIFACT_PATH: &str = "snapshots/dialog.html";
const DOC_PATH: &str = "docs/generated/components/dialog-basic.md";
const ARTIFACT: &[u8] = b"typst evidence";
const METEORITE_ARTIFACT: &[u8] = b"dom evidence";
const TUI_SNAPSHOT_WIDTH: u16 = 80;
const TUI_SNAPSHOT_HEIGHT: u16 = 24;
const WEB_SNAPSHOT_WIDTH: u16 = 640;
const WEB_SNAPSHOT_HEIGHT: u16 = 480;

#[test]
fn manifest_validates_with_matching_artifact_hash() {
    let entry = sample_entry();
    let fixtures = std::collections::BTreeSet::from([FIXTURE.to_string()]);
    let artifacts = vec![SnapshotArtifact::new(ARTIFACT_PATH, ARTIFACT)];

    let outcome = validate_snapshot_manifest(&[entry], &fixtures, &artifacts);

    assert!(outcome.is_valid());
}

#[test]
fn manifest_rejects_missing_stale_duplicate_and_unsupported() {
    let mut stale = sample_entry();
    stale.blake3 = "stale".to_string();
    let duplicate = stale.clone();
    let invalid_renderer_entry = SnapshotManifestEntry {
        fixture_id: "missing".to_string(),
        renderer: "browser".to_string(),
        artifact_path: "missing.png".to_string(),
        ..sample_entry()
    };
    let fixtures = std::collections::BTreeSet::from([FIXTURE.to_string()]);
    let artifacts = vec![SnapshotArtifact::new(ARTIFACT_PATH, ARTIFACT)];

    let outcome = validate_snapshot_manifest(
        &[stale, duplicate, invalid_renderer_entry],
        &fixtures,
        &artifacts,
    );

    assert!(!outcome.is_valid());
    assert!(!outcome.issues.is_empty());
    assert_issue(&outcome, SnapshotIssueCode::DuplicateId);
    assert_issue(&outcome, SnapshotIssueCode::MissingFixture);
    assert_issue(&outcome, SnapshotIssueCode::MissingArtifact);
    assert_issue(&outcome, SnapshotIssueCode::UnsupportedRenderer);
    assert_issue(&outcome, SnapshotIssueCode::StaleHash);
}

#[test]
fn generator_emits_fixture_backed_page() {
    let source = ComponentDocSource::new(FIXTURE, "Dialog")
        .with_state("default")
        .with_control("Enter accepts")
        .with_edge_case("tiny viewport clips safely")
        .with_snippet("render_dialog();");

    let (page, issues) = generate_component_page(&source, &[sample_entry()]);

    assert!(issues.is_empty());
    assert!(page.contains(GENERATED_COMMENT));
    assert!(page.contains(ARTIFACT_PATH));
    assert!(page.contains("tiny viewport"));
}

#[test]
fn generator_requires_snippets_and_publication_checklist_names_review_steps() {
    let source = ComponentDocSource::new(FIXTURE, "Dialog");

    let (_page, issues) = generate_component_page(&source, &[sample_entry()]);

    assert_eq!(issues[0].code, SnapshotIssueCode::MissingSnippet);
    assert!(
        publication_checklist()
            .iter()
            .any(|step| step.contains("BLAKE3"))
    );
}

#[test]
fn parity_manifest_gate_accepts_complete_renderer_evidence() {
    let rows = vec![parity_row()];
    let entries = vec![sample_entry(), meteorite_entry()];
    let pages = vec![GeneratedComponentPage::new(FIXTURE, DOC_PATH)];
    let artifacts = vec![
        SnapshotArtifact::new(ARTIFACT_PATH, ARTIFACT),
        SnapshotArtifact::new(METEORITE_ARTIFACT_PATH, METEORITE_ARTIFACT),
    ];

    let outcome = validate_parity_manifest_gate(&rows, &entries, &pages, &artifacts);

    assert!(outcome.is_valid());
}

#[test]
fn parity_manifest_gate_rejects_missing_page_missing_entry_and_stale_hash() {
    let rows = vec![parity_row()];
    let mut stale_entry = sample_entry();
    stale_entry.blake3 = "stale".to_string();
    let artifacts = vec![SnapshotArtifact::new(ARTIFACT_PATH, ARTIFACT)];

    let outcome = validate_parity_manifest_gate(&rows, &[stale_entry], &[], &artifacts);

    assert!(!outcome.is_valid());
    assert_issue(&outcome, SnapshotIssueCode::MissingDocPage);
    assert_issue(&outcome, SnapshotIssueCode::MissingManifestEntry);
    assert_issue(&outcome, SnapshotIssueCode::StaleHash);
}

fn sample_entry() -> SnapshotManifestEntry {
    SnapshotManifestEntry::new(
        FIXTURE,
        "subwayrat-typst",
        ARTIFACT_PATH,
        ARTIFACT,
        SnapshotSize::new(TUI_SNAPSHOT_WIDTH, TUI_SNAPSHOT_HEIGHT),
    )
}

fn meteorite_entry() -> SnapshotManifestEntry {
    SnapshotManifestEntry::new(
        FIXTURE,
        "meteorite-dom",
        METEORITE_ARTIFACT_PATH,
        METEORITE_ARTIFACT,
        SnapshotSize::new(WEB_SNAPSHOT_WIDTH, WEB_SNAPSHOT_HEIGHT),
    )
}

fn parity_row() -> crate::showcase_fixtures::FixtureParityRow {
    crate::showcase_fixtures::FixtureParityRow::new(FIXTURE, "dialog", DOC_PATH)
        .with_renderer(crate::showcase_fixtures::FixtureParityRenderer::supported(
            crate::showcase_fixtures::ShowcaseRenderer::Subwayrat,
            crate::showcase_fixtures::FixtureParityEvidenceStatus::Complete,
        ))
        .with_renderer(crate::showcase_fixtures::FixtureParityRenderer::supported(
            crate::showcase_fixtures::ShowcaseRenderer::Meteorite,
            crate::showcase_fixtures::FixtureParityEvidenceStatus::Complete,
        ))
}

fn assert_issue(report: &SnapshotValidationReport, code: SnapshotIssueCode) {
    assert!(report.issues.iter().any(|issue| issue.code == code));
}
