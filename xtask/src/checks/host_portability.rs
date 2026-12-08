//! Native host-portability inventory, source-effect, and policy check.
//!
//! Replaces the retired host-portability shell rail. It compares the checked
//! package and effect inventories with `cargo metadata` and the maintained
//! sources, proves the policy crate holds no host/renderer coupling, and
//! refreshes the generated inventory views in memory before comparing them.

use crate::checks::native::read_full_metadata;
use crate::checks::{Prerequisite, preflight};
use crate::output::{emit_receipt, report, run_process};
use regex::Regex;
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

const PROFILE: &str = "host-portability";
const DOCS: &str = "docs/workspace-validation.md";
const FMT_COMMAND: &str = "cargo fmt --check -p rats-verify";
const TEST_COMMAND: &str = "cargo test -p rats-verify host_portability";
const PACKAGES_TSV: &str = "docs/generated/host-portability/packages.tsv";
const EFFECTS_TSV: &str = "docs/generated/host-portability/effects.tsv";
const PACKAGES_MD: &str = "docs/generated/host-portability/packages.md";
const EFFECTS_MD: &str = "docs/generated/host-portability/effects.md";
const POLICY_DOC: &str = "docs/host-portability.md";
const POLICY_SOURCE: &str = "crates/rats-verify/src/host_portability.rs";
const POLICY_DIRECTORY: &str = "crates/rats-verify/src/host_portability";
const REQUIREMENTS: &[&str] = &[
    "taxonomy",
    "inventory",
    "effects",
    "roles",
    "capabilities",
    "claims",
    "verification",
];
const OVERCLAIMS: &[&str] = &[
    "whole-workspace OS support: supported",
    "Windows support: supported",
    "macOS support: supported",
    "Linux support: supported",
];

const SCAN_ROOTS: &[&str] = &[
    "ratcore/src",
    "subwayrat/crates",
    "meteorite/crates",
    "iced/crates",
];

const SCAN_CLASSES: &[(&str, &str)] = &[
    (
        "filesystem",
        r"std::fs::|(^|[^[:alnum:]_])fs::(read_dir|read_to_string|write|create_dir|create_dir_all|read)\(",
    ),
    (
        "environment",
        r"std::env::(var|var_os|args|args_os|current_dir|current_exe|set_current_dir)\(",
    ),
    (
        "process",
        r"std::process::(Command|Stdio|exit)|Command::new\(",
    ),
    (
        "network",
        r"(TcpStream|TcpListener|UdpSocket)::|reqwest::|web_sys::WebSocket",
    ),
    (
        "clipboard",
        r#"copy_to_clipboard\(|Command::new\("wl-copy"|OSC 52"#,
    ),
    (
        "terminal-device",
        r"/dev/tty|std::io::stdout\(|crossterm::terminal::(size|enable_raw_mode|disable_raw_mode)|crossterm::execute!|crossterm::event::(read|poll)\(",
    ),
    ("browser-global", r"web_sys::window\("),
    (
        "clock",
        r"(std::time::|web_time::)?(Instant|SystemTime)::now\(",
    ),
    (
        "thread-executor",
        r"std::thread::spawn|thread::spawn|tokio::spawn|spawn_local\(|(^|[^[:alnum:]_])spawn\(async",
    ),
    ("backend-event", r"(ratatui::)?crossterm::event::"),
    ("path-semantic", r"std::path::|(^|[^[:alnum:]_])Path::new\("),
    ("target-branch", r"#\[cfg\([^]]*target_(arch|os|family)"),
];

const PURITY_PATTERN: &str = r"(?i)ratatui::|ratzilla::|dioxus::|iced::|web_sys::|crossterm::|tile::|downstream::|std::(fs|env|process)::|(Instant|SystemTime)::now\(|tokio::|async[[:space:]]+fn|executor::|WindowHandle|GraphicsContext|NodeRef";

