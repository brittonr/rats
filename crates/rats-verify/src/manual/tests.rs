use super::*;

mod doc {
    pub(super) mod assertions;
}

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
const EXPECTED_BASELINE_ENTRY_COUNT: usize = 11;
const EXPECTED_ICED_ENTRY_COUNT: usize = 3;
const ICED_VISUAL: &str = "iced-visual";
/// BLAKE3 of `docs/generated/snapshot-manifest.md` before Iced joined the maintained scope.
const PRE_PROMOTION_MANIFEST_BLAKE3: &str =
    "e5afb6db1803d7e1b021c13972d437dbbdaf8d82c6b458b12a0d67b619e13101";
/// BLAKE3 of each generated component page before Iced joined the maintained scope.
const PRE_PROMOTION_PAGE_BLAKE3: [(&str, &str); 4] = [
    (
        "docs/generated/components/dialog-basic.md",
        "a5ad8b1c80ddd693a35a0c46ab74ccb2bc5a9699560ed5fedce5847fea027ccd",
    ),
    (
        "docs/generated/components/chrome-shell.md",
        "67309446b3fa8d37be0065314360a7bb98e3140f317e177468d3fb720ff4aed7",
    ),
    (
        "docs/generated/components/knowledge-workflow.md",
        "e5c21ef7dc56a9ac07bfa91ef569472481c6b21cead52425eb43ecf79a805128",
    ),
    (
        "docs/generated/components/theme-tokens.md",
        "90f624cb98534f0c2ce1d06568f2725f2472bf1b3fa482b21083b37786e146cd",
    ),
];
const SNAPSHOT_MANIFEST_DOC: &str = "docs/generated/snapshot-manifest.md";
const DIALOG_DOC: &str = "docs/generated/components/dialog-basic.md";
const CHROME_DOC: &str = "docs/generated/components/chrome-shell.md";
const KNOWLEDGE_DOC: &str = "docs/generated/components/knowledge-workflow.md";
const THEME_DOC: &str = "docs/generated/components/theme-tokens.md";
const CHECKED_IN_MANIFEST: &str = include_str!("../../../../docs/generated/snapshot-manifest.md");
const CHECKED_IN_DIALOG_DOC: &str =
    include_str!("../../../../docs/generated/components/dialog-basic.md");
const CHECKED_IN_CHROME_DOC: &str =
    include_str!("../../../../docs/generated/components/chrome-shell.md");
const CHECKED_IN_KNOWLEDGE_DOC: &str =
    include_str!("../../../../docs/generated/components/knowledge-workflow.md");
const CHECKED_IN_THEME_DOC: &str =
    include_str!("../../../../docs/generated/components/theme-tokens.md");
const CHECKED_IN_ICED_VISUAL_MANIFEST: &str =
    include_str!("../../../../docs/generated/iced/visual-manifest.json");

#[test]
fn manifest_validates_with_matching_artifact_hash() {
    let entry = sample_entry();
    let fixtures =
        std::collections::BTreeSet::from([ratcore::showcase_fixtures::FixtureId::new(FIXTURE)]);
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
        fixture_id: ratcore::showcase_fixtures::FixtureId::new("missing"),
        renderer: "browser".to_string(),
        artifact_path: "missing.png".to_string(),
        ..sample_entry()
    };
    let fixtures =
        std::collections::BTreeSet::from([ratcore::showcase_fixtures::FixtureId::new(FIXTURE)]);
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
    assert!(page.contains(super::fixtures::GENERATED_COMMENT));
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

#[test]
fn built_in_snapshot_manifest_validates_real_artifacts() {
    let entries = built_in_snapshot_manifest_entries();
    let fixtures = built_in_snapshot_fixture_ids();
    let artifacts = built_in_snapshot_artifacts();

    let outcome = validate_snapshot_manifest(&entries, &fixtures, &artifacts);

    assert!(outcome.is_valid());
    assert_eq!(entries.len(), EXPECTED_BASELINE_ENTRY_COUNT);
    assert!(entries.iter().any(|entry| {
        entry.fixture_id == "chrome.shell" && entry.renderer == "subwayrat-typst"
    }));
    assert!(entries.iter().any(|entry| {
        entry.fixture_id == "knowledge.workflow" && entry.renderer == "meteorite-dom"
    }));
    assert!(
        entries.iter().any(|entry| {
            entry.fixture_id == "theme.tokens" && entry.renderer == "meteorite-dom"
        })
    );
}

#[test]
fn built_in_shared_snapshot_parity_gate_accepts_real_baselines() {
    let rows = built_in_snapshot_parity_rows();
    let entries = built_in_snapshot_manifest_entries();
    let pages = built_in_component_pages();
    let artifacts = built_in_snapshot_artifacts();

    let outcome = validate_parity_manifest_gate(&rows, &entries, &pages, &artifacts);

    assert!(outcome.is_valid());
}

