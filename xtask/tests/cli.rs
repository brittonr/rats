//! CLI contract tests for the xtask scaffold and hygiene rails.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use rats_verify::hygiene::FORBIDDEN_RATCORE_GOVERNANCE_MODULES;

fn binary() -> &'static str {
    env!("CARGO_BIN_EXE_rats-xtask")
}

fn workspace_root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("xtask lives under the workspace root")
}

fn run(args: &[&str]) -> Output {
    Command::new(binary())
        .args(args)
        .env("RATS_ROOT", workspace_root())
        .current_dir(workspace_root())
        .output()
        .expect("xtask runs")
}

fn run_without_environment(args: &[&str]) -> Output {
    Command::new(binary())
        .args(args)
        .env_clear()
        .env("RATS_ROOT", workspace_root())
        .current_dir(workspace_root())
        .output()
        .expect("xtask runs")
}

fn run_in(root: &Path, args: &[&str]) -> Output {
    Command::new(binary())
        .args(args)
        .env("RATS_ROOT", root)
        .current_dir(root)
        .output()
        .expect("xtask runs")
}

fn combined(output: &Output) -> String {
    format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    )
}

#[test]
fn list_names_every_supported_check_and_command() {
    let output = run(&["list"]);
    assert!(output.status.success(), "{}", combined(&output));
    let text = String::from_utf8_lossy(&output.stdout);
    for expected in [
        "commands:",
        "checks:",
        "check",
        "hygiene",
        "matrix",
        "bless",
        "metadata",
        "ratcore",
        "host-portability-matrix-policy",
        "downstream-authority",
        "terminal-integrity",
        "hygiene",
        "all",
    ] {
        assert!(text.contains(expected), "missing {expected} in {text}");
    }
}

#[test]
fn unknown_check_exits_nonzero_lists_names_and_emits_no_receipt() {
    let output = run(&["check", "not-a-real-check"]);
    assert!(!output.status.success());
    assert_eq!(output.status.code(), Some(64));
    let text = combined(&output);
    assert!(text.contains("unsupported workspace check"), "{text}");
    assert!(
        text.contains("requested profile=not-a-real-check"),
        "{text}"
    );
    assert!(text.contains("supported checks:"), "{text}");
    assert!(text.contains("host-portability-matrix-policy"), "{text}");
    assert!(
        !String::from_utf8_lossy(&output.stdout).contains("validation receipt:"),
        "unknown checks must not emit a receipt"
    );
}

#[test]
fn mixed_known_and_unknown_check_runs_nothing() {
    let output = run(&["check", "metadata", "not-a-real-check"]);
    assert!(!output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        !stdout.contains("== metadata:") && !stdout.contains("validation receipt:"),
        "pre-validation must reject the batch before running anything: {stdout}"
    );
}

fn write_file(directory: &Path, name: &str, contents: &str) -> PathBuf {
    let path = directory.join(name);
    std::fs::write(&path, contents).expect("fixture writes");
    path
}

fn hygiene_fixture(
    directory: &Path,
    package: &str,
    dependency: &str,
    role: &str,
) -> (PathBuf, PathBuf) {
    let metadata = format!(
        r#"{{
  "packages": [
    {{"id": "pkg:{package}", "name": "{package}", "dependencies": [{{"name": "{dependency}"}}]}},
    {{"id": "pkg:{dependency}", "name": "{dependency}", "dependencies": []}}
  ],
  "workspace_members": ["pkg:{package}", "pkg:{dependency}"],
  "resolve": {{"nodes": [
    {{"id": "pkg:{package}", "deps": [{{"pkg": "pkg:{dependency}"}}]}},
    {{"id": "pkg:{dependency}", "deps": []}}
  ]}}
}}"#
    );
    let (maturity, publication) = match role {
        "application" => ("maintained", "non-publishable"),
        "evidence-fixture" => ("evidence-only", "non-publishable"),
        _ => ("preview", "not-approved"),
    };
    let inventory = format!(
        "package\trole\tmaturity\tpublication\ttarget\tdocumentation\n{package}\t{role}\t{maturity}\t{publication}\tportable\t-\n"
    );
    (
        write_file(directory, "metadata.json", &metadata),
        write_file(directory, "inventory.tsv", &inventory),
    )
}

