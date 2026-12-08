//! Native backend-neutral input boundary scans.
//!
//! Mirrors the backend-neutral input rail so the text-selection check can
//! enforce the logical keymap, widget, adapter, dependency, inventory,
//! renderer-policy, and host-portability boundaries without a script call
//! chain. The checked inventory is embedded so the generated markdown is
//! regenerated from the same authoritative rows as the retired rail.

use super::scan::{self, Finding, Source};
use crate::output::{CheckFailure, run_process};
use regex::Regex;
use std::path::Path;

const PROFILE: &str = "backend-neutral-input";
const DOC: &str = "docs/backend-neutral-input.md";
const INVENTORY_TSV: &str = "docs/generated/backend-neutral-input/inventory.tsv";
const INVENTORY_MD: &str = "docs/generated/backend-neutral-input/inventory.md";
const POLICY_DOC: &str = "docs/renderer-target-policy.md";
const POLICY_SOURCE: &str = "ratcore/src/showcase_renderers/taxonomy";

const INVENTORY_TEXT: &str = concat!(
    "id\tpackage\tpath\tsurface\tprechange_identity\tcanonical_identity\tfinal_owner\tcoupling\tstatus\tgap\n",
    "input.ratcore.logical\tratcore\tratcore/src/action/key_sequence/logical.rs\tpure-model\tRatcore-logical\tRatcore-logical\tRatcore\tlogical\tcanonical\tphysical-location-and-display-remain-nominal\n",
    "input.ratcore.layered\tratcore\tratcore/src/action/key_sequence/reducer.rs\tapplication-resolution\tlogical-sequence\tgeneration-bound-layered-catalog\tapplication\tlogical\tcanonical\tlocal-widget-map-is-not-application-authority\n",
    "input.ratcore.replay\tratcore\tratcore/src/action/key_sequence/replay.rs\treplay\tlogical-sequence\tproduction-reducer\tRatcore\tlogical\tconforming\tphysical-delivery-not-proven\n",
    "input.rat-keymap.map\trat-keymap\tsubwayrat/crates/rat-keymap/src/keymap.rs\tcomponent-local\tCrossterm-KeyEvent\tRatcore-LogicalKeystroke\treusable-component\ttransitive\tconforming\tone-stroke-only\n",
    "input.rat-keymap.parse\trat-keymap\tsubwayrat/crates/rat-keymap/src/combo.rs\tconfiguration\tCrossterm-KeyCode\tRatcore-LogicalKeystroke\treusable-component\tdirect\tconforming\tcanonical-neutral-labels-only\n",
    "input.rat-tree.defaults\trat-tree\tsubwayrat/crates/rat-tree/src/keymap.rs\twidget-default\tCrossterm-KeyCode\tRatcore-LogicalKeystroke\treusable-component\treexported\tconforming\tcomponent-local-navigation-only\n",
    "input.rat-leaderkey.state\trat-leaderkey\tsubwayrat/crates/rat-leaderkey/src/state.rs\twidget-state\tCrossterm-KeyEvent\tMenuInput-or-LogicalKeystroke\treusable-component\treexported\tconforming\tonly-escape-and-character-menu-input\n",
    "input.subwayrat.terminal\trat-showcase\tsubwayrat/crates/rat-showcase/src/terminal/input.rs\tnative-adapter\tCrossterm-event\tRatcore-LogicalKeystroke\tapplication-shell\tdirect\tadapter-owned\tcomposition-and-location-unavailable\n",
    "input.ratzilla.browser\tratcore\tratcore/src/subwayrat_web/events/normalization.rs\tbrowser-adapter\tRatzilla-facts\tRatcore-LogicalKeystroke\tRatzilla-shell\tbackend\tadapter-owned\trepeat-and-composition-rejected\n",
    "input.meteorite.dom\tmet-widgets\tmeteorite/crates/met-widgets/src/key_sequence.rs\tDOM-adapter\tDioxus-DOM-facts\tRatcore-LogicalKeystroke\tMeteorite-adapter\tbackend\tadapter-owned\tglobal-shortcut-and-IME-delivery-unclaimed\n",
    "input.meteorite.leader\tmet-leaderkey\tmeteorite/crates/met-leaderkey/src/overlay.rs\tDOM-widget-adapter\tDioxus-Key\tMenuInput\tMeteorite-widget-adapter\tbackend\tadapter-owned\tfeature-specific-not-layered-dispatch\n",
    "input.iced.native\ticed-widgets\ticed/crates/iced-widgets/src/input.rs\tnative-adapter\tIced-keyboard-event\tRatcore-LogicalKeystroke\tIced-adapter\tbackend\tadapter-owned\trepeat-and-composition-rejected-native-evidence-linux-only\n",
    "input.showcase.dispatch\trat-showcase\tsubwayrat/crates/rat-showcase/src/application.rs\tapplication-shell\tapplication-key-view\tlogical-stroke-plus-shell-view\tapplication-shell\tapplication\tconforming\tcontextual-effects-remain-application-owned\n",
    "dep.rat-keymap.ratcore\trat-keymap\tsubwayrat/crates/rat-keymap/Cargo.toml\tmanifest\tRatatui-crossterm-feature\tRatcore-only\treusable-component\tdirect\tconforming\t-\n",
    "dep.rat-tree.logical\trat-tree\tsubwayrat/crates/rat-tree/Cargo.toml\tmanifest\ttransitive-Crossterm-via-keymap\tRatcore-logical-via-keymap\treusable-component\ttransitive\tconforming\tRatatui-rendering-remains\n",
    "dep.rat-leaderkey.logical\trat-leaderkey\tsubwayrat/crates/rat-leaderkey/Cargo.toml\tmanifest\tRatatui-reexported-Crossterm\tRatcore-MenuInput\treusable-component\treexported\tconforming\tRatatui-rendering-remains\n",
    "dep.rat-showcase.crossterm\trat-showcase\tsubwayrat/crates/rat-showcase/Cargo.toml\tmanifest\tdirect-Crossterm\tdirect-Crossterm\tapplication-shell\tdirect\tadapter-owned\tnative-target-runtime-evidence-separate\n",
    "dep.browser.adapters\tmet-widgets;rat-ratzilla\tmeteorite/crates/met-widgets/Cargo.toml;subwayrat/crates/rat-ratzilla/Cargo.toml\tmanifest\tbrowser-framework-events\tplain-adapter-facts\tbrowser-shells\tfeature-gated\tadapter-owned\tbrowser-engine-and-accessibility-delivery-unclaimed\n",
);

