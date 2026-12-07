use super::{
    ApiItem, ApiKind, CHANGELOG_PATH, DECISION_PATH, MirroredSource, PublicationIssueCode,
    SourceFile, TargetCell, api_drift, automated_publish_issues, changelog_digest,
    changelog_issues, declared_target_issues, extract_public_api, manifest_issues,
    mirrored_source_issues, owner_decision_issues, package_content_issues, parse_api_inventory,
    parse_declared_targets, profile_freshness_gaps, render_api_inventory,
};
use crate::graduation::{DECISION_HOLD, DECISION_PUBLISH, PublicationDecision};

fn manifest() -> String {
    let include = [
        "Cargo.toml",
        "README.md",
        "CHANGELOG.md",
        "LICENSE",
        "src/**/*.rs",
        "src/generated/**",
    ]
    .iter()
    .map(|entry| format!("  \"{entry}\",\n"))
    .collect::<String>();
    format!(
        "[package]\nname = \"ratcore\"\nversion = \"0.1.0\"\nedition = \"2024\"\nlicense = \"MIT\"\ndescription = \"Renderer-neutral application logic\"\ndocumentation = \"https://docs.rs/ratcore\"\nreadme = \"README.md\"\nrust-version = \"1.85\"\nkeywords = [\"tui\", \"ratatui\", \"ui\"]\ncategories = [\"gui\", \"development-tools\"]\ninclude = [\n{include}]\n"
    )
}

fn package_files() -> Vec<String> {
    [
        "Cargo.toml",
        ".cargo_vcs_info.json",
        "Cargo.toml.orig",
        "README.md",
        "CHANGELOG.md",
        "LICENSE",
        "src/lib.rs",
        "src/query/mod.rs",
        "src/generated/theme/adaptive/ratatui.txt",
    ]
    .iter()
    .map(|file| (*file).to_string())
    .collect()
}

fn readme_with_targets(targets: &[&str]) -> String {
    let block = targets.join("\n");
    format!("# Ratcore\n\n## Release targets\n\nr[ratcore.targets]\n\n```targets\n{block}\n```\n")
}

fn api_fixture(include_validate: bool) -> Vec<SourceFile> {
    let checks = if include_validate {
        "pub struct Query;\n\nimpl Query {\n    pub fn new() -> Self {\n        Self\n    }\n}\n\npub fn validate_query() {}\n\nsemantic_string_id! {\n    pub struct QueryId;\n}\n"
    } else {
        "pub struct Query;\n\nimpl Query {\n    pub fn new() -> Self {\n        Self\n    }\n}\n\nsemantic_string_id! {\n    pub struct QueryId;\n}\n"
    };
    let reexports = if include_validate {
        "pub use checks::{Query, QueryId, validate_query};"
    } else {
        "pub use checks::{Query, QueryId};"
    };
    vec![
        SourceFile::new(
            "src/lib.rs",
            "#[path = \"filter/core.rs\"]\nmod filter_core;\n\npub mod query {\n    pub use crate::filter_core::*;\n}\n",
        ),
        SourceFile::new("src/filter/core.rs", format!("mod checks;\n{reexports}\n")),
        SourceFile::new("src/filter/checks.rs", checks),
    ]
}

fn api_paths(items: &[ApiItem]) -> Vec<String> {
    items
        .iter()
        .map(|item| format!("{}\t{}", item.path, item.kind.as_str()))
        .collect()
}

#[test]
fn package_contents_reject_governance_and_unlisted_paths() {
    assert!(package_content_issues(&package_files()).is_empty());

    let mut files = package_files();
    files.push("src/host_portability.rs".to_string());
    let issues = package_content_issues(&files);
    assert!(
        issues.iter().any(|issue| {
            issue.code == PublicationIssueCode::PackageContent
                && issue.subject == "src/host_portability.rs"
                && issue.message.contains("governance")
        }),
        "{issues:#?}"
    );

    let mut files = package_files();
    files.push("src/generated/theme/interaction_replay.rs".to_string());
    let issues = package_content_issues(&files);
    assert!(
        issues.iter().any(|issue| {
            issue.subject == "src/generated/theme/interaction_replay.rs"
                && issue.message.contains("governance module")
        }),
        "{issues:#?}"
    );

    let mut files = package_files();
    files.push("flake.nix".to_string());
    let issues = package_content_issues(&files);
    assert!(
        issues.iter().any(|issue| issue.subject == "flake.nix"),
        "{issues:#?}"
    );

    let mut files = package_files();
    files.retain(|file| file != "CHANGELOG.md");
    let issues = package_content_issues(&files);
    assert!(
        issues
            .iter()
            .any(|issue| issue.subject == "CHANGELOG.md" && issue.message.contains("missing")),
        "{issues:#?}"
    );
}