#[test]
fn built_in_snapshot_manifest_rejects_stale_artifact_bytes() {
    let entries = built_in_snapshot_manifest_entries();
    let fixtures = built_in_snapshot_fixture_ids();
    let mut artifacts = built_in_snapshot_artifacts();
    if let Some(first) = artifacts.first_mut() {
        first.bytes.push(b'!');
    }

    let outcome = validate_snapshot_manifest(&entries, &fixtures, &artifacts);

    assert!(!outcome.is_valid());
    assert_issue(&outcome, SnapshotIssueCode::StaleHash);
}

#[test]
fn checked_in_snapshot_artifacts_match_built_in_generation() {
    let artifacts = built_in_snapshot_artifacts();

    assert_eq!(artifacts.len(), EXPECTED_BASELINE_ENTRY_COUNT);
    assert!(artifacts.iter().all(|artifact| !artifact.bytes.is_empty()));
    for expected in doc::assertions::EXPECTED_ARTIFACTS {
        doc::assertions::assert_artifact_bytes(&artifacts, expected);
    }
}

#[test]
fn generated_manifest_and_component_pages_match_checked_in_docs() {
    let entries = built_in_snapshot_manifest_entries();
    let manifest = generate_snapshot_manifest_page(&entries);
    let manifest_status = validate_generated_document(GeneratedDocumentCheck {
        subject: SNAPSHOT_MANIFEST_DOC.to_string(),
        expected: &manifest,
        checked_in: CHECKED_IN_MANIFEST,
    });

    assert!(manifest_status.is_valid());
    assert!(manifest.contains("# Snapshot manifest"));
    let expected_docs = [
        (DIALOG_DOC, CHECKED_IN_DIALOG_DOC),
        (CHROME_DOC, CHECKED_IN_CHROME_DOC),
        (KNOWLEDGE_DOC, CHECKED_IN_KNOWLEDGE_DOC),
        (THEME_DOC, CHECKED_IN_THEME_DOC),
    ];
    for (path, checked_in) in expected_docs {
        doc::assertions::assert_generated_document(doc::assertions::ExpectedGeneratedDocument {
            path,
            checked_in,
        });
    }
}

#[test]
fn generated_document_validation_rejects_stale_bytes() {
    let entries = built_in_snapshot_manifest_entries();
    let manifest = generate_snapshot_manifest_page(&entries);
    let stale_manifest = manifest.replace("snapshot-docs-v1", "snapshot-docs-v0");

    let outcome = validate_generated_document(GeneratedDocumentCheck {
        subject: SNAPSHOT_MANIFEST_DOC.to_string(),
        expected: &manifest,
        checked_in: &stale_manifest,
    });

    assert!(!outcome.is_valid());
    assert_issue(&outcome, SnapshotIssueCode::StaleGeneratedDoc);
}

fn without_iced(entries: Vec<SnapshotManifestEntry>) -> Vec<SnapshotManifestEntry> {
    entries
        .into_iter()
        .filter(|entry| entry.renderer != ICED_VISUAL)
        .collect()
}

#[test]
fn iced_baseline_entries_equal_the_iced_visual_manifest() {
    let iced = built_in_snapshot_manifest_entries()
        .into_iter()
        .filter(|entry| entry.renderer == ICED_VISUAL)
        .collect::<Vec<_>>();
    assert_eq!(iced.len(), EXPECTED_ICED_ENTRY_COUNT);
    let lines = CHECKED_IN_ICED_VISUAL_MANIFEST.lines().collect::<Vec<_>>();
    for entry in iced {
        let at = lines
            .iter()
            .position(|line| {
                line.contains(&format!("\"artifact_path\": \"{}\"", entry.artifact_path))
            })
            .unwrap_or_else(|| panic!("{} is in the Iced manifest", entry.artifact_path));
        // fixture_id, adapter, artifact_path, blake3, width, height
        assert!(
            lines[at - 2].contains(&format!("\"fixture_id\": \"{}\"", entry.fixture_id)),
            "{}",
            lines[at - 2]
        );
        assert!(lines[at - 1].contains(&format!("\"adapter\": \"{ICED_VISUAL}\"")));
        assert!(
            lines[at + 1].contains(&format!("\"blake3\": \"{}\"", entry.blake3)),
            "{}",
            lines[at + 1]
        );
        assert!(lines[at + 2].contains(&format!("\"width\": {}", entry.size.width)));
        assert!(lines[at + 3].contains(&format!("\"height\": {}", entry.size.height)));
        assert_eq!(entry.generator, "iced-visual-v1");
    }
}

