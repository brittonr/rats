//! Native reusable host-effect boundary scans.
//!
//! Mirrors the rules of the reusable host-effect shell rail so the
//! text-selection check can enforce the same clipboard, terminal-image,
//! filesystem, persistence, time, default, and authority boundaries without a
//! script call chain.

use super::native::read_full_metadata;
use super::scan::{self, Finding, Source};
use crate::output::CheckFailure;
use std::path::Path;

const DOC: &str = "docs/reusable-host-effects.md";
const PACKAGE_TSV: &str = "docs/generated/host-portability/packages.tsv";
const EFFECT_TSV: &str = "docs/generated/host-portability/effects.tsv";

const REUSABLE_SOURCES: &[&str] = &[
    "subwayrat/crates/rat-selection/src/lib.rs",
    "subwayrat/crates/rat-selection/src/clipboard.rs",
    "subwayrat/crates/rat-image/src/lib.rs",
    "subwayrat/crates/rat-widgets/src/path_complete.rs",
    "subwayrat/crates/rat-widgets/src/command_history.rs",
    "subwayrat/crates/rat-widgets/src/notification.rs",
    "subwayrat/crates/rat-diff/src/lib.rs",
    "meteorite/crates/met-overlay/src/toast.rs",
    "meteorite/crates/met-widgets/src/searchable_select.rs",
];

const AMBIENT_SCAN: &str = r"std::fs::|(^|[^[:alnum:]_])fs::(read_dir|read_to_string|write|create_dir|create_dir_all|read)\(|std::env::|std::process::|/dev/tty|std::io::stdout\(|web_sys::window\(|(Instant|SystemTime)::now\(|gloo_timers|spawn\(async|spawn_local\(|std::thread::spawn|tokio::spawn|#\[cfg\([^]]*target_(arch|os|family)";

const REMOVED_API_SCAN: &str = r"copy_to_clipboard|write_prepared_to_controlling_terminal|render_image_to_terminal|ProtocolEnvironment::from_process|DiffView::compute|path_completer|load_json|save_json|pub fn (info|warning|error)\(|pub fn is_expired\(";

const REMOVED_API_ROOTS: &[&str] = &[
    "subwayrat/crates/rat-selection",
    "subwayrat/crates/rat-image",
    "subwayrat/crates/rat-widgets",
    "subwayrat/crates/rat-diff",
];

const CONTRACT_SOURCES: &[&str] = &[
    "subwayrat/crates/rat-selection/src/clipboard.rs",
    "subwayrat/crates/rat-image/src/lib.rs",
    "subwayrat/crates/rat-widgets/src/path_complete.rs",
    "subwayrat/crates/rat-widgets/src/command_history.rs",
    "subwayrat/crates/rat-widgets/src/notification.rs",
    "subwayrat/crates/rat-diff/src/lib.rs",
];

const AUTHORITY_SCAN: &str = r"(?i)trait (host|platform)|service.?locator|Box<dyn Fn|callback|WindowHandle|GraphicsContext|Executor|BackendEvent|tile::|amethyst|downstream::";

const CONFORMING_PACKAGES: &[&str] = &[
    "rat-selection",
    "rat-image",
    "rat-widgets",
    "rat-diff",
    "met-overlay",
    "met-widgets",
];

const INVENTORY_BLOCKER_SCAN: &str = r"isolate-reusable-host-effects|migration-blocker.*(rat-selection|rat-image|rat-widgets|rat-diff|rat-inline|met-overlay|met-widgets)";

const DOC_MARKERS: &[&str] = &[
    "r[reusable_host_effects.contracts]",
    "r[reusable_host_effects.clipboard]",
    "r[reusable_host_effects.terminal_image]",
    "r[reusable_host_effects.filesystem]",
    "r[reusable_host_effects.history]",
    "r[reusable_host_effects.time]",
    "r[reusable_host_effects.defaults]",
    "r[reusable_host_effects.authority]",
    "r[reusable_host_effects.verification]",
];

/// Validates every reusable host-effect boundary.
pub(crate) fn validate(root: &Path) -> Result<(), CheckFailure> {
    check_sources_present(root)?;
    check_ambient_effects(root)?;
    check_removed_apis(root)?;
    check_contract_authority(root)?;
    check_metadata(root)?;
    check_inventory(root)?;
    check_documentation(root)
}

fn read_relative(root: &Path, relative: &str) -> Result<String, CheckFailure> {
    std::fs::read_to_string(root.join(relative))
        .map_err(|error| CheckFailure::Failed(format!("cannot read {relative}: {error}")))
}

fn check_sources_present(root: &Path) -> Result<(), CheckFailure> {
    for relative in REUSABLE_SOURCES {
        if !root.join(relative).is_file() {
            return Err(CheckFailure::Failed(format!(
                "missing reusable host-effect source: {relative}"
            )));
        }
    }
    Ok(())
}

fn sources(root: &Path, paths: &[&str]) -> Result<Vec<Source>, CheckFailure> {
    scan::collect(root, paths, &["rs"], false).map_err(CheckFailure::Failed)
}

fn fail(findings: &[Finding], message: &str) -> Result<(), CheckFailure> {
    for finding in findings {
        eprintln!("{}:{}: {}", finding.path, finding.line, finding.token);
    }
    Err(CheckFailure::Failed(message.to_string()))
}

