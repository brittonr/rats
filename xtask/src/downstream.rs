//! Native downstream application-authority contract check.
//!
//! Replaces the retired downstream-authority shell rail. Pure inventory,
//! matrix, and source rules live in `rats_verify::downstream_authority`; this
//! module only reads files, compiles the examples, and writes the
//! content-addressed contract receipt under the build target directory.

use crate::output::{CheckFailure, report, run_process};
use rats_verify::downstream_authority::{
    AuthorityFinding, PINNED_TILE_REVISION, render_contract_receipt, scan_folio_authority,
    scan_forbidden_source, validate_inventory, validate_matrix,
};
use std::path::{Path, PathBuf};
use std::process::Command;

const PROFILE: &str = "downstream-authority";
const INVENTORY: &str = "docs/generated/downstream-authority/tile-inventory.tsv";
const MATRIX: &str = "docs/generated/downstream-authority/authority-matrix.tsv";
const EXAMPLES: &str = "tools/downstream-authority-examples.rs";
const RECEIPT: &str = "docs/generated/downstream-authority/contract-receipt.txt";
const COMPATIBILITY_BLOCKER: &str =
    "docs/generated/downstream-authority/tile-compatibility-blocker.txt";
const AUTHORITY_DOC: &str = "docs/downstream-application-authority.md";

const REUSABLE_DIRS: &[&str] = &[
    "ratcore",
    "subwayrat/crates",
    "meteorite/crates",
    "iced/crates",
];
const REUSABLE_MANIFESTS: &[&str] = &[
    "Cargo.toml",
    "ratcore/Cargo.toml",
    "subwayrat/crates/rat-widgets/Cargo.toml",
    "meteorite/crates/met-widgets/Cargo.toml",
];
const FOLIO_DIRS: &[&str] = &["ratcore", "iced/crates/iced-widgets"];
const FOLIO_MANIFESTS: &[&str] = &["ratcore/Cargo.toml", "iced/crates/iced-widgets/Cargo.toml"];

/// Runs the native downstream-authority check.
pub(crate) fn run(root: &Path) -> u8 {
    if let Err(code) = crate::checks::preflight(
        root,
        PROFILE,
        "contract",
        "cargo xtask check downstream-authority",
        &[
            crate::checks::Prerequisite::Command("cargo"),
            crate::checks::Prerequisite::Command("rustc"),
            crate::checks::Prerequisite::Command("rustfmt"),
            crate::checks::Prerequisite::Command("sha256sum"),
        ],
    ) {
        return code;
    }
    let format = report(
        PROFILE,
        "format",
        "rustfmt --edition 2024 --check tools/downstream-authority-examples.rs",
        run_process(
            PROFILE,
            "format",
            root,
            "rustfmt",
            &[
                "--edition",
                "2024",
                "--check",
                "tools/downstream-authority-examples.rs",
            ],
        ),
    );
    if format != 0 {
        return format;
    }
    let contract = report(
        PROFILE,
        "contract",
        "cargo xtask check downstream-authority contract",
        run_contract(root),
    );
    if contract != 0 {
        return contract;
    }
    report(
        PROFILE,
        "packages",
        "cargo check -p ratcore -p rat-widgets -p met-widgets",
        run_process(
            PROFILE,
            "packages",
            root,
            "cargo",
            &[
                "check",
                "-p",
                "ratcore",
                "-p",
                "rat-widgets",
                "-p",
                "met-widgets",
            ],
        ),
    )
}

