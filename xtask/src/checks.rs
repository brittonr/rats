//! Check registry and package-scoped check execution.

mod backend_neutral;
mod component_inspection;
mod consumer_test_kit;
mod docking;
mod editor_document_view;
mod format;
mod glyph;
mod host_effects;
mod host_portability;
mod native;
mod profiles;
mod prompt;
mod scan;
mod showcase_coverage;
mod spreadsheet;
mod table;
mod terminal_image;
mod text_selection;

use crate::hygiene;
use crate::output::{
    CheckFailure, CheckResult, EX_DATAERR, EX_USAGE, emit_receipt, report, run_process,
    run_process_captured, run_process_with_env,
};
use std::path::Path;

/// One named validation check.
#[derive(Debug, Clone, Copy)]
pub struct CheckSpec {
    /// Stable check name accepted by `cargo xtask check`.
    pub name: &'static str,
    /// Receipt scope used for the primary phase.
    pub scope: &'static str,
    /// One-line description for `cargo xtask list`.
    pub description: &'static str,
    /// Whether this check is implemented natively by xtask.
    pub ported: bool,
}

const fn spec(
    name: &'static str,
    scope: &'static str,
    description: &'static str,
    ported: bool,
) -> CheckSpec {
    CheckSpec {
        name,
        scope,
        description,
        ported,
    }
}

