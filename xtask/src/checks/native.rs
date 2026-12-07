//! Native implementations for retired shell rails.
//!
//! Process execution and filesystem access stay in this module; pure policy
//! lives in `rats_verify::application_runtime` and `rats_verify::hygiene`.

use crate::output::{EX_DATAERR, emit_receipt, report, run_process};
use rats_verify::application_runtime::{
    RuntimePackage, SourceText, mutable_view_receivers, render_body_writes,
    scan_application_update_sources, scan_command_model_binding, scan_command_palette_core,
    scan_renderer_coupling, validate_application_runtime_metadata, validate_command_model_metadata,
};
use rats_verify::hygiene::validate_transitive_tool_exclusion;
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::process::Command;

const RUNTIME_CONTRACTS_PROFILE: &str = "runtime-contracts";
const APPLICATION_RUNTIME_PROFILE: &str = "application-runtime";
const COMMAND_MODEL_PROFILE: &str = "command-model";
const DOCS: &str = "docs/workspace-validation.md";

/// Runs the runtime-contracts rail: governance exclusion plus declared-target builds.
pub(crate) fn run_runtime_contracts(root: &Path) -> u8 {
    if let Err(code) = crate::checks::preflight(
        root,
        RUNTIME_CONTRACTS_PROFILE,
        "metadata",
        "cargo metadata --locked --format-version 1",
        &[crate::checks::Prerequisite::Command("cargo")],
    ) {
        return code;
    }
    let metadata = match read_full_metadata(root) {
        Ok(metadata) => metadata,
        Err(error) => {
            emit_receipt(
                RUNTIME_CONTRACTS_PROFILE,
                "metadata",
                "cargo metadata --locked --format-version 1",
                "fail",
                &error,
                DOCS,
            );
            eprintln!("{RUNTIME_CONTRACTS_PROFILE}: metadata: {error}");
            return 1;
        }
    };
    let roles = BTreeMap::from([
        ("rat-ratzilla".to_string(), "public-library".to_string()),
        ("iced-widgets".to_string(), "public-library".to_string()),
    ]);
    let closures = match resolve_closures(&metadata) {
        Ok(closures) => closures,
        Err(error) => {
            emit_receipt(
                RUNTIME_CONTRACTS_PROFILE,
                "metadata",
                "cargo metadata --locked --format-version 1",
                "fail",
                &error,
                DOCS,
            );
            eprintln!("{RUNTIME_CONTRACTS_PROFILE}: metadata: {error}");
            return 1;
        }
    };
    for package in ["rat-ratzilla", "iced-widgets"] {
        if !closures.contains_key(package) {
            emit_receipt(
                RUNTIME_CONTRACTS_PROFILE,
                "metadata",
                "cargo metadata --locked --format-version 1",
                "fail",
                &format!("missing workspace package: {package}"),
                DOCS,
            );
            eprintln!("{RUNTIME_CONTRACTS_PROFILE}: missing workspace package: {package}");
            return 1;
        }
    }
    let violations = validate_transitive_tool_exclusion(&closures, &roles);
    if !violations.is_empty() {
        for violation in &violations {
            eprintln!("{RUNTIME_CONTRACTS_PROFILE}: {}", violation.message);
        }
        emit_receipt(
            RUNTIME_CONTRACTS_PROFILE,
            "metadata",
            "cargo metadata --locked --format-version 1",
            "fail",
            &format!("{} governance dependencies", violations.len()),
            DOCS,
        );
        return 1;
    }
    emit_receipt(
        RUNTIME_CONTRACTS_PROFILE,
        "metadata",
        "cargo metadata --locked --format-version 1",
        "pass",
        "-",
        DOCS,
    );

    let code = report(
        RUNTIME_CONTRACTS_PROFILE,
        "rat-ratzilla-wasm",
        "cargo check --locked -p rat-ratzilla --target wasm32-unknown-unknown",
        run_process(
            RUNTIME_CONTRACTS_PROFILE,
            "rat-ratzilla-wasm",
            root,
            "cargo",
            &[
                "check",
                "--locked",
                "-p",
                "rat-ratzilla",
                "--target",
                "wasm32-unknown-unknown",
            ],
        ),
    );
    if code != 0 {
        return code;
    }
    report(
        RUNTIME_CONTRACTS_PROFILE,
        "iced-widgets-host",
        "cargo check --locked -p iced-widgets",
        run_process(
            RUNTIME_CONTRACTS_PROFILE,
            "iced-widgets-host",
            root,
            "cargo",
            &["check", "--locked", "-p", "iced-widgets"],
        ),
    )
}

