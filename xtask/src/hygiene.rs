//! Cargo-metadata, inventory, and source-backed hygiene checks.

use crate::output::{EX_DATAERR, emit_receipt, run_process_captured};
use rats_verify::hygiene::{
    PackageFacts, SourceFile, ambient_violations, no_std_readiness, scan_ambient_sources,
    validate_dependency_direction, validate_transitive_tool_exclusion,
};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

/// Runs the hygiene rail.
pub fn run(root: &Path, metadata_file: Option<&Path>, inventory_file: Option<&Path>) -> u8 {
    let metadata = match read_metadata(root, metadata_file) {
        Ok(metadata) => metadata,
        Err(reason) => {
            emit_receipt(
                "hygiene",
                "metadata",
                "cargo metadata --locked --format-version 1",
                "blocked",
                &reason,
                "docs/workspace-validation.md",
            );
            eprintln!("hygiene: blocked: {reason}");
            return EX_DATAERR;
        }
    };
    let inventory_path = inventory_file
        .map(Path::to_path_buf)
        .unwrap_or_else(|| root.join("docs/package-inventory.tsv"));
    let roles = match read_inventory(&inventory_path) {
        Ok(roles) => roles,
        Err(reason) => {
            emit_receipt(
                "hygiene",
                "inventory",
                "docs/package-inventory.tsv",
                "blocked",
                &reason,
                "docs/workspace-validation.md",
            );
            eprintln!("hygiene: blocked: {reason}");
            return EX_DATAERR;
        }
    };

    let direct = validate_dependency_direction(&metadata.packages, &roles);
    let transitive = validate_transitive_tool_exclusion(&metadata.closures, &roles);
    let source_root = root.join("ratcore/src");
    let (source_findings, readiness_output) = match read_source_tree(&source_root, root) {
        Ok(sources) => {
            let source_files = sources
                .iter()
                .map(|(path, contents)| SourceFile {
                    path,
                    contents,
                })
                .collect::<Vec<_>>();
            let findings = scan_ambient_sources(&source_files);
            let readiness = no_std_readiness(&source_files);
            (findings, readiness.render())
        }
        Err(reason) => {
            emit_receipt(
                "hygiene",
                "ambient-sources",
                "ratcore/src",
                "blocked",
                &reason,
                "docs/workspace-validation.md",
            );
            eprintln!("hygiene: blocked: {reason}");
            return EX_DATAERR;
        }
    };
    print!("{readiness_output}");
    let ambient = ambient_violations(&source_findings);

    let mut violations = Vec::new();
    violations.extend(direct);
    violations.extend(transitive);
    violations.extend(ambient);
    if violations.is_empty() {
        emit_receipt(
            "hygiene",
            "workspace",
            "cargo xtask hygiene",
            "pass",
            "-",
            "docs/workspace-validation.md",
        );
        return 0;
    }
    for violation in &violations {
        eprintln!("hygiene violation: {}", violation.message);
    }
    emit_receipt(
        "hygiene",
        "workspace",
        "cargo xtask hygiene",
        "fail",
        &format!("{} dependency or ambient violations", violations.len()),
        "docs/workspace-validation.md",
    );
    1
}

struct MetadataFacts {
    packages: Vec<PackageFacts>,
    closures: BTreeMap<String, Vec<String>>,
}

fn read_metadata(root: &Path, metadata_file: Option<&Path>) -> Result<MetadataFacts, String> {
    let text = if let Some(path) = metadata_file {
        std::fs::read_to_string(path)
            .map_err(|error| format!("cannot read metadata file {}: {error}", path.display()))?
    } else {
        let output = run_process_captured(
            "hygiene",
            "metadata",
            root,
            "cargo",
            &["metadata", "--locked", "--format-version", "1"],
        )
        .map_err(|failure| format!("{failure:?}"))?;
        let _ = output;
        return read_metadata_from_cargo(root);
    };
    parse_metadata(&text)
}

fn read_metadata_from_cargo(root: &Path) -> Result<MetadataFacts, String> {
    let output = std::process::Command::new("cargo")
        .args(["metadata", "--locked", "--format-version", "1"])
        .current_dir(root)
        .output()
        .map_err(|error| format!("cannot run cargo metadata: {error}"))?;
    if !output.status.success() {
        return Err(format!(
            "cargo metadata exited with status {}",
            output.status.code().unwrap_or(-1)
        ));
    }
    let text = String::from_utf8(output.stdout)
        .map_err(|error| format!("cargo metadata output is not UTF-8: {error}"))?;
    parse_metadata(&text)
}