/// Every check name supported by the workspace, including `all`.
pub const CHECKS: &[CheckSpec] = &[
    spec(
        "metadata",
        "workspace",
        "resolve root workspace metadata",
        true,
    ),
    spec(
        "ratcore",
        "ratcore",
        "format and test the shared pure-logic crate",
        true,
    ),
    spec(
        "workbench",
        "workbench",
        "compare Workbench model receipts across every surface",
        true,
    ),
    spec(
        "readme-quickstart",
        "readme",
        "execute every README quickstart command",
        true,
    ),
    spec(
        "ratcore-publication",
        "ratcore",
        "verify package contents, API baseline, targets, and the owner decision",
        true,
    ),
    spec(
        "ratcore-format",
        "ratcore",
        "format-check only the shared pure-logic crate",
        true,
    ),
    spec(
        "runtime-contracts",
        "runtime-contracts",
        "require governance-free Ratzilla and Iced trees to build their declared targets",
        true,
    ),
    spec(
        "application-runtime",
        "application-runtime",
        "validate the typed application runtime boundaries",
        true,
    ),
    spec(
        "command-model",
        "command-model",
        "validate the Dioxus command-model boundaries",
        true,
    ),
    spec(
        "met-showcase",
        "met-showcase",
        "test the Meteorite showcase",
        true,
    ),
    spec(
        "mobile-android",
        "build",
        "build the Meteorite Android APK",
        true,
    ),
    spec(
        "mobile-iced-android",
        "build",
        "build the Iced Android APK",
        true,
    ),
    spec(
        "mobile-folio",
        "build",
        "build the Folio-identity Iced shell APK",
        true,
    ),
    spec(
        "rat-showcase",
        "rat-showcase",
        "check the Subwayrat showcase",
        true,
    ),
    spec(
        "starter",
        "starter",
        "test the Linux starter and PTY lifecycle",
        true,
    ),
    spec(
        "consumer-test-kit",
        "consumer-test-kit",
        "test the consumer test kit",
        true,
    ),
    spec(
        "performance-short",
        "evidence",
        "run release Linux performance samples",
        true,
    ),
    spec(
        "performance-extended",
        "evidence",
        "run exact-Chromium release samples",
        true,
    ),
    spec(
        "subwayrat-web",
        "subwayrat-web",
        "run wasm checks and browser smoke",
        true,
    ),
    spec(
        "meteorite-showcase-web",
        "runtime",
        "run production Meteorite browser interactions",
        true,
    ),
    spec(
        "meteorite-ratzilla-embedding",
        "runtime",
        "run the embedded Ratzilla host scenarios",
        true,
    ),
    spec(
        "browser-delivery",
        "browser-delivery",
        "verify release bundles and engine receipts",
        true,
    ),
    spec(
        "iced-showcase",
        "iced-showcase",
        "test Iced packages and run the native smoke",
        true,
    ),
    spec(
        "headless-components",
        "headless-components",
        "test shared components and adapters",
        true,
    ),
    spec(
        "headless-conformance",
        "headless-conformance",
        "verify canonical Core 10 scripts and checked family receipts",
        true,
    ),
    spec(
        "date-picker-model",
        "date-picker-model",
        "test shared date-picker behavior",
        true,
    ),
    spec(
        "mounted-tabs-policy",
        "mounted-tabs-policy",
        "validate mounted-tabs policy and receipts",
        true,
    ),
    spec(
        "mounted-tabs-runtime",
        "mounted-tabs-runtime",
        "rebuild mounted tabs runtime receipts",
        true,
    ),
    spec(
        "docking-identities",
        "docking-identities",
        "test docking identities and persistence",
        true,
    ),
    spec(
        "spreadsheet-addresses",
        "spreadsheet-addresses",
        "test typed spreadsheet coordinates",
        true,
    ),
    spec(
        "text-selection",
        "text-selection",
        "test text selection and adapters",
        true,
    ),
    spec(
        "prompt-completion",
        "prompt-completion",
        "test prompt sessions and adapters",
        true,
    ),
    spec(
        "host-portability",
        "host-portability",
        "validate host-portability policy and inventories",
        true,
    ),
    spec(
        "reusable-host-effects",
        "reusable-host-effects",
        "test reusable host-effect boundaries",
        true,
    ),
    spec(
        "backend-neutral-input",
        "backend-neutral-input",
        "test logical input and adapters",
        true,
    ),
    spec(
        "wasm-library-coverage",
        "wasm-library-coverage",
        "compile reusable component libraries for WASM",
        true,
    ),
    spec(
        "host-portability-matrix-policy",
        "host-portability-matrix-policy",
        "validate exact matrix policy and freshness",
        true,
    ),
    spec(
        "host-portability-matrix",
        "host-portability-matrix",
        "require every maintained cell to pass",
        true,
    ),
    spec(
        "browser-accessibility-runtime",
        "browser-accessibility-runtime",
        "capture mounted accessibility evidence",
        true,
    ),
    spec(
        "downstream-authority",
        "downstream-authority",
        "validate owner and authority boundaries",
        true,
    ),
    spec(
        "downstream-authority-compat",
        "downstream-authority-compat",
        "compile pinned Tile source evidence",
        true,
    ),
    spec(
        "terminal-image-boundary",
        "terminal-image-boundary",
        "validate terminal image admission and writers",
        true,
    ),
    spec(
        "terminal-glyph-boundary",
        "terminal-glyph-boundary",
        "validate Glyph Protocol frames and writers",
        true,
    ),
    spec(
        "terminal-integrity",
        "terminal-integrity",
        "run reference-oracle, Kitty, starter, and renderer PTY cases",
        true,
    ),
    spec(
        "arlan-vault-port-catalog",
        "arlan-vault-port-catalog",
        "validate the immutable Vault catalog",
        true,
    ),
    spec(
        "arlan-vault-batches",
        "arlan-vault-batches",
        "validate Vault semantic batches",
        true,
    ),
    spec(
        "arlan-vault-showcase",
        "arlan-vault-showcase",
        "validate all Vault fixtures and receipts",
        true,
    ),
    spec(
        "arlan-vault-runtime",
        "arlan-vault-runtime",
        "rebuild Vault runtime receipts",
        true,
    ),
    spec(
        "component-ir-pilot",
        "component-ir-pilot",
        "validate the component IR defer decision",
        true,
    ),
    spec(
        "application-persistence",
        "application-persistence",
        "validate native and browser storage boundaries",
        true,
    ),
    spec(
        "browser-persistence-runtime",
        "browser-persistence-runtime",
        "run browser persistence scenarios",
        true,
    ),
    spec(
        "browser-application-effects",
        "browser-application-effects",
        "run clipboard and file import/export scenarios",
        true,
    ),
    spec(
        "editor-document-view-evaluation",
        "editor-document-view-evaluation",
        "validate the editor/view defer decision",
        true,
    ),
    spec(
        "component-inspection-evaluation",
        "component-inspection-evaluation",
        "validate the inspector defer decision",
        true,
    ),
    spec(
        "accessibility-evals",
        "accessibility-evals",
        "execute the controlled-widget and decision rails",
        true,
    ),
    spec(
        "simulation-hooks",
        "simulation-hooks",
        "test deterministic hooks and compatibility",
        true,
    ),
    spec(
        "showcase-coverage",
        "showcase-coverage",
        "require component showcase coverage",
        true,
    ),
    spec(
        "hygiene",
        "workspace",
        "validate dependency direction and ambient effects",
        true,
    ),
    spec(
        "quality",
        "workspace",
        "run the Octet pre-commit quality gate",
        true,
    ),
    spec("all", "workspace", "run every included check", true),
];

/// Returns every supported check name.
#[must_use]
pub fn supported_names() -> Vec<&'static str> {
    CHECKS.iter().map(|check| check.name).collect()
}

/// Returns the supported checks as a comma-separated string.
#[must_use]
pub fn supported_names_csv() -> String {
    supported_names().join(", ")
}

/// Looks up a check by exact name.
#[must_use]
pub fn find(name: &str) -> Option<&'static CheckSpec> {
    CHECKS.iter().find(|check| check.name == name)
}