/// Runs the typed application-runtime dependency and ownership rail.
pub(crate) fn run_application_runtime(root: &Path) -> u8 {
    let packages = match metadata_packages(root, APPLICATION_RUNTIME_PROFILE) {
        Ok(packages) => packages,
        Err(code) => return code,
    };
    let violations = validate_application_runtime_metadata(&packages);
    if !violations.is_empty() {
        for violation in &violations {
            eprintln!("{APPLICATION_RUNTIME_PROFILE}: {violation}");
        }
        emit_receipt(
            APPLICATION_RUNTIME_PROFILE,
            "metadata",
            "cargo metadata --locked --no-deps --format-version 1",
            "fail",
            &format!("{} metadata boundary violations", violations.len()),
            DOCS,
        );
        return 1;
    }
    emit_receipt(
        APPLICATION_RUNTIME_PROFILE,
        "metadata",
        "cargo metadata --locked --no-deps --format-version 1",
        "pass",
        "-",
        DOCS,
    );

    let update_sources = match read_sources(
        root,
        &[
            "subwayrat/crates/rat-showcase/src/application.rs",
            "subwayrat/crates/rat-showcase/src/application/operation.rs",
        ],
    ) {
        Ok(sources) => sources,
        Err(error) => {
            emit_receipt(
                APPLICATION_RUNTIME_PROFILE,
                "sources",
                "read application update sources",
                "fail",
                &error,
                DOCS,
            );
            eprintln!("{APPLICATION_RUNTIME_PROFILE}: {error}");
            return 1;
        }
    };
    let findings = scan_application_update_sources(&update_sources);
    if !findings.is_empty() {
        for finding in &findings {
            eprintln!(
                "{APPLICATION_RUNTIME_PROFILE}: {}:{}: forbidden token '{}'",
                finding.path, finding.line, finding.detail
            );
        }
        emit_receipt(
            APPLICATION_RUNTIME_PROFILE,
            "update-boundary",
            "scan typed application update files",
            "fail",
            &format!("{} renderer or ambient effects", findings.len()),
            DOCS,
        );
        return 1;
    }
    emit_receipt(
        APPLICATION_RUNTIME_PROFILE,
        "update-boundary",
        "scan typed application update files",
        "pass",
        "-",
        DOCS,
    );

    let coupling_sources = match read_source_trees(
        root,
        &["subwayrat/crates/rat-showcase/src", "ratcore/src", "meteorite/crates"],
    ) {
        Ok(sources) => sources,
        Err(error) => {
            emit_receipt(
                APPLICATION_RUNTIME_PROFILE,
                "coupling",
                "read application-runtime source trees",
                "fail",
                &error,
                DOCS,
            );
            eprintln!("{APPLICATION_RUNTIME_PROFILE}: {error}");
            return 1;
        }
    };
    let findings = scan_renderer_coupling(&coupling_sources);
    if !findings.is_empty() {
        for finding in &findings {
            eprintln!(
                "{APPLICATION_RUNTIME_PROFILE}: {}:{}: forbidden coupling '{}'",
                finding.path, finding.line, finding.detail
            );
        }
        emit_receipt(
            APPLICATION_RUNTIME_PROFILE,
            "coupling",
            "scan application-runtime sources for Iced or ratatui-elm",
            "fail",
            &format!("{} renderer coupling facts", findings.len()),
            DOCS,
        );
        return 1;
    }
    emit_receipt(
        APPLICATION_RUNTIME_PROFILE,
        "coupling",
        "scan application-runtime sources for Iced or ratatui-elm",
        "pass",
        "-",
        DOCS,
    );

    let package_dirs = collect_package_sources(root, "subwayrat");
    let package_refs = package_dirs
        .iter()
        .map(String::as_str)
        .collect::<Vec<_>>();
    let view_sources = match read_source_trees(root, &package_refs) {
        Ok(sources) => sources,
        Err(error) => {
            emit_receipt(
                APPLICATION_RUNTIME_PROFILE,
                "view-writes",
                "read Subwayrat package sources",
                "fail",
                &error,
                DOCS,
            );
            eprintln!("{APPLICATION_RUNTIME_PROFILE}: {error}");
            return 1;
        }
    };
    let mutable = mutable_view_receivers(&view_sources);
    let writes = render_body_writes(&view_sources);
    if !mutable.is_empty() || !writes.is_empty() {
        for finding in mutable.iter().chain(writes.iter()) {
            eprintln!(
                "{APPLICATION_RUNTIME_PROFILE}: {}:{}: {}",
                finding.path, finding.line, finding.detail
            );
        }
        emit_receipt(
            APPLICATION_RUNTIME_PROFILE,
            "view-writes",
            "scan Subwayrat view renderers",
            "fail",
            &format!(
                "{} mutable receivers and {} view-body writes",
                mutable.len(),
                writes.len()
            ),
            DOCS,
        );
        return 1;
    }
    emit_receipt(
        APPLICATION_RUNTIME_PROFILE,
        "view-writes",
        "scan Subwayrat view renderers",
        "pass",
        "-",
        DOCS,
    );
    0
}