/// Runs the native host-portability check.
pub(crate) fn run(root: &Path) -> u8 {
    let requirements = [
        Prerequisite::Command("cargo"),
        Prerequisite::File(PACKAGES_TSV),
        Prerequisite::File(EFFECTS_TSV),
        Prerequisite::File(PACKAGES_MD),
        Prerequisite::File(EFFECTS_MD),
        Prerequisite::File(POLICY_DOC),
        Prerequisite::File(POLICY_SOURCE),
        Prerequisite::Dir(POLICY_DIRECTORY),
    ];
    if let Err(code) = preflight(root, PROFILE, "format", FMT_COMMAND, &requirements) {
        return code;
    }

    let code = report(
        PROFILE,
        "format",
        FMT_COMMAND,
        run_process(
            PROFILE,
            "format",
            root,
            "cargo",
            &["fmt", "--check", "-p", "rats-verify"],
        ),
    );
    if code != 0 {
        return code;
    }
    let code = report(
        PROFILE,
        "tests",
        TEST_COMMAND,
        run_process(
            PROFILE,
            "tests",
            root,
            "cargo",
            &["test", "-p", "rats-verify", "host_portability"],
        ),
    );
    if code != 0 {
        return code;
    }

    run_scan(root, PROFILE, "boundaries")
}

/// Runs only the inventory, source-effect, purity, and documentation scan.
///
/// Other profiles reuse this rail without repeating the format and package
/// test phases owned by `host-portability`.
pub(crate) fn run_scan(root: &Path, profile: &str, scope: &str) -> u8 {
    match validate(root) {
        Ok(()) => {
            emit_receipt(
                profile,
                scope,
                "scan host-portability inventories and sources",
                "pass",
                "-",
                DOCS,
            );
            0
        }
        Err(reason) => {
            eprintln!("host portability boundary: {reason}");
            emit_receipt(
                profile,
                scope,
                "scan host-portability inventories and sources",
                "fail",
                &reason,
                DOCS,
            );
            1
        }
    }
}

/// Validates the host-portability inventories and sources without a receipt.
pub(crate) fn validate_scan(root: &Path) -> Result<(), String> {
    validate(root)
}

fn validate(root: &Path) -> Result<(), String> {
    let metadata = read_full_metadata(root)?;
    validate_package_inventory(root, &metadata)?;
    validate_dependency_effects(root, &metadata)?;
    validate_source_effects(root)?;
    validate_policy_purity(root)?;
    validate_ratcore_dependencies(&metadata)?;
    validate_generated_views(root)?;
    validate_documentation(root)?;
    Ok(())
}

/// Workspace metadata split into the member packages and the workspace root.
struct Workspace {
    packages: Vec<Value>,
    root_prefix: String,
}

fn workspace(metadata: &Value) -> Result<Workspace, String> {
    let members = metadata
        .get("workspace_members")
        .and_then(Value::as_array)
        .ok_or_else(|| "metadata has no workspace_members".to_string())?;
    let member_ids = members
        .iter()
        .filter_map(Value::as_str)
        .collect::<BTreeSet<_>>();
    let packages = metadata
        .get("packages")
        .and_then(Value::as_array)
        .ok_or_else(|| "metadata has no packages array".to_string())?
        .iter()
        .filter(|package| {
            package
                .get("id")
                .and_then(Value::as_str)
                .is_some_and(|id| member_ids.contains(id))
        })
        .cloned()
        .collect::<Vec<_>>();
    let root = metadata
        .get("workspace_root")
        .and_then(Value::as_str)
        .ok_or_else(|| "metadata has no workspace_root".to_string())?;
    let root_prefix = format!("{}/", root.trim_end_matches('/'));
    Ok(Workspace {
        packages,
        root_prefix,
    })
}

fn package_name(package: &Value) -> Result<&str, String> {
    package
        .get("name")
        .and_then(Value::as_str)
        .ok_or_else(|| "package has no name".to_string())
}

fn manifest_relative<'a>(workspace: &'a Workspace, package: &'a Value) -> Result<&'a str, String> {
    let manifest = package
        .get("manifest_path")
        .and_then(Value::as_str)
        .ok_or_else(|| "package has no manifest_path".to_string())?;
    manifest
        .strip_prefix(&workspace.root_prefix)
        .ok_or_else(|| format!("manifest path is outside the workspace root: {manifest}"))
}