const AUTHORITY_SCAN: &str =
    r"ActionShortcut|binding_catalog_from_registry_defaults|with_shortcut[[:space:]]*\(";
const FIELD_SCAN: &str = r"pub[[:space:]]+shortcut:[[:space:]]*Option";

const REUSABLE_PATHS: &[&str] = &[
    "subwayrat/crates/rat-keymap/src",
    "subwayrat/crates/rat-tree/src",
    "subwayrat/crates/rat-leaderkey/src",
];

const TERMINAL_IDENTITY_SCAN: &str =
    r"(^|[^[:alnum:]_])(ratatui::)?crossterm::|ratatui::crossterm|KeyEvent|KeyCode|KeyModifiers";
const POLICY_AUTHORITY_SCAN: &str = r"#\[cfg\([^]]*target_(os|family)|cfg!\([^)]*target_(os|family)|std::env::|option_env!|TERM|keyboard[_-]layout|Box<dyn Fn|Arc<dyn Fn|Rc<dyn Fn";
const DUPLICATE_VOCABULARY_SCAN: &str = r"(^|[[:space:]])(pub[[:space:]]+)?(enum|struct)[[:space:]]+(Portable|Neutral|BackendNeutral)?(KeyCode|KeyEvent|KeyModifiers)";

const RENDERER_SCAN: &str = r"(?i)ratatui::|ratzilla::|dioxus::|iced::|web_sys|crossterm::|std::(fs|env|process|time)|tokio::|async[[:space:]]+fn|executor::|WindowHandle|GraphicsContext|NodeRef|(^|[^A-Za-z])Document([^A-Za-z]|$)|terminal::";