/// Runs the typed command-model dependency and ownership rail.
pub(crate) fn run_command_model(root: &Path) -> u8 {
    let packages = match metadata_packages(root, COMMAND_MODEL_PROFILE) {
        Ok(packages) => packages,
        Err(code) => return code,
    };
    let violations = validate_command_model_metadata(&packages);
    if !violations.is_empty() {
        for violation in &violations {
            eprintln!("{COMMAND_MODEL_PROFILE}: {violation}");
        }
        emit_receipt(
            COMMAND_MODEL_PROFILE,
            "metadata",
            "cargo metadata --locked --no-deps --format-version 1",
            "fail",
            &format!("{} metadata boundary violations", violations.len()),
            DOCS,
        );
        return 1;
    }
    emit_receipt(
        COMMAND_MODEL_PROFILE,
        "metadata",
        "cargo metadata --locked --no-deps --format-version 1",
        "pass",
        "-",
        DOCS,
    );

    let binding = match read_sources(
        root,
        &["meteorite/crates/met-hooks/src/use/command_model.rs"],
    ) {
        Ok(sources) => sources,
        Err(error) => {
            emit_receipt(
                COMMAND_MODEL_PROFILE,
                "binding",
                "read the command-model binding",
                "fail",
                &error,
                DOCS,
            );
            eprintln!("{COMMAND_MODEL_PROFILE}: {error}");
            return 1;
        }
    };
    let findings = scan_command_model_binding(&binding);
    if !findings.is_empty() {
        for finding in &findings {
            eprintln!(
                "{COMMAND_MODEL_PROFILE}: {}:{}: forbidden binding infrastructure '{}'",
                finding.path, finding.line, finding.detail
            );
        }
        emit_receipt(
            COMMAND_MODEL_PROFILE,
            "binding",
            "scan the command-model binding",
            "fail",
            &format!("{} coroutine or channel facts", findings.len()),
            DOCS,
        );
        return 1;
    }
    emit_receipt(
        COMMAND_MODEL_PROFILE,
        "binding",
        "scan the command-model binding",
        "pass",
        "-",
        DOCS,
    );

    let palette = match read_sources(root, &["ratcore/src/command_palette.rs"]) {
        Ok(sources) => sources,
        Err(error) => {
            emit_receipt(
                COMMAND_MODEL_PROFILE,
                "palette",
                "read the Ratcore command palette",
                "fail",
                &error,
                DOCS,
            );
            eprintln!("{COMMAND_MODEL_PROFILE}: {error}");
            return 1;
        }
    };
    let findings = scan_command_palette_core(&palette);
    if !findings.is_empty() {
        for finding in &findings {
            eprintln!(
                "{COMMAND_MODEL_PROFILE}: {}:{}: renderer or Meteorite coupling '{}'",
                finding.path, finding.line, finding.detail
            );
        }
        emit_receipt(
            COMMAND_MODEL_PROFILE,
            "palette",
            "scan the Ratcore command palette",
            "fail",
            &format!("{} renderer or Meteorite facts", findings.len()),
            DOCS,
        );
        return 1;
    }
    emit_receipt(
        COMMAND_MODEL_PROFILE,
        "palette",
        "scan the Ratcore command palette",
        "pass",
        "-",
        DOCS,
    );
    0
}