fn parse_metadata(text: &str) -> Result<MetadataFacts, String> {
    let value: Value =
        serde_json::from_str(text).map_err(|error| format!("invalid cargo metadata JSON: {error}"))?;
    let packages_value = value
        .get("packages")
        .and_then(Value::as_array)
        .ok_or_else(|| "cargo metadata has no packages array".to_string())?;
    let members = value
        .get("workspace_members")
        .and_then(Value::as_array)
        .map(|members| {
            members
                .iter()
                .filter_map(Value::as_str)
                .map(str::to_string)
                .collect::<BTreeSet<_>>()
        })
        .unwrap_or_default();
    let mut id_to_name = BTreeMap::new();
    for package in packages_value {
        let (Some(id), Some(name)) = (
            package.get("id").and_then(Value::as_str),
            package.get("name").and_then(Value::as_str),
        ) else {
            continue;
        };
        id_to_name.insert(id.to_string(), name.to_string());
    }
    let mut packages = Vec::new();
    let mut package_names = BTreeSet::new();
    for package in packages_value {
        let Some(id) = package.get("id").and_then(Value::as_str) else {
            continue;
        };
        if !members.is_empty() && !members.contains(id) {
            continue;
        }
        let Some(name) = package.get("name").and_then(Value::as_str) else {
            continue;
        };
        let dependencies = package
            .get("dependencies")
            .and_then(Value::as_array)
            .map(|dependencies| {
                dependencies
                    .iter()
                    .filter_map(|dependency| dependency.get("name"))
                    .filter_map(Value::as_str)
                    .map(str::to_string)
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default();
        package_names.insert(name.to_string());
        packages.push(PackageFacts {
            name: name.to_string(),
            dependencies,
        });
    }
    let mut closures = BTreeMap::new();
    if let Some(nodes) = value
        .get("resolve")
        .and_then(|resolve| resolve.get("nodes"))
        .and_then(Value::as_array)
    {
        let edges = nodes
            .iter()
            .filter_map(|node| {
                let id = node.get("id").and_then(Value::as_str)?;
                let dependencies = node
                    .get("deps")
                    .and_then(Value::as_array)?
                    .iter()
                    .filter_map(|dependency| dependency.get("pkg").and_then(Value::as_str))
                    .filter_map(|dependency| id_to_name.get(dependency).cloned())
                    .collect::<Vec<_>>();
                Some((id_to_name.get(id).cloned()?, dependencies))
            })
            .collect::<BTreeMap<_, _>>();
        for package in &package_names {
            let mut closure = BTreeSet::new();
            let mut stack = edges.get(package).cloned().unwrap_or_default();
            while let Some(name) = stack.pop() {
                if name == *package || !closure.insert(name.clone()) {
                    continue;
                }
                if let Some(next) = edges.get(&name) {
                    stack.extend(next.iter().cloned());
                }
            }
            closures.insert(package.clone(), closure.into_iter().collect());
        }
    } else {
        for package in &packages {
            closures.insert(package.name.clone(), package.dependencies.clone());
        }
    }
    Ok(MetadataFacts { packages, closures })
}

fn read_inventory(path: &Path) -> Result<BTreeMap<String, String>, String> {
    let text = std::fs::read_to_string(path)
        .map_err(|error| format!("cannot read inventory {}: {error}", path.display()))?;
    let mut roles = BTreeMap::new();
    for line in text.lines().skip(1) {
        let mut columns = line.split('\t');
        let Some(package) = columns.next() else {
            continue;
        };
        let Some(role) = columns.next() else {
            continue;
        };
        if package.is_empty() {
            continue;
        }
        roles.insert(package.to_string(), role.to_string());
    }
    Ok(roles)
}

fn read_source_tree(root: &Path, repo_root: &Path) -> Result<Vec<(String, String)>, String> {
    let mut sources = Vec::new();
    let mut stack = vec![root.to_path_buf()];
    while let Some(directory) = stack.pop() {
        let entries = std::fs::read_dir(&directory)
            .map_err(|error| format!("cannot read {}: {error}", directory.display()))?;
        let mut paths = entries
            .filter_map(Result::ok)
            .map(|entry| entry.path())
            .collect::<Vec<PathBuf>>();
        paths.sort();
        for path in paths {
            if path.is_dir() {
                stack.push(path);
            } else if path.extension().is_some_and(|extension| extension == "rs") {
                let display = path
                    .strip_prefix(repo_root)
                    .unwrap_or(&path)
                    .to_string_lossy()
                    .replace('\\', "/");
                let contents = std::fs::read_to_string(&path)
                    .map_err(|error| format!("cannot read {}: {error}", path.display()))?;
                sources.push((display, contents));
            }
        }
    }
    Ok(sources)
}

#[cfg(test)]
mod tests {
    use super::parse_metadata;

    #[test]
    fn metadata_closure_includes_transitive_tool_packages() {
        let metadata = r#"{
            "packages": [
                {"id": "pkg:rat-widgets", "name": "rat-widgets", "dependencies": [{"name": "rat-layers"}]},
                {"id": "pkg:rat-layers", "name": "rat-layers", "dependencies": [{"name": "rats-verify"}]},
                {"id": "pkg:rats-verify", "name": "rats-verify", "dependencies": []}
            ],
            "workspace_members": ["pkg:rat-widgets", "pkg:rat-layers", "pkg:rats-verify"],
            "resolve": {"nodes": [
                {"id": "pkg:rat-widgets", "deps": [{"pkg": "pkg:rat-layers"}]},
                {"id": "pkg:rat-layers", "deps": [{"pkg": "pkg:rats-verify"}]},
                {"id": "pkg:rats-verify", "deps": []}
            ]}
        }"#;
        let facts = parse_metadata(metadata).expect("fixture parses");
        let closure = facts.closures.get("rat-widgets").expect("closure");
        assert!(closure.contains(&"rats-verify".to_string()), "{closure:?}");
    }
}
