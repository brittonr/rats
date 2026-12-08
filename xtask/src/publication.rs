//! `cargo xtask check ratcore-publication` and `bless public-api`.
//!
//! Policy lives in `rats_verify::publication`; this module runs
//! `cargo package -p ratcore --list` and a credentialed-free
//! `cargo publish --dry-run -p ratcore`, reads checked files, builds the
//! current host-portability matrix, and emits receipts. The dry run aborts
//! before upload; this module never publishes.

use std::fs;
use std::path::Path;
use std::process::Command;

use rats_verify::graduation::parse_publication_decisions;
use rats_verify::publication::{
    API_INVENTORY_PATH, CHANGELOG_PATH, CHECK_PROFILE, DECISION_PATH, INVENTORY_PATH,
    MANIFEST_PATH, MIRRORED_PACKAGE_SOURCES, MirroredSource, PROFILE, PUBLICATION_DOC_PATH,
    PublicationIssue, PublicationIssueCode, README_PATH, SEMVER_POLICY_PATH, SourceFile,
    TargetCell, api_drift, automated_publish_issues, changelog_digest, changelog_issues,
    declared_target_issues, extract_public_api, manifest_field, manifest_issues,
    mirrored_source_issues, owner_decision_issues, package_content_issues, parse_api_inventory,
    parse_declared_targets, profile_freshness_gaps, render_api_inventory,
};

use crate::output::{EX_DATAERR, emit_receipt};

const COMMAND: &str = "cargo xtask check ratcore-publication";

/// Runs the publication readiness check.
pub fn run(root: &Path) -> u8 {
    if let Err(code) = crate::checks::preflight(
        root,
        PROFILE,
        "package",
        COMMAND,
        &[crate::checks::Prerequisite::Command("cargo")],
    ) {
        return code;
    }
    let package_list = match cargo_package_list(root) {
        Ok(files) => files,
        Err(error) => return fail("package", &error),
    };
    let manifest = match read_file(root, MANIFEST_PATH) {
        Ok(text) => text,
        Err(error) => return fail("package", &error),
    };
    let version = manifest_field(&manifest, "version").unwrap_or_default();

    let mut package_issues = package_content_issues(&package_list);
    package_issues.extend(manifest_issues(&manifest));
    match mirror_issues(root) {
        Ok(issues) => package_issues.extend(issues),
        Err(error) => package_issues.push(PublicationIssue::new(
            PublicationIssueCode::PackageContent,
            "src/generated/theme/source",
            error,
        )),
    }

    let dry_run_issues = dry_run_publish(root);
    let api_issues = api_issues(root, &version).unwrap_or_else(|error| {
        vec![PublicationIssue::new(
            PublicationIssueCode::ApiDrift,
            API_INVENTORY_PATH,
            error,
        )]
    });
    let targets = target_report(root);
    let owner_issues = owner_issues(root, &version).unwrap_or_else(|error| {
        vec![PublicationIssue::new(
            PublicationIssueCode::OwnerDecision,
            DECISION_PATH,
            error,
        )]
    });
    let publish_issues = publish_issues(root).unwrap_or_else(|error| {
        vec![PublicationIssue::new(
            PublicationIssueCode::AutomatedPublish,
            ".github/workflows",
            error,
        )]
    });

    print_issues(&package_issues);
    print_issues(&dry_run_issues);
    print_issues(&api_issues);
    print_issues(&targets.violations);
    print_issues(&targets.gaps);
    print_issues(&owner_issues);
    print_issues(&publish_issues);

    let package_result = if package_issues.is_empty() {
        "pass"
    } else {
        "fail"
    };
    emit_receipt(
        CHECK_PROFILE,
        "package",
        COMMAND,
        package_result,
        &summarize(&package_issues),
        PUBLICATION_DOC_PATH,
    );
    let dry_run_result = if dry_run_issues.is_empty() {
        "pass"
    } else {
        "fail"
    };
    emit_receipt(
        CHECK_PROFILE,
        "dry-run",
        COMMAND,
        dry_run_result,
        &summarize(&dry_run_issues),
        PUBLICATION_DOC_PATH,
    );
    let api_result = if api_issues.is_empty() {
        "pass"
    } else {
        "fail"
    };
    emit_receipt(
        CHECK_PROFILE,
        "api",
        COMMAND,
        api_result,
        &summarize(&api_issues),
        PUBLICATION_DOC_PATH,
    );
    let (target_result, target_blocker) = if !targets.violations.is_empty() {
        ("fail", summarize(&targets.violations))
    } else if targets.declared == 0 {
        (
            "blocked",
            "no release target is declared in ratcore/README.md".to_string(),
        )
    } else if !targets.gaps.is_empty() || !targets.fresh {
        ("blocked", summarize(&targets.gaps))
    } else {
        ("pass", "-".to_string())
    };
    emit_receipt(
        CHECK_PROFILE,
        "targets",
        COMMAND,
        target_result,
        &target_blocker,
        PUBLICATION_DOC_PATH,
    );
    let owner_result = if owner_issues.is_empty() {
        "pass"
    } else {
        "fail"
    };
    emit_receipt(
        CHECK_PROFILE,
        "owner-decision",
        COMMAND,
        owner_result,
        &summarize(&owner_issues),
        PUBLICATION_DOC_PATH,
    );
    let publish_result = if publish_issues.is_empty() {
        "pass"
    } else {
        "fail"
    };
    emit_receipt(
        CHECK_PROFILE,
        "automated-publish",
        COMMAND,
        publish_result,
        &summarize(&publish_issues),
        PUBLICATION_DOC_PATH,
    );

    let ready = package_issues.is_empty()
        && dry_run_issues.is_empty()
        && api_issues.is_empty()
        && targets.violations.is_empty()
        && targets.declared > 0
        && targets.gaps.is_empty()
        && targets.fresh
        && owner_issues.is_empty()
        && publish_issues.is_empty();
    println!(
        "{CHECK_PROFILE}: ready={} declared={} fresh={} gaps={}",
        if ready { "yes" } else { "no" },
        targets.declared,
        targets.fresh,
        targets.gaps.len()
    );

    if package_issues.is_empty()
        && dry_run_issues.is_empty()
        && api_issues.is_empty()
        && targets.violations.is_empty()
        && owner_issues.is_empty()
        && publish_issues.is_empty()
    {
        0
    } else {
        EX_DATAERR
    }
}