fn metadata_packages(root: &Path, profile: &str) -> Result<Vec<RuntimePackage>, u8> {
    if let Err(code) = crate::checks::preflight(
        root,
        profile,
        "metadata",
        "cargo metadata --locked --no-deps --format-version 1",
        &[crate::checks::Prerequisite::Command("cargo")],
    ) {
        return Err(code);
    }
    let output = Command::new("cargo")
        .args([
            "metadata",
            "--locked",
            "--no-deps",
            "--format-version",
            "1",
        ])
        .current_dir(root)
        .output()
        .map_err(|error| {
            emit_receipt(
                profile,
                "metadata",
                "cargo metadata --locked --no-deps --format-version 1",
                "fail",
                &format!("cannot run cargo metadata: {error}"),
                DOCS,
            );
            EX_DATAERR
        })?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        let summary = stderr.lines().rev().take(4).collect::<Vec<_>>().join(" | ");
        emit_receipt(
            profile,
            "metadata",
            "cargo metadata --locked --no-deps --format-version 1",
            "fail",
            &format!("cargo metadata failed: {summary}"),
            DOCS,
        );
        return Err(1);
    }
    let text = String::from_utf8_lossy(&output.stdout);
    parse_packages(&text).map_err(|error| {
        emit_receipt(
            profile,
            "metadata",
            "cargo metadata --locked --no-deps --format-version 1",
            "fail",
            &format!("cannot parse cargo metadata: {error}"),
            DOCS,
        );
        EX_DATAERR
    })
}

fn read_full_metadata(root: &Path) -> Result<Value, String> {
    let output = Command::new("cargo")
        .args(["metadata", "--locked", "--format-version", "1"])
        .current_dir(root)
        .output()
        .map_err(|error| format!("cannot run cargo metadata: {error}"))?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(format!(
            "cargo metadata failed: {}",
            stderr.lines().rev().take(4).collect::<Vec<_>>().join(" | ")
        ));
    }
    let text = String::from_utf8_lossy(&output.stdout);
    serde_json::from_str(&text).map_err(|error| format!("cannot parse cargo metadata: {error}"))
}