const POLICY_REQUIREMENTS: &[&str] = &[
    "r[renderer_target_policy.taxonomy]",
    "r[renderer_target_policy.catalog]",
    "r[renderer_target_policy.scopes]",
    "r[renderer_target_policy.validation]",
    "r[renderer_target_policy.specialized_matrices]",
    "r[renderer_target_policy.compatibility]",
    "r[renderer_target_policy.boundary]",
    "r[renderer_target_policy.verification]",
    "r[renderer_parity_matrix.renderer_scope_policy]",
    "r[showcase_fixtures.renderer_scope_policy]",
    "r[snapshot_docs.evidence_adapter_registry]",
];

const RUSTFMT_FILES: &[&str] = &[
    "ratcore/src/action/key_sequence/adapters.rs",
    "ratcore/src/subwayrat_web/events.rs",
    "subwayrat/crates/rat-keymap/src/lib.rs",
    "subwayrat/crates/rat-keymap/src/combo.rs",
    "subwayrat/crates/rat-keymap/src/keymap.rs",
    "subwayrat/crates/rat-keymap/src/keymap/tests.rs",
    "subwayrat/crates/rat-tree/src/lib.rs",
    "subwayrat/crates/rat-tree/src/keymap.rs",
    "subwayrat/crates/rat-leaderkey/src/lib.rs",
    "subwayrat/crates/rat-leaderkey/src/state.rs",
    "subwayrat/crates/rat-leaderkey/src/types.rs",
    "subwayrat/crates/rat-showcase/src/application.rs",
    "subwayrat/crates/rat-showcase/src/terminal/input.rs",
    "meteorite/crates/met-widgets/src/key_sequence.rs",
];

const TESTS: &[(&str, &[&str])] = &[
    ("keymap-tests", &["test", "-p", "rat-keymap"]),
    ("tree-tests", &["test", "-p", "rat-tree"]),
    ("leaderkey-tests", &["test", "-p", "rat-leaderkey"]),
    (
        "ratcore-binding",
        &["test", "-p", "ratcore", "binding_core", "--lib"],
    ),
    (
        "ratcore-events",
        &["test", "-p", "ratcore", "sr_core::events", "--lib"],
    ),
    (
        "meteorite-key-sequence",
        &["test", "-p", "met-widgets", "key_sequence::tests"],
    ),
    (
        "iced-input",
        &["test", "-p", "iced-widgets", "input::tests"],
    ),
    ("showcase-tests", &["test", "-p", "rat-showcase"]),
];

/// Validates every backend-neutral input boundary.
pub(crate) fn validate(root: &Path) -> Result<(), CheckFailure> {
    check_files_present(root)?;
    check_inventory(root)?;
    check_dependencies(root)?;
    check_retired_authority(root)?;
    self_probe()?;
    check_reusable_inputs(root)?;
    check_adapters(root)?;
    check_documentation(root)?;
    check_format(root)?;
    run_tests(root)?;
    check_clippy(root)?;
    check_renderer_policy(root)?;
    super::host_portability::validate_scan(root).map_err(CheckFailure::Failed)
}

fn read_relative(root: &Path, relative: &str) -> Result<String, CheckFailure> {
    std::fs::read_to_string(root.join(relative))
        .map_err(|error| CheckFailure::Failed(format!("cannot read {relative}: {error}")))
}

fn check_files_present(root: &Path) -> Result<(), CheckFailure> {
    for relative in [
        DOC,
        INVENTORY_TSV,
        INVENTORY_MD,
        "tools/render-backend-neutral-input-inventory.sh",
    ] {
        if !root.join(relative).is_file() {
            return Err(CheckFailure::Failed(format!(
                "backend-neutral input boundary missing checked file: {relative}"
            )));
        }
    }
    Ok(())
}

fn render_inventory_tsv() -> String {
    INVENTORY_TEXT.to_string()
}

fn render_inventory_md() -> String {
    let mut text = String::from(
        "# Backend-neutral input inventory\n\n\
         Generated by `tools/render-backend-neutral-input-inventory.sh`. Classification records ownership and coupling; it is not a universal keyboard or target-support claim.\n\n\
         | ID | Package | Surface | Canonical identity | Final owner | Coupling | Status | Remaining gap |\n\
         | --- | --- | --- | --- | --- | --- | --- | --- |\n",
    );
    for row in INVENTORY_TEXT.lines().skip(1) {
        let fields = row.split('\t').collect::<Vec<_>>();
        let surface = fields[3].replace('-', " ");
        let canonical = fields[5].replace('-', " ");
        let owner = fields[6].replace('-', " ");
        let gap = fields[9].replace('-', " ");
        text.push_str(&format!(
            "| `{}` | `{}` | {} | {} | {} | `{}` | `{}` | {} |\n",
            fields[0], fields[1], surface, canonical, owner, fields[7], fields[8], gap
        ));
    }
    text
}

