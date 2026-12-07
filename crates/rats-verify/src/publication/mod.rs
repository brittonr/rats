//! Ratcore crates.io publication readiness policy.
//!
//! The policy is pure: callers supply `cargo package --list` output, the
//! manifest text, crate sources, the checked public-API inventory, README
//! target declarations, exact host-portability cells, the publication
//! decision record, and automated job files. Filesystem, process, and matrix
//! access stay in `rats-xtask`.

/// Cargo package covered by this policy.
pub const PACKAGE: &str = "ratcore";
/// Host-portability profile whose exact cells gate the declared targets.
pub const PROFILE: &str = "pure-core";
/// Checked public-API baseline.
pub const API_INVENTORY_PATH: &str = "ratcore/public-api.tsv";
/// Crate README carrying the declared release targets.
pub const README_PATH: &str = "ratcore/README.md";
/// Crate changelog bound to the API baseline.
pub const CHANGELOG_PATH: &str = "ratcore/CHANGELOG.md";
/// Crate manifest.
pub const MANIFEST_PATH: &str = "ratcore/Cargo.toml";
/// Written semver policy.
pub const SEMVER_POLICY_PATH: &str = "ratcore/SEMVER.md";
/// Owner publication decision record.
pub const DECISION_PATH: &str = "docs/publication-decisions.tsv";
/// Workspace package inventory.
pub const INVENTORY_PATH: &str = "docs/package-inventory.tsv";
/// Publication dossier.
pub const PUBLICATION_DOC_PATH: &str = "docs/ratcore-publication.md";
/// xtask profile name.
pub const CHECK_PROFILE: &str = "ratcore-publication";
/// Schema line for the checked public-API inventory.
pub const API_SCHEMA: &str = "rats.ratcore-public-api.v1";

/// Manifest fields required before publication.
pub const REQUIRED_MANIFEST_FIELDS: &[&str] = &[
    "description",
    "documentation",
    "keywords",
    "categories",
    "license",
    "readme",
    "rust-version",
    "include",
];

/// Edition-2024 minimum MSRV.
pub const MINIMUM_RUST_VERSION: (u32, u32) = (1, 85);

/// Files allowed at the crate root of the package.
pub const ALLOWED_PACKAGE_FILES: &[&str] = &[
    "Cargo.toml",
    "Cargo.toml.orig",
    "Cargo.lock",
    ".cargo_vcs_info.json",
    "README.md",
    "CHANGELOG.md",
    "LICENSE",
];

/// Files that must be present in the package.
pub const REQUIRED_PACKAGE_FILES: &[&str] = &[
    "Cargo.toml",
    "README.md",
    "CHANGELOG.md",
    "LICENSE",
    "src/lib.rs",
];

/// Governance modules that belong in `rats-verify`, never in the published
/// crate.
pub const GOVERNANCE_PACKAGE_PATHS: &[&str] = &[
    "src/host_portability.rs",
    "src/host_portability/",
    "src/renderer_parity.rs",
    "src/ratatui_integration.rs",
    "src/snapshot_docs.rs",
    "src/interaction_replay.rs",
    "src/interaction_replay/",
];

/// Governance module stems rejected at any depth under `src/`.
pub const GOVERNANCE_MODULE_STEMS: &[&str] = &[
    "host_portability",
    "renderer_parity",
    "ratatui_integration",
    "snapshot_docs",
    "interaction_replay",
];

/// `include` entries the manifest must declare.
pub const REQUIRED_INCLUDE_ENTRIES: &[&str] = &[
    "Cargo.toml",
    "README.md",
    "CHANGELOG.md",
    "LICENSE",
    "src/**/*.rs",
    "src/generated/**",
];

/// Sources outside the crate root that are mirrored byte-for-byte into the
/// package under `src/generated/theme/source/`.
pub const MIRRORED_PACKAGE_SOURCES: &[(&str, &str)] = &[
    (
        "ratcore/src/generated/theme/source/rats-theme-tokens.ncl",
        "themes/rats-theme-tokens.ncl",
    ),
    (
        "ratcore/src/generated/theme/source/adaptive-theme-tokens.css",
        "meteorite/crates/met-core/generated/adaptive-theme-tokens.css",
    ),
];