struct TargetReport {
    declared: usize,
    fresh: bool,
    violations: Vec<PublicationIssue>,
    gaps: Vec<PublicationIssue>,
}

fn target_report(root: &Path) -> TargetReport {
    let mut report = TargetReport {
        declared: 0,
        fresh: false,
        violations: Vec::new(),
        gaps: Vec::new(),
    };
    let readme = match read_file(root, README_PATH) {
        Ok(readme) => readme,
        Err(error) => {
            report.violations.push(PublicationIssue::new(
                PublicationIssueCode::TargetEvidence,
                README_PATH,
                error,
            ));
            return report;
        }
    };
    let declared = match parse_declared_targets(&readme) {
        Ok(declared) => declared,
        Err(issue) => {
            report.violations.push(issue);
            return report;
        }
    };
    report.declared = declared.len();
    let (outcome, receipt_issues) =
        match crate::commands::matrix::current_matrix(root, Some(PROFILE)) {
            Ok(result) => result,
            Err(error) => {
                report.gaps.push(PublicationIssue::new(
                    PublicationIssueCode::TargetEvidence,
                    "matrix",
                    error,
                ));
                return report;
            }
        };
    if !receipt_issues.is_empty() {
        report.gaps.push(PublicationIssue::new(
            PublicationIssueCode::TargetEvidence,
            "matrix",
            format!(
                "the host-portability receipt table has {} parse issue(s)",
                receipt_issues.len()
            ),
        ));
    }
    let cells = outcome
        .build
        .cells
        .iter()
        .filter(|cell| cell.profile.as_str() == PROFILE)
        .map(|cell| {
            TargetCell::new(
                cell.target.as_str(),
                cell.status.as_str(),
                cell.reason.clone(),
            )
        })
        .collect::<Vec<_>>();
    report.violations = declared_target_issues(&declared, &cells);
    report.gaps = profile_freshness_gaps(&cells);
    report.fresh = outcome.require_fresh_passed && receipt_issues.is_empty();
    if declared.is_empty() {
        report.gaps.push(PublicationIssue::new(
            PublicationIssueCode::TargetEvidence,
            README_PATH,
            format!(
                "no release target is declared; declare one only after its '{PROFILE}' cells are Supported"
            ),
        ));
    }
    report
}