fn check_inventory(root: &Path) -> Result<(), CheckFailure> {
    let tsv = read_relative(root, INVENTORY_TSV)?;
    if tsv != render_inventory_tsv() {
        return Err(CheckFailure::Failed(format!(
            "stale backend-neutral input inventory: inventory.tsv"
        )));
    }
    let markdown = read_relative(root, INVENTORY_MD)?;
    if markdown != render_inventory_md() {
        return Err(CheckFailure::Failed(format!(
            "stale backend-neutral input inventory: inventory.md"
        )));
    }
    Ok(())
}

fn packages(metadata: &serde_json::Value) -> Result<Vec<&serde_json::Value>, CheckFailure> {
    metadata
        .get("packages")
        .and_then(serde_json::Value::as_array)
        .map(|packages| packages.iter().collect())
        .ok_or_else(|| CheckFailure::Failed("metadata has no packages array".to_string()))
}

fn package<'a>(
    packages: &[&'a serde_json::Value],
    name: &str,
) -> Result<&'a serde_json::Value, CheckFailure> {
    packages
        .iter()
        .copied()
        .find(|package| package.get("name").and_then(serde_json::Value::as_str) == Some(name))
        .ok_or_else(|| CheckFailure::Failed(format!("metadata has no {name} package")))
}

fn dependency_names(package: &serde_json::Value) -> Vec<String> {
    package
        .get("dependencies")
        .and_then(serde_json::Value::as_array)
        .map(|dependencies| {
            dependencies
                .iter()
                .filter_map(|dependency| dependency.get("name").and_then(serde_json::Value::as_str))
                .map(str::to_string)
                .collect::<Vec<_>>()
        })
        .unwrap_or_default()
}

fn check_dependencies(root: &Path) -> Result<(), CheckFailure> {
    let metadata = super::native::read_full_metadata(root).map_err(CheckFailure::Failed)?;
    let packages = packages(&metadata)?;
    for name in ["rat-keymap", "rat-tree", "rat-leaderkey"] {
        let package = package(&packages, name)?;
        if dependency_names(package)
            .iter()
            .any(|dependency| dependency == "crossterm")
        {
            return Err(CheckFailure::Failed(format!(
                "{name} has a direct Crossterm dependency"
            )));
        }
        let tree = captured_stdout(
            root,
            "cargo",
            &[
                "tree",
                "--locked",
                "-p",
                name,
                "-e",
                "features",
                "--target",
                "wasm32-unknown-unknown",
            ],
        )?;
        if tree.to_ascii_lowercase().contains("crossterm") {
            return Err(CheckFailure::Failed(format!(
                "{name} transitively enables Crossterm in its portable WASM graph"
            )));
        }
    }
    let keymap = package(&packages, "rat-keymap")?;
    let mut dependencies = dependency_names(keymap);
    dependencies.sort();
    if dependencies != ["ratcore"] {
        return Err(CheckFailure::Failed(
            "rat-keymap must depend only on Ratcore".to_string(),
        ));
    }
    Ok(())
}

fn captured_stdout(root: &Path, program: &str, args: &[&str]) -> Result<String, CheckFailure> {
    let output = std::process::Command::new(program)
        .args(args)
        .current_dir(root)
        .stdin(std::process::Stdio::null())
        .output()
        .map_err(|error| CheckFailure::Failed(format!("cannot run {program}: {error}")))?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(CheckFailure::Failed(format!(
            "{program} {} failed: {}",
            args.join(" "),
            stderr.lines().rev().take(4).collect::<Vec<_>>().join(" | ")
        )));
    }
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

fn scan_roots(root: &Path, paths: &[&str]) -> Result<Vec<Source>, CheckFailure> {
    scan::collect(root, paths, &["rs"], false).map_err(CheckFailure::Failed)
}