fn parse_packages(text: &str) -> Result<Vec<RuntimePackage>, String> {
    let value: Value =
        serde_json::from_str(text).map_err(|error| format!("invalid JSON: {error}"))?;
    let packages = value
        .get("packages")
        .and_then(Value::as_array)
        .ok_or_else(|| "metadata has no packages array".to_string())?;
    let mut facts = Vec::with_capacity(packages.len());
    for package in packages {
        let name = package
            .get("name")
            .and_then(Value::as_str)
            .ok_or_else(|| "package has no name".to_string())?;
        let dependencies = package
            .get("dependencies")
            .and_then(Value::as_array)
            .map(|dependencies| {
                dependencies
                    .iter()
                    .filter_map(|dependency| dependency.get("name").and_then(Value::as_str))
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default();
        facts.push(RuntimePackage::new(name, &dependencies));
    }
    Ok(facts)
}

fn resolve_closures(metadata: &Value) -> Result<BTreeMap<String, Vec<String>>, String> {
    let packages = metadata
        .get("packages")
        .and_then(Value::as_array)
        .ok_or_else(|| "metadata has no packages array".to_string())?;
    let mut names = BTreeMap::new();
    for package in packages {
        let id = package
            .get("id")
            .and_then(Value::as_str)
            .ok_or_else(|| "package has no id".to_string())?;
        let name = package
            .get("name")
            .and_then(Value::as_str)
            .ok_or_else(|| "package has no name".to_string())?;
        names.insert(id.to_string(), name.to_string());
    }
    let nodes = metadata
        .get("resolve")
        .and_then(|resolve| resolve.get("nodes"))
        .and_then(Value::as_array)
        .ok_or_else(|| "metadata has no resolve nodes".to_string())?;
    let mut graph: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for node in nodes {
        let id = node
            .get("id")
            .and_then(Value::as_str)
            .ok_or_else(|| "resolve node has no id".to_string())?;
        let name = names
            .get(id)
            .ok_or_else(|| format!("resolve node references unknown package id: {id}"))?
            .clone();
        let dependencies = node
            .get("deps")
            .and_then(Value::as_array)
            .map(|deps| {
                deps.iter()
                    .filter_map(|dependency| dependency.get("pkg").and_then(Value::as_str))
                    .filter_map(|id| names.get(id).cloned())
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default();
        graph.insert(name, dependencies);
    }
    let mut closures = BTreeMap::new();
    for package in graph.keys() {
        let mut seen = BTreeSet::new();
        let mut stack = vec![package.clone()];
        while let Some(current) = stack.pop() {
            for dependency in graph.get(&current).into_iter().flatten() {
                if seen.insert(dependency.clone()) {
                    stack.push(dependency.clone());
                }
            }
        }
        closures.insert(package.clone(), seen.into_iter().collect());
    }
    Ok(closures)
}

fn read_sources(root: &Path, paths: &[&str]) -> Result<Vec<SourceText>, String> {
    paths
        .iter()
        .map(|path| {
            let contents = std::fs::read_to_string(root.join(path))
                .map_err(|error| format!("cannot read {path}: {error}"))?;
            Ok(SourceText {
                path: (*path).to_string(),
                contents,
            })
        })
        .collect()
}

fn read_source_trees(root: &Path, dirs: &[&str]) -> Result<Vec<SourceText>, String> {
    let mut sources = Vec::new();
    for dir in dirs {
        let start = root.join(dir);
        if !start.is_dir() {
            return Err(format!("missing source directory: {dir}"));
        }
        let mut stack = vec![start];
        while let Some(directory) = stack.pop() {
            let mut paths = std::fs::read_dir(&directory)
                .map_err(|error| format!("cannot read {}: {error}", directory.display()))?
                .filter_map(Result::ok)
                .map(|entry| entry.path())
                .collect::<Vec<_>>();
            paths.sort();
            for path in paths {
                if path.is_dir() {
                    stack.push(path);
                } else if path.extension().is_some_and(|extension| extension == "rs") {
                    let display = path
                        .strip_prefix(root)
                        .unwrap_or(&path)
                        .to_string_lossy()
                        .replace('\\', "/");
                    let contents = std::fs::read_to_string(&path)
                        .map_err(|error| format!("cannot read {display}: {error}"))?;
                    sources.push(SourceText {
                        path: display,
                        contents,
                    });
                }
            }
        }
    }
    sources.sort_by(|left, right| left.path.cmp(&right.path));
    Ok(sources)
}

fn collect_package_sources(root: &Path, group: &str) -> Vec<String> {
    let crates = root.join(group).join("crates");
    let mut dirs = Vec::new();
    let Ok(entries) = std::fs::read_dir(&crates) else {
        return dirs;
    };
    for entry in entries.filter_map(Result::ok) {
        let candidate = entry.path().join("src");
        if candidate.is_dir() {
            dirs.push(
                PathBuf::from(group)
                    .join("crates")
                    .join(entry.file_name())
                    .join("src")
                    .to_string_lossy()
                    .replace('\\', "/"),
            );
        }
    }
    dirs.sort();
    dirs
}

#[cfg(test)]
mod tests {
    use super::{parse_packages, resolve_closures};
    use rats_verify::hygiene::validate_transitive_tool_exclusion;
    use std::collections::BTreeMap;

    const METADATA: &str = r#"{
        "packages": [
            {"id": "pkg:rat-ratzilla", "name": "rat-ratzilla", "dependencies": [{"name": "ratcore"}]},
            {"id": "pkg:iced-widgets", "name": "iced-widgets", "dependencies": [{"name": "ratcore"}, {"name": "rats-verify"}]},
            {"id": "pkg:ratcore", "name": "ratcore", "dependencies": []},
            {"id": "pkg:rats-verify", "name": "rats-verify", "dependencies": []}
        ],
        "resolve": {"nodes": [
            {"id": "pkg:rat-ratzilla", "deps": [{"pkg": "pkg:ratcore"}]},
            {"id": "pkg:iced-widgets", "deps": [{"pkg": "pkg:ratcore"}, {"pkg": "pkg:rats-verify"}]},
            {"id": "pkg:ratcore", "deps": []},
            {"id": "pkg:rats-verify", "deps": []}
        ]}
    }"#;

    #[test]
    fn metadata_parser_keeps_direct_dependency_names() {
        let packages = parse_packages(METADATA).expect("fixture parses");
        assert!(packages.iter().any(|package| {
            package.name == "iced-widgets"
                && package.dependencies.contains(&"rats-verify".to_string())
        }));
    }

    #[test]
    fn ratzilla_and_iced_widget_trees_report_governance_dependencies() {
        let metadata: serde_json::Value =
            serde_json::from_str(METADATA).expect("fixture parses");
        let closures = resolve_closures(&metadata).expect("closures resolve");
        let roles = BTreeMap::from([
            ("rat-ratzilla".to_string(), "public-library".to_string()),
            ("iced-widgets".to_string(), "public-library".to_string()),
        ]);
        let violations = validate_transitive_tool_exclusion(&closures, &roles);
        assert_eq!(violations.len(), 1, "{violations:?}");
        assert_eq!(violations[0].package, "iced-widgets");
        assert_eq!(violations[0].subject, "rats-verify");
    }
}