fn api_issues(root: &Path, version: &str) -> Result<Vec<PublicationIssue>, String> {
    let sources = crate_sources(root)?;
    let current = extract_public_api(&sources)?;
    let inventory = read_file(root, API_INVENTORY_PATH)?;
    let recorded = parse_api_inventory(&inventory)?;
    let changelog = read_file(root, CHANGELOG_PATH)?;
    let mut issues = changelog_issues(&changelog);
    issues.extend(api_drift(&recorded, &current, version, &changelog));
    if !root.join(SEMVER_POLICY_PATH).is_file() {
        issues.push(PublicationIssue::new(
            PublicationIssueCode::ApiDrift,
            SEMVER_POLICY_PATH,
            "the written semver policy is missing",
        ));
    }
    Ok(issues)
}

fn mirror_issues(root: &Path) -> Result<Vec<PublicationIssue>, String> {
    let mut owned = Vec::new();
    for (package_path, authoritative_path) in MIRRORED_PACKAGE_SOURCES {
        let package_bytes = fs::read(root.join(package_path))
            .map_err(|error| format!("cannot read {package_path}: {error}"))?;
        let authoritative_bytes = fs::read(root.join(authoritative_path))
            .map_err(|error| format!("cannot read {authoritative_path}: {error}"))?;
        owned.push((
            *package_path,
            *authoritative_path,
            package_bytes,
            authoritative_bytes,
        ));
    }
    let mirrors = owned
        .iter()
        .map(
            |(package_path, authoritative_path, package_bytes, authoritative_bytes)| {
                MirroredSource {
                    package_path,
                    authoritative_path,
                    package_bytes,
                    authoritative_bytes,
                }
            },
        )
        .collect::<Vec<_>>();
    Ok(mirrored_source_issues(&mirrors))
}

fn owner_issues(root: &Path, version: &str) -> Result<Vec<PublicationIssue>, String> {
    let decisions_text = read_file(root, DECISION_PATH)?;
    let decisions = parse_publication_decisions(&decisions_text)?;
    let inventory = read_file(root, INVENTORY_PATH)?;
    Ok(owner_decision_issues(&inventory, &decisions, version))
}

fn publish_issues(root: &Path) -> Result<Vec<PublicationIssue>, String> {
    let mut files = collect_files(root, ".github/workflows", None)?;
    files.extend(collect_files(root, "tools", Some("sh"))?);
    let sources = files
        .into_iter()
        .map(|(path, contents)| SourceFile::new(path, contents))
        .collect::<Vec<_>>();
    Ok(automated_publish_issues(&sources))
}

fn crate_sources(root: &Path) -> Result<Vec<SourceFile>, String> {
    collect_files(root, "ratcore/src", Some("rs"))?
        .into_iter()
        .map(|(path, contents)| {
            let relative = path
                .strip_prefix("ratcore/")
                .ok_or_else(|| format!("source path '{path}' is outside ratcore/"))?;
            Ok(SourceFile::new(relative, contents))
        })
        .collect()
}

fn collect_files(
    root: &Path,
    relative_directory: &str,
    extension: Option<&str>,
) -> Result<Vec<(String, String)>, String> {
    let directory = root.join(relative_directory);
    if !directory.is_dir() {
        return Ok(Vec::new());
    }
    let mut files = Vec::new();
    walk(root, &directory, extension, &mut files)?;
    files.sort_by(|left, right| left.0.cmp(&right.0));
    Ok(files)
}