fn run_contract(root: &Path) -> Result<(), CheckFailure> {
    let inventory = read(root, INVENTORY)?;
    let matrix = read(root, MATRIX)?;
    let blocker = read(root, COMPATIBILITY_BLOCKER)?;
    let authority_doc = read(root, AUTHORITY_DOC)?;
    validate_inventory(&inventory).map_err(CheckFailure::Failed)?;
    validate_matrix(&matrix).map_err(CheckFailure::Failed)?;
    if !inventory.contains(PINNED_TILE_REVISION) || !authority_doc.contains(PINNED_TILE_REVISION) {
        return Err(CheckFailure::Failed(format!(
            "pinned Tile revision {PINNED_TILE_REVISION} is missing from the inventory or {AUTHORITY_DOC}"
        )));
    }
    for required in [
        "result=blocked".to_string(),
        "claim=no source compatibility evidence".to_string(),
        format!("downstream_revision={PINNED_TILE_REVISION}"),
    ] {
        if !blocker.lines().any(|line| line == required) {
            return Err(CheckFailure::Failed(format!(
                "compatibility blocker is missing '{required}'"
            )));
        }
    }

    let target = root.join("target/downstream-authority");
    std::fs::create_dir_all(&target).map_err(|error| {
        CheckFailure::Failed(format!("cannot create {}: {error}", target.display()))
    })?;
    run_examples(root, &target)?;
    compile_fail_identity(root, &target)?;
    metadata_boundary(root)?;

    scan_tree_roots(
        root,
        REUSABLE_DIRS,
        REUSABLE_MANIFESTS,
        scan_forbidden_source,
    )?;
    scan_tree_roots(root, FOLIO_DIRS, FOLIO_MANIFESTS, scan_folio_authority)?;
    forbidden_seeds(root, &target)?;
    folio_seeds(root, &target)?;
    invalid_matrix(&matrix)?;

    let receipt = render_contract_receipt(
        &sha256(root, INVENTORY)?,
        &sha256(root, MATRIX)?,
        &sha256(root, EXAMPLES)?,
    );
    let checked_in = std::fs::read_to_string(root.join(RECEIPT))
        .map_err(|error| CheckFailure::Failed(format!("cannot read {RECEIPT}: {error}")))?;
    if receipt != checked_in {
        return Err(CheckFailure::Failed(format!(
            "generated downstream contract receipt differs from {RECEIPT}"
        )));
    }
    Ok(())
}

fn run_examples(root: &Path, target: &Path) -> Result<(), CheckFailure> {
    let binary = target.join("downstream-authority-examples");
    let binary_text = binary.to_string_lossy().to_string();
    let compile = Command::new("rustc")
        .args(["--edition", "2024", "--test", EXAMPLES, "-o", &binary_text])
        .current_dir(root)
        .status()
        .map_err(|error| CheckFailure::Failed(format!("cannot run rustc: {error}")))?;
    if !compile.success() {
        return Err(CheckFailure::Failed(format!(
            "downstream example tests failed to compile: {EXAMPLES}"
        )));
    }
    let status = Command::new(&binary)
        .current_dir(root)
        .status()
        .map_err(|error| CheckFailure::Failed(format!("cannot run examples: {error}")))?;
    if !status.success() {
        return Err(CheckFailure::Failed(format!(
            "downstream example tests failed: {}",
            binary.display()
        )));
    }
    Ok(())
}

fn compile_fail_identity(root: &Path, target: &Path) -> Result<(), CheckFailure> {
    let source = target.join("identity-domain-mismatch.rs");
    std::fs::write(
        &source,
        "struct ComponentRowId(u64);\n\
         struct DownstreamViewId(u64);\n\
         fn main() {\n    \
             let component = ComponentRowId(11);\n    \
             let _downstream: DownstreamViewId = component;\n\
         }\n",
    )
    .map_err(|error| CheckFailure::Failed(format!("cannot write {}: {error}", source.display())))?;
    let binary = target.join("identity-domain-mismatch");
    let log = target.join("identity-domain-mismatch.log");
    let source_text = source.to_string_lossy().to_string();
    let binary_text = binary.to_string_lossy().to_string();
    let output = Command::new("rustc")
        .args(["--edition", "2024", &source_text, "-o", &binary_text])
        .current_dir(root)
        .output()
        .map_err(|error| CheckFailure::Failed(format!("cannot run rustc: {error}")))?;
    std::fs::write(&log, &output.stderr).map_err(|error| {
        CheckFailure::Failed(format!("cannot write {}: {error}", log.display()))
    })?;
    if output.status.success() {
        return Err(CheckFailure::Failed(
            "nominal downstream identity mismatch unexpectedly compiled".to_string(),
        ));
    }
    Ok(())
}

