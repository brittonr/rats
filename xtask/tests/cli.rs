//! CLI contract tests for the xtask scaffold and hygiene rails.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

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
        ("consumer-test-kit", "missing-prerequisite:command:bash"),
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
        ("docking-identities", "missing-prerequisite:command:bash"),
        ("spreadsheet-addresses", "missing-prerequisite:command:bash"),
        ("text-selection", "missing-prerequisite:command:bash"),
        ("prompt-completion", "missing-prerequisite:command:bash"),
        ("host-portability", "missing-prerequisite:command:bash"),
        ("reusable-host-effects", "missing-prerequisite:command:bash"),
        ("backend-neutral-input", "missing-prerequisite:command:bash"),
        ("wasm-library-coverage", "missing-prerequisite:command:bash"),
        (
            "downstream-authority-compat",
            "missing-prerequisite:env:TILE_SOURCE",
        ),
        (
            "terminal-image-boundary",
            "missing-prerequisite:command:bash",
        ),
        (
            "terminal-glyph-boundary",
            "missing-prerequisite:command:bash",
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
            "missing-prerequisite:command:bash",
        ),
        (
            "component-inspection-evaluation",
            "missing-prerequisite:command:bash",
        ),
        ("accessibility-evals", "missing-prerequisite:command:bash"),
        ("showcase-coverage", "missing-prerequisite:command:bash"),
        ("quality", "missing-prerequisite:command:bash"),
    ] {
        let output = run_without_environment(&["check", profile]);
        let text = combined(&output);
        assert_eq!(output.status.code(), Some(65), "{text}");
        assert!(
            text.contains(&format!("profile={profile} ")),
            "receipt names another profile: {text}"
        );
        assert!(text.contains("result=blocked"), "{text}");
        assert!(
            text.contains(&format!("blocker={blocker}")),
            "missing typed blocker for {profile}: {text}"
        );
    }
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
    for name in ["receipts.tsv", "matrix.tsv"] {
        std::fs::copy(source.join(name), matrix_dir.join(name)).expect("checked view copies");
    }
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
            .any(|line| line.contains("pure-core") && line.contains("stale")),
        "the checked matrix view does not show a stale pure-core cell"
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
