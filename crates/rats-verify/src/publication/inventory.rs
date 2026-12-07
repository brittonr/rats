//! Checked public-API baseline, rendering, and drift detection.

use std::collections::{BTreeMap, BTreeSet};

use super::api::{ApiItem, ApiKind};
use super::{API_SCHEMA, CHANGELOG_PATH, PACKAGE, PublicationIssue, PublicationIssueCode};

/// Parsed checked public-API inventory.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ApiInventory {
    /// Inventory schema.
    pub schema: String,
    /// Crate name.
    pub crate_name: String,
    /// Crate version the baseline covers.
    pub version: String,
    /// Changelog digest recorded with the baseline.
    pub changelog: String,
    /// Sorted unique items.
    pub items: Vec<ApiItem>,
}

/// Parses `ratcore/public-api.tsv`.
///
/// # Errors
///
/// Returns a diagnostic naming the line for a malformed row, unknown kind,
/// duplicate item, or missing required header.
pub fn parse_api_inventory(text: &str) -> Result<ApiInventory, String> {
    let mut headers = BTreeMap::new();
    let mut items = BTreeSet::new();
    for (index, line) in text.lines().enumerate() {
        let line_number = index + 1;
        if line.trim().is_empty() {
            continue;
        }
        if let Some(header) = line.strip_prefix('#') {
            let Some((key, value)) = header.split_once(':') else {
                return Err(format!(
                    "ratcore/public-api.tsv:{line_number}: malformed header line"
                ));
            };
            headers.insert(key.trim().to_string(), value.trim().to_string());
            continue;
        }
        let columns = line.split('\t').collect::<Vec<_>>();
        if columns.len() != 2 {
            return Err(format!(
                "ratcore/public-api.tsv:{line_number}: expected 2 columns, found {}",
                columns.len()
            ));
        }
        if columns[0].trim().is_empty() {
            return Err(format!(
                "ratcore/public-api.tsv:{line_number}: item path is empty"
            ));
        }
        let Some(kind) = ApiKind::parse(columns[1].trim()) else {
            return Err(format!(
                "ratcore/public-api.tsv:{line_number}: unknown API kind '{}'",
                columns[1]
            ));
        };
        if !items.insert(ApiItem::new(columns[0].trim(), kind)) {
            return Err(format!(
                "ratcore/public-api.tsv:{line_number}: duplicate item '{}'",
                columns[0]
            ));
        }
    }
    for required in ["schema", "crate", "version", "changelog"] {
        if !headers.contains_key(required) {
            return Err(format!(
                "ratcore/public-api.tsv: missing required header '{required}'"
            ));
        }
    }
    Ok(ApiInventory {
        schema: headers["schema"].clone(),
        crate_name: headers["crate"].clone(),
        version: headers["version"].clone(),
        changelog: headers["changelog"].clone(),
        items: items.into_iter().collect(),
    })
}

/// Renders the checked inventory deterministically.
#[must_use]
pub fn render_api_inventory(items: &[ApiItem], version: &str, changelog_digest: &str) -> String {
    let mut text = format!(
        "# schema: {API_SCHEMA}\n# crate: {PACKAGE}\n# version: {version}\n# changelog: {changelog_digest}\n"
    );
    let mut unique = items.to_vec();
    unique.sort();
    unique.dedup();
    for item in unique {
        text.push_str(&item.path);
        text.push('\t');
        text.push_str(item.kind.as_str());
        text.push('\n');
    }
    text
}

/// Returns the blake3 digest of the changelog bytes.
#[must_use]
pub fn changelog_digest(text: &str) -> String {
    blake3::hash(text.as_bytes()).to_hex().to_string()
}