mod api;
mod inventory;

pub use api::{ApiItem, ApiKind, extract_public_api};
pub use inventory::{
    ApiInventory, api_drift, changelog_digest, changelog_issues, parse_api_inventory,
    render_api_inventory,
};

use crate::graduation::PublicationDecision;

/// One repository or crate file passed to a pure policy function.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceFile {
    /// Repository- or crate-relative path used in diagnostics.
    pub path: String,
    /// Complete UTF-8 contents.
    pub contents: String,
}

/// One packaged mirror and its authoritative repository source.
#[derive(Debug, Clone, Copy)]
pub struct MirroredSource<'a> {
    /// Repository-relative packaged path.
    pub package_path: &'a str,
    /// Repository-relative authoritative path.
    pub authoritative_path: &'a str,
    /// Packaged bytes.
    pub package_bytes: &'a [u8],
    /// Authoritative bytes.
    pub authoritative_bytes: &'a [u8],
}

impl SourceFile {
    /// Builds one source file.
    #[must_use]
    pub fn new(path: impl Into<String>, contents: impl Into<String>) -> Self {
        Self {
            path: path.into(),
            contents: contents.into(),
        }
    }
}

/// Stable publication issue class.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum PublicationIssueCode {
    /// Unexpected, missing, or governance package content.
    PackageContent,
    /// Missing or invalid manifest metadata.
    PackageMetadata,
    /// Public-API baseline drift.
    ApiDrift,
    /// A declared target lacks fresh exact evidence.
    TargetEvidence,
    /// The owner decision record does not authorize `published`.
    OwnerDecision,
    /// An automated job runs `cargo publish`.
    AutomatedPublish,
}

impl PublicationIssueCode {
    /// Stable lower-case label.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::PackageContent => "package-content",
            Self::PackageMetadata => "package-metadata",
            Self::ApiDrift => "api-drift",
            Self::TargetEvidence => "target-evidence",
            Self::OwnerDecision => "owner-decision",
            Self::AutomatedPublish => "automated-publish",
        }
    }
}

/// One fail-closed publication diagnostic.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct PublicationIssue {
    /// Issue class.
    pub code: PublicationIssueCode,
    /// File, item, package, target, or cell the issue names.
    pub subject: String,
    /// Human-readable explanation.
    pub message: String,
}

impl PublicationIssue {
    /// Builds one issue.
    #[must_use]
    pub fn new(
        code: PublicationIssueCode,
        subject: impl Into<String>,
        message: impl Into<String>,
    ) -> Self {
        Self {
            code,
            subject: subject.into(),
            message: message.into(),
        }
    }
}

/// Validates every path listed by `cargo package -p ratcore --list`.
#[must_use]
pub fn package_content_issues(files: &[String]) -> Vec<PublicationIssue> {
    let mut issues = Vec::new();
    if files.is_empty() {
        issues.push(PublicationIssue::new(
            PublicationIssueCode::PackageContent,
            PACKAGE,
            "cargo package --list returned no files",
        ));
        return issues;
    }
    for file in files {
        if let Some(governance) = GOVERNANCE_PACKAGE_PATHS
            .iter()
            .find(|candidate| file == *candidate || file.starts_with(*candidate))
        {
            issues.push(PublicationIssue::new(
                PublicationIssueCode::PackageContent,
                file,
                format!(
                    "governance path '{governance}' would be packaged; it belongs in rats-verify and must not ship in the crate"
                ),
            ));
            continue;
        }
        if let Some(stem) = governance_stem(file) {
            issues.push(PublicationIssue::new(
                PublicationIssueCode::PackageContent,
                file,
                format!(
                    "governance module '{stem}' would be packaged; it belongs in rats-verify and must not ship in the crate"
                ),
            ));
            continue;
        }
        if ALLOWED_PACKAGE_FILES.contains(&file.as_str())
            || file == "src/lib.rs"
            || file.starts_with("src/") && file.ends_with(".rs")
            || file.starts_with("src/generated/")
        {
            continue;
        }
        issues.push(PublicationIssue::new(
            PublicationIssueCode::PackageContent,
            file,
            "path is not in the Ratcore package allowlist",
        ));
    }
    for required in REQUIRED_PACKAGE_FILES {
        if !files.iter().any(|file| file == required) {
            issues.push(PublicationIssue::new(
                PublicationIssueCode::PackageContent,
                *required,
                "required Ratcore package file is missing from cargo package --list",
            ));
        }
    }
    issues.sort();
    issues.dedup();
    issues
}