/// Runs one named check and returns its process exit code.
#[must_use]
pub fn run(root: &Path, name: &str) -> u8 {
    let Some(check) = find(name) else {
        eprintln!(
            "unsupported workspace check: requested profile={name}; supported checks: {}",
            supported_names_csv()
        );
        return EX_USAGE;
    };
    if name == "all" {
        return run_all(root);
    }
    if !check.ported {
        emit_receipt(
            check.name,
            check.scope,
            "cargo xtask check",
            "blocked",
            "check-not-ported-to-xtask",
            "docs/workspace-validation.md",
        );
        eprintln!(
            "check is not yet ported to xtask: profile={}; the original script remains authoritative",
            check.name
        );
        return EX_DATAERR;
    }
    match name {
        "metadata" => run_metadata(root),
        "runtime-contracts" => native::run_runtime_contracts(root),
        "application-runtime" => native::run_application_runtime(root),
        "command-model" => native::run_command_model(root),
        "terminal-integrity" => run_terminal_integrity(root),
        "ratcore-format" => run_ratcore_format(root),
        "ratcore" => run_ratcore(root),
        "workbench" => run_workbench(root),
        "readme-quickstart" => crate::readme::run(root),
        "ratcore-publication" => crate::publication::run(root),
        "downstream-authority" => run_downstream_authority(root),
        "simulation-hooks" => run_simulation_hooks(root),
        "mobile-android" => run_mobile_android(root),
        "mobile-iced-android" => run_mobile_iced_android(root),
        "mobile-folio" => run_mobile_folio(root),
        "browser-accessibility-runtime" => run_browser_accessibility_runtime(root),
        "host-portability-matrix-policy" => run_host_portability_matrix_policy(root),
        "host-portability-matrix" => run_host_portability_matrix(root),
        "terminal-glyph-boundary" => glyph::run(root),
        "terminal-image-boundary" => terminal_image::run(root),
        "consumer-test-kit" => consumer_test_kit::run(root),
        "text-selection" => text_selection::run(root),
        "docking-identities" => docking::run(root),
        "spreadsheet-addresses" => spreadsheet::run(root),
        "prompt-completion" => prompt::run(root),
        "host-portability" => host_portability::run(root),
        "showcase-coverage" => showcase_coverage::run(root),
        "component-inspection-evaluation" => component_inspection::run(root),
        "editor-document-view-evaluation" => editor_document_view::run(root),
        "hygiene" => hygiene::run(root, None, None),
        _ => profiles::run(root, name)
            .unwrap_or_else(|| unreachable!("ported check without a handler: {name}")),
    }
}

/// Profiles the documented `all` aggregate runs, in execution order.
const AGGREGATE: &[&str] = &[
    "metadata",
    "ratcore",
    "runtime-contracts",
    "application-runtime",
    "command-model",
    "met-showcase",
    "rat-showcase",
    "iced-showcase",
    "starter",
    "consumer-test-kit",
    "performance-short",
    "meteorite-showcase-web",
    "headless-components",
    "date-picker-model",
    "mounted-tabs-policy",
    "docking-identities",
    "spreadsheet-addresses",
    "text-selection",
    "prompt-completion",
    "host-portability",
    "reusable-host-effects",
    "backend-neutral-input",
    "wasm-library-coverage",
    "host-portability-matrix-policy",
    "downstream-authority",
    "terminal-image-boundary",
    "terminal-glyph-boundary",
    "terminal-integrity",
    "arlan-vault-port-catalog",
    "arlan-vault-batches",
    "arlan-vault-showcase",
    "component-ir-pilot",
    "editor-document-view-evaluation",
    "component-inspection-evaluation",
    "accessibility-evals",
    "showcase-coverage",
    "hygiene",
];

fn run_all(root: &Path) -> u8 {
    let mut failed = false;
    for name in AGGREGATE {
        let Some(check) = find(name) else {
            panic!("aggregate check is not registered: {name}");
        };
        if !check.ported {
            emit_receipt(
                check.name,
                check.scope,
                "cargo xtask check all",
                "blocked",
                "check-not-ported-to-xtask",
                "docs/workspace-validation.md",
            );
            failed = true;
            continue;
        }
        let code = run(root, check.name);
        if code != 0 {
            failed = true;
        }
    }
    if failed { 1 } else { 0 }
}

fn run_metadata(root: &Path) -> u8 {
    let command = "cargo metadata --locked --no-deps --format-version 1";
    if let Err(code) = preflight(
        root,
        "metadata",
        "workspace",
        command,
        &[Prerequisite::Command("cargo")],
    ) {
        return code;
    }
    let result = run_process_captured(
        "metadata",
        "workspace",
        root,
        "cargo",
        &["metadata", "--locked", "--no-deps", "--format-version", "1"],
    );
    report("metadata", "workspace", command, result)
}