/// Requires a versioned changelog section with at least one entry.
#[must_use]
pub fn changelog_issues(text: &str) -> Vec<PublicationIssue> {
    let mut issues = Vec::new();
    let has_version_section = text
        .lines()
        .any(|line| line.trim_start().starts_with("## ["));
    if !has_version_section {
        issues.push(PublicationIssue::new(
            PublicationIssueCode::ApiDrift,
            CHANGELOG_PATH,
            "the changelog has no versioned heading such as '## [Unreleased]'",
        ));
    }
    let first_section = text
        .lines()
        .position(|line| line.trim_start().starts_with("## ["));
    let has_entry = first_section.is_some_and(|start| {
        text.lines()
            .skip(start + 1)
            .take_while(|line| !line.trim_start().starts_with("## "))
            .any(|line| line.trim_start().starts_with("- "))
    });
    if !has_entry {
        issues.push(PublicationIssue::new(
            PublicationIssueCode::ApiDrift,
            CHANGELOG_PATH,
            "the first changelog section contains no '- ' entry",
        ));
    }
    issues
}

/// Compares the checked baseline with the current exported surface.
#[must_use]
pub fn api_drift(
    recorded: &ApiInventory,
    current: &[ApiItem],
    manifest_version: &str,
    current_changelog: &str,
) -> Vec<PublicationIssue> {
    let mut issues = Vec::new();
    if recorded.schema != API_SCHEMA {
        issues.push(PublicationIssue::new(
            PublicationIssueCode::ApiDrift,
            "schema",
            format!(
                "public-API inventory schema '{}' is not '{API_SCHEMA}'",
                recorded.schema
            ),
        ));
    }
    if recorded.crate_name != PACKAGE {
        issues.push(PublicationIssue::new(
            PublicationIssueCode::ApiDrift,
            "crate",
            format!(
                "public-API inventory names crate '{}', not '{PACKAGE}'",
                recorded.crate_name
            ),
        ));
    }
    if recorded.version != manifest_version {
        issues.push(PublicationIssue::new(
            PublicationIssueCode::ApiDrift,
            "version",
            format!(
                "public-API inventory covers version '{}' but the Cargo manifest version is '{manifest_version}'",
                recorded.version
            ),
        ));
    }
    if recorded.changelog != changelog_digest(current_changelog) {
        issues.push(PublicationIssue::new(
            PublicationIssueCode::ApiDrift,
            CHANGELOG_PATH,
            "the public-API baseline was recorded against a different changelog; run 'cargo xtask bless public-api' after updating the changelog",
        ));
    }
    let recorded_by_path = recorded
        .items
        .iter()
        .map(|item| (item.path.as_str(), item.kind))
        .collect::<BTreeMap<_, _>>();
    let current_by_path = current
        .iter()
        .map(|item| (item.path.as_str(), item.kind))
        .collect::<BTreeMap<_, _>>();
    for (path, kind) in &recorded_by_path {
        match current_by_path.get(path) {
            None => issues.push(PublicationIssue::new(
                PublicationIssueCode::ApiDrift,
                *path,
                format!(
                    "public API removal: '{}' ({}) is in the baseline but not exported; record the removal in ratcore/public-api.tsv and ratcore/CHANGELOG.md (breaking changes need a semver bump)",
                    path,
                    kind.as_str()
                ),
            )),
            Some(current_kind) if current_kind != kind => {
                issues.push(PublicationIssue::new(
                    PublicationIssueCode::ApiDrift,
                    *path,
                    format!(
                        "public API kind change: '{}' was '{}' and is now '{}'",
                        path,
                        kind.as_str(),
                        current_kind.as_str()
                    ),
                ));
            }
            Some(_) => {}
        }
    }
    for (path, kind) in &current_by_path {
        if !recorded_by_path.contains_key(path) {
            issues.push(PublicationIssue::new(
                PublicationIssueCode::ApiDrift,
                *path,
                format!(
                    "public API addition: '{}' ({}) is exported but missing from ratcore/public-api.tsv; add a changelog entry and run 'cargo xtask bless public-api'",
                    path,
                    kind.as_str()
                ),
            ));
        }
    }
    issues.sort();
    issues.dedup();
    issues
}