fn fail(findings: &[Finding], message: &str) -> Result<(), CheckFailure> {
    for finding in findings {
        eprintln!("{}:{}: {}", finding.path, finding.line, finding.token);
    }
    Err(CheckFailure::Failed(message.to_string()))
}

fn check_retired_authority(root: &Path) -> Result<(), CheckFailure> {
    let roots = [
        "ratcore/src",
        "subwayrat/crates",
        "meteorite/crates",
        "iced/crates",
        "crates/rats-verify",
    ];
    let sources = scan_roots(root, &roots)?;
    let findings = scan::regex_findings(&sources, AUTHORITY_SCAN).map_err(CheckFailure::Failed)?;
    if !findings.is_empty() {
        return fail(
            &findings,
            "retired descriptor shortcut authority was reintroduced",
        );
    }
    let action = scan_roots(root, &["ratcore/src/action"])?;
    let findings = scan::regex_findings(&action, FIELD_SCAN).map_err(CheckFailure::Failed)?;
    if !findings.is_empty() {
        return fail(
            &findings,
            "retired ActionDescriptor shortcut field was reintroduced",
        );
    }
    Ok(())
}

fn self_probe() -> Result<(), CheckFailure> {
    let probe =
        "pub struct Probe {\n    pub shortcut: Option<String>,\n}\npub struct ActionShortcut;\n";
    let field = Regex::new(FIELD_SCAN)
        .map_err(|error| CheckFailure::Failed(format!("invalid probe pattern: {error}")))?;
    let authority = Regex::new(AUTHORITY_SCAN)
        .map_err(|error| CheckFailure::Failed(format!("invalid probe pattern: {error}")))?;
    if !probe.lines().any(|line| field.is_match(line)) {
        return Err(CheckFailure::Failed(
            "negative probe: reintroduced descriptor shortcut field was not detected".to_string(),
        ));
    }
    if !probe.lines().any(|line| authority.is_match(line)) {
        return Err(CheckFailure::Failed(
            "negative probe: reintroduced ActionShortcut authority was not detected".to_string(),
        ));
    }
    eprintln!(
        "negative probe: descriptor shortcut field and ActionShortcut authority are rejected"
    );
    Ok(())
}

fn check_reusable_inputs(root: &Path) -> Result<(), CheckFailure> {
    let sources = scan_roots(root, REUSABLE_PATHS)?;
    let findings =
        scan::regex_findings(&sources, TERMINAL_IDENTITY_SCAN).map_err(CheckFailure::Failed)?;
    if !findings.is_empty() {
        return fail(
            &findings,
            "reusable input source contains a concrete terminal event identity",
        );
    }
    let findings =
        scan::regex_findings(&sources, POLICY_AUTHORITY_SCAN).map_err(CheckFailure::Failed)?;
    if !findings.is_empty() {
        return fail(
            &findings,
            "reusable input source contains OS/environment policy or callback authority",
        );
    }
    let findings =
        scan::regex_findings(&sources, DUPLICATE_VOCABULARY_SCAN).map_err(CheckFailure::Failed)?;
    if !findings.is_empty() {
        return fail(
            &findings,
            "reusable input source defines a duplicate backend-neutral key vocabulary",
        );
    }
    Ok(())
}

fn check_source_markers(
    root: &Path,
    relative: &str,
    markers: &[&str],
    message: &str,
) -> Result<(), CheckFailure> {
    let text = if root.join(relative).is_dir() {
        scan_roots(root, &[relative])?
            .iter()
            .map(|source| source.text.as_str())
            .collect::<Vec<_>>()
            .join("\n")
    } else {
        read_relative(root, relative)?
    };
    for marker in markers {
        if !text.contains(marker) {
            return Err(CheckFailure::Failed(format!("{message}: {marker}")));
        }
    }
    Ok(())
}