fn governance_stem(file: &str) -> Option<&'static str> {
    let name = file.rsplit('/').next()?;
    let stem = name.split_once('.').map_or(name, |(stem, _)| stem);
    GOVERNANCE_MODULE_STEMS
        .iter()
        .find(|candidate| **candidate == stem)
        .copied()
}

/// Fails when a packaged mirror differs from its authoritative source.
#[must_use]
pub fn mirrored_source_issues(sources: &[MirroredSource<'_>]) -> Vec<PublicationIssue> {
    let mut issues = Vec::new();
    for source in sources {
        if source.package_bytes != source.authoritative_bytes {
            issues.push(PublicationIssue::new(
                PublicationIssueCode::PackageContent,
                source.package_path,
                format!(
                    "packaged mirror is not byte-identical to '{}'; regenerate the mirror before packaging",
                    source.authoritative_path
                ),
            ));
        }
    }
    issues.sort();
    issues.dedup();
    issues
}

/// Validates the crate manifest metadata and include list.
#[must_use]
pub fn manifest_issues(manifest: &str) -> Vec<PublicationIssue> {
    let mut issues = Vec::new();
    let lines = manifest.lines().map(str::trim).collect::<Vec<_>>();
    for field in REQUIRED_MANIFEST_FIELDS {
        let present = lines.iter().any(|line| {
            line.starts_with(&format!("{field} ")) || line.starts_with(&format!("{field}="))
        });
        if !present {
            issues.push(PublicationIssue::new(
                PublicationIssueCode::PackageMetadata,
                *field,
                format!("ratcore/Cargo.toml is missing required field '{field}'"),
            ));
        }
    }
    if lines
        .iter()
        .any(|line| line.starts_with("publish ") || line.starts_with("publish="))
        && lines
            .iter()
            .any(|line| line.starts_with("publish") && line.contains("false"))
    {
        issues.push(PublicationIssue::new(
            PublicationIssueCode::PackageMetadata,
            "publish",
            "ratcore/Cargo.toml sets publish = false, which blocks publication",
        ));
    }
    match manifest_string(manifest, "rust-version") {
        Some(version) => match parse_rust_version(&version) {
            Some(parsed) if parsed >= MINIMUM_RUST_VERSION => {}
            Some(parsed) => issues.push(PublicationIssue::new(
                PublicationIssueCode::PackageMetadata,
                "rust-version",
                format!(
                    "rust-version {}.{} is below the edition-2024 minimum {}.{}",
                    parsed.0, parsed.1, MINIMUM_RUST_VERSION.0, MINIMUM_RUST_VERSION.1
                ),
            )),
            None => issues.push(PublicationIssue::new(
                PublicationIssueCode::PackageMetadata,
                "rust-version",
                format!("rust-version '{version}' is not a major.minor version"),
            )),
        },
        None => {}
    }
    match manifest_string(manifest, "readme") {
        Some(readme) if readme.contains("README.md") => {}
        Some(readme) => issues.push(PublicationIssue::new(
            PublicationIssueCode::PackageMetadata,
            "readme",
            format!("readme '{readme}' must name README.md"),
        )),
        None => {}
    }
    match manifest_string(manifest, "documentation") {
        Some(documentation) if documentation.contains("docs.rs") => {}
        Some(documentation) => issues.push(PublicationIssue::new(
            PublicationIssueCode::PackageMetadata,
            "documentation",
            format!("documentation '{documentation}' must be a docs.rs URL"),
        )),
        None => {}
    }
    match manifest_array(manifest, "keywords") {
        Some(keywords) => {
            if keywords.is_empty() || keywords.len() > 5 {
                issues.push(PublicationIssue::new(
                    PublicationIssueCode::PackageMetadata,
                    "keywords",
                    format!(
                        "keywords must contain 1 to 5 entries, found {}",
                        keywords.len()
                    ),
                ));
            }
            for keyword in &keywords {
                if keyword.is_empty()
                    || keyword.len() > 20
                    || !keyword.chars().all(|character| {
                        character.is_ascii_lowercase()
                            || character.is_ascii_digit()
                            || character == '-'
                    })
                {
                    issues.push(PublicationIssue::new(
                        PublicationIssueCode::PackageMetadata,
                        "keywords",
                        format!(
                            "keyword '{keyword}' must be lowercase ASCII, at most 20 characters, and hyphenated"
                        ),
                    ));
                }
            }
        }
        None => {}
    }
    match manifest_array(manifest, "categories") {
        Some(categories) if !categories.is_empty() => {}
        Some(_) => issues.push(PublicationIssue::new(
            PublicationIssueCode::PackageMetadata,
            "categories",
            "categories must not be empty",
        )),
        None => {}
    }
    match manifest_array(manifest, "include") {
        Some(includes) => {
            for required in REQUIRED_INCLUDE_ENTRIES {
                if !includes.iter().any(|entry| entry == required) {
                    issues.push(PublicationIssue::new(
                        PublicationIssueCode::PackageMetadata,
                        "include",
                        format!("include list is missing '{required}'"),
                    ));
                }
            }
        }
        None => {}
    }
    issues.sort();
    issues.dedup();
    issues
}

/// Returns one quoted manifest field value.
#[must_use]
pub fn manifest_field(manifest: &str, key: &str) -> Option<String> {
    manifest_string(manifest, key)
}

fn manifest_string(manifest: &str, key: &str) -> Option<String> {
    manifest.lines().find_map(|line| {
        let line = line.trim();
        let rest = line.strip_prefix(key)?.trim_start();
        let rest = rest.strip_prefix('=')?.trim();
        let value = rest.trim_matches('"');
        if value.is_empty() {
            None
        } else {
            Some(value.to_string())
        }
    })
}

fn manifest_array(manifest: &str, key: &str) -> Option<Vec<String>> {
    let mut collecting = false;
    let mut values = Vec::new();
    for line in manifest.lines() {
        let line = line.trim();
        if !collecting {
            let Some(rest) = line.strip_prefix(key) else {
                continue;
            };
            let rest = rest.trim_start();
            let Some(rest) = rest.strip_prefix('=') else {
                continue;
            };
            let rest = rest.trim();
            if !rest.starts_with('[') {
                return None;
            }
            collecting = true;
            collect_quoted(rest, &mut values);
            if rest.contains(']') {
                return Some(values);
            }
            continue;
        }
        collect_quoted(line, &mut values);
        if line.contains(']') {
            return Some(values);
        }
    }
    if collecting { Some(values) } else { None }
}

fn collect_quoted(line: &str, values: &mut Vec<String>) {
    let mut current = String::new();
    let mut inside = false;
    for character in line.chars() {
        match character {
            '"' if inside => {
                values.push(std::mem::take(&mut current));
                inside = false;
            }
            '"' => inside = true,
            _ if inside => current.push(character),
            _ => {}
        }
    }
}

fn parse_rust_version(value: &str) -> Option<(u32, u32)> {
    let mut parts = value.split('.');
    let major = parts.next()?.parse().ok()?;
    let minor = parts.next()?.parse().ok()?;
    Some((major, minor))
}

/// Parses the `targets` fenced block under `## Release targets` in the README.
///
/// # Errors
///
/// Returns a diagnostic when the heading or `targets` block is missing, a line
/// is not an exact target triple, or a target is duplicated.
pub fn parse_declared_targets(readme: &str) -> Result<Vec<String>, PublicationIssue> {
    let mut in_section = false;
    let mut in_block = false;
    let mut saw_block = false;
    let mut targets = Vec::new();
    for (index, line) in readme.lines().enumerate() {
        let trimmed = line.trim();
        if !in_section {
            if trimmed == "## Release targets" {
                in_section = true;
            }
            continue;
        }
        if !in_block && trimmed.starts_with("## ") {
            break;
        }
        if !in_block {
            if trimmed == "```targets" {
                in_block = true;
                saw_block = true;
            }
            continue;
        }
        if trimmed == "```" {
            in_block = false;
            continue;
        }
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        if !is_target_triple(trimmed) {
            return Err(PublicationIssue::new(
                PublicationIssueCode::TargetEvidence,
                README_PATH,
                format!(
                    "line {} declares '{trimmed}', which is not an exact target triple",
                    index + 1
                ),
            ));
        }
        if targets.iter().any(|target| target == trimmed) {
            return Err(PublicationIssue::new(
                PublicationIssueCode::TargetEvidence,
                README_PATH,
                format!("target '{trimmed}' is declared more than once"),
            ));
        }
        targets.push(trimmed.to_string());
    }
    if !in_section {
        return Err(PublicationIssue::new(
            PublicationIssueCode::TargetEvidence,
            README_PATH,
            "ratcore/README.md has no '## Release targets' section",
        ));
    }
    if !saw_block {
        return Err(PublicationIssue::new(
            PublicationIssueCode::TargetEvidence,
            README_PATH,
            "ratcore/README.md has no fenced 'targets' block",
        ));
    }
    Ok(targets)
}

fn is_target_triple(value: &str) -> bool {
    !value.contains(char::is_whitespace)
        && value
            .chars()
            .all(|character| character.is_ascii_alphanumeric() || "_-.".contains(character))
        && value.split('-').count() >= 3
}

/// One exact `pure-core` profile/target cell.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TargetCell {
    /// Exact Rust target triple.
    pub target: String,
    /// Aggregated cell status (`supported`, `stale`, `missing`, ...).
    pub status: String,
    /// Grade statuses or the supported reason.
    pub reason: String,
}