fn metadata_boundary(root: &Path) -> Result<(), CheckFailure> {
    let output = Command::new("cargo")
        .args(["metadata", "--locked", "--format-version", "1"])
        .current_dir(root)
        .output()
        .map_err(|error| CheckFailure::Failed(format!("cannot run cargo metadata: {error}")))?;
    if !output.status.success() {
        return Err(CheckFailure::Failed(
            "cargo metadata failed while checking the downstream boundary".to_string(),
        ));
    }
    let text = String::from_utf8_lossy(&output.stdout);
    let value: serde_json::Value = serde_json::from_str(&text)
        .map_err(|error| CheckFailure::Failed(format!("cannot parse cargo metadata: {error}")))?;
    let packages = value
        .get("packages")
        .and_then(serde_json::Value::as_array)
        .ok_or_else(|| CheckFailure::Failed("metadata has no packages array".to_string()))?;
    for package in packages {
        let name = package
            .get("name")
            .and_then(serde_json::Value::as_str)
            .unwrap_or_default();
        let manifest = package
            .get("manifest_path")
            .and_then(serde_json::Value::as_str)
            .unwrap_or_default()
            .replace('\\', "/");
        if matches!(
            name,
            "tile-core" | "tile-protocol" | "tile-daemon" | "tile-tui"
        ) || manifest.contains("/tile/crates/tile-")
        {
            return Err(CheckFailure::Failed(format!(
                "downstream Tile package entered Rats workspace metadata: {name}"
            )));
        }
    }
    Ok(())
}

fn scan_tree_roots(
    root: &Path,
    dirs: &[&str],
    manifests: &[&str],
    scan: fn(&str, &str) -> Vec<AuthorityFinding>,
) -> Result<(), CheckFailure> {
    let mut findings = Vec::new();
    for dir in dirs {
        let files = source_files(&root.join(dir))?;
        for path in files {
            let display = display_path(root, &path);
            let contents = std::fs::read_to_string(&path)
                .map_err(|error| CheckFailure::Failed(format!("cannot read {display}: {error}")))?;
            findings.extend(scan(&display, &contents));
        }
    }
    for manifest in manifests {
        let contents = std::fs::read_to_string(root.join(manifest))
            .map_err(|error| CheckFailure::Failed(format!("cannot read {manifest}: {error}")))?;
        findings.extend(scan(manifest, &contents));
    }
    if findings.is_empty() {
        return Ok(());
    }
    for finding in &findings {
        eprintln!(
            "{PROFILE}: downstream authority violation: {}:{}: {}",
            finding.path, finding.line, finding.detail
        );
    }
    Err(CheckFailure::Failed(format!(
        "{} downstream authority findings",
        findings.len()
    )))
}

fn forbidden_seeds(root: &Path, target: &Path) -> Result<(), CheckFailure> {
    const SEEDS: &[(&str, &str, &str)] = &[
        ("forbidden-import", "lib.rs", "use tile_core::ViewId;\n"),
        (
            "forbidden-path",
            "Cargo.toml",
            "[dependencies]\ntile-protocol = { path = \"../tile/crates/tile-protocol\" }\n",
        ),
        (
            "hidden-source",
            "build.rs",
            "const SOURCE: &str = env!(\"TILE_SOURCE\");\n",
        ),
        (
            "generated-dto",
            "generated.rs",
            "extern crate tile_protocol;\nstruct GeneratedWire(tile_protocol::PaneId);\n",
        ),
        (
            "direct-callback",
            "lib.rs",
            "use tile_daemon::Daemon;\nfn callback(_: Daemon) {}\n",
        ),
        (
            "shadow-persistence",
            "storage.rs",
            "use tile_protocol::WorkspaceSnapshot;\nfn persist(_: WorkspaceSnapshot) {}\n",
        ),
    ];
    for (seed, file, contents) in SEEDS {
        let directory = target.join(seed);
        std::fs::create_dir_all(&directory).map_err(|error| {
            CheckFailure::Failed(format!("cannot create {}: {error}", directory.display()))
        })?;
        let path = directory.join(file);
        std::fs::write(&path, contents).map_err(|error| {
            CheckFailure::Failed(format!("cannot write {}: {error}", path.display()))
        })?;
        let display = display_path(root, &path);
        if scan_forbidden_source(&display, contents).is_empty() {
            return Err(CheckFailure::Failed(format!(
                "forbidden downstream seed escaped source scan: {seed}"
            )));
        }
    }
    Ok(())
}

