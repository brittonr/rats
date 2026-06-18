const FEATURE_SHARED: &str = "fixtures.shared";
const FEATURE_TUI: &str = "chrome.overlay";
const FAMILY_FIXTURES: &str = "fixtures";
const FAMILY_CHROME: &str = "chrome";
const OWNER_RATCORE: &str = "ratcore";
const NEXT_DONE: &str = "maintain parity evidence";
const NEXT_METEORITE: &str = "build Meteorite adapter";
const EVIDENCE_DOCS: &str = "docs/showcase-fixture-coverage.md";
const REASON_TERMINAL: &str = "terminal-only chrome primitive";
const MALFORMED_ROW_COUNT: usize = 3;
const MIN_MALFORMED_ISSUES: usize = 5;

#[test]
fn complete_shared_rows_pass_with_evidence() {
    let rows = vec![
        crate::renderer_parity::Row::new(FEATURE_SHARED, FAMILY_FIXTURES, OWNER_RATCORE, NEXT_DONE)
            .with_renderer(
                crate::renderer_parity::Support::new("subwayrat", "complete")
                    .with_evidence(EVIDENCE_DOCS),
            )
            .with_renderer(
                crate::renderer_parity::Support::new("meteorite", "complete")
                    .with_evidence(EVIDENCE_DOCS),
            ),
    ];

    let outcome = crate::renderer_parity::validate(&rows);

    assert!(outcome.is_valid(), "issues: {:?}", outcome.issues);
    assert_eq!(outcome.rows[0].feature_id, FEATURE_SHARED);
}

#[test]
fn malformed_rows_fail_with_deterministic_diagnostics() {
    let duplicate = crate::renderer_parity::Row::new(FEATURE_TUI, FAMILY_CHROME, OWNER_RATCORE, "")
        .with_renderer(crate::renderer_parity::Support::new(
            "subwayrat",
            "complete",
        ))
        .with_renderer(crate::renderer_parity::Support::new(
            "meteorite",
            "unsupported",
        ));
    let unknown =
        crate::renderer_parity::Row::new("unknown.status", "chrome", "ratcore", NEXT_METEORITE)
            .with_renderer(crate::renderer_parity::Support::new("subwayrat", "ready"))
            .with_renderer(
                crate::renderer_parity::Support::new("meteorite", "divergent")
                    .with_reason(REASON_TERMINAL),
            );

    let outcome = crate::renderer_parity::validate(&[duplicate.clone(), duplicate, unknown]);

    assert!(!outcome.is_valid());
    assert_eq!(outcome.rows.len(), MALFORMED_ROW_COUNT);
    assert!(outcome.issues.len() >= MIN_MALFORMED_ISSUES);
    assert_issue(
        &outcome.issues,
        crate::renderer_parity::IssueCode::DuplicateFeatureId,
    );
    assert_issue(
        &outcome.issues,
        crate::renderer_parity::IssueCode::MissingEvidence,
    );
    assert_issue(
        &outcome.issues,
        crate::renderer_parity::IssueCode::MissingReason,
    );
    assert_issue(
        &outcome.issues,
        crate::renderer_parity::IssueCode::MissingNextAction,
    );
    assert_issue(
        &outcome.issues,
        crate::renderer_parity::IssueCode::UnknownStatus,
    );
}

#[test]
fn missing_label_is_reported() {
    let row =
        crate::renderer_parity::Row::new(FEATURE_TUI, FAMILY_CHROME, OWNER_RATCORE, NEXT_METEORITE)
            .with_renderer(
                crate::renderer_parity::Support::new("subwayrat", "complete")
                    .with_evidence(EVIDENCE_DOCS),
            );

    let outcome = crate::renderer_parity::validate(&[row]);

    assert!(!outcome.is_valid());
    assert_eq!(outcome.issues[0].subject, "meteorite");
    assert_issue(
        &outcome.issues,
        crate::renderer_parity::IssueCode::MissingRendererLabel,
    );
}

fn assert_issue(issues: &[crate::renderer_parity::Issue], code: crate::renderer_parity::IssueCode) {
    assert!(issues.iter().any(|issue| issue.code == code));
}