impl TargetCell {
    /// Builds one target cell.
    #[must_use]
    pub fn new(
        target: impl Into<String>,
        status: impl Into<String>,
        reason: impl Into<String>,
    ) -> Self {
        Self {
            target: target.into(),
            status: status.into(),
            reason: reason.into(),
        }
    }
}

/// Fails when a README-declared target is not `Supported` in `pure-core`.
#[must_use]
pub fn declared_target_issues(declared: &[String], cells: &[TargetCell]) -> Vec<PublicationIssue> {
    let mut issues = Vec::new();
    for target in declared {
        let Some(cell) = cells.iter().find(|cell| cell.target == *target) else {
            issues.push(PublicationIssue::new(
                PublicationIssueCode::TargetEvidence,
                format!("cell.{PROFILE}.{target}"),
                format!(
                    "declared target '{target}' has no exact '{PROFILE}' cell in the host-portability matrix"
                ),
            ));
            continue;
        };
        if cell.status == "supported" {
            continue;
        }
        let mut named = false;
        for part in cell.reason.split(',').map(str::trim) {
            if let Some((grade, status)) = part.split_once('=') {
                named = true;
                issues.push(PublicationIssue::new(
                    PublicationIssueCode::TargetEvidence,
                    format!("cell.{PROFILE}.{target}.{grade}"),
                    format!(
                        "declared target '{target}' requires fresh '{PROFILE}' evidence but cell cell.{PROFILE}.{target}.{grade} is '{status}'"
                    ),
                ));
            }
        }
        if !named {
            issues.push(PublicationIssue::new(
                PublicationIssueCode::TargetEvidence,
                format!("cell.{PROFILE}.{target}"),
                format!(
                    "declared target '{target}' has '{PROFILE}' cell status '{}' ({})",
                    cell.status, cell.reason
                ),
            ));
        }
    }
    issues.sort();
    issues.dedup();
    issues
}