fn run_terminal_integrity(root: &Path) -> u8 {
    let command = "bash tools/check-terminal-integrity.sh runtime";
    const REQUIREMENTS: &[Prerequisite] = &[
        Prerequisite::File("tools/check-terminal-integrity.sh"),
        Prerequisite::Command("bash"),
        Prerequisite::Command("cargo"),
        Prerequisite::Command("cmp"),
        Prerequisite::Command("awk"),
        Prerequisite::Command("rg"),
        Prerequisite::Command("sha256sum"),
        Prerequisite::Command("rustfmt"),
    ];
    if let Err(code) = preflight(root, "terminal-integrity", "runtime", command, REQUIREMENTS) {
        return code;
    }
    let result = run_process(
        "terminal-integrity",
        "runtime",
        root,
        "bash",
        &["tools/check-terminal-integrity.sh", "runtime"],
    );
    report("terminal-integrity", "runtime", command, result)
}

fn run_ratcore_format(root: &Path) -> u8 {
    let command = "cargo fmt --check -p ratcore";
    if let Err(code) = preflight(
        root,
        "ratcore-format",
        "ratcore",
        command,
        &[Prerequisite::Command("cargo")],
    ) {
        return code;
    }
    let result = run_process(
        "ratcore-format",
        "ratcore",
        root,
        "cargo",
        &["fmt", "--check", "-p", "ratcore"],
    );
    report("ratcore-format", "ratcore", command, result)
}

fn run_ratcore(root: &Path) -> u8 {
    if let Err(code) = preflight(
        root,
        "ratcore",
        "format",
        "cargo fmt --check -p ratcore",
        &[Prerequisite::Command("cargo")],
    ) {
        return code;
    }
    let format = run_process(
        "ratcore",
        "format",
        root,
        "cargo",
        &["fmt", "--check", "-p", "ratcore"],
    );
    let format_code = report("ratcore", "format", "cargo fmt --check -p ratcore", format);
    if format_code != 0 {
        return format_code;
    }
    let test = run_process(
        "ratcore",
        "tests",
        root,
        "cargo",
        &["test", "-p", "ratcore"],
    );
    report("ratcore", "tests", "cargo test -p ratcore", test)
}

fn run_workbench(root: &Path) -> u8 {
    if let Err(code) = preflight(
        root,
        "workbench",
        "model",
        "cargo test -p rats-workbench",
        &[Prerequisite::Command("cargo")],
    ) {
        return code;
    }
    const SURFACES: &[(&str, &str)] = &[
        ("model", "rats-workbench"),
        ("conformance", "rats-workbench-conformance"),
        ("subwayrat", "rat-workbench"),
        ("iced", "iced-workbench"),
        ("meteorite", "met-workbench"),
    ];
    for (scope, package) in SURFACES {
        let command = format!("cargo test -p {package}");
        let result = run_process("workbench", scope, root, "cargo", &["test", "-p", package]);
        let code = report("workbench", scope, &command, result);
        if code != 0 {
            return code;
        }
    }

    let wasm_command = "cargo check -p met-workbench --target wasm32-unknown-unknown";
    let result = run_process(
        "workbench",
        "met-workbench-wasm32",
        root,
        "cargo",
        &[
            "check",
            "-p",
            "met-workbench",
            "--target",
            "wasm32-unknown-unknown",
        ],
    );
    let code = report("workbench", "met-workbench-wasm32", wasm_command, result);
    if code != 0 {
        return code;
    }

    let evidence_command =
        "cargo xtask check workbench (validate docs/generated/workbench/runtime-status.tsv)";
    let code = report(
        "workbench",
        "surface-evidence",
        evidence_command,
        run_workbench_evidence(root),
    );
    if code != 0 {
        return code;
    }

    let android_prerequisite = ["ANDROID_NDK_HOME", "ANDROID_NDK_ROOT", "ANDROID_HOME"]
        .iter()
        .find_map(|name| std::env::var_os(name).map(|_| *name));
    let android_command = "cargo check --manifest-path mobile/iced-workbench-mobile/Cargo.toml --target aarch64-linux-android";
    match android_prerequisite {
        Some(_) => {
            let result = run_process(
                "workbench",
                "mobile-iced-android",
                root,
                "cargo",
                &[
                    "check",
                    "--manifest-path",
                    "mobile/iced-workbench-mobile/Cargo.toml",
                    "--target",
                    "aarch64-linux-android",
                ],
            );
            let code = report("workbench", "mobile-iced-android", android_command, result);
            if code != 0 {
                return code;
            }
        }
        None => emit_receipt(
            "workbench",
            "mobile-iced-android",
            android_command,
            "blocked",
            "ANDROID_NDK_HOME, ANDROID_NDK_ROOT, and ANDROID_HOME are unset; the Android shell and shared update path are covered by iced-workbench host tests only",
            "docs/workbench-demo.md",
        ),
    }

    emit_receipt(
        "workbench",
        "receipts",
        "cargo test -p rats-workbench -p rats-workbench-conformance -p rat-workbench -p iced-workbench -p met-workbench; cargo check -p met-workbench --target wasm32-unknown-unknown",
        "pass",
        "-",
        "docs/workbench-demo.md",
    );
    0
}