fn assert_hygiene_probe(package: &str, dependency: &str, role: &str, expected_rule: &str) {
    let directory = std::env::temp_dir().join(format!(
        "rats-xtask-hygiene-{package}-{dependency}-{}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&directory);
    std::fs::create_dir_all(&directory).expect("fixture directory");
    let (metadata, inventory) = hygiene_fixture(&directory, package, dependency, role);
    let output = run(&[
        "hygiene",
        "--metadata-file",
        metadata.to_str().expect("utf-8 path"),
        "--inventory-file",
        inventory.to_str().expect("utf-8 path"),
    ]);
    let text = combined(&output);
    assert!(!output.status.success(), "{text}");
    assert!(text.contains(&format!("package '{package}'")), "{text}");
    assert!(text.contains(dependency), "{text}");
    assert!(text.contains(expected_rule), "{text}");
    assert!(text.contains("validation receipt:"), "{text}");
    let _ = std::fs::remove_dir_all(&directory);
}

#[test]
fn rats_verify_in_a_public_library_fails_with_package_and_rule() {
    assert_hygiene_probe(
        "rat-widgets",
        "rats-verify",
        "public-library",
        "public-library-tool-dependency",
    );
}

#[test]
fn ratatui_in_ratcore_fails_with_package_and_rule() {
    assert_hygiene_probe(
        "ratcore",
        "ratatui",
        "public-library",
        "ratcore-pure-dependencies",
    );
}

#[test]
fn iced_in_rats_verify_fails_with_package_and_rule() {
    assert_hygiene_probe(
        "rats-verify",
        "iced",
        "evidence-fixture",
        "rats-verify-renderer-dependency",
    );
}

#[test]
fn readding_a_moved_governance_module_fails_the_hygiene_rail() {
    let root = std::env::temp_dir().join(format!(
        "rats-xtask-governance-eviction-{}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join("ratcore/src")).expect("ratcore source directory");
    std::fs::create_dir_all(root.join("crates/rats-sim/src")).expect("simulation source directory");
    write_file(
        &root,
        "Cargo.toml",
        "[workspace]\nmembers = []\nresolver = \"2\"\n",
    );
    write_file(
        &root.join("crates/rats-sim/src"),
        "lib.rs",
        "//! Simulation contract.\n",
    );
    let (metadata, inventory) = hygiene_fixture(&root, "ratcore", "blake3", "public-library");
    let args = [
        "hygiene",
        "--metadata-file",
        metadata.to_str().expect("utf-8 path"),
        "--inventory-file",
        inventory.to_str().expect("utf-8 path"),
    ];
    write_file(
        &root.join("ratcore/src"),
        "lib.rs",
        "//! Kernel.\npub mod showcase_renderers;\npub mod showcase_fixtures {\n    pub use crate::catalog_core::*;\n}\npub mod arlan_vault {\n    pub use crate::vault_core::*;\n}\n",
    );
    let clean = combined(&run_in(&root, &args));
    assert!(
        !clean.contains("ratcore-governance-eviction"),
        "the clean kernel and retained runtime contracts must pass the governance rule: {clean}"
    );
    for module in FORBIDDEN_RATCORE_GOVERNANCE_MODULES {
        write_file(
            &root.join("ratcore/src"),
            "lib.rs",
            &format!("//! Kernel.\npub mod {module};\n"),
        );
        let output = run_in(&root, &args);
        let text = combined(&output);
        assert!(!output.status.success(), "{text}");
        assert!(text.contains("ratcore-governance-eviction"), "{text}");
        assert!(text.contains(module), "{text}");
        assert!(text.contains("ratcore/src/lib.rs:2"), "{text}");
    }
    let _ = std::fs::remove_dir_all(&root);
}

fn facade_fixture(
    directory: &Path,
    package: &str,
    source: &str,
    inventory_rows: &str,
) -> (PathBuf, PathBuf) {
    let package_root = directory.join("facade-packages").join(package);
    std::fs::create_dir_all(package_root.join("src")).expect("facade source directory");
    write_file(
        &package_root,
        "Cargo.toml",
        "[package]\nname = \"facade\"\n",
    );
    write_file(&package_root.join("src"), "lib.rs", source);
    let manifest = package_root.join("Cargo.toml");
    let metadata = format!(
        r#"{{
  "packages": [
    {{"id": "pkg:{package}", "name": "{package}", "manifest_path": "{}", "dependencies": [{{"name": "rat-widgets"}}]}},
    {{"id": "pkg:rat-widgets", "name": "rat-widgets", "dependencies": []}}
  ],
  "workspace_members": ["pkg:{package}", "pkg:rat-widgets"],
  "resolve": {{"nodes": [
    {{"id": "pkg:{package}", "deps": [{{"pkg": "pkg:rat-widgets"}}]}},
    {{"id": "pkg:rat-widgets", "deps": []}}
  ]}}
}}"#,
        manifest.display()
    );
    let inventory =
        format!("package\trole\tmaturity\tpublication\ttarget\tdocumentation\n{inventory_rows}");
    (
        write_file(directory, "metadata.json", &metadata),
        write_file(directory, "inventory.tsv", &inventory),
    )
}

#[test]
fn facade_defined_item_fails_naming_package_and_item() {
    let directory =
        std::env::temp_dir().join(format!("rats-xtask-facade-item-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&directory);
    std::fs::create_dir_all(&directory).expect("fixture directory");
    let (metadata, inventory) = facade_fixture(
        &directory,
        "subwayrat",
        "pub use rat_widgets;\npub struct App;\n",
        "subwayrat\tfacade\tpreview\tnot-approved\tlinux-terminal\t./docs/package-inventory.md\n\
         rat-widgets\tpublic-library\tpreview\tnot-approved\tlinux-terminal\t-\n\
         meteorite\tfacade\tpreview\tnot-approved\tbrowser-wasm\t-\n\
         rats-iced\tfacade\tpreview\tnot-approved\tlinux-x86_64\t-\n",
    );
    let output = run(&[
        "hygiene",
        "--metadata-file",
        metadata.to_str().expect("utf-8 path"),
        "--inventory-file",
        inventory.to_str().expect("utf-8 path"),
    ]);
    let text = combined(&output);
    assert!(!output.status.success(), "{text}");
    assert!(text.contains("facade 'subwayrat'"), "{text}");
    assert!(text.contains("pub struct App"), "{text}");
    assert!(text.contains("facade-content"), "{text}");
    let _ = std::fs::remove_dir_all(&directory);
}

#[test]
fn unlisted_reexport_only_package_fails_the_inventory_rail() {
    let directory =
        std::env::temp_dir().join(format!("rats-xtask-facade-unlisted-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&directory);
    std::fs::create_dir_all(&directory).expect("fixture directory");
    let (metadata, inventory) = facade_fixture(
        &directory,
        "new-facade",
        "pub use rat_widgets;\n",
        "rat-widgets\tpublic-library\tpreview\tnot-approved\tlinux-terminal\t-\n\
         subwayrat\tfacade\tpreview\tnot-approved\tlinux-terminal\t-\n\
         meteorite\tfacade\tpreview\tnot-approved\tbrowser-wasm\t-\n\
         rats-iced\tfacade\tpreview\tnot-approved\tlinux-x86_64\t-\n",
    );
    let output = run(&[
        "hygiene",
        "--metadata-file",
        metadata.to_str().expect("utf-8 path"),
        "--inventory-file",
        inventory.to_str().expect("utf-8 path"),
    ]);
    let text = combined(&output);
    assert!(!output.status.success(), "{text}");
    assert!(
        text.contains(
            "package 'new-facade' is re-export only but is missing from docs/package-inventory.tsv"
        ),
        "{text}"
    );
    assert!(text.contains("facade-membership"), "{text}");
    let _ = std::fs::remove_dir_all(&directory);
}

#[test]
fn ratatui_in_rats_sim_fails_with_package_and_rule() {
    assert_hygiene_probe("rats-sim", "ratatui", "public-library", "rats-sim-boundary");
}

#[test]
fn iced_in_rats_sim_fails_with_package_and_rule() {
    assert_hygiene_probe("rats-sim", "iced", "public-library", "rats-sim-boundary");
}

#[test]
fn renderer_in_the_workbench_model_fails_with_package_and_rule() {
    for renderer in ["ratatui", "dioxus"] {
        assert_hygiene_probe(
            "rats-workbench",
            renderer,
            "application",
            "workbench-model-dependency",
        );
    }
}

#[test]
fn readme_quickstart_missing_package_fails_with_command_and_status() {
    let root = std::env::temp_dir().join(format!("rats-readme-quickstart-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).expect("temp root");
    std::fs::write(
        root.join("Cargo.toml"),
        "[workspace]\nmembers = []\nresolver = \"2\"\n",
    )
    .expect("workspace manifest");
    std::fs::write(
        root.join("README.md"),
        "## Quickstart\n\n```bash\ncargo test --offline -p rats-package-that-does-not-exist\ncargo run -p rat-starter\n```\n",
    )
    .expect("README");
    let output = run_in(&root, &["check", "readme-quickstart"]);
    let text = combined(&output);
    assert_eq!(output.status.code(), Some(65), "{text}");
    assert!(
        text.contains("cargo test --offline -p rats-package-that-does-not-exist"),
        "{text}"
    );
    assert!(text.contains("status 101"), "{text}");
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn list_marks_every_newly_ported_check() {
    let output = run(&["list"]);
    assert!(output.status.success(), "{}", combined(&output));
    let text = String::from_utf8_lossy(&output.stdout);
    for name in [
        "downstream-authority",
        "simulation-hooks",
        "mobile-android",
        "mobile-iced-android",
        "mobile-folio",
        "browser-accessibility-runtime",
        "host-portability-matrix-policy",
        "host-portability-matrix",
        "terminal-integrity",
        "readme-quickstart",
        "workbench",
        "met-showcase",
        "rat-showcase",
        "starter",
        "consumer-test-kit",
        "performance-short",
        "performance-extended",
        "subwayrat-web",
        "meteorite-showcase-web",
        "meteorite-ratzilla-embedding",
        "browser-delivery",
        "iced-showcase",
        "headless-components",
        "headless-conformance",
        "date-picker-model",
        "mounted-tabs-policy",
        "mounted-tabs-runtime",
        "docking-identities",
        "spreadsheet-addresses",
        "text-selection",
        "prompt-completion",
        "host-portability",
        "reusable-host-effects",
        "backend-neutral-input",
        "wasm-library-coverage",
        "downstream-authority-compat",
        "terminal-image-boundary",
        "terminal-glyph-boundary",
        "arlan-vault-port-catalog",
        "arlan-vault-batches",
        "arlan-vault-showcase",
        "arlan-vault-runtime",
        "component-ir-pilot",
        "application-persistence",
        "browser-persistence-runtime",
        "browser-application-effects",
        "editor-document-view-evaluation",
        "component-inspection-evaluation",
        "accessibility-evals",
        "showcase-coverage",
        "quality",
    ] {
        let row = text
            .lines()
            .find(|line| {
                line.trim_start()
                    .split('\t')
                    .next()
                    .is_some_and(|value| value == name)
            })
            .unwrap_or_else(|| panic!("missing check row: {name}\n{text}"));
        assert!(row.contains("\tported\t"), "check is not ported: {row}");
    }
}

#[test]
fn list_covers_every_script_supported_check() {
    let script = std::fs::read_to_string(workspace_root().join("tools/check-workspace.sh"))
        .expect("check-workspace script is readable");
    let names = script
        .split("SUPPORTED_CHECKS=(")
        .nth(1)
        .and_then(|tail| tail.split(')').next())
        .expect("the script declares SUPPORTED_CHECKS")
        .split_whitespace();
    let output = run(&["list"]);
    assert!(output.status.success(), "{}", combined(&output));
    let text = String::from_utf8_lossy(&output.stdout);
    for name in names {
        assert!(
            text.lines().any(|line| {
                line.trim_start()
                    .split('\t')
                    .next()
                    .is_some_and(|value| value == name)
            }),
            "cargo xtask list omits a script profile: {name}"
        );
    }
}

#[test]
fn script_wrapper_delegates_every_ported_expansion_profile() {
    let script = std::fs::read_to_string(workspace_root().join("tools/check-workspace.sh"))
        .expect("check-workspace script is readable");
    for name in [
        "met-showcase",
        "rat-showcase",
        "starter",
        "consumer-test-kit",
        "performance-short",
        "performance-extended",
        "subwayrat-web",
        "meteorite-showcase-web",
        "meteorite-ratzilla-embedding",
        "browser-delivery",
        "iced-showcase",
        "headless-components",
        "headless-conformance",
        "date-picker-model",
        "mounted-tabs-policy",
        "mounted-tabs-runtime",
        "docking-identities",
        "spreadsheet-addresses",
        "text-selection",
        "prompt-completion",
        "host-portability",
        "reusable-host-effects",
        "backend-neutral-input",
        "wasm-library-coverage",
        "downstream-authority-compat",
        "terminal-image-boundary",
        "terminal-glyph-boundary",
        "arlan-vault-port-catalog",
        "arlan-vault-batches",
        "arlan-vault-showcase",
        "arlan-vault-runtime",
        "component-ir-pilot",
        "application-persistence",
        "browser-persistence-runtime",
        "browser-application-effects",
        "editor-document-view-evaluation",
        "component-inspection-evaluation",
        "accessibility-evals",
        "showcase-coverage",
        "quality",
    ] {
        assert!(
            script.contains(&format!("run_xtask_profile {name}")),
            "script wrapper does not delegate a ported profile: {name}"
        );
    }
}

#[test]
fn ported_checks_emit_typed_blocked_receipts_without_prerequisites() {
    for (profile, blocker) in [
        ("metadata", "missing-prerequisite:command:cargo"),
        ("ratcore", "missing-prerequisite:command:cargo"),
        ("ratcore-format", "missing-prerequisite:command:cargo"),
        ("workbench", "missing-prerequisite:command:cargo"),
        ("runtime-contracts", "missing-prerequisite:command:cargo"),
        ("application-runtime", "missing-prerequisite:command:cargo"),
        ("command-model", "missing-prerequisite:command:cargo"),
        ("readme-quickstart", "missing-prerequisite:command:bash"),
        ("ratcore-publication", "missing-prerequisite:command:cargo"),
        ("hygiene", "missing-prerequisite:command:cargo"),
        ("downstream-authority", "missing-prerequisite:command:cargo"),
        (
            "simulation-hooks",
            "missing-prerequisite:env:CHAOSCONTROL_SOURCE",
        ),
        ("mobile-android", "missing-prerequisite:env:ANDROID_HOME"),
        (
            "mobile-iced-android",
            "missing-prerequisite:env:ANDROID_HOME",
        ),
        ("mobile-folio", "missing-prerequisite:env:ANDROID_HOME"),
        (
            "browser-accessibility-runtime",
            "missing-prerequisite:command:bash",
        ),
        (
            "host-portability-matrix-policy",
            "missing-prerequisite:command:bash",
        ),
        (
            "host-portability-matrix",
            "missing-prerequisite:command:bash",
        ),
        ("terminal-integrity", "missing-prerequisite:command:bash"),
        ("met-showcase", "missing-prerequisite:command:cargo"),
        ("rat-showcase", "missing-prerequisite:command:cargo"),
        ("starter", "missing-prerequisite:command:bash"),
        ("consumer-test-kit", "missing-prerequisite:command:cargo"),
        ("performance-short", "missing-prerequisite:command:bash"),
        ("performance-extended", "missing-prerequisite:command:bash"),
        ("subwayrat-web", "missing-prerequisite:command:bash"),
        (
            "meteorite-showcase-web",
            "missing-prerequisite:command:bash",
        ),
        (
            "meteorite-ratzilla-embedding",
            "missing-prerequisite:command:bash",
        ),
        ("browser-delivery", "missing-prerequisite:command:bash"),
        ("iced-showcase", "missing-prerequisite:command:bash"),
        ("headless-components", "missing-prerequisite:command:bash"),
        ("headless-conformance", "missing-prerequisite:command:bash"),
        ("date-picker-model", "missing-prerequisite:command:bash"),
        ("mounted-tabs-policy", "missing-prerequisite:command:bash"),
        ("mounted-tabs-runtime", "missing-prerequisite:command:bash"),
        ("docking-identities", "missing-prerequisite:command:cargo"),
        (
            "spreadsheet-addresses",
            "missing-prerequisite:command:cargo",
        ),
        ("text-selection", "missing-prerequisite:command:cargo"),
        ("prompt-completion", "missing-prerequisite:command:cargo"),
        ("host-portability", "missing-prerequisite:command:cargo"),
        ("reusable-host-effects", "missing-prerequisite:command:bash"),
        ("backend-neutral-input", "missing-prerequisite:command:bash"),
        ("wasm-library-coverage", "missing-prerequisite:command:bash"),
        (
            "downstream-authority-compat",
            "missing-prerequisite:env:TILE_SOURCE",
        ),
        (
            "terminal-image-boundary",
            "missing-prerequisite:command:cargo",
        ),
        (
            "terminal-glyph-boundary",
            "missing-prerequisite:command:cargo",
        ),
        (
            "arlan-vault-port-catalog",
            "missing-prerequisite:command:bash",
        ),
        ("arlan-vault-batches", "missing-prerequisite:command:bash"),
        ("arlan-vault-showcase", "missing-prerequisite:command:bash"),
        ("arlan-vault-runtime", "missing-prerequisite:command:bash"),
        ("component-ir-pilot", "missing-prerequisite:command:bash"),
        (
            "application-persistence",
            "missing-prerequisite:command:bash",
        ),
        (
            "browser-persistence-runtime",
            "missing-prerequisite:command:bash",
        ),
        (
            "browser-application-effects",
            "missing-prerequisite:command:bash",
        ),
        (
            "editor-document-view-evaluation",
            "missing-prerequisite:command:rustfmt",
        ),
        (
            "component-inspection-evaluation",
            "missing-prerequisite:command:rustfmt",
        ),
        ("accessibility-evals", "missing-prerequisite:command:bash"),
        ("quality", "missing-prerequisite:command:bash"),
    ] {
        let output = run_without_environment(&["check", profile]);
        let text = combined(&output);
        assert_eq!(output.status.code(), Some(65), "{text}");
        let receipt_profile = match profile {
            // The publication rail has always emitted the `pure-core` receipt
            // name; the check registry keeps the historical script label.
            "ratcore-publication" => "pure-core",
            other => other,
        };
        assert!(
            text.contains(&format!("profile={receipt_profile} ")),
            "receipt names another profile: {text}"
        );
        assert!(text.contains("result=blocked"), "{text}");
        assert!(
            text.contains(&format!("blocker={blocker}")),
            "missing typed blocker for {profile}: {text}"
        );
    }
}

const SHOWCASE_METEORITE_ROOTS: &[&str] = &[
    "meteorite/crates/met-widgets/src",
    "meteorite/crates/met-overlay/src",
    "meteorite/crates/met-table/src",
    "meteorite/crates/met-tree/src",
    "meteorite/crates/met-datepicker/src",
    "meteorite/crates/met-markdown/src",
    "meteorite/crates/met-command-palette/src",
    "meteorite/crates/met-leaderkey/src",
    "meteorite/crates/met-layout/src",
];

const SHOWCASE_RAT_COMPONENTS: &[&str] = &[
    "ConfirmDialog",
    "InputDialog",
    "Loader",
    "Notification",
    "NotificationStackWidget",
    "ProgressBar",
    "ScrollableList",
    "SelectList",
    "Slider",
    "TabBar",
    "TextInput",
    "TreeView",
    "GridSelect",
    "DataTable",
    "Strip",
    "Tree",
    "Editor",
    "Outline",
    "Agenda",
    "CalendarGrid",
    "TimeInput",
    "RepeaterInput",
    "DiffView",
    "FuzzyFinder",
    "BacklinksPanel",
    "NodeGraphWidget",
    "LeaderMenu",
    "CaptureOverlay",
    "StreamingOutput",
];

const SHOWCASE_ICED_MODULES: &[&str] = &[
    "date_picker",
    "dialog",
    "listbox",
    "menu",
    "tabs",
    "time_input",
    "tree",
];

fn showcase_fixture(directory: &Path) {
    std::fs::create_dir_all(directory).expect("fixture root");
    write_file(directory, "Cargo.toml", "[workspace]\nmembers = []\n");
    for root in SHOWCASE_METEORITE_ROOTS {
        std::fs::create_dir_all(directory.join(root)).expect("meteorite fixture root");
    }
    let showcase = directory.join("meteorite/crates/met-showcase/src");
    std::fs::create_dir_all(&showcase).expect("meteorite showcase fixture");
    let subwayrat = directory.join("subwayrat/crates/rat-showcase/src");
    std::fs::create_dir_all(&subwayrat).expect("subwayrat showcase fixture");
    let gallery = directory.join("iced/crates/iced-showcase/src");
    std::fs::create_dir_all(&gallery).expect("iced showcase fixture");

    write_file(
        &directory.join("meteorite/crates/met-widgets/src"),
        "covered.rs",
        "#[component]\npub fn Covered() {}\n",
    );
    write_file(&showcase, "lib.rs", "pub fn demo() { Covered(); }\n");
    write_file(
        &subwayrat,
        "lib.rs",
        &format!(
            "pub fn demo() {{ {} }}\n",
            SHOWCASE_RAT_COMPONENTS.join(" ")
        ),
    );
    let iced = SHOWCASE_ICED_MODULES
        .iter()
        .map(|module| format!("\"{module}\","))
        .collect::<Vec<_>>()
        .join("\n");
    write_file(&gallery, "gallery.rs", &iced);
}

#[test]
fn showcase_coverage_runs_without_any_external_command() {
    let output = run_without_environment(&["check", "showcase-coverage"]);
    let text = combined(&output);
    assert!(output.status.success(), "{text}");
    assert!(
        text.contains("profile=showcase-coverage scope=workspace"),
        "{text}"
    );
    assert!(text.contains("result=pass"), "{text}");
}

#[test]
fn showcase_coverage_reports_a_planted_component_on_each_front_end() {
    let directory = std::env::temp_dir().join(format!(
        "rats-xtask-showcase-coverage-{}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&directory);
    showcase_fixture(&directory);

    let output = run_in(&directory, &["check", "showcase-coverage"]);
    assert!(output.status.success(), "{}", combined(&output));

    write_file(
        &directory.join("meteorite/crates/met-widgets/src"),
        "uncovered.rs",
        "#[component]\npub fn UncoveredShowcaseProbe() {}\n",
    );
    let output = run_in(&directory, &["check", "showcase-coverage"]);
    let text = combined(&output);
    assert_eq!(output.status.code(), Some(1), "{text}");
    assert!(
        text.contains("missing meteorite example: UncoveredShowcaseProbe"),
        "{text}"
    );
    assert!(
        text.contains("blocker='1 missing showcase examples'"),
        "{text}"
    );
    std::fs::remove_file(directory.join("meteorite/crates/met-widgets/src/uncovered.rs"))
        .expect("probe removal");

    let subwayrat = directory.join("subwayrat/crates/rat-showcase/src");
    let without_slider = SHOWCASE_RAT_COMPONENTS
        .iter()
        .filter(|name| **name != "Slider")
        .copied()
        .collect::<Vec<_>>()
        .join(" ");
    write_file(
        &subwayrat,
        "lib.rs",
        &format!("pub fn demo() {{ {without_slider} }}\n"),
    );
    let output = run_in(&directory, &["check", "showcase-coverage"]);
    let text = combined(&output);
    assert_eq!(output.status.code(), Some(1), "{text}");
    assert!(text.contains("missing subwayrat example: Slider"), "{text}");

    write_file(
        &subwayrat,
        "lib.rs",
        &format!(
            "pub fn demo() {{ {} }}\n",
            SHOWCASE_RAT_COMPONENTS.join(" ")
        ),
    );
    let gallery = directory.join("iced/crates/iced-showcase/src");
    let without_tabs = SHOWCASE_ICED_MODULES
        .iter()
        .filter(|module| **module != "tabs")
        .map(|module| format!("\"{module}\","))
        .collect::<Vec<_>>()
        .join("\n");
    write_file(&gallery, "gallery.rs", &without_tabs);
    let output = run_in(&directory, &["check", "showcase-coverage"]);
    let text = combined(&output);
    assert_eq!(output.status.code(), Some(1), "{text}");
    assert!(text.contains("missing iced example: tabs"), "{text}");

    let _ = std::fs::remove_dir_all(&directory);
}

#[cfg(unix)]
#[test]
fn missing_chromium_blocks_the_showcase_web_check_with_a_typed_receipt() {
    use std::os::unix::fs::symlink;

    let directory =
        std::env::temp_dir().join(format!("rats-xtask-chromium-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&directory);
    std::fs::create_dir_all(&directory).expect("fixture directory");
    let executable = std::env::current_exe().expect("test binary path");
    for command in [
        "bash", "cargo", "rustc", "rustfmt", "dx", "git", "jq", "rg", "awk", "sort", "cmp",
    ] {
        symlink(&executable, directory.join(command)).expect("fixture command");
    }
    let output = Command::new(binary())
        .args(["check", "meteorite-showcase-web"])
        .env("RATS_ROOT", workspace_root())
        .env("PATH", &directory)
        .current_dir(workspace_root())
        .output()
        .expect("xtask runs");
    let text = combined(&output);
    assert_eq!(output.status.code(), Some(65), "{text}");
    assert!(
        text.contains("profile=meteorite-showcase-web"),
        "receipt names another profile: {text}"
    );
    assert!(text.contains("result=blocked"), "{text}");
    assert!(
        text.contains("blocker=missing-prerequisite:command:chromium"),
        "missing Chromium blocker: {text}"
    );
    let _ = std::fs::remove_dir_all(&directory);
}

#[cfg(unix)]
#[test]
fn aggregate_without_chromium_reports_the_showcase_web_blocked_receipt() {
    use std::os::unix::fs::symlink;

    let directory = std::env::temp_dir().join(format!(
        "rats-xtask-aggregate-chromium-{}",
        std::process::id()
    ));
    let root =
        std::env::temp_dir().join(format!("rats-xtask-aggregate-root-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&directory);
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&directory).expect("fixture directory");
    std::fs::create_dir_all(&root).expect("fixture root");
    std::fs::write(
        root.join("Cargo.toml"),
        "[workspace]\nmembers = []\nresolver = \"2\"\n",
    )
    .expect("fixture workspace manifest");
    let executable = std::env::current_exe().expect("test binary path");
    for command in [
        "bash",
        "cargo",
        "rustc",
        "rustfmt",
        "dx",
        "git",
        "jq",
        "rg",
        "awk",
        "sort",
        "cmp",
        "sha256sum",
        "find",
        "sed",
        "mktemp",
        "grep",
        "tr",
        "wc",
        "cut",
        "head",
        "tail",
    ] {
        symlink(&executable, directory.join(command)).expect("fixture command");
    }
    let output = Command::new(binary())
        .args(["check", "all"])
        .env("RATS_ROOT", &root)
        .env("PATH", &directory)
        .current_dir(&root)
        .output()
        .expect("xtask runs");
    let text = combined(&output);
    assert_eq!(output.status.code(), Some(1), "{text}");
    assert!(
        text.contains("profile=meteorite-showcase-web "),
        "aggregate did not run the browser member: {text}"
    );
    assert!(
        text.contains("validation receipt: profile=meteorite-showcase-web ")
            && text.contains("result=blocked"),
        "browser member did not emit a blocked receipt: {text}"
    );
    assert!(
        text.contains("blocker=missing-prerequisite:command:chromium"),
        "missing Chromium blocker absent from the aggregate: {text}"
    );
    let _ = std::fs::remove_dir_all(&directory);
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn bless_snapshot_leaves_receipts_and_stale_matrix_views_unchanged() {
    let root =
        std::env::temp_dir().join(format!("rats-xtask-bless-receipts-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let matrix_dir = root.join("docs/generated/host-portability-matrix");
    std::fs::create_dir_all(&matrix_dir).expect("matrix directory");
    std::fs::write(
        root.join("Cargo.toml"),
        "[workspace]\nmembers = []\nresolver = \"2\"\n",
    )
    .expect("workspace manifest");
    let source = workspace_root().join("docs/generated/host-portability-matrix");
    std::fs::copy(source.join("receipts.tsv"), matrix_dir.join("receipts.tsv"))
        .expect("checked receipts copy");
    let mut matrix_seed =
        std::fs::read_to_string(source.join("matrix.tsv")).expect("checked matrix is readable");
    if !matrix_seed
        .lines()
        .any(|line| line.contains("native-terminal") && line.contains("stale"))
    {
        matrix_seed.push_str(
            "rats.host-portability-matrix.v1\tnative-terminal\tx86_64-unknown-linux-gnu\tstale\tcompile,native-host-test,native-runtime-smoke\tsource-hash-changed\n",
        );
    }
    std::fs::write(matrix_dir.join("matrix.tsv"), matrix_seed).expect("stale matrix seed");
    let receipts_before =
        std::fs::read(matrix_dir.join("receipts.tsv")).expect("receipts are readable");
    let matrix_before = std::fs::read(matrix_dir.join("matrix.tsv")).expect("matrix is readable");

    let output = Command::new(binary())
        .args(["bless", "snapshot"])
        .env("RATS_ROOT", &root)
        .env("RATS_HOST_TARGET", "x86_64-unknown-linux-gnu")
        .current_dir(&root)
        .output()
        .expect("xtask runs");
    let text = combined(&output);
    assert!(output.status.success(), "{text}");
    assert_eq!(
        std::fs::read(matrix_dir.join("receipts.tsv")).expect("receipts are readable"),
        receipts_before,
        "bless wrote host-portability receipts"
    );
    assert_eq!(
        std::fs::read(matrix_dir.join("matrix.tsv")).expect("matrix is readable"),
        matrix_before,
        "bless wrote the matrix view"
    );
    let matrix = String::from_utf8_lossy(&matrix_before);
    assert!(
        matrix
            .lines()
            .any(|line| line.contains("native-terminal") && line.contains("stale")),
        "the checked matrix view does not show a stale native-terminal cell"
    );
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn xtask_sources_never_invoke_workspace_wide_test_fmt_or_clippy() {
    fn sources(directory: &Path, files: &mut Vec<PathBuf>) {
        for entry in std::fs::read_dir(directory).expect("xtask source directory") {
            let path = entry.expect("source entry").path();
            if path.is_dir() {
                sources(&path, files);
            } else if path.extension().is_some_and(|extension| extension == "rs") {
                files.push(path);
            }
        }
    }
    let mut files = Vec::new();
    sources(&workspace_root().join("xtask/src"), &mut files);
    assert!(!files.is_empty(), "no xtask sources found");
    for file in files {
        let text = std::fs::read_to_string(&file).expect("xtask source is readable");
        assert!(
            !text.contains("--workspace"),
            "{} invokes a workspace-wide command",
            file.display()
        );
        for line in text.lines() {
            if line.contains("fmt --check") || line.contains("\"fmt\", \"--check\"") {
                assert!(
                    line.contains("-p ")
                        || line.contains("\"-p\"")
                        || line.contains("--manifest-path"),
                    "{} formats the whole workspace: {line}",
                    file.display()
                );
            }
        }
    }
}

#[test]
fn downstream_authority_parity_record_matches_the_retired_script_evidence() {
    let record = std::fs::read_to_string(
        workspace_root().join("docs/generated/downstream-authority/script-parity.txt"),
    )
    .expect("parity record is readable");
    for expected in [
        "clean_script=pass",
        "clean_xtask=pass",
        "planted_probe_script=fail:",
        "planted_probe_xtask=fail:",
        "claim=script-deleted-in-the-recording-commit",
    ] {
        assert!(
            record
                .lines()
                .any(|line| line == expected || line.starts_with(expected)),
            "parity record is missing {expected}"
        );
    }
    let recorded = record
        .lines()
        .find_map(|line| line.strip_prefix("clean_contract_receipt_sha256="))
        .expect("parity record names the contract receipt digest");
    let output = Command::new("sha256sum")
        .arg("docs/generated/downstream-authority/contract-receipt.txt")
        .current_dir(workspace_root())
        .output()
        .expect("sha256sum runs");
    assert!(output.status.success());
    let digest = String::from_utf8_lossy(&output.stdout);
    assert_eq!(
        digest.split_whitespace().next(),
        Some(recorded),
        "parity record digest drift"
    );
    assert!(
        !workspace_root()
            .join("tools/check-downstream-authority.sh")
            .exists(),
        "the retired downstream-authority script still exists"
    );
}

fn xtask_sources() -> String {
    fn collect(directory: &Path, text: &mut String) {
        for entry in std::fs::read_dir(directory).expect("xtask source directory") {
            let path = entry.expect("source entry").path();
            if path.is_dir() {
                collect(&path, text);
            } else if path.extension().is_some_and(|extension| extension == "rs") {
                text.push_str(&std::fs::read_to_string(&path).expect("xtask source is readable"));
                text.push('\n');
            }
        }
    }
    let mut text = String::new();
    collect(&workspace_root().join("xtask/src"), &mut text);
    collect(&workspace_root().join("xtask/tests"), &mut text);
    text
}

fn parity_manifest_rows() -> Vec<(String, String, String, String)> {
    let manifest =
        std::fs::read_to_string(workspace_root().join("docs/generated/check-parity/manifest.tsv"))
            .expect("parity manifest is readable");
    manifest
        .lines()
        .filter(|line| !line.trim().is_empty() && !line.starts_with('#'))
        .map(|line| {
            let fields = line.split('\t').collect::<Vec<_>>();
            assert_eq!(fields.len(), 4, "malformed manifest row: {line}");
            (
                fields[0].to_string(),
                fields[1].to_string(),
                fields[2].to_string(),
                fields[3].to_string(),
            )
        })
        .collect()
}

const PARITY_RECORD: &str = "docs/generated/check-parity/receipts.tsv";
const PARITY_COLUMNS: &[&str] = &[
    "check",
    "authority",
    "script",
    "clean_command",
    "clean_exit",
    "clean_result",
    "clean_receipts",
    "clean_reason",
    "negative_probe",
    "negative_exit",
    "negative_result",
    "negative_receipts",
    "negative_missing_prerequisite",
    "retired_script_clean_receipts",
    "retired_script_negative_receipts",
    "claim",
];

#[derive(Debug, Clone)]
struct ParityRecord {
    check: String,
    authority: String,
    script: String,
    clean_command: String,
    clean_exit: String,
    clean_result: String,
    clean_receipts: String,
    clean_reason: String,
    negative_probe: String,
    negative_exit: String,
    negative_result: String,
    negative_receipts: String,
    negative_missing_prerequisite: String,
    retired_script_clean_receipts: String,
    retired_script_negative_receipts: String,
    claim: String,
}

fn parity_record_token(check: &str) -> String {
    format!("record:{PARITY_RECORD}#{check}")
}

fn parity_records() -> BTreeMap<String, ParityRecord> {
    let text = std::fs::read_to_string(workspace_root().join(PARITY_RECORD))
        .expect("parity receipts are readable");
    let mut lines = text
        .lines()
        .filter(|line| !line.trim().is_empty() && !line.starts_with('#'));
    let header = lines.next().expect("parity receipts have a header");
    assert_eq!(
        header.split('\t').collect::<Vec<_>>(),
        PARITY_COLUMNS,
        "parity receipt columns drifted"
    );
    let mut records = BTreeMap::new();
    for line in lines {
        let fields = line.split('\t').collect::<Vec<_>>();
        assert_eq!(
            fields.len(),
            PARITY_COLUMNS.len(),
            "malformed parity receipt row: {line}"
        );
        let record = ParityRecord {
            check: fields[0].to_string(),
            authority: fields[1].to_string(),
            script: fields[2].to_string(),
            clean_command: fields[3].to_string(),
            clean_exit: fields[4].to_string(),
            clean_result: fields[5].to_string(),
            clean_receipts: fields[6].to_string(),
            clean_reason: fields[7].to_string(),
            negative_probe: fields[8].to_string(),
            negative_exit: fields[9].to_string(),
            negative_result: fields[10].to_string(),
            negative_receipts: fields[11].to_string(),
            negative_missing_prerequisite: fields[12].to_string(),
            retired_script_clean_receipts: fields[13].to_string(),
            retired_script_negative_receipts: fields[14].to_string(),
            claim: fields[15].to_string(),
        };
        assert!(
            records.insert(record.check.clone(), record).is_none(),
            "duplicate parity record"
        );
    }
    records
}

fn receipt_lines(text: &str) -> Vec<&str> {
    if text == "-" {
        Vec::new()
    } else {
        text.split("||").collect()
    }
}

fn assert_validation_receipts(check: &str, column: &str, receipts: &str) {
    for line in receipt_lines(receipts) {
        assert!(
            line.starts_with("validation receipt: "),
            "parity {check} {column} is not a validation receipt: {line}"
        );
        assert!(
            line.contains("profile=") && line.contains("docs="),
            "parity {check} {column} omits profile or docs: {line}"
        );
    }
}

fn assert_parity_result(
    check: &str,
    column: &str,
    result: &str,
    exit: &str,
    receipts: &str,
    missing: &str,
) {
    let lines = receipt_lines(receipts);
    match result {
        "pass" => {
            assert_eq!(exit, "0", "parity {check} {column} pass exit drift");
            assert!(
                !lines.is_empty(),
                "parity {check} {column} pass has no receipt"
            );
            assert_validation_receipts(check, column, receipts);
            for line in &lines {
                assert!(
                    line.contains("result=pass"),
                    "parity {check} {column} pass names another result: {line}"
                );
            }
        }
        "pass_with_blocked_scope" => {
            assert_eq!(exit, "0", "parity {check} {column} exit drift");
            assert_validation_receipts(check, column, receipts);
            assert!(
                lines.iter().any(|line| line.contains("result=pass")),
                "parity {check} {column} has no passing scope"
            );
            for line in &lines {
                assert!(
                    line.contains("result=pass") || line.contains("result=blocked"),
                    "parity {check} {column} pass_with_blocked_scope has another result: {line}"
                );
            }
        }
        "fail" => {
            assert_ne!(exit, "0", "parity {check} {column} fail exit drift");
            assert_ne!(exit, "-", "parity {check} {column} fail has no exit");
            assert_validation_receipts(check, column, receipts);
            assert!(
                lines.iter().any(|line| line.contains("result=fail")),
                "parity {check} {column} fail has no failing receipt"
            );
            assert_ne!(missing, "-", "parity {check} {column} fail has no reason");
        }
        "blocked" => {
            assert_eq!(exit, "65", "parity {check} {column} blocked exit drift");
            assert_validation_receipts(check, column, receipts);
            assert!(
                missing.starts_with("missing-prerequisite:"),
                "parity {check} {column} blocked has no typed prerequisite: {missing}"
            );
            assert!(
                lines.iter().any(|line| line.contains("result=blocked")
                    && line
                        .contains(&format!("blocker={missing}").replace("blocker='", "blocker="))),
                "parity {check} {column} blocked receipt does not name {missing}"
            );
        }
        "script-owned" => {
            assert_eq!(exit, "-", "parity {check} {column} script-owned exit drift");
            assert_eq!(
                receipts, "-",
                "parity {check} {column} script-owned has receipts"
            );
            assert!(
                matches!(column, "negative"),
                "only the negative column may be script-owned"
            );
        }
        "unverified" => {
            assert_eq!(exit, "-", "parity {check} {column} unverified exit drift");
            assert_eq!(
                receipts, "-",
                "parity {check} {column} unverified has receipts"
            );
            assert_ne!(
                missing, "-",
                "parity {check} {column} unverified has no reason"
            );
        }
        other => panic!("parity {check} {column} has an unknown result: {other}"),
    }
}

fn validate_parity_record(check: &str, record: &ParityRecord) {
    assert_eq!(record.check, check, "parity record names another check");
    assert_eq!(
        record.clean_command,
        format!("cargo xtask check {check}"),
        "parity {check} clean command drift"
    );
    assert!(!record.claim.is_empty(), "parity {check} has no claim");
    assert_parity_result(
        check,
        "clean",
        &record.clean_result,
        &record.clean_exit,
        &record.clean_receipts,
        &record.clean_reason,
    );
    assert_parity_result(
        check,
        "negative",
        &record.negative_result,
        &record.negative_exit,
        &record.negative_receipts,
        &record.negative_missing_prerequisite,
    );
    if record.authority == "native" {
        assert!(
            !matches!(
                record.negative_result.as_str(),
                "script-owned" | "unverified"
            ),
            "native check {check} needs a native negative receipt"
        );
    }
    if record.negative_result == "script-owned" {
        assert!(
            matches!(record.authority.as_str(), "script" | "external"),
            "parity {check} script-owned negative is not script-authoritative"
        );
        for path in record.script.split('+') {
            assert!(
                workspace_root().join(path).is_file(),
                "parity {check} names a missing script: {path}"
            );
        }
    }
    if record.authority == "script" || record.authority == "external" {
        for path in record.script.split('+') {
            assert!(
                workspace_root().join(path).is_file(),
                "parity {check} names a missing script: {path}"
            );
        }
    }
    if record.retired_script_clean_receipts != "-" {
        assert!(
            record.claim.contains("retired"),
            "parity {check} has retired-script evidence without a retirement claim"
        );
        assert!(
            !workspace_root().join(&record.script).exists(),
            "retired script still exists for {check}"
        );
    }
}

#[test]
fn check_parity_manifest_names_every_check_with_clean_and_negative_evidence() {
    let output = run(&["list"]);
    assert!(output.status.success(), "{}", combined(&output));
    let listing = String::from_utf8_lossy(&output.stdout).into_owned();
    let mut checks = listing
        .lines()
        .skip_while(|line| *line != "checks:")
        .skip(1)
        .filter(|line| !line.trim().is_empty())
        .map(|line| {
            line.trim_start()
                .split('\t')
                .next()
                .expect("check name")
                .to_string()
        })
        .collect::<Vec<_>>();
    checks.sort();

    let rows = parity_manifest_rows();
    let mut recorded = rows.iter().map(|row| row.0.clone()).collect::<Vec<_>>();
    recorded.sort();
    assert_eq!(
        recorded, checks,
        "the parity manifest must name every check exactly once"
    );

    let records = parity_records();
    let mut recorded_checks = records.keys().cloned().collect::<Vec<_>>();
    recorded_checks.sort();
    assert_eq!(
        recorded_checks, checks,
        "the parity ledger must name every check exactly once"
    );
    for (check, kind, clean, negative) in &rows {
        assert!(
            matches!(
                kind.as_str(),
                "native" | "delegated" | "external" | "aggregate"
            ),
            "manifest {check} has an unknown kind: {kind}"
        );
        let expected = parity_record_token(check);
        assert_eq!(clean, &expected, "manifest {check} clean evidence");
        assert_eq!(negative, &expected, "manifest {check} negative evidence");
        let record = records
            .get(check)
            .unwrap_or_else(|| panic!("manifest {check} has no parity record"));
        validate_parity_record(check, record);
        for (column, evidence) in [("clean", clean), ("negative", negative)] {
            assert!(
                !evidence.is_empty(),
                "manifest {check} has no {column} evidence"
            );
        }
        match kind.as_str() {
            "delegated" => {
                assert!(
                    record.authority == "script",
                    "delegated check {check} must be script-authoritative"
                );
            }
            "native" => {
                assert!(
                    record.authority == "native",
                    "native check {check} must be natively owned"
                );
            }
            "external" => {
                assert!(
                    record.authority == "external",
                    "external check {check} must name an external authority"
                );
            }
            "aggregate" => {
                assert!(
                    record.authority == "aggregate",
                    "aggregate check {check} must be aggregate"
                );
            }
            _ => unreachable!("kind was validated above"),
        }
    }
}

#[test]
fn closeout_receipt_names_remaining_split_tasks() {
    let record =
        std::fs::read_to_string(workspace_root().join("docs/generated/check-parity/closeout.txt"))
            .expect("closeout receipt is readable");
    for expected in [
        "schema=rats-xtask-check-parity-v2",
        "parity_records=60",
        "parity_result_pass=25",
        "parity_result_pass_with_blocked_scope=2",
        "parity_result_fail=3",
        "parity_result_blocked=17",
        "parity_result_unverified=13",
        "parity_manifest_test=check_parity_manifest_names_every_check_with_clean_and_negative_evidence",
        "parity_receipt_test=check_parity_manifest_names_every_check_with_clean_and_negative_evidence",
        "focused_tests_result=pass",
        "hygiene_result=pass",
        "aggregate_without_chromium_exit=1",
        "aggregate_without_chromium_browser_receipt=profile=meteorite-showcase-web result=blocked blocker=missing-prerequisite:command:chromium",
        "retired_script=tools/check-terminal-glyph-boundary.sh",
        "native_replacement=cargo xtask check terminal-glyph-boundary",
        "retired_script=tools/check-docking-identities.sh",
        "native_replacement=cargo xtask check docking-identities",
        "retired_script=tools/check-spreadsheet-addresses.sh",
        "native_replacement=cargo xtask check spreadsheet-addresses",
        "retired_script=tools/check-prompt-completion.sh",
        "native_replacement=cargo xtask check prompt-completion",
        "retired_script=tools/check-terminal-image-boundary.sh",
        "native_replacement=cargo xtask check terminal-image-boundary",
        "retired_script=tools/check-text-selection.sh",
        "native_replacement=cargo xtask check text-selection",
        "retired_script=tools/check-consumer-test-kit.sh",
        "native_replacement=cargo xtask check consumer-test-kit",
        "completed=check_parity.manifest",
        "completed=rats_xtask.check_parity",
        "completed=rats_xtask.check_parity.scenario",
        "unverified=all",
        "remaining=ratcore_kernel_boundary.governance_eviction",
        "remaining=ratcore_kernel_boundary.governance_eviction.scenario",
        "remaining=phase5.modified_deltas",
        "remaining=phase5.closeout_verification",
    ] {
        assert!(
            record.lines().any(|line| line == expected),
            "closeout receipt is missing {expected}"
        );
    }
    let aggregate = std::fs::read_to_string(workspace_root().join("xtask/src/checks.rs"))
        .expect("check registry is readable");
    let aggregate = aggregate
        .split("const AGGREGATE: &[&str] = &[")
        .nth(1)
        .and_then(|tail| tail.split("];").next())
        .expect("the aggregate constant is declared");
    assert!(
        aggregate.contains("\"meteorite-showcase-web\""),
        "the closeout receipt claims a browser aggregate member that is not registered"
    );
    let sources = xtask_sources();
    for test in [
        "aggregate_without_chromium_reports_the_showcase_web_blocked_receipt",
        "check_parity_manifest_names_every_check_with_clean_and_negative_evidence",
    ] {
        assert!(
            sources.contains(&format!("fn {test}(")),
            "closeout receipt names a missing verification test: {test}"
        );
    }
}