fn folio_seeds(root: &Path, target: &Path) -> Result<(), CheckFailure> {
    const SEEDS: &[(&str, &str, &str)] = &[
        (
            "folio-import",
            "lib.rs",
            "use folio_engine::doc::Locator;\n",
        ),
        (
            "folio-reader-import",
            "lib.rs",
            "fn open(_: folio_reader::FolioReader) {}\n",
        ),
        (
            "folio-manifest",
            "Cargo.toml",
            "[dependencies]\nfolio-engine = { path = \"../../mobile/folio/engine\" }\n",
        ),
        (
            "folio-generated-source",
            "generated.rs",
            "fn locator() { let _ = folio_engine::doc::Locator::default(); }\n",
        ),
    ];
    for (seed, file, contents) in SEEDS {
        let directory = target.join(seed);
        std::fs::create_dir_all(&directory).map_err(|error| {
            CheckFailure::Failed(format!("cannot create {}: {error}", directory.display()))
        })?;
        let path = directory.join(file);
        std::fs::write(&path, contents).map_err(|error| {
            CheckFailure::Failed(format!("cannot write {}: {error}", path.display()))
        })?;
        let display = display_path(root, &path);
        let findings = scan_folio_authority(&display, contents);
        if findings.is_empty() {
            return Err(CheckFailure::Failed(format!(
                "Folio authority seed escaped the source scan: {seed}"
            )));
        }
        if !findings.iter().all(|finding| finding.path.contains(seed)) {
            return Err(CheckFailure::Failed(format!(
                "Folio authority seed diagnostic omitted the file: {seed}"
            )));
        }
        let has_type = findings.iter().any(|finding| {
            finding.detail.contains("folio_engine::doc::Locator")
                || matches!(
                    finding.detail.as_str(),
                    "folio_reader::FolioReader" | "folio-engine" | "folio_engine"
                )
        });
        if !has_type {
            return Err(CheckFailure::Failed(format!(
                "Folio authority seed diagnostic omitted the type: {seed}"
            )));
        }
    }
    Ok(())
}

fn invalid_matrix(matrix: &str) -> Result<(), CheckFailure> {
    let mut invalid = matrix.to_string();
    invalid.push_str("ambiguous\tinvalid\tunresolved\tunresolved\tnone\tnone\tnone\ttwo writers\n");
    match validate_matrix(&invalid) {
        Ok(_) => Err(CheckFailure::Failed(
            "ambiguous authority row unexpectedly passed".to_string(),
        )),
        Err(_) => Ok(()),
    }
}

fn source_files(root: &Path) -> Result<Vec<PathBuf>, CheckFailure> {
    if !root.is_dir() {
        return Err(CheckFailure::Failed(format!(
            "missing source directory: {}",
            root.display()
        )));
    }
    let mut files = Vec::new();
    let mut stack = vec![root.to_path_buf()];
    while let Some(directory) = stack.pop() {
        let mut paths = std::fs::read_dir(&directory)
            .map_err(|error| {
                CheckFailure::Failed(format!("cannot read {}: {error}", directory.display()))
            })?
            .filter_map(Result::ok)
            .map(|entry| entry.path())
            .collect::<Vec<_>>();
        paths.sort();
        for path in paths {
            if path.is_dir() {
                stack.push(path);
            } else if path.extension().is_some_and(|extension| extension == "rs")
                || path.file_name().is_some_and(|name| name == "Cargo.toml")
            {
                files.push(path);
            }
        }
    }
    Ok(files)
}

fn display_path(root: &Path, path: &Path) -> String {
    path.strip_prefix(root)
        .unwrap_or(path)
        .to_string_lossy()
        .replace('\\', "/")
}

fn sha256(root: &Path, path: &str) -> Result<String, CheckFailure> {
    let output = Command::new("sha256sum")
        .arg(path)
        .current_dir(root)
        .output()
        .map_err(|error| CheckFailure::Failed(format!("cannot run sha256sum: {error}")))?;
    if !output.status.success() {
        return Err(CheckFailure::Failed(format!("sha256sum failed for {path}")));
    }
    let text = String::from_utf8_lossy(&output.stdout);
    text.split_whitespace()
        .next()
        .map(str::to_string)
        .ok_or_else(|| CheckFailure::Failed(format!("sha256sum produced no digest for {path}")))
}

fn read(root: &Path, path: &str) -> Result<String, CheckFailure> {
    std::fs::read_to_string(root.join(path))
        .map_err(|error| CheckFailure::Failed(format!("cannot read {path}: {error}")))
}