#[test]
fn subwayrat_and_meteorite_generated_output_is_byte_identical_to_the_pre_promotion_docs() {
    let existing = without_iced(built_in_snapshot_manifest_entries());
    assert_eq!(
        existing.len(),
        EXPECTED_BASELINE_ENTRY_COUNT - EXPECTED_ICED_ENTRY_COUNT
    );

    assert_eq!(
        ratcore::hash::blake3_hex(generate_snapshot_manifest_page(&existing).as_bytes()),
        PRE_PROMOTION_MANIFEST_BLAKE3
    );
    let documents = build_generated_component_documents(
        &built_in_component_doc_sources(),
        &built_in_component_pages(),
        &existing,
    );
    for (path, expected) in PRE_PROMOTION_PAGE_BLAKE3 {
        let document = documents
            .iter()
            .find(|document| document.page.path == path)
            .unwrap_or_else(|| panic!("{path} is generated"));
        assert_eq!(
            ratcore::hash::blake3_hex(document.content.as_bytes()),
            expected,
            "{path}"
        );
    }
}

#[test]
fn an_unsupported_iced_fixture_needs_no_iced_artifact() {
    let entries = built_in_snapshot_manifest_entries();
    assert!(
        entries
            .iter()
            .all(|entry| entry.fixture_id != "knowledge.workflow" || entry.renderer != ICED_VISUAL),
        "Iced does not support knowledge.workflow, so no capture of it may be claimed"
    );
    let outcome = validate_parity_manifest_gate(
        &built_in_snapshot_parity_rows(),
        &entries,
        &built_in_component_pages(),
        &built_in_snapshot_artifacts(),
    );
    assert!(outcome.is_valid(), "{:?}", outcome.issues);
}

#[test]
fn the_parity_gate_requires_visual_evidence_for_every_supported_iced_cell() {
    let outcome = validate_parity_manifest_gate(
        &built_in_snapshot_parity_rows(),
        &without_iced(built_in_snapshot_manifest_entries()),
        &built_in_component_pages(),
        &built_in_snapshot_artifacts(),
    );

    let mut missing = outcome
        .issues
        .iter()
        .filter(|issue| issue.code == SnapshotIssueCode::MissingManifestEntry)
        .map(|issue| issue.subject.as_str())
        .collect::<Vec<_>>();
    missing.sort_unstable();
    assert_eq!(
        missing,
        [
            "chrome.shell:iced-visual",
            "dialog.basic:iced-visual",
            "theme.tokens:iced-visual"
        ]
    );
}

#[test]
fn a_drifted_iced_capture_fails_with_a_stale_hash() {
    let entries = built_in_snapshot_manifest_entries();
    let fixtures = built_in_snapshot_fixture_ids();
    let mut artifacts = built_in_snapshot_artifacts();
    let capture = artifacts
        .iter_mut()
        .find(|artifact| artifact.path.ends_with(".iced-visual.png"))
        .expect("an embedded Iced capture");
    let path = capture.path.clone();
    capture.bytes.push(0);

    let outcome = validate_snapshot_manifest(&entries, &fixtures, &artifacts);

    let stale = outcome
        .issues
        .iter()
        .find(|issue| issue.code == SnapshotIssueCode::StaleHash)
        .expect("drifted bytes are reported");
    assert_eq!(stale.subject, path);
}

#[test]
fn an_iced_capture_relabeled_as_another_iced_adapter_is_rejected() {
    let mut entries = built_in_snapshot_manifest_entries();
    let fixtures = built_in_snapshot_fixture_ids();
    let artifacts = built_in_snapshot_artifacts();
    let entry = entries
        .iter_mut()
        .find(|entry| entry.renderer == ICED_VISUAL)
        .expect("an Iced entry");
    entry.renderer = "iced-semantic".to_string();
    entry.evidence_adapter = crate::showcase_renderers::EvidenceAdapterId::new("iced-semantic");

    let outcome = validate_snapshot_manifest(&entries, &fixtures, &artifacts);

    assert_issue(&outcome, SnapshotIssueCode::WrongEvidenceRole);
    assert_issue(&outcome, SnapshotIssueCode::UnknownEvidenceAdapter);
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

fn parity_row() -> ratcore::showcase_fixtures::FixtureParityRow {
    ratcore::showcase_fixtures::FixtureParityRow::new(FIXTURE, "dialog", DOC_PATH)
        .with_renderer(
            ratcore::showcase_fixtures::FixtureParityRenderer::supported(
                ratcore::showcase_fixtures::ShowcaseRenderer::Subwayrat,
                ratcore::showcase_fixtures::FixtureParityEvidenceStatus::Complete,
            ),
        )
        .with_renderer(
            ratcore::showcase_fixtures::FixtureParityRenderer::supported(
                ratcore::showcase_fixtures::ShowcaseRenderer::Meteorite,
                ratcore::showcase_fixtures::FixtureParityEvidenceStatus::Complete,
            ),
        )
}

fn assert_issue(report: &SnapshotValidationReport, code: SnapshotIssueCode) {
    assert!(report.issues.iter().any(|issue| issue.code == code));
}
