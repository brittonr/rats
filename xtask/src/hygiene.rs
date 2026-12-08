//! Cargo-metadata, inventory, and source-backed hygiene checks.

use crate::output::{EX_DATAERR, emit_receipt};
use rats_verify::graduation::{
    GraduationFacts, InventoryEntry, parse_publication_decisions, validate_graduation,
};
use rats_verify::hygiene::{
    FacadePackageFacts, InventoryRow, PackageFacts, PackageSource, SourceFile, ambient_violations,
    governance_violations, no_std_readiness, retired_script_violations, scan_ambient_sources,
    scan_simulation_sources, simulation_violations, validate_dependency_direction,
    validate_facade_crates, validate_rats_sim_inventory, validate_rats_sim_migration,
    validate_transitive_tool_exclusion,
};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

/// Runs the hygiene rail.
pub fn run(root: &Path, metadata_file: Option<&Path>, inventory_file: Option<&Path>) -> u8 {
    if let Err(code) = crate::checks::preflight(
        root,
        "hygiene",
        "metadata",
        "cargo metadata --locked --format-version 1",
        &[crate::checks::Prerequisite::Command("cargo")],
    ) {
        return code;
    }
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
    let inventory = match read_inventory(&inventory_path) {
        Ok(inventory) => inventory,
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

    let direct = validate_dependency_direction(&metadata.packages, &inventory.roles);
    let transitive = validate_transitive_tool_exclusion(&metadata.closures, &inventory.roles);
    let facade_packages = metadata
        .packages
        .iter()
        .map(|package| FacadePackageFacts {
            name: package.name.clone(),
            dependencies: metadata
                .normal_dependencies
                .get(&package.name)
                .cloned()
                .unwrap_or_default(),
            source: metadata
                .manifest_paths
                .get(&package.name)
                .and_then(|manifest| read_library_source(root, manifest)),
        })
        .collect::<Vec<_>>();
    let facade = validate_facade_crates(&facade_packages, &inventory.roles);
    let graduation_facts = graduation_facts(root, &metadata, &inventory);
    let graduation = validate_graduation(&inventory.entries, &graduation_facts);
    let source_root = root.join("ratcore/src");
    let ratcore_sources = match read_source_tree(&source_root, root) {
        Ok(sources) => sources,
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
    let source_files = ratcore_sources
        .iter()
        .map(|(path, contents)| SourceFile { path, contents })
        .collect::<Vec<_>>();
    print!("{}", no_std_readiness(&source_files).render());
    let ambient = ambient_violations(&scan_ambient_sources(&source_files));
    let governance = governance_violations(&source_files);
    let simulation_root = root.join("crates/rats-sim/src");
    let simulation_sources = match read_source_tree(&simulation_root, root) {
        Ok(sources) => sources,
        Err(reason) => {
            emit_receipt(
                "hygiene",
                "rats-sim-sources",
                "crates/rats-sim/src",
                "blocked",
                &reason,
                "docs/workspace-validation.md",
            );
            eprintln!("hygiene: blocked: {reason}");
            return EX_DATAERR;
        }
    };
    let contract_sources = simulation_sources
        .iter()
        .filter(|(path, _)| !path.ends_with("tests.rs"))
        .map(|(path, contents)| SourceFile { path, contents })
        .collect::<Vec<_>>();
    let simulation = simulation_violations(&scan_simulation_sources(&contract_sources));
    let mut migration_sources = source_files;
    migration_sources.extend(contract_sources);
    let migration = validate_rats_sim_migration(&migration_sources);
    let inventory_rules = if metadata
        .packages
        .iter()
        .any(|package| package.name == "rats-sim")
    {
        validate_rats_sim_inventory(&inventory.rows)
    } else {
        Vec::new()
    };
    let repository_files = match read_repository_text_files(root) {
        Ok(files) => files,
        Err(reason) => {
            emit_receipt(
                "hygiene",
                "repository-sources",
                "scan tracked text files for retired script paths",
                "blocked",
                &reason,
                "docs/workspace-validation.md",
            );
            eprintln!("hygiene: blocked: {reason}");
            return EX_DATAERR;
        }
    };
    let repository_sources = repository_files
        .iter()
        .map(|(path, contents)| SourceFile { path, contents })
        .collect::<Vec<_>>();
    let retired = retired_script_violations(&repository_sources);

    let mut violations = Vec::new();
    violations.extend(direct);
    violations.extend(transitive);
    violations.extend(facade);
    violations.extend(graduation);
    violations.extend(ambient);
    violations.extend(governance);
    violations.extend(simulation);
    violations.extend(migration);
    violations.extend(inventory_rules);
    violations.extend(retired);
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
        &format!("{} workspace violations", violations.len()),
        "docs/workspace-validation.md",
    );
    1
}

struct MetadataFacts {
    packages: Vec<PackageFacts>,
    closures: BTreeMap<String, Vec<String>>,
    normal_dependencies: BTreeMap<String, Vec<String>>,
    manifest_paths: BTreeMap<String, PathBuf>,
    consumers: BTreeMap<String, Vec<String>>,
}

fn read_metadata(root: &Path, metadata_file: Option<&Path>) -> Result<MetadataFacts, String> {
    let text = if let Some(path) = metadata_file {
        std::fs::read_to_string(path)
            .map_err(|error| format!("cannot read metadata file {}: {error}", path.display()))?
    } else {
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
    let value: Value = serde_json::from_str(text)
        .map_err(|error| format!("invalid cargo metadata JSON: {error}"))?;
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
    let mut normal_dependencies = BTreeMap::new();
    let mut manifest_paths = BTreeMap::new();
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
        let normal = package
            .get("dependencies")
            .and_then(Value::as_array)
            .map(|dependencies| {
                dependencies
                    .iter()
                    .filter(|dependency| dependency.get("kind").and_then(Value::as_str).is_none())
                    .filter_map(|dependency| dependency.get("name"))
                    .filter_map(Value::as_str)
                    .map(str::to_string)
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default();
        if let Some(manifest_path) = package.get("manifest_path").and_then(Value::as_str) {
            manifest_paths.insert(name.to_string(), PathBuf::from(manifest_path));
        }
        normal_dependencies.insert(name.to_string(), normal);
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
    let mut consumers = BTreeMap::<String, Vec<String>>::new();
    for (package, dependencies) in &normal_dependencies {
        for dependency in dependencies {
            consumers
                .entry(dependency.clone())
                .or_default()
                .push(package.clone());
        }
    }
    for packages in consumers.values_mut() {
        packages.sort();
        packages.dedup();
    }
    Ok(MetadataFacts {
        packages,
        closures,
        normal_dependencies,
        manifest_paths,
        consumers,
    })
}

struct Inventory {
    entries: Vec<InventoryEntry>,
    roles: BTreeMap<String, String>,
    rows: Vec<InventoryRow>,
}

fn read_inventory(path: &Path) -> Result<Inventory, String> {
    let text = std::fs::read_to_string(path)
        .map_err(|error| format!("cannot read inventory {}: {error}", path.display()))?;
    parse_inventory(&text)
}

fn parse_inventory(text: &str) -> Result<Inventory, String> {
    let mut entries = Vec::new();
    let mut roles = BTreeMap::new();
    let mut rows = Vec::new();
    let mut seen = BTreeSet::new();
    for line in text.lines().skip(1) {
        if line.trim().is_empty() {
            continue;
        }
        let mut columns = line.split('\t');
        let package = columns.next().unwrap_or_default().trim();
        if package.is_empty() {
            continue;
        }
        if !seen.insert(package.to_string()) {
            return Err(format!("duplicate inventory row for '{package}'"));
        }
        let role = columns.next().unwrap_or_default().trim().to_string();
        let maturity = columns.next().unwrap_or_default().trim().to_string();
        let publication = columns.next().unwrap_or_default().trim().to_string();
        let target = columns.next().unwrap_or_default().trim().to_string();
        let documentation = columns.next().unwrap_or_default().trim().to_string();
        roles.insert(package.to_string(), role.clone());
        rows.push(InventoryRow::new(
            package,
            role.clone(),
            maturity.clone(),
            publication.clone(),
        ));
        entries.push(InventoryEntry {
            package: package.to_string(),
            role,
            maturity,
            publication,
            target,
            documentation,
            owner: inventory_owner(package),
        });
    }
    Ok(Inventory {
        entries,
        roles,
        rows,
    })
}

fn inventory_owner(package: &str) -> String {
    let owner = if package.starts_with("met-") || package == "meteorite" {
        "meteorite-maintainers"
    } else if package.starts_with("iced-") || package == "rats-iced" {
        "iced-maintainers"
    } else if package.starts_with("rat-") || package == "subwayrat" || package == "splat-core" {
        "subwayrat-maintainers"
    } else {
        "ratcore-maintainers"
    };
    owner.to_string()
}

fn read_library_source(root: &Path, manifest_path: &Path) -> Option<PackageSource> {
    let manifest = if manifest_path.is_absolute() {
        manifest_path.to_path_buf()
    } else {
        root.join(manifest_path)
    };
    let library = manifest.parent()?.join("src/lib.rs");
    let contents = std::fs::read_to_string(&library).ok()?;
    let path = library
        .strip_prefix(root)
        .unwrap_or(&library)
        .to_string_lossy()
        .replace('\\', "/");
    Some(PackageSource { path, contents })
}

fn read_document(root: &Path, documentation: &str) -> Option<String> {
    if documentation.is_empty() || documentation == "-" {
        return None;
    }
    let relative = documentation.strip_prefix("./").unwrap_or(documentation);
    std::fs::read_to_string(root.join(relative)).ok()
}

fn graduation_facts(
    root: &Path,
    metadata: &MetadataFacts,
    inventory: &Inventory,
) -> Vec<GraduationFacts> {
    let matrix = read_host_matrix(root);
    let decisions = std::fs::read_to_string(root.join("docs/publication-decisions.tsv"))
        .ok()
        .and_then(|text| parse_publication_decisions(&text).ok())
        .unwrap_or_default();
    inventory
        .entries
        .iter()
        .map(|entry| {
            let documentation = read_document(root, &entry.documentation);
            let manifest_text = metadata
                .manifest_paths
                .get(&entry.package)
                .and_then(|path| std::fs::read_to_string(path).ok());
            let snake = entry.package.replace('-', "_");
            let mut facts = GraduationFacts::new(&entry.package);
            facts.members = metadata
                .normal_dependencies
                .get(&entry.package)
                .cloned()
                .unwrap_or_default();
            facts.consumers = metadata
                .consumers
                .get(&entry.package)
                .cloned()
                .unwrap_or_default();
            if let Some(text) = &documentation {
                let lower = text.to_ascii_lowercase();
                facts.documented_public_api = lower.contains(&entry.package.to_ascii_lowercase());
                facts.package_rails = root
                    .join(format!("tools/check-{}.sh", entry.package))
                    .is_file()
                    || text.contains(&format!("r[{snake}."));
                facts.owner_decision = decisions
                    .iter()
                    .any(|decision| decision.package == entry.package);
                facts.semver_policy =
                    text.contains(&format!("r[{snake}.semver")) || lower.contains("semver policy");
                facts.cargo_package = text.contains(&format!("r[{snake}.cargo_package"))
                    || lower.contains("cargo package");
            }
            if let Some(text) = &manifest_text {
                facts.msrv = text
                    .lines()
                    .any(|line| line.trim_start().starts_with("rust-version"));
                facts.license_notice_audit = text
                    .lines()
                    .any(|line| line.trim_start().starts_with("license"))
                    && (root.join("NOTICE").is_file()
                        || documentation.as_deref().is_some_and(|text| {
                            let lower = text.to_ascii_lowercase();
                            lower.contains("license audit") || lower.contains("notice audit")
                        }));
                facts.manifest_version = manifest_version(text);
            }
            if let Some(decision) = decisions
                .iter()
                .find(|decision| decision.package == entry.package)
            {
                facts.recorded_decision = Some(decision.decision.clone());
                facts.recorded_version = Some(decision.version.clone());
            }
            facts.host_cells_supported =
                host_cells_supported(&matrix, &entry.package, &entry.target);
            facts
        })
        .collect()
}

fn manifest_version(manifest: &str) -> Option<String> {
    manifest.lines().find_map(|line| {
        let rest = line.trim().strip_prefix("version")?.trim_start();
        let value = rest.strip_prefix('=')?.trim();
        let value = value.trim_matches('"');
        if value.is_empty() {
            None
        } else {
            Some(value.to_string())
        }
    })
}

#[derive(Default)]
struct HostMatrix {
    profiles: BTreeMap<String, Vec<String>>,
    supported: BTreeSet<(String, String)>,
}

fn read_host_matrix(root: &Path) -> HostMatrix {
    let base = root.join("docs/generated/host-portability-matrix");
    let mut matrix = HostMatrix::default();
    if let Ok(text) = std::fs::read_to_string(base.join("profiles.tsv")) {
        for line in text.lines().skip(1) {
            let mut columns = line.split('\t');
            let Some(profile) = columns.next() else {
                continue;
            };
            let _role = columns.next();
            let Some(package) = columns.next() else {
                continue;
            };
            if profile == "evidence-only" || package.is_empty() {
                continue;
            }
            matrix
                .profiles
                .entry(package.to_string())
                .or_default()
                .push(profile.to_string());
        }
    }
    for profiles in matrix.profiles.values_mut() {
        profiles.sort();
        profiles.dedup();
    }
    if let Ok(text) = std::fs::read_to_string(base.join("matrix.tsv")) {
        for line in text.lines().skip(1) {
            let mut columns = line.split('\t');
            let _schema = columns.next();
            let Some(profile) = columns.next() else {
                continue;
            };
            let Some(target) = columns.next() else {
                continue;
            };
            let Some(status) = columns.next() else {
                continue;
            };
            if status == "supported" {
                matrix
                    .supported
                    .insert((profile.to_string(), target.to_string()));
            }
        }
    }
    matrix
}

fn declared_targets(target: &str) -> &'static [&'static str] {
    const X86_64_LINUX: &str = "x86_64-unknown-linux-gnu";
    const X86_64_WINDOWS: &str = "x86_64-pc-windows-msvc";
    const AARCH64_MACOS: &str = "aarch64-apple-darwin";
    const WASM: &str = "wasm32-unknown-unknown";
    match target {
        "portable" => &[X86_64_LINUX, X86_64_WINDOWS, AARCH64_MACOS, WASM],
        "browser-wasm" => &[WASM],
        "linux-x86_64" | "linux-terminal" => &[X86_64_LINUX],
        _ => &[],
    }
}

fn host_cells_supported(matrix: &HostMatrix, package: &str, target: &str) -> bool {
    let Some(profiles) = matrix.profiles.get(package) else {
        return false;
    };
    let targets = declared_targets(target);
    !profiles.is_empty()
        && !targets.is_empty()
        && targets.iter().all(|target| {
            profiles.iter().any(|profile| {
                matrix
                    .supported
                    .contains(&(profile.clone(), (*target).to_string()))
            })
        })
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

/// Reads repository text files for retired-script references.
///
/// Cairn history and the active change package intentionally retain retired
/// paths, so `.cairn/` is excluded. Build outputs, VCS data, and dependency
/// directories are not repository text.
fn read_repository_text_files(root: &Path) -> Result<Vec<(String, String)>, String> {
    const SKIPPED_DIRS: &[&str] = &[
        ".git",
        ".cairn",
        "target",
        "result",
        "node_modules",
        ".direnv",
        ".venv",
        "dist",
    ];
    const TEXT_EXTENSIONS: &[&str] = &[
        "md", "rs", "sh", "toml", "yml", "yaml", "json", "tsv", "txt", "ncl", "lock",
    ];
    let mut sources = Vec::new();
    let mut stack = vec![root.to_path_buf()];
    while let Some(directory) = stack.pop() {
        let mut paths = std::fs::read_dir(&directory)
            .map_err(|error| format!("cannot read {}: {error}", directory.display()))?
            .filter_map(Result::ok)
            .map(|entry| entry.path())
            .collect::<Vec<_>>();
        paths.sort();
        for path in paths {
            let name = path
                .file_name()
                .map(|name| name.to_string_lossy().to_string())
                .unwrap_or_default();
            if SKIPPED_DIRS.contains(&name.as_str()) {
                continue;
            }
            let Ok(metadata) = std::fs::symlink_metadata(&path) else {
                continue;
            };
            if metadata.file_type().is_symlink() {
                continue;
            }
            if metadata.is_dir() {
                stack.push(path);
                continue;
            }
            let extension = path
                .extension()
                .map(|extension| extension.to_string_lossy().to_string())
                .unwrap_or_default();
            if !TEXT_EXTENSIONS.contains(&extension.as_str()) || metadata.len() > 1_048_576 {
                continue;
            }
            let Ok(contents) = std::fs::read_to_string(&path) else {
                continue;
            };
            let display = path
                .strip_prefix(root)
                .unwrap_or(&path)
                .to_string_lossy()
                .replace('\\', "/");
            sources.push((display, contents));
        }
    }
    Ok(sources)
}

#[cfg(test)]
mod tests {
    use super::{parse_inventory, parse_metadata};
    use rats_verify::hygiene::{
        RULE_RATS_SIM_BOUNDARY, validate_dependency_direction, validate_rats_sim_inventory,
    };
    use std::collections::BTreeMap;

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

    #[test]
    fn metadata_with_ratatui_in_rats_sim_fails_the_boundary_rule() {
        let metadata = r#"{
            "packages": [
                {"id": "pkg:rats-sim", "name": "rats-sim", "dependencies": [
                    {"name": "blake3"}, {"name": "ratcore"}, {"name": "ratatui"}
                ]},
                {"id": "pkg:ratcore", "name": "ratcore", "dependencies": [{"name": "blake3"}]}
            ],
            "workspace_members": ["pkg:rats-sim", "pkg:ratcore"],
            "resolve": {"nodes": [
                {"id": "pkg:rats-sim", "deps": [{"pkg": "pkg:ratcore"}]},
                {"id": "pkg:ratcore", "deps": []}
            ]}
        }"#;
        let facts = parse_metadata(metadata).expect("fixture parses");
        let violations = validate_dependency_direction(&facts.packages, &BTreeMap::new());
        assert!(
            violations.iter().any(|violation| {
                violation.package == "rats-sim"
                    && violation.subject == "ratatui"
                    && violation.rule == RULE_RATS_SIM_BOUNDARY
            }),
            "{violations:#?}"
        );
    }

    #[test]
    fn inventory_parser_keeps_the_checked_rats_sim_row() {
        let inventory = parse_inventory(
            "package\trole\tmaturity\tpublication\ttarget\tdocumentation\n\
             rats-sim\tpublic-library\tpreview\tnot-approved\tportable\t./docs/x.md\n",
        )
        .expect("fixture parses");
        assert_eq!(
            inventory.roles.get("rats-sim").map(String::as_str),
            Some("public-library")
        );
        assert!(validate_rats_sim_inventory(&inventory.rows).is_empty());
    }
}