fn check_ambient_effects(root: &Path) -> Result<(), CheckFailure> {
    let sources = sources(root, REUSABLE_SOURCES)?;
    let findings = scan::regex_findings(&sources, AMBIENT_SCAN).map_err(CheckFailure::Failed)?;
    if !findings.is_empty() {
        return fail(
            &findings,
            "reusable host-effect source regained ambient acquisition, execution, or target fallback",
        );
    }
    Ok(())
}

fn check_removed_apis(root: &Path) -> Result<(), CheckFailure> {
    let sources = sources(root, REMOVED_API_ROOTS)?;
    let findings =
        scan::regex_findings(&sources, REMOVED_API_SCAN).map_err(CheckFailure::Failed)?;
    if !findings.is_empty() {
        return fail(
            &findings,
            "an unbounded ambient compatibility API remains enabled",
        );
    }
    Ok(())
}

fn check_contract_authority(root: &Path) -> Result<(), CheckFailure> {
    let sources = sources(root, CONTRACT_SOURCES)?;
    let findings = scan::regex_findings(&sources, AUTHORITY_SCAN).map_err(CheckFailure::Failed)?;
    if !findings.is_empty() {
        return fail(
            &findings,
            "feature-specific data contracts contain broad runtime or downstream authority",
        );
    }
    Ok(())
}

fn package_dependencies(packages: &[&serde_json::Value], name: &str) -> Option<Vec<String>> {
    packages
        .iter()
        .find(|package| package.get("name").and_then(serde_json::Value::as_str) == Some(name))
        .map(|package| {
            package
                .get("dependencies")
                .and_then(serde_json::Value::as_array)
                .map(|dependencies| {
                    dependencies
                        .iter()
                        .filter_map(|dependency| {
                            dependency.get("name").and_then(serde_json::Value::as_str)
                        })
                        .map(str::to_string)
                        .collect::<Vec<_>>()
                })
                .unwrap_or_default()
        })
}

fn check_metadata(root: &Path) -> Result<(), CheckFailure> {
    let metadata = read_full_metadata(root).map_err(CheckFailure::Failed)?;
    let packages = metadata
        .get("packages")
        .and_then(serde_json::Value::as_array)
        .map(|packages| packages.iter().collect::<Vec<_>>())
        .ok_or_else(|| CheckFailure::Failed("metadata has no packages array".to_string()))?;
    let default_features_empty = packages
        .iter()
        .find(|package| {
            package.get("name").and_then(serde_json::Value::as_str) == Some("rat-widgets")
        })
        .and_then(|package| package.get("features"))
        .and_then(|features| features.get("default"))
        .and_then(serde_json::Value::as_array)
        .is_some_and(Vec::is_empty);
    let expectations = [
        ("rat-selection", "base64"),
        ("rat-widgets", "serde_json"),
        ("rat-diff", "tempfile"),
        ("met-overlay", "gloo-timers"),
        ("met-widgets", "gloo-timers"),
    ];
    let mut valid = default_features_empty;
    for (package, forbidden) in expectations {
        let dependencies = package_dependencies(&packages, package);
        valid &= dependencies.is_some_and(|dependencies| {
            !dependencies
                .iter()
                .any(|dependency| dependency == forbidden)
        });
    }
    if !valid {
        return Err(CheckFailure::Failed(
            "reusable default dependency/features regained an effectful compatibility edge"
                .to_string(),
        ));
    }
    Ok(())
}

fn check_inventory(root: &Path) -> Result<(), CheckFailure> {
    let packages = read_relative(root, PACKAGE_TSV)?;
    for package in CONFORMING_PACKAGES {
        let found = packages.lines().skip(1).any(|line| {
            let fields = line.split('\t').collect::<Vec<_>>();
            fields.len() >= 10
                && fields[0].starts_with("package.")
                && fields[1] == *package
                && fields[9] == "conforming"
        });
        if !found {
            return Err(CheckFailure::Failed(format!(
                "non-conforming reusable package inventory: {package}"
            )));
        }
    }
    let inline = packages.lines().skip(1).any(|line| {
        let fields = line.split('\t').collect::<Vec<_>>();
        fields.len() >= 10
            && fields[0] == "package.rat-inline.production"
            && fields[4] == "backend-adapter"
            && fields[9] == "conforming"
    });
    if !inline {
        return Err(CheckFailure::Failed(
            "rat-inline is not classified as the named terminal adapter".to_string(),
        ));
    }
    let effects = read_relative(root, EFFECT_TSV)?;
    let sources = vec![
        Source {
            path: PACKAGE_TSV.to_string(),
            text: packages,
        },
        Source {
            path: EFFECT_TSV.to_string(),
            text: effects,
        },
    ];
    let findings =
        scan::regex_findings(&sources, INVENTORY_BLOCKER_SCAN).map_err(CheckFailure::Failed)?;
    if !findings.is_empty() {
        return fail(
            &findings,
            "completed reusable-host-effect migration remains classified as a blocker",
        );
    }
    Ok(())
}

fn check_documentation(root: &Path) -> Result<(), CheckFailure> {
    let doc = read_relative(root, DOC)?;
    for marker in DOC_MARKERS {
        if !doc.contains(marker) {
            return Err(CheckFailure::Failed(format!(
                "missing reusable host-effect documentation marker: {marker}"
            )));
        }
    }
    Ok(())
}