/// Reports every `pure-core` cell that is not fresh at the current source.
#[must_use]
pub fn profile_freshness_gaps(cells: &[TargetCell]) -> Vec<PublicationIssue> {
    let mut gaps = Vec::new();
    for cell in cells {
        if cell.status == "supported" {
            continue;
        }
        gaps.push(PublicationIssue::new(
            PublicationIssueCode::TargetEvidence,
            format!("cell.{PROFILE}.{}", cell.target),
            format!(
                "'{PROFILE}' evidence is not fresh for '{}': {} ({})",
                cell.target, cell.status, cell.reason
            ),
        ));
    }
    gaps.sort();
    gaps.dedup();
    gaps
}

/// Fails when an automated job invokes `cargo publish`.
#[must_use]
pub fn automated_publish_issues(files: &[SourceFile]) -> Vec<PublicationIssue> {
    let mut issues = Vec::new();
    for file in files {
        for (index, line) in file.contents.lines().enumerate() {
            let trimmed = line.trim();
            if trimmed.starts_with('#') || trimmed.starts_with("//") {
                continue;
            }
            let tokens = trimmed.split_whitespace().collect::<Vec<_>>();
            let invokes = tokens
                .windows(2)
                .any(|pair| pair[0] == "cargo" && pair[1] == "publish");
            if invokes {
                issues.push(PublicationIssue::new(
                    PublicationIssueCode::AutomatedPublish,
                    file.path.clone(),
                    format!(
                        "line {} runs 'cargo publish'; publication is an owner decision and never an automated job",
                        index + 1
                    ),
                ));
            }
        }
    }
    issues.sort();
    issues.dedup();
    issues
}