fn walk(
    root: &Path,
    directory: &Path,
    extension: Option<&str>,
    files: &mut Vec<(String, String)>,
) -> Result<(), String> {
    let mut entries = fs::read_dir(directory)
        .map_err(|error| format!("cannot read {}: {error}", directory.display()))?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|error| format!("cannot read {}: {error}", directory.display()))?;
    entries.sort_by_key(std::fs::DirEntry::path);
    for entry in entries {
        let path = entry.path();
        let file_type = entry
            .file_type()
            .map_err(|error| format!("cannot inspect {}: {error}", path.display()))?;
        if file_type.is_dir() {
            walk(root, &path, extension, files)?;
            continue;
        }
        if !file_type.is_file() {
            continue;
        }
        if let Some(extension) = extension
            && path.extension().and_then(std::ffi::OsStr::to_str) != Some(extension)
        {
            continue;
        }
        let relative = path
            .strip_prefix(root)
            .map_err(|_| format!("{} is outside the repository", path.display()))?
            .to_string_lossy()
            .replace('\\', "/");
        let contents = fs::read_to_string(&path)
            .map_err(|error| format!("cannot read {relative}: {error}"))?;
        files.push((relative, contents));
    }
    Ok(())
}

/// Verifies the crate with `cargo publish --dry-run`, which aborts before upload.
///
/// The verification build uses a dedicated target directory so it cannot wait on
/// the target-directory lock the invoking `cargo xtask` process already holds.
fn dry_run_publish(root: &Path) -> Vec<PublicationIssue> {
    let target = root.join("target/ratcore-publication-dry-run");
    let output = match Command::new("cargo")
        .args([
            "publish",
            "--dry-run",
            "-p",
            "ratcore",
            "--locked",
            "--allow-dirty",
        ])
        .env("CARGO_TARGET_DIR", &target)
        .current_dir(root)
        .output()
    {
        Ok(output) => output,
        Err(error) => {
            return vec![PublicationIssue::new(
                PublicationIssueCode::PackageContent,
                "cargo publish --dry-run",
                format!("cannot run cargo publish --dry-run -p ratcore: {error}"),
            )];
        }
    };
    if output.status.success() {
        return Vec::new();
    }
    let stderr = String::from_utf8_lossy(&output.stderr);
    vec![PublicationIssue::new(
        PublicationIssueCode::PackageContent,
        "cargo publish --dry-run",
        format!(
            "cargo publish --dry-run -p ratcore exited with {}: {}",
            output.status,
            stderr
                .lines()
                .rev()
                .take(8)
                .collect::<Vec<_>>()
                .into_iter()
                .rev()
                .collect::<Vec<_>>()
                .join(" ")
        ),
    )]
}

fn cargo_package_list(root: &Path) -> Result<Vec<String>, String> {
    let output = Command::new("cargo")
        .args([
            "package",
            "-p",
            "ratcore",
            "--list",
            "--offline",
            "--allow-dirty",
        ])
        .current_dir(root)
        .output()
        .map_err(|error| format!("cannot run cargo package -p ratcore --list: {error}"))?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(format!(
            "cargo package -p ratcore --list exited with {}: {}",
            output.status,
            stderr
                .lines()
                .rev()
                .take(8)
                .collect::<Vec<_>>()
                .into_iter()
                .rev()
                .collect::<Vec<_>>()
                .join(" ")
        ));
    }
    Ok(parse_package_list(&String::from_utf8_lossy(&output.stdout)))
}

fn parse_package_list(stdout: &str) -> Vec<String> {
    stdout
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(str::to_string)
        .collect()
}

fn read_file(root: &Path, relative: &str) -> Result<String, String> {
    fs::read_to_string(root.join(relative))
        .map_err(|error| format!("cannot read {relative}: {error}"))
}

fn print_issues(issues: &[PublicationIssue]) {
    for issue in issues {
        eprintln!(
            "{CHECK_PROFILE}: {}: {}: {}",
            issue.code.as_str(),
            issue.subject,
            issue.message
        );
    }
}