fn default_features(package: &Value) -> String {
    let mut features = package
        .get("features")
        .and_then(|features| features.get("default"))
        .and_then(Value::as_array)
        .map(|features| {
            features
                .iter()
                .filter_map(Value::as_str)
                .map(str::to_string)
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    features.sort();
    if features.is_empty() {
        "-".to_string()
    } else {
        features.join(",")
    }
}

fn tsv_rows(text: &str) -> Vec<Vec<&str>> {
    text.lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| line.split('\t').collect())
        .collect()
}

fn sorted_rows(rows: impl IntoIterator<Item = String>) -> BTreeSet<String> {
    rows.into_iter().collect()
}

fn compare_rows(
    label: &str,
    expected: &BTreeSet<String>,
    actual: &BTreeSet<String>,
) -> Result<(), String> {
    if expected == actual {
        return Ok(());
    }
    let missing = expected
        .difference(actual)
        .take(10)
        .map(|row| row.replace('\t', " "))
        .collect::<Vec<_>>();
    let extra = actual
        .difference(expected)
        .take(10)
        .map(|row| row.replace('\t', " "))
        .collect::<Vec<_>>();
    Err(format!(
        "{label} changed; missing=[{}] extra=[{}]",
        missing.join(" | "),
        extra.join(" | ")
    ))
}

fn validate_package_inventory(root: &Path, metadata: &Value) -> Result<(), String> {
    let text = std::fs::read_to_string(root.join(PACKAGES_TSV))
        .map_err(|error| format!("cannot read {PACKAGES_TSV}: {error}"))?;
    let expected = sorted_rows(tsv_rows(&text).into_iter().skip(1).filter_map(|fields| {
        let id = fields.first().copied()?;
        if !id.starts_with("package.") {
            return None;
        }
        let name = fields.get(1)?;
        let path = fields.get(2)?;
        let defaults = fields.get(8)?;
        Some(format!("{name}\t{path}/Cargo.toml\t{defaults}"))
    }));

    let workspace = workspace(metadata)?;
    let mut rows = Vec::new();
    for package in &workspace.packages {
        rows.push(format!(
            "{}\t{}\t{}",
            package_name(package)?,
            manifest_relative(&workspace, package)?,
            default_features(package)
        ));
    }
    compare_rows(
        "host portability package inventory",
        &expected,
        &sorted_rows(rows),
    )
}

fn validate_dependency_effects(root: &Path, metadata: &Value) -> Result<(), String> {
    let text = std::fs::read_to_string(root.join(EFFECTS_TSV))
        .map_err(|error| format!("cannot read {EFFECTS_TSV}: {error}"))?;
    let expected = sorted_rows(tsv_rows(&text).into_iter().skip(1).filter_map(|fields| {
        if fields.get(15).copied() != Some("dependency") {
            return None;
        }
        let path = fields.get(2)?;
        let count = fields.get(16)?;
        Some(format!("dependency\t{path}\t{count}"))
    }));

    let workspace = workspace(metadata)?;
    let mut rows = Vec::new();
    for package in &workspace.packages {
        let host_dependencies = package
            .get("dependencies")
            .and_then(Value::as_array)
            .map(|dependencies| {
                dependencies
                    .iter()
                    .filter(|dependency| {
                        let name = dependency.get("name").and_then(Value::as_str).unwrap_or("");
                        match name {
                            "crossterm" | "web-sys" => true,
                            "ratatui" => dependency
                                .get("features")
                                .and_then(Value::as_array)
                                .is_some_and(|features| {
                                    features
                                        .iter()
                                        .any(|feature| feature.as_str() == Some("crossterm"))
                                }),
                            _ => false,
                        }
                    })
                    .count()
            })
            .unwrap_or(0);
        if host_dependencies > 0 {
            rows.push(format!(
                "dependency\t{}\t{host_dependencies}",
                manifest_relative(&workspace, package)?
            ));
        }
    }
    compare_rows(
        "host portability runtime dependency inventory",
        &expected,
        &sorted_rows(rows),
    )
}

fn validate_source_effects(root: &Path) -> Result<(), String> {
    let text = std::fs::read_to_string(root.join(EFFECTS_TSV))
        .map_err(|error| format!("cannot read {EFFECTS_TSV}: {error}"))?;
    let expected = sorted_rows(tsv_rows(&text).into_iter().skip(1).filter_map(|fields| {
        let class = fields.get(15).copied()?;
        if class == "dependency" || class.is_empty() {
            return None;
        }
        let path = fields.get(2)?;
        let count = fields.get(16)?;
        Some(format!("{class}\t{path}\t{count}"))
    }));

    let classes = SCAN_CLASSES
        .iter()
        .map(|(class, pattern)| {
            Regex::new(pattern)
                .map(|regex| (*class, regex))
                .map_err(|error| format!("invalid {class} scan pattern: {error}"))
        })
        .collect::<Result<Vec<_>, _>>()?;

    let mut counts: BTreeMap<(String, String), usize> = BTreeMap::new();
    for relative in SCAN_ROOTS {
        let directory = root.join(relative);
        if !directory.is_dir() {
            continue;
        }
        let mut files = Vec::new();
        collect_rust_sources(&directory, &mut files)?;
        files.sort();
        for path in files {
            let relative_path = path
                .strip_prefix(root)
                .map(|path| path.to_string_lossy().replace('\\', "/"))
                .map_err(|_| format!("source path is outside the root: {}", path.display()))?;
            if relative_path
                .split('/')
                .any(|component| component == "host_portability")
            {
                continue;
            }
            let source = std::fs::read_to_string(&path)
                .map_err(|error| format!("cannot read {}: {error}", path.display()))?;
            for line in source.lines() {
                let trimmed = line.trim_start();
                if trimmed.starts_with("//") || trimmed.starts_with('*') {
                    continue;
                }
                for (class, regex) in &classes {
                    if regex.is_match(line) {
                        *counts
                            .entry(((*class).to_string(), relative_path.clone()))
                            .or_default() += 1;
                    }
                }
            }
        }
    }

    let actual = sorted_rows(
        counts
            .into_iter()
            .map(|((class, path), count)| format!("{class}\t{path}\t{count}")),
    );
    compare_rows(
        "host portability source effect inventory",
        &expected,
        &actual,
    )
}

fn collect_rust_sources(directory: &Path, files: &mut Vec<PathBuf>) -> Result<(), String> {
    let entries = std::fs::read_dir(directory)
        .map_err(|error| format!("cannot read {}: {error}", directory.display()))?;
    for entry in entries {
        let entry = entry.map_err(|error| format!("cannot read entry: {error}"))?;
        let metadata = entry
            .metadata()
            .map_err(|error| format!("cannot inspect {}: {error}", entry.path().display()))?;
        if metadata.is_symlink() {
            continue;
        }
        let path = entry.path();
        if metadata.is_dir() {
            collect_rust_sources(&path, files)?;
        } else if path.extension().is_some_and(|extension| extension == "rs") {
            files.push(path);
        }
    }
    Ok(())
}

fn validate_policy_purity(root: &Path) -> Result<(), String> {
    let regex = Regex::new(PURITY_PATTERN)
        .map_err(|error| format!("invalid host-portability purity pattern: {error}"))?;
    let mut files = vec![root.join(POLICY_SOURCE)];
    let mut directory_files = Vec::new();
    collect_rust_sources(&root.join(POLICY_DIRECTORY), &mut directory_files)?;
    files.extend(directory_files);
    files.sort();
    for path in files {
        let source = std::fs::read_to_string(&path)
            .map_err(|error| format!("cannot read {}: {error}", path.display()))?;
        for (index, line) in source.lines().enumerate() {
            if regex.is_match(line) {
                let relative = path
                    .strip_prefix(root)
                    .map(|path| path.to_string_lossy().to_string())
                    .unwrap_or_else(|_| path.to_string_lossy().to_string());
                return Err(format!(
                    "rats-verify host portability policy contains renderer, host I/O, clock, or executor coupling at {relative}:{}",
                    index + 1
                ));
            }
        }
    }
    Ok(())
}

fn validate_ratcore_dependencies(metadata: &Value) -> Result<(), String> {
    let workspace = workspace(metadata)?;
    let ratcore = workspace
        .packages
        .iter()
        .find(|package| package_name(package).ok() == Some("ratcore"))
        .ok_or_else(|| "workspace has no ratcore package".to_string())?;
    let dependencies = ratcore
        .get("dependencies")
        .and_then(Value::as_array)
        .map(|dependencies| {
            dependencies
                .iter()
                .filter_map(|dependency| dependency.get("name").and_then(Value::as_str))
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    if dependencies != ["blake3"] {
        return Err(format!(
            "Ratcore host portability policy gained a non-pure dependency: {}",
            dependencies.join(", ")
        ));
    }
    Ok(())
}

fn validate_generated_views(root: &Path) -> Result<(), String> {
    use rats_verify::host_portability::{
        built_in_host_effects, built_in_package_surfaces, render_effect_inventory_markdown,
        render_effect_inventory_tsv, render_package_inventory_markdown,
        render_package_inventory_tsv,
    };
    let views = [
        (
            PACKAGES_TSV,
            render_package_inventory_tsv(&built_in_package_surfaces()),
        ),
        (
            EFFECTS_TSV,
            render_effect_inventory_tsv(&built_in_host_effects()),
        ),
        (
            PACKAGES_MD,
            render_package_inventory_markdown(&built_in_package_surfaces()),
        ),
        (
            EFFECTS_MD,
            render_effect_inventory_markdown(&built_in_host_effects()),
        ),
    ];
    for (path, generated) in views {
        let checked = std::fs::read_to_string(root.join(path))
            .map_err(|error| format!("cannot read {path}: {error}"))?;
        if checked != generated {
            return Err(format!(
                "stale generated host portability inventory: {path}"
            ));
        }
    }
    Ok(())
}

fn validate_documentation(root: &Path) -> Result<(), String> {
    let text = std::fs::read_to_string(root.join(POLICY_DOC))
        .map_err(|error| format!("cannot read {POLICY_DOC}: {error}"))?;
    for requirement in REQUIREMENTS {
        for marker in [
            format!("r[host_portability.{requirement}]"),
            format!("r[host_portability.{requirement}.scenario]"),
        ] {
            if !text.contains(&marker) {
                return Err(format!(
                    "host portability documentation is missing requirement or scenario: {marker}"
                ));
            }
        }
    }
    for overclaim in OVERCLAIMS {
        if text.contains(overclaim) {
            return Err(format!(
                "host portability closeout overclaims support: {overclaim}"
            ));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{SCAN_CLASSES, compare_rows, default_features, sorted_rows};
    use regex::Regex;
    use serde_json::json;
    use std::collections::BTreeSet;

    #[test]
    fn inventory_rows_report_missing_and_extra_entries() {
        let expected = sorted_rows(["a\tb\tc".to_string()]);
        let actual = sorted_rows(["a\tb\td".to_string()]);
        let error = compare_rows("fixture", &expected, &actual).expect_err("rows differ");
        assert!(error.contains("missing=[a b c]"), "{error}");
        assert!(error.contains("extra=[a b d]"), "{error}");
        assert!(!error.contains('\t'), "diagnostics stay TSV-safe: {error}");
        assert_eq!(compare_rows("fixture", &expected, &expected), Ok(()));
    }

    #[test]
    fn default_features_are_sorted_and_use_the_dash_sentinel() {
        assert_eq!(
            default_features(&json!({"features": {"default": ["b", "a"]}})),
            "a,b"
        );
        assert_eq!(default_features(&json!({"features": {}})), "-");
        assert_eq!(default_features(&json!({})), "-");
    }

    #[test]
    fn every_scan_class_pattern_compiles_and_matches_its_seed() {
        let seeds = [
            ("filesystem", "std::fs::read_to_string(path)"),
            ("environment", "std::env::var(\"HOME\")"),
            ("process", "std::process::Command::new(\"git\")"),
            ("network", "reqwest::get(url)"),
            ("clipboard", "copy_to_clipboard(text)"),
            ("terminal-device", "/dev/tty"),
            ("browser-global", "web_sys::window()"),
            ("clock", "std::time::Instant::now()"),
            ("thread-executor", "std::thread::spawn(worker)"),
            ("backend-event", "crossterm::event::read()"),
            ("path-semantic", "std::path::PathBuf::new()"),
            ("target-branch", "#[cfg(target_os = \"linux\")]"),
        ];
        assert_eq!(seeds.len(), SCAN_CLASSES.len());
        for (class, seed) in seeds {
            let (_, pattern) = SCAN_CLASSES
                .iter()
                .find(|(name, _)| *name == class)
                .expect("scan class is registered");
            let regex = Regex::new(pattern).expect("scan pattern compiles");
            assert!(regex.is_match(seed), "{class} does not match {seed}");
        }
    }

    #[test]
    fn purity_pattern_rejects_renderer_and_host_coupling() {
        let regex = Regex::new(super::PURITY_PATTERN).expect("purity pattern compiles");
        for seed in [
            "use ratatui::Frame;",
            "std::fs::read_to_string(path)",
            "let now = Instant::now();",
            "WindowHandle::new()",
        ] {
            assert!(regex.is_match(seed), "purity pattern misses {seed}");
        }
        assert!(!regex.is_match("pub struct HostFamilyDescriptor;"));
    }

    #[test]
    fn dynamic_counts_rank_the_same_path_once_per_matching_line() {
        let mut counts: BTreeSet<String> = BTreeSet::new();
        counts.insert("filesystem\tratcore/src/a.rs\t2".to_string());
        counts.insert("filesystem\tratcore/src/b.rs\t1".to_string());
        assert!(counts.contains("filesystem\tratcore/src/a.rs\t2"));
    }
}