/// Cross-checks the inventory row and the owner decision record.
#[must_use]
pub fn owner_decision_issues(
    inventory: &str,
    decisions: &[PublicationDecision],
    manifest_version: &str,
) -> Vec<PublicationIssue> {
    let mut issues = Vec::new();
    let Some(publication) = inventory_publication(inventory, PACKAGE) else {
        issues.push(PublicationIssue::new(
            PublicationIssueCode::OwnerDecision,
            INVENTORY_PATH,
            format!("no inventory row for '{PACKAGE}'"),
        ));
        return issues;
    };
    let decision = decisions
        .iter()
        .find(|decision| decision.package == PACKAGE);
    if publication != "published" {
        return issues;
    }
    let Some(decision) = decision else {
        issues.push(PublicationIssue::new(
            PublicationIssueCode::OwnerDecision,
            PACKAGE,
            format!(
                "the inventory marks '{PACKAGE}' published but {DECISION_PATH} records no owner decision"
            ),
        ));
        return issues;
    };
    if decision.decision != crate::graduation::DECISION_PUBLISH {
        issues.push(PublicationIssue::new(
            PublicationIssueCode::OwnerDecision,
            PACKAGE,
            format!(
                "the inventory marks '{PACKAGE}' published but the recorded owner decision is '{}'",
                decision.decision
            ),
        ));
    }
    if decision.version != manifest_version {
        issues.push(PublicationIssue::new(
            PublicationIssueCode::OwnerDecision,
            PACKAGE,
            format!(
                "the recorded owner decision covers version '{}' but the Cargo manifest version is '{manifest_version}'",
                decision.version
            ),
        ));
    }
    issues.sort();
    issues.dedup();
    issues
}

fn inventory_publication(inventory: &str, package: &str) -> Option<String> {
    let mut lines = inventory
        .lines()
        .filter(|line| !line.trim().is_empty() && !line.trim_start().starts_with('#'));
    let header = lines.next()?;
    let columns = header.split('\t').collect::<Vec<_>>();
    let package_index = columns.iter().position(|column| *column == "package")?;
    let publication_index = columns.iter().position(|column| *column == "publication")?;
    for line in lines {
        let fields = line.split('\t').collect::<Vec<_>>();
        if fields.get(package_index) == Some(&package) {
            return fields
                .get(publication_index)
                .map(|value| (*value).to_string());
        }
    }
    None
}

#[cfg(test)]
mod tests;
