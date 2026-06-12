use super::*;

const FIXTURE: &str = "dialog.basic";
const ARTIFACT_PATH: &str = "snapshots/dialog.typ";
const ARTIFACT: &[u8] = b"typst evidence";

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

fn sample_entry() -> SnapshotManifestEntry {
    SnapshotManifestEntry::new(
        FIXTURE,
        "subwayrat-typst",
        ARTIFACT_PATH,
        ARTIFACT,
        SnapshotSize::new(80, 24),
    )
}

fn assert_issue(report: &SnapshotValidationReport, code: SnapshotIssueCode) {
    assert!(report.issues.iter().any(|issue| issue.code == code));
}