#[test]
fn manifest_requires_metadata_and_include_entries() {
    assert!(
        manifest_issues(&manifest()).is_empty(),
        "{:#?}",
        manifest_issues(&manifest())
    );

    let text = manifest().replace("keywords = [\"tui\", \"ratatui\", \"ui\"]\n", "");
    let issues = manifest_issues(&text);
    assert!(
        issues
            .iter()
            .any(|issue| issue.subject == "keywords" && issue.message.contains("missing")),
        "{issues:#?}"
    );

    let text = manifest().replace("  \"CHANGELOG.md\",\n", "");
    let issues = manifest_issues(&text);
    assert!(
        issues
            .iter()
            .any(|issue| issue.subject == "include" && issue.message.contains("CHANGELOG.md")),
        "{issues:#?}"
    );
}

#[test]
fn extractor_follows_reexports_methods_and_identity_macros() {
    let items = extract_public_api(&api_fixture(true)).expect("fixture extracts");
    let paths = api_paths(&items);
    for expected in [
        "query\tmodule",
        "query::Query\tstruct",
        "query::Query::new\tfn",
        "query::QueryId\tstruct",
        "query::validate_query\tfn",
    ] {
        assert!(
            paths.contains(&expected.to_string()),
            "missing {expected}: {paths:#?}"
        );
    }
    assert!(
        paths.iter().all(|path| !path.starts_with("filter_core")),
        "private modules are not public surface: {paths:#?}"
    );
}

#[test]
fn unrecorded_query_removal_fails_naming_the_item() {
    let before = extract_public_api(&api_fixture(true)).expect("fixture extracts");
    let changelog = "## [Unreleased]\n\n- Initial baseline.\n";
    let rendered = render_api_inventory(&before, "0.1.0", &changelog_digest(changelog));
    let recorded = parse_api_inventory(&rendered).expect("baseline parses");

    let after = extract_public_api(&api_fixture(false)).expect("fixture extracts");
    let issues = api_drift(&recorded, &after, "0.1.0", changelog);
    assert!(
        issues.iter().any(|issue| {
            issue.code == PublicationIssueCode::ApiDrift
                && issue.subject == "query::validate_query"
                && issue.message.contains("public API removal")
        }),
        "{issues:#?}"
    );
}

#[test]
fn changelog_digest_and_entry_are_checked() {
    let changelog = "## [Unreleased]\n\n- Initial baseline.\n";
    assert!(changelog_issues(changelog).is_empty());

    let before = extract_public_api(&api_fixture(true)).expect("fixture extracts");
    let rendered = render_api_inventory(&before, "0.1.0", &changelog_digest(changelog));
    let recorded = parse_api_inventory(&rendered).expect("baseline parses");
    let changed = "## [Unreleased]\n\n- Initial baseline.\n- New entry.\n";
    let issues = api_drift(&recorded, &before, "0.1.0", changed);
    assert!(
        issues.iter().any(|issue| {
            issue.subject == CHANGELOG_PATH && issue.message.contains("bless public-api")
        }),
        "{issues:#?}"
    );

    let issues = changelog_issues("## [Unreleased]\n\nNo entries.\n");
    assert!(
        issues
            .iter()
            .any(|issue| issue.subject == CHANGELOG_PATH && issue.message.contains("'- '")),
        "{issues:#?}"
    );
}

#[test]
fn declared_stale_target_fails_readiness_naming_target_and_cell() {
    let readme = readme_with_targets(&["wasm32-unknown-unknown"]);
    let declared = parse_declared_targets(&readme).expect("targets parse");
    let cells = vec![TargetCell::new(
        "wasm32-unknown-unknown",
        "stale",
        "compile=stale",
    )];
    let issues = declared_target_issues(&declared, &cells);
    assert!(
        issues.iter().any(|issue| {
            issue.code == PublicationIssueCode::TargetEvidence
                && issue.subject == "cell.pure-core.wasm32-unknown-unknown.compile"
                && issue.message.contains("wasm32-unknown-unknown")
        }),
        "{issues:#?}"
    );

    let gaps = profile_freshness_gaps(&cells);
    assert_eq!(gaps.len(), 1);
    assert_eq!(gaps[0].subject, "cell.pure-core.wasm32-unknown-unknown");
}

#[test]
fn empty_target_block_parses_and_missing_block_fails() {
    let declared = parse_declared_targets(&readme_with_targets(&[])).expect("empty block parses");
    assert!(declared.is_empty());

    let issue =
        parse_declared_targets("# Ratcore\n\nNo targets here.\n").expect_err("missing section");
    assert!(issue.message.contains("## Release targets"), "{issue:?}");
}