fn check_adapters(root: &Path) -> Result<(), CheckFailure> {
    check_source_markers(
        root,
        "subwayrat/crates/rat-showcase/src/terminal/input.rs",
        &[
            "normalize_renderer_key_input",
            "ReleaseExcluded",
            "RepeatExcluded",
            "UnsupportedModifier",
        ],
        "Crossterm adapter is missing typed boundary",
    )?;
    check_source_markers(
        root,
        "ratcore/src/subwayrat_web/events",
        &[
            "normalize_ratzilla_key_input",
            "CompositionExcluded",
            "RepeatExcluded",
        ],
        "Ratzilla adapter is missing typed boundary",
    )?;
    check_source_markers(
        root,
        "meteorite/crates/met-widgets/src/key_sequence.rs",
        &[
            "normalize_renderer_key_input",
            "composing",
            "repeat",
            "location",
        ],
        "Meteorite adapter is missing typed fact",
    )?;
    check_source_markers(
        root,
        "iced/crates/iced-widgets/src/input.rs",
        &["normalize_renderer_key_input", "IcedKeyInput", "location"],
        "Iced adapter is missing typed fact",
    )
}

fn check_documentation(root: &Path) -> Result<(), CheckFailure> {
    let doc = read_relative(root, DOC)?;
    for marker in [
        "universal keyboard layouts",
        "Map::resolve(mode, &LogicalKeystroke)",
        "Control+s",
        "Meta+s",
        "Iced adapter",
    ] {
        if !doc.contains(marker) {
            return Err(CheckFailure::Failed(format!(
                "backend-neutral input documentation is missing marker: {marker}"
            )));
        }
    }
    Ok(())
}

fn check_format(root: &Path) -> Result<(), CheckFailure> {
    let mut args = vec!["--edition", "2024", "--check"];
    args.extend(RUSTFMT_FILES.iter().copied());
    let command = format!("rustfmt {}", args.join(" "));
    run_process(PROFILE, "format", root, "rustfmt", &args)
        .map_err(|_| CheckFailure::Failed(format!("backend-neutral input format drift: {command}")))
}

fn run_tests(root: &Path) -> Result<(), CheckFailure> {
    for (scope, args) in TESTS {
        run_process(PROFILE, scope, root, "cargo", args).map_err(|_| {
            CheckFailure::Failed(format!(
                "backend-neutral input tests failed: cargo {}",
                args.join(" ")
            ))
        })?;
    }
    Ok(())
}

fn check_clippy(root: &Path) -> Result<(), CheckFailure> {
    let args = [
        "clippy",
        "--locked",
        "-p",
        "rat-keymap",
        "-p",
        "rat-tree",
        "-p",
        "rat-leaderkey",
        "--no-deps",
        "--",
        "-D",
        "warnings",
    ];
    run_process(PROFILE, "clippy", root, "cargo", &args)
        .map_err(|_| CheckFailure::Failed("backend-neutral input strict Clippy failed".to_string()))
}

fn check_renderer_policy(root: &Path) -> Result<(), CheckFailure> {
    let metadata = super::native::read_full_metadata(root).map_err(CheckFailure::Failed)?;
    let members = metadata
        .get("workspace_members")
        .and_then(serde_json::Value::as_array)
        .ok_or_else(|| CheckFailure::Failed("metadata has no workspace members".to_string()))?;
    let packages = packages(&metadata)?;
    let ratcore = packages
        .iter()
        .copied()
        .find(|package| {
            package
                .get("id")
                .and_then(serde_json::Value::as_str)
                .is_some_and(|id| members.iter().any(|member| member.as_str() == Some(id)))
                && package.get("name").and_then(serde_json::Value::as_str) == Some("ratcore")
        })
        .ok_or_else(|| {
            CheckFailure::Failed("metadata has no Ratcore workspace package".to_string())
        })?;
    if dependency_names(ratcore) != ["blake3"] {
        return Err(CheckFailure::Failed(
            "Ratcore renderer target policy gained a non-pure dependency".to_string(),
        ));
    }
    let sources = scan_roots(root, &[POLICY_SOURCE])?;
    let findings = scan::regex_findings(&sources, RENDERER_SCAN).map_err(CheckFailure::Failed)?;
    if !findings.is_empty() {
        return fail(
            &findings,
            "Ratcore renderer target policy contains renderer, runtime, I/O, clock, environment, or executor coupling",
        );
    }
    let doc = read_relative(root, POLICY_DOC)?;
    for requirement in POLICY_REQUIREMENTS {
        if !doc.contains(requirement) {
            return Err(CheckFailure::Failed(format!(
                "renderer target policy evidence is missing requirement: {requirement}"
            )));
        }
    }
    eprintln!("renderer target policy purity and evidence boundaries passed");
    Ok(())
}