fn run_workbench_evidence(root: &Path) -> CheckResult {
    let path = rats_verify::workbench_evidence::RUNTIME_STATUS_PATH;
    let input = std::fs::read_to_string(root.join(path))
        .map_err(|error| CheckFailure::Failed(format!("cannot read {path}: {error}")))?;
    let report = rats_verify::workbench_evidence::validate_runtime_status(&input);
    if report.is_valid() {
        return Ok(());
    }
    Err(CheckFailure::Failed(report.summary()))
}

/// One prerequisite a ported check needs before it may run.
#[derive(Debug, Clone, Copy)]
pub(crate) enum Prerequisite {
    /// A command that must be executable on `PATH`.
    Command(&'static str),
    /// An environment variable that must be set and non-empty.
    Env(&'static str),
    /// A repository-relative directory that must exist.
    Dir(&'static str),
    /// A repository-relative file that must exist.
    File(&'static str),
}

/// Verifies every prerequisite, emitting one typed blocked receipt on the first miss.
pub(crate) fn preflight(
    root: &Path,
    profile: &str,
    scope: &str,
    command: &str,
    requirements: &[Prerequisite],
) -> Result<(), u8> {
    for requirement in requirements {
        match requirement {
            Prerequisite::Command(name) => {
                if !command_on_path(name) {
                    return Err(blocked_requirement(
                        profile,
                        scope,
                        command,
                        &format!("missing-prerequisite:command:{name}"),
                        &format!("required command is not executable on PATH: {name}"),
                    ));
                }
            }
            Prerequisite::Env(name) => {
                if std::env::var_os(name).is_none_or(|value| value.is_empty()) {
                    return Err(blocked_requirement(
                        profile,
                        scope,
                        command,
                        &format!("missing-prerequisite:env:{name}"),
                        &format!("required environment variable is unset or empty: {name}"),
                    ));
                }
            }
            Prerequisite::File(path) => {
                if !root.join(path).is_file() {
                    return Err(blocked_requirement(
                        profile,
                        scope,
                        command,
                        &format!("missing-prerequisite:file:{path}"),
                        &format!("required repository file is missing: {path}"),
                    ));
                }
            }
            Prerequisite::Dir(path) => {
                if !root.join(path).is_dir() {
                    return Err(blocked_requirement(
                        profile,
                        scope,
                        command,
                        &format!("missing-prerequisite:directory:{path}"),
                        &format!("required repository directory is missing: {path}"),
                    ));
                }
            }
        }
    }
    Ok(())
}

pub(crate) fn blocked_requirement(
    profile: &str,
    scope: &str,
    command: &str,
    code: &str,
    detail: &str,
) -> u8 {
    emit_receipt(
        profile,
        scope,
        command,
        "blocked",
        code,
        "docs/workspace-validation.md",
    );
    eprintln!("{profile}: blocked: {code}: {detail}");
    EX_DATAERR
}

pub(crate) fn command_on_path(program: &str) -> bool {
    if program.contains('/') || (cfg!(windows) && program.contains('\\')) {
        return is_executable_file(Path::new(program));
    }
    let Some(path) = std::env::var_os("PATH") else {
        return false;
    };
    std::env::split_paths(&path).any(|directory| {
        let candidate = directory.join(program);
        if is_executable_file(&candidate) {
            return true;
        }
        #[cfg(windows)]
        let found = candidate.with_extension("exe").is_file();
        #[cfg(not(windows))]
        let found = false;
        found
    })
}

fn is_executable_file(path: &Path) -> bool {
    let Ok(metadata) = std::fs::metadata(path) else {
        return false;
    };
    if !metadata.is_file() {
        return false;
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        metadata.permissions().mode() & 0o111 != 0
    }
    #[cfg(not(unix))]
    {
        true
    }
}

fn run_downstream_authority(root: &Path) -> u8 {
    crate::downstream::run(root)
}

fn run_simulation_hooks(root: &Path) -> u8 {
    const PROFILE: &str = "simulation-hooks";
    const BRIDGE_COMMAND: &str =
        "CHAOSCONTROL_SOURCE=<reviewed-checkout> bash tools/check-chaoscontrol-bridge.sh --check";
    const REQUIREMENTS: &[Prerequisite] = &[
        Prerequisite::Env("CHAOSCONTROL_SOURCE"),
        Prerequisite::File("tools/check-simulation-boundaries.sh"),
        Prerequisite::File("tools/check-chaoscontrol-bridge.sh"),
        Prerequisite::Command("bash"),
        Prerequisite::Command("cargo"),
        Prerequisite::Command("rustfmt"),
        Prerequisite::Command("jq"),
        Prerequisite::Command("rg"),
        Prerequisite::Command("git"),
        Prerequisite::Command("grep"),
        Prerequisite::Command("cmp"),
    ];
    if let Err(code) = preflight(
        root,
        PROFILE,
        "chaoscontrol-bridge",
        BRIDGE_COMMAND,
        REQUIREMENTS,
    ) {
        return code;
    }
    let format = run_process(
        PROFILE,
        "format",
        root,
        "cargo",
        &["fmt", "--check", "-p", "rats-sim"],
    );
    let code = report(PROFILE, "format", "cargo fmt --check -p rats-sim", format);
    if code != 0 {
        return code;
    }
    let tests = run_process(PROFILE, "tests", root, "cargo", &["test", "-p", "rats-sim"]);
    let code = report(PROFILE, "tests", "cargo test -p rats-sim", tests);
    if code != 0 {
        return code;
    }
    let evidence = run_process(
        PROFILE,
        "evidence",
        root,
        "cargo",
        &[
            "run",
            "-p",
            "rats-sim",
            "--example",
            "deterministic_simulation_evidence",
            "--",
            "--check",
        ],
    );
    let code = report(
        PROFILE,
        "evidence",
        "cargo run -p rats-sim --example deterministic_simulation_evidence -- --check",
        evidence,
    );
    if code != 0 {
        return code;
    }
    let boundary = run_process(
        PROFILE,
        "dependency-boundary",
        root,
        "bash",
        &["tools/check-simulation-boundaries.sh"],
    );
    let code = report(
        PROFILE,
        "dependency-boundary",
        "bash tools/check-simulation-boundaries.sh",
        boundary,
    );
    if code != 0 {
        return code;
    }
    let source = std::env::var("CHAOSCONTROL_SOURCE").unwrap_or_default();
    let bridge = run_process_with_env(
        PROFILE,
        "chaoscontrol-bridge",
        root,
        "bash",
        &["tools/check-chaoscontrol-bridge.sh", "--check"],
        &[("CHAOSCONTROL_SOURCE", source.as_str())],
    );
    report(PROFILE, "chaoscontrol-bridge", BRIDGE_COMMAND, bridge)
}

fn run_mobile_android(root: &Path) -> u8 {
    const REQUIREMENTS: &[Prerequisite] = &[
        Prerequisite::Env("ANDROID_HOME"),
        Prerequisite::Env("ANDROID_NDK_HOME"),
        Prerequisite::Env("JAVA_HOME"),
        Prerequisite::File("tools/build-mobile-android.sh"),
        Prerequisite::Command("bash"),
        Prerequisite::Command("dx"),
    ];
    run_mobile(
        root,
        "mobile-android",
        "tools/build-mobile-android.sh",
        &[],
        REQUIREMENTS,
    )
}

fn run_mobile_iced_android(root: &Path) -> u8 {
    const REQUIREMENTS: &[Prerequisite] = &[
        Prerequisite::Env("ANDROID_HOME"),
        Prerequisite::Env("ANDROID_NDK_HOME"),
        Prerequisite::Env("JAVA_HOME"),
        Prerequisite::File("tools/build-mobile-iced-android.sh"),
        Prerequisite::Command("bash"),
        Prerequisite::Command("cargo"),
    ];
    run_mobile(
        root,
        "mobile-iced-android",
        "tools/build-mobile-iced-android.sh",
        &[],
        REQUIREMENTS,
    )
}

fn run_mobile_folio(root: &Path) -> u8 {
    const REQUIREMENTS: &[Prerequisite] = &[
        Prerequisite::Env("ANDROID_HOME"),
        Prerequisite::Env("ANDROID_NDK_HOME"),
        Prerequisite::Env("JAVA_HOME"),
        Prerequisite::File("tools/build-mobile-folio-android.sh"),
        Prerequisite::Command("bash"),
        Prerequisite::Command("cargo"),
    ];
    run_mobile(
        root,
        "mobile-folio",
        "tools/build-mobile-folio-android.sh",
        &["--apk"],
        REQUIREMENTS,
    )
}

fn run_mobile(
    root: &Path,
    profile: &str,
    script: &str,
    extra_args: &[&str],
    requirements: &[Prerequisite],
) -> u8 {
    let mut args = vec![script];
    args.extend_from_slice(extra_args);
    let command = format!("bash {}", args.join(" "));
    if let Err(code) = preflight(root, profile, "build", &command, requirements) {
        return code;
    }
    report(
        profile,
        "build",
        &command,
        run_process(profile, "build", root, "bash", &args),
    )
}

fn run_browser_accessibility_runtime(root: &Path) -> u8 {
    const PROFILE: &str = "browser-accessibility-runtime";
    const RUNTIME_COMMAND: &str = "bash tools/check-browser-accessibility-runtime.sh";
    const PACKAGE_FILES: &[&str] = &[
        "meteorite/crates/met-widgets/src/browser_accessibility.rs",
        "meteorite/crates/met-widgets/src/mounted_knowledge_graph.rs",
        "meteorite/crates/met-widgets/examples/browser_accessibility_manifest.rs",
        "meteorite/crates/met-accessibility-runtime-fixture/src/main.rs",
    ];
    const HARNESS_FILES: &[&str] = &[
        "tools/browser-accessibility-harness/src/main.rs",
        "tools/browser-accessibility-harness/src/harness/core.rs",
        "tools/browser-accessibility-harness/src/harness/input.rs",
        "tools/browser-accessibility-harness/src/harness/validation.rs",
        "tools/browser-accessibility-harness/src/harness/capture.rs",
        "tools/browser-accessibility-harness/src/harness/normalization.rs",
        "tools/browser-accessibility-harness/src/harness/runtime.rs",
        "tools/browser-accessibility-harness/src/harness/self_test.rs",
    ];
    const REQUIREMENTS: &[Prerequisite] = &[
        Prerequisite::File("tools/check-browser-accessibility-runtime.sh"),
        Prerequisite::File("tools/check-browser-accessibility-boundaries.sh"),
        Prerequisite::File("tools/browser-accessibility-harness/Cargo.toml"),
        Prerequisite::File("meteorite/crates/met-accessibility-runtime-fixture/Cargo.toml"),
        Prerequisite::File("meteorite/crates/met-widgets/src/browser_accessibility.rs"),
        Prerequisite::File("meteorite/crates/met-widgets/src/mounted_knowledge_graph.rs"),
        Prerequisite::File(
            "meteorite/crates/met-widgets/examples/browser_accessibility_manifest.rs",
        ),
        Prerequisite::File("meteorite/crates/met-accessibility-runtime-fixture/src/main.rs"),
        Prerequisite::File("tools/browser-accessibility-harness/src/main.rs"),
        Prerequisite::File("tools/browser-accessibility-harness/src/harness/core.rs"),
        Prerequisite::File("tools/browser-accessibility-harness/src/harness/input.rs"),
        Prerequisite::File("tools/browser-accessibility-harness/src/harness/validation.rs"),
        Prerequisite::File("tools/browser-accessibility-harness/src/harness/capture.rs"),
        Prerequisite::File("tools/browser-accessibility-harness/src/harness/normalization.rs"),
        Prerequisite::File("tools/browser-accessibility-harness/src/harness/runtime.rs"),
        Prerequisite::File("tools/browser-accessibility-harness/src/harness/self_test.rs"),
        Prerequisite::Command("bash"),
        Prerequisite::Command("cargo"),
        Prerequisite::Command("rustfmt"),
        Prerequisite::Command("jq"),
        Prerequisite::Command("perl"),
        Prerequisite::Command("rg"),
        Prerequisite::Command("cmp"),
        Prerequisite::Command("dx"),
    ];
    if let Err(code) = preflight(root, PROFILE, PROFILE, RUNTIME_COMMAND, REQUIREMENTS) {
        return code;
    }
    let browser =
        std::env::var("METEORITE_ACCESSIBILITY_BROWSER").unwrap_or_else(|_| "chromium".to_string());
    if !command_on_path(&browser) {
        return blocked_requirement(
            PROFILE,
            "browser-runtime",
            RUNTIME_COMMAND,
            &format!("missing-prerequisite:command:{browser}"),
            &format!("pinned browser is not executable on PATH: {browser}"),
        );
    }
    let mut package_args = vec![
        "--edition",
        "2024",
        "--check",
        "--config-path",
        "meteorite/rustfmt.toml",
    ];
    package_args.extend_from_slice(PACKAGE_FILES);
    let package_format = run_process(PROFILE, "package-format", root, "rustfmt", &package_args);
    let code = report(
        PROFILE,
        "package-format",
        "rustfmt --edition 2024 --check <package files>",
        package_format,
    );
    if code != 0 {
        return code;
    }
    let mut harness_args = vec!["--edition", "2024", "--check"];
    harness_args.extend_from_slice(HARNESS_FILES);
    let harness_format = run_process(PROFILE, "harness-format", root, "rustfmt", &harness_args);
    let code = report(
        PROFILE,
        "harness-format",
        "rustfmt --edition 2024 --check <harness files>",
        harness_format,
    );
    if code != 0 {
        return code;
    }
    let ordinary = run_process(
        PROFILE,
        "ordinary-build",
        root,
        "cargo",
        &[
            "check",
            "-p",
            "ratcore",
            "-p",
            "met-widgets",
            "-p",
            "met-accessibility-runtime-fixture",
            "-p",
            "rat-widgets",
        ],
    );
    let code = report(
        PROFILE,
        "ordinary-build",
        "cargo check -p ratcore -p met-widgets -p met-accessibility-runtime-fixture -p rat-widgets",
        ordinary,
    );
    if code != 0 {
        return code;
    }
    for (scope, args) in [
        (
            "semantic-tests",
            &[
                "test",
                "-p",
                "ratcore",
                "attention_core::accessibility::tests",
            ][..],
        ),
        (
            "projection-tests",
            &["test", "-p", "met-widgets", "chrome::accessibility::tests"][..],
        ),
        (
            "mounted-knowledge-graph-tests",
            &["test", "-p", "met-widgets", "mounted_knowledge_graph"][..],
        ),
    ] {
        let result = run_process(PROFILE, scope, root, "cargo", args);
        let command = format!("cargo {}", args.join(" "));
        let code = report(PROFILE, scope, &command, result);
        if code != 0 {
            return code;
        }
    }
    let harness_clippy = run_process(
        PROFILE,
        "harness-clippy",
        root,
        "cargo",
        &[
            "clippy",
            "--manifest-path",
            "tools/browser-accessibility-harness/Cargo.toml",
            "--all-targets",
            "--",
            "-D",
            "warnings",
        ],
    );
    let code = report(
        PROFILE,
        "harness-clippy",
        "cargo clippy --manifest-path tools/browser-accessibility-harness/Cargo.toml --all-targets -- -D warnings",
        harness_clippy,
    );
    if code != 0 {
        return code;
    }
    let runtime = run_process_with_env(
        PROFILE,
        "runtime",
        root,
        "bash",
        &["tools/check-browser-accessibility-runtime.sh"],
        &[("METEORITE_ACCESSIBILITY_BROWSER", browser.as_str())],
    );
    let code = report(PROFILE, "runtime", RUNTIME_COMMAND, runtime);
    if code != 0 {
        return code;
    }
    let boundaries = run_process(
        PROFILE,
        "boundaries",
        root,
        "bash",
        &["tools/check-browser-accessibility-boundaries.sh"],
    );
    report(
        PROFILE,
        "boundaries",
        "bash tools/check-browser-accessibility-boundaries.sh",
        boundaries,
    )
}

fn run_host_portability_matrix_policy(root: &Path) -> u8 {
    const PROFILE: &str = "host-portability-matrix-policy";
    const COMMAND: &str = "bash tools/check-host-portability-matrix.sh policy";
    const REQUIREMENTS: &[Prerequisite] = &[
        Prerequisite::File("tools/check-host-portability-matrix.sh"),
        Prerequisite::Command("bash"),
        Prerequisite::Command("cargo"),
        Prerequisite::Command("git"),
        Prerequisite::Command("awk"),
        Prerequisite::Command("sort"),
        Prerequisite::Command("cmp"),
        Prerequisite::Command("rg"),
    ];
    if let Err(code) = preflight(root, PROFILE, "policy", COMMAND, REQUIREMENTS) {
        return code;
    }
    let policy = run_process(
        PROFILE,
        "policy",
        root,
        "bash",
        &["tools/check-host-portability-matrix.sh", "policy"],
    );
    report(PROFILE, "policy", COMMAND, policy)
}

fn run_host_portability_matrix(root: &Path) -> u8 {
    const PROFILE: &str = "host-portability-matrix";
    const COMMAND: &str = "bash tools/check-host-portability-matrix.sh gate";
    const REQUIREMENTS: &[Prerequisite] = &[
        Prerequisite::File("tools/check-host-portability-matrix.sh"),
        Prerequisite::Command("bash"),
        Prerequisite::Command("cargo"),
        Prerequisite::Command("git"),
        Prerequisite::Command("awk"),
        Prerequisite::Command("sort"),
        Prerequisite::Command("cmp"),
        Prerequisite::Command("rg"),
    ];
    if let Err(code) = preflight(root, PROFILE, "policy", COMMAND, REQUIREMENTS) {
        return code;
    }
    let code = run_host_portability_matrix_policy(root);
    if code != 0 {
        return code;
    }
    let gate = run_process(
        PROFILE,
        "aggregate",
        root,
        "bash",
        &["tools/check-host-portability-matrix.sh", "gate"],
    );
    report(PROFILE, "aggregate", COMMAND, gate)
}

#[cfg(test)]
mod tests {
    use super::{AGGREGATE, CHECKS};

    #[test]
    fn aggregate_names_are_registered_exactly_once() {
        for name in AGGREGATE {
            assert_eq!(
                CHECKS.iter().filter(|check| check.name == *name).count(),
                1,
                "aggregate check is missing or duplicated: {name}"
            );
        }
    }

    #[test]
    fn aggregate_keeps_device_profiles_out_and_a_browser_member_in() {
        assert!(
            AGGREGATE.contains(&"meteorite-showcase-web"),
            "the aggregate needs one representative browser member so a missing Chromium blocks `check all`"
        );
        for excluded in [
            "mobile-android",
            "mobile-iced-android",
            "mobile-folio",
            "browser-accessibility-runtime",
            "host-portability-matrix",
            "simulation-hooks",
        ] {
            assert!(
                !AGGREGATE.contains(&excluded),
                "aggregate must not run a device, browser, or private-source profile: {excluded}"
            );
        }
    }
}