#[test]
fn automated_jobs_must_not_run_cargo_publish() {
    let files = vec![
        SourceFile::new(
            ".github/workflows/release.yml",
            "jobs:\n  publish:\n    steps:\n      - run: cargo publish -p ratcore\n",
        ),
        SourceFile::new("tools/check-release.sh", "# cargo publish is owner-only\n"),
    ];
    let issues = automated_publish_issues(&files);
    assert_eq!(issues.len(), 1);
    assert_eq!(issues[0].subject, ".github/workflows/release.yml");
    assert_eq!(issues[0].code, PublicationIssueCode::AutomatedPublish);
}

#[test]
fn packaged_theme_mirror_must_match_authoritative_bytes() {
    let matching = MirroredSource {
        package_path: "ratcore/src/generated/theme/source/rats-theme-tokens.ncl",
        authoritative_path: "themes/rats-theme-tokens.ncl",
        package_bytes: b"source",
        authoritative_bytes: b"source",
    };
    assert!(mirrored_source_issues(&[matching]).is_empty());

    let stale = MirroredSource {
        package_path: "ratcore/src/generated/theme/source/rats-theme-tokens.ncl",
        authoritative_path: "themes/rats-theme-tokens.ncl",
        package_bytes: b"stale",
        authoritative_bytes: b"source",
    };
    let issues = mirrored_source_issues(&[stale]);
    assert_eq!(issues.len(), 1);
    assert_eq!(
        issues[0].subject,
        "ratcore/src/generated/theme/source/rats-theme-tokens.ncl"
    );
    assert!(
        issues[0].message.contains("themes/rats-theme-tokens.ncl"),
        "{issues:#?}"
    );
}

fn inventory_with(publication: &str) -> String {
    format!(
        "package\trole\tmaturity\tpublication\ttarget\tdocumentation\nratcore\tpublic-library\tpreview\t{publication}\tportable\t./docs/ratcore-publication.md\n"
    )
}

fn decision(value: &str, version: &str) -> PublicationDecision {
    PublicationDecision {
        package: "ratcore".to_string(),
        decision: value.to_string(),
        version: version.to_string(),
        owner: "ratcore-maintainers".to_string(),
        decided_on: "2026-12-07".to_string(),
    }
}

#[test]
fn published_row_requires_a_matching_publish_decision() {
    let issues = owner_decision_issues(&inventory_with("published"), &[], "0.1.0");
    assert!(
        issues
            .iter()
            .any(|issue| issue.code == PublicationIssueCode::OwnerDecision
                && issue.message.contains("no owner decision")),
        "{issues:#?}"
    );

    let issues = owner_decision_issues(
        &inventory_with("published"),
        &[decision(DECISION_HOLD, "0.1.0")],
        "0.1.0",
    );
    assert!(
        issues.iter().any(|issue| issue.message.contains("'hold'")),
        "{issues:#?}"
    );

    let issues = owner_decision_issues(
        &inventory_with("published"),
        &[decision(DECISION_PUBLISH, "0.2.0")],
        "0.1.0",
    );
    assert!(
        issues.iter().any(|issue| {
            issue.message.contains("'0.2.0'") && issue.message.contains("'0.1.0'")
        }),
        "{issues:#?}"
    );

    let issues = owner_decision_issues(
        &inventory_with("published"),
        &[decision(DECISION_PUBLISH, "0.1.0")],
        "0.1.0",
    );
    assert!(issues.is_empty(), "{issues:#?}");

    let issues = owner_decision_issues(
        &inventory_with("approved"),
        &[decision(DECISION_HOLD, "0.1.0")],
        "0.1.0",
    );
    assert!(
        issues.is_empty(),
        "approved rows need no publish decision: {issues:#?}"
    );
}

#[test]
fn inventory_round_trip_is_sorted_and_rejects_unknown_kinds() {
    let items = vec![
        ApiItem::new("query::validate_query", ApiKind::Fn),
        ApiItem::new("query", ApiKind::Module),
        ApiItem::new("query::Query", ApiKind::Struct),
    ];
    let text = render_api_inventory(&items, "0.1.0", "abc");
    let parsed = parse_api_inventory(&text).expect("inventory parses");
    assert_eq!(parsed.items.len(), 3);
    assert_eq!(parsed.items[0].path, "query");

    let bad = text.replace("query::Query\tstruct", "query::Query\tnonsense");
    let error = parse_api_inventory(&bad).expect_err("unknown kind");
    assert!(error.contains("unknown API kind"), "{error}");

    assert!(
        DECISION_PATH.ends_with(".tsv"),
        "decision record remains a checked TSV"
    );
}