fn summarize(issues: &[PublicationIssue]) -> String {
    match issues.first() {
        None => "-".to_string(),
        Some(first) if issues.len() == 1 => first.message.clone(),
        Some(first) => format!("{} (+{} more)", first.message, issues.len() - 1),
    }
}

fn fail(scope: &str, reason: &str) -> u8 {
    emit_receipt(
        CHECK_PROFILE,
        scope,
        COMMAND,
        "fail",
        reason,
        PUBLICATION_DOC_PATH,
    );
    eprintln!("{CHECK_PROFILE}: {reason}");
    EX_DATAERR
}

/// Regenerates or verifies `ratcore/public-api.tsv`.
///
/// Returns [`EX_DATAERR`] when the baseline drifts or a write would record an
/// API change without a changelog update.
pub(crate) fn bless_api(root: &Path, check: bool) -> u8 {
    let sources = match crate_sources(root) {
        Ok(sources) => sources,
        Err(error) => {
            eprintln!("bless public-api: {error}");
            return EX_DATAERR;
        }
    };
    let current = match extract_public_api(&sources) {
        Ok(items) => items,
        Err(error) => {
            eprintln!("bless public-api: {error}");
            return EX_DATAERR;
        }
    };
    let manifest = match read_file(root, MANIFEST_PATH) {
        Ok(manifest) => manifest,
        Err(error) => {
            eprintln!("bless public-api: {error}");
            return EX_DATAERR;
        }
    };
    let Some(version) = manifest_field(&manifest, "version") else {
        eprintln!("bless public-api: ratcore/Cargo.toml has no version");
        return EX_DATAERR;
    };
    let changelog = match read_file(root, CHANGELOG_PATH) {
        Ok(changelog) => changelog,
        Err(error) => {
            eprintln!("bless public-api: {error}");
            return EX_DATAERR;
        }
    };
    let digest = changelog_digest(&changelog);
    let rendered = render_api_inventory(&current, &version, &digest);
    let path = root.join(API_INVENTORY_PATH);
    let existing = fs::read_to_string(&path).ok();

    if check {
        match existing {
            Some(text) if text == rendered => {
                println!(
                    "bless --check: {API_INVENTORY_PATH} matches {} public items",
                    current.len()
                );
                return 0;
            }
            Some(text) => match parse_api_inventory(&text) {
                Ok(recorded) => {
                    for issue in api_drift(&recorded, &current, &version, &changelog) {
                        eprintln!(
                            "bless --check: {}: {}: {}",
                            issue.code.as_str(),
                            issue.subject,
                            issue.message
                        );
                    }
                }
                Err(error) => eprintln!("bless --check: {error}"),
            },
            None => eprintln!("bless --check: {API_INVENTORY_PATH} is missing"),
        }
        return EX_DATAERR;
    }

    if let Some(text) = &existing {
        let recorded = match parse_api_inventory(text) {
            Ok(recorded) => recorded,
            Err(error) => {
                eprintln!("bless public-api: {error}");
                return EX_DATAERR;
            }
        };
        if recorded.items != current && recorded.changelog == digest {
            eprintln!(
                "bless public-api: the public API changed but ratcore/CHANGELOG.md is unchanged; add a changelog entry before blessing"
            );
            return EX_DATAERR;
        }
        if recorded.version != version && recorded.changelog == digest {
            eprintln!(
                "bless public-api: the version changed from '{}' to '{version}' without a changelog update",
                recorded.version
            );
            return EX_DATAERR;
        }
    }
    if let Err(error) = fs::write(&path, rendered) {
        eprintln!("bless public-api: cannot write {API_INVENTORY_PATH}: {error}");
        return EX_DATAERR;
    }
    println!(
        "bless public-api: wrote {API_INVENTORY_PATH} with {} items at version {version}",
        current.len()
    );
    0
}

#[cfg(test)]
mod tests {
    use super::parse_package_list;

    #[test]
    fn package_list_ignores_blank_lines_and_keeps_order() {
        assert_eq!(
            parse_package_list("Cargo.toml\n\nsrc/lib.rs\n"),
            vec!["Cargo.toml".to_string(), "src/lib.rs".to_string()]
        );
    }
}
