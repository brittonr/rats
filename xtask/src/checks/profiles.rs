//! Native implementations for the remaining workspace validation profiles.
//!
//! Each profile preserves the command sequence documented in
//! `tools/check-workspace.sh`. The shell script keeps the labels and delegates
//! to `cargo xtask check <profile>` from the matching devshell; xtask itself
//! only runs commands that are already available in that environment. Missing
//! external tools produce a typed `blocked` receipt before any phase runs.

use super::{Prerequisite, blocked_requirement, command_on_path, preflight};
use crate::output::{report, run_process, run_process_with_env};
use std::path::{Path, PathBuf};

/// Dispatches one ported profile, returning `None` for profiles handled by
/// `checks.rs` itself.
pub(crate) fn run(root: &Path, name: &str) -> Option<u8> {
    let code = match name {
        "met-showcase" => run_met_showcase(root),
        "rat-showcase" => run_rat_showcase(root),
        "starter" => run_starter(root),
        "consumer-test-kit" => run_consumer_test_kit(root),
        "performance-short" => run_performance_short(root),
        "performance-extended" => run_performance_extended(root),
        "subwayrat-web" => run_subwayrat_web(root),
        "meteorite-showcase-web" => run_meteorite_showcase_web(root),
        "meteorite-ratzilla-embedding" => run_meteorite_ratzilla_embedding(root),
        "browser-delivery" => run_browser_delivery(root),
        "iced-showcase" => run_iced_showcase(root),
        "headless-components" => run_headless_components(root),
        "headless-conformance" => run_headless_conformance(root),
        "date-picker-model" => run_date_picker_model(root),
        "mounted-tabs-policy" => run_mounted_tabs_policy(root),
        "mounted-tabs-runtime" => run_mounted_tabs_runtime(root),
        "docking-identities" => run_docking_identities(root),
        "spreadsheet-addresses" => run_spreadsheet_addresses(root),
        "text-selection" => run_text_selection(root),
        "prompt-completion" => run_prompt_completion(root),
        "host-portability" => run_host_portability(root),
        "reusable-host-effects" => run_reusable_host_effects(root),
        "backend-neutral-input" => run_backend_neutral_input(root),
        "wasm-library-coverage" => run_wasm_library_coverage(root),
        "downstream-authority-compat" => run_downstream_authority_compat(root),
        "terminal-image-boundary" => run_terminal_image_boundary(root),
        "terminal-glyph-boundary" => run_terminal_glyph_boundary(root),
        "arlan-vault-port-catalog" => run_arlan_vault_port_catalog(root),
        "arlan-vault-batches" => run_arlan_vault_batches(root),
        "arlan-vault-showcase" => run_arlan_vault_showcase(root),
        "arlan-vault-runtime" => run_arlan_vault_runtime(root),
        "component-ir-pilot" => run_component_ir_pilot(root),
        "application-persistence" => run_application_persistence(root),
        "browser-persistence-runtime" => run_browser_persistence_runtime(root),
        "browser-application-effects" => run_browser_application_effects(root),
        "editor-document-view-evaluation" => run_editor_document_view_evaluation(root),
        "component-inspection-evaluation" => run_component_inspection_evaluation(root),
        "accessibility-evals" => run_accessibility_evals(root),
        "showcase-coverage" => run_showcase_coverage(root),
        "quality" => run_quality(root),
        _ => return None,
    };
    Some(code)
}

fn target_root(root: &Path) -> PathBuf {
    root.join("target/workspace-validation/no-rustc-wrapper")
}

fn cargo(root: &Path, profile: &str, scope: &str, args: &[&str]) -> u8 {
    let command = format!("cargo {}", args.join(" "));
    report(
        profile,
        scope,
        &command,
        run_process(profile, scope, root, "cargo", args),
    )
}

fn cargo_env(root: &Path, profile: &str, scope: &str, args: &[&str], envs: &[(&str, &str)]) -> u8 {
    let command = format!("cargo {}", args.join(" "));
    report(
        profile,
        scope,
        &command,
        run_process_with_env(profile, scope, root, "cargo", args, envs),
    )
}

fn rustfmt(root: &Path, profile: &str, scope: &str, args: &[&str]) -> u8 {
    let command = format!("rustfmt {}", args.join(" "));
    report(
        profile,
        scope,
        &command,
        run_process(profile, scope, root, "rustfmt", args),
    )
}

fn rustc(root: &Path, profile: &str, scope: &str, args: &[&str]) -> u8 {
    let command = format!("rustc {}", args.join(" "));
    report(
        profile,
        scope,
        &command,
        run_process(profile, scope, root, "rustc", args),
    )
}

fn bash(root: &Path, profile: &str, scope: &str, args: &[&str]) -> u8 {
    let command = format!("bash {}", args.join(" "));
    report(
        profile,
        scope,
        &command,
        run_process(profile, scope, root, "bash", args),
    )
}

fn bash_env(root: &Path, profile: &str, scope: &str, args: &[&str], envs: &[(&str, &str)]) -> u8 {
    let command = format!("bash {}", args.join(" "));
    report(
        profile,
        scope,
        &command,
        run_process_with_env(profile, scope, root, "bash", args, envs),
    )
}

fn missing_artifact(profile: &str, scope: &str, command: &str, path: &Path) -> u8 {
    let blocker = format!("missing-artifact:{}", path.display());
    crate::output::emit_receipt(
        profile,
        scope,
        command,
        "fail",
        &blocker,
        "docs/workspace-validation.md",
    );
    eprintln!(
        "{profile}: {scope}: expected artifact is missing: {}",
        path.display()
    );
    crate::output::EX_DATAERR
}

fn blocked_browser(profile: &str, scope: &str, command: &str, browser: &str) -> u8 {
    blocked_requirement(
        profile,
        scope,
        command,
        &format!("missing-prerequisite:command:{browser}"),
        &format!("required browser is not executable on PATH: {browser}"),
    )
}

/// Resolves a browser command from an environment override, defaulting to
/// Chromium. Returns `Err` after emitting the typed blocked receipt.
fn require_browser(
    profile: &str,
    scope: &str,
    command: &str,
    variable: Option<&str>,
    fallback: &str,
) -> Result<String, u8> {
    let browser = variable
        .and_then(|name| std::env::var(name).ok())
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| fallback.to_string());
    if command_on_path(&browser) {
        Ok(browser)
    } else {
        Err(blocked_browser(profile, scope, command, &browser))
    }
}

macro_rules! next {
    ($code:expr) => {{
        let code = $code;
        if code != 0 {
            return code;
        }
    }};
}

fn run_met_showcase(root: &Path) -> u8 {
    const PROFILE: &str = "met-showcase";
    const REQUIREMENTS: &[Prerequisite] = &[
        Prerequisite::Command("cargo"),
        Prerequisite::File("meteorite/crates/met-showcase/Cargo.toml"),
    ];
    if let Err(code) = preflight(
        root,
        PROFILE,
        PROFILE,
        "cargo test -p met-showcase",
        REQUIREMENTS,
    ) {
        return code;
    }
    cargo(root, PROFILE, "tests", &["test", "-p", "met-showcase"])
}

fn run_rat_showcase(root: &Path) -> u8 {
    const PROFILE: &str = "rat-showcase";
    const REQUIREMENTS: &[Prerequisite] = &[
        Prerequisite::Command("cargo"),
        Prerequisite::File("subwayrat/crates/rat-showcase/Cargo.toml"),
    ];
    if let Err(code) = preflight(
        root,
        PROFILE,
        PROFILE,
        "cargo check -p rat-showcase",
        REQUIREMENTS,
    ) {
        return code;
    }
    cargo(root, PROFILE, "check", &["check", "-p", "rat-showcase"])
}

fn run_starter(root: &Path) -> u8 {
    const PROFILE: &str = "starter";
    const REQUIREMENTS: &[Prerequisite] = &[
        Prerequisite::Command("bash"),
        Prerequisite::Command("cargo"),
        Prerequisite::Command("rustfmt"),
        Prerequisite::Command("jq"),
        Prerequisite::Command("rg"),
        Prerequisite::Command("awk"),
        Prerequisite::Command("cmp"),
        Prerequisite::Command("sed"),
        Prerequisite::Command("mktemp"),
        Prerequisite::File("tools/check-linux-terminal-starter.sh"),
    ];
    if let Err(code) = preflight(
        root,
        PROFILE,
        "format",
        "cargo fmt --check -p rat-starter",
        REQUIREMENTS,
    ) {
        return code;
    }
    let target = target_root(root);
    let target_text = target.to_string_lossy().into_owned();
    let env = [("CARGO_TARGET_DIR", target_text.as_str())];
    next!(cargo_env(
        root,
        PROFILE,
        "format",
        &["fmt", "--check", "-p", "rat-starter"],
        &env,
    ));
    next!(cargo_env(
        root,
        PROFILE,
        "tests",
        &["test", "-p", "rat-starter", "--all-targets"],
        &env,
    ));
    next!(cargo_env(
        root,
        PROFILE,
        "clippy",
        &[
            "clippy",
            "-p",
            "rat-starter",
            "--all-targets",
            "--no-deps",
            "--",
            "-D",
            "warnings",
        ],
        &env,
    ));
    next!(bash(
        root,
        PROFILE,
        "policy",
        &["tools/check-linux-terminal-starter.sh", "policy"]
    ));
    next!(cargo_env(
        root,
        PROFILE,
        "binary",
        &["build", "-p", "rat-starter", "--bin", "rat-starter"],
        &env,
    ));
    let binary = target_root(root).join("debug/rat-starter");
    let binary = binary.to_string_lossy().into_owned();
    bash(
        root,
        PROFILE,
        "runtime",
        &["tools/check-linux-terminal-starter.sh", "runtime", &binary],
    )
}

fn run_consumer_test_kit(root: &Path) -> u8 {
    const PROFILE: &str = "consumer-test-kit";
    const REQUIREMENTS: &[Prerequisite] = &[
        Prerequisite::Command("bash"),
        Prerequisite::Command("cargo"),
        Prerequisite::Command("rustfmt"),
        Prerequisite::Command("jq"),
        Prerequisite::Command("rg"),
        Prerequisite::File("tools/check-consumer-test-kit.sh"),
    ];
    if let Err(code) = preflight(
        root,
        PROFILE,
        "format",
        "cargo fmt --check -p rat-test-kit -p rat-starter -p rat-showcase",
        REQUIREMENTS,
    ) {
        return code;
    }
    next!(cargo(
        root,
        PROFILE,
        "format",
        &[
            "fmt",
            "--check",
            "-p",
            "rat-test-kit",
            "-p",
            "rat-starter",
            "-p",
            "rat-showcase",
        ]
    ));
    next!(rustfmt(
        root,
        PROFILE,
        "meteorite-format",
        &[
            "--edition",
            "2024",
            "--check",
            "meteorite/crates/met-widgets/tests/test_kit_snapshot.rs",
        ]
    ));
    next!(cargo(
        root,
        PROFILE,
        "subwayrat-tests",
        &[
            "test",
            "-p",
            "rat-test-kit",
            "-p",
            "rat-starter",
            "-p",
            "rat-showcase",
        ]
    ));
    next!(cargo(
        root,
        PROFILE,
        "meteorite-projection",
        &["test", "-p", "met-widgets", "--test", "test_kit_snapshot"]
    ));
    next!(cargo(
        root,
        PROFILE,
        "clippy",
        &[
            "clippy",
            "-p",
            "rat-test-kit",
            "--all-targets",
            "--no-deps",
            "--",
            "-D",
            "warnings",
        ]
    ));
    bash(
        root,
        PROFILE,
        "boundaries",
        &["tools/check-consumer-test-kit.sh"],
    )
}

fn performance_target(root: &Path) -> PathBuf {
    target_root(root).join("performance-evidence")
}

fn run_performance_short(root: &Path) -> u8 {
    const PROFILE: &str = "performance-short";
    const REQUIREMENTS: &[Prerequisite] = &[
        Prerequisite::Command("bash"),
        Prerequisite::Command("cargo"),
        Prerequisite::Command("rustfmt"),
        Prerequisite::Command("jq"),
        Prerequisite::Command("rg"),
        Prerequisite::Command("git"),
        Prerequisite::File("tools/check-performance-evidence.sh"),
        Prerequisite::File("tools/subwayrat-web-browser-smoke.rs"),
    ];
    if let Err(code) = preflight(
        root,
        PROFILE,
        "format",
        "cargo fmt --check -p rat-performance-evidence",
        REQUIREMENTS,
    ) {
        return code;
    }
    next!(cargo(
        root,
        PROFILE,
        "format",
        &["fmt", "--check", "-p", "rat-performance-evidence"]
    ));
    next!(rustfmt(
        root,
        PROFILE,
        "smoke-format",
        &[
            "--edition",
            "2024",
            "--check",
            "tools/subwayrat-web-browser-smoke.rs",
        ]
    ));
    next!(cargo(
        root,
        PROFILE,
        "clippy",
        &[
            "clippy",
            "-p",
            "rat-performance-evidence",
            "--all-targets",
            "--no-deps",
            "--",
            "-D",
            "warnings",
        ]
    ));
    let target = performance_target(root);
    let target = target.to_string_lossy().into_owned();
    bash_env(
        root,
        PROFILE,
        "evidence",
        &["tools/check-performance-evidence.sh", "native"],
        &[("CARGO_TARGET_DIR", target.as_str())],
    )
}

fn run_performance_extended(root: &Path) -> u8 {
    const PROFILE: &str = "performance-extended";
    const REQUIREMENTS: &[Prerequisite] = &[
        Prerequisite::Command("bash"),
        Prerequisite::Command("cargo"),
        Prerequisite::Command("rustfmt"),
        Prerequisite::Command("jq"),
        Prerequisite::Command("rg"),
        Prerequisite::Command("git"),
        Prerequisite::Command("trunk"),
        Prerequisite::Command("chromium"),
        Prerequisite::File("tools/check-performance-evidence.sh"),
    ];
    if let Err(code) = preflight(
        root,
        PROFILE,
        "evidence",
        "CARGO_TARGET_DIR=<target>/performance-evidence bash tools/check-performance-evidence.sh browser",
        REQUIREMENTS,
    ) {
        return code;
    }
    let target = performance_target(root);
    let target = target.to_string_lossy().into_owned();
    bash_env(
        root,
        PROFILE,
        "evidence",
        &["tools/check-performance-evidence.sh", "browser"],
        &[("CARGO_TARGET_DIR", target.as_str())],
    )
}

fn env_override(name: &str) -> Option<String> {
    std::env::var(name).ok().filter(|value| !value.is_empty())
}

fn run_subwayrat_web(root: &Path) -> u8 {
    const PROFILE: &str = "subwayrat-web";
    const REQUIREMENTS: &[Prerequisite] = &[
        Prerequisite::Command("bash"),
        Prerequisite::Command("cargo"),
        Prerequisite::Command("rustc"),
        Prerequisite::Command("jq"),
        Prerequisite::Command("rg"),
        Prerequisite::Command("awk"),
        Prerequisite::Command("cmp"),
        Prerequisite::Command("sha256sum"),
        Prerequisite::Command("find"),
        Prerequisite::Command("sort"),
        Prerequisite::Command("cut"),
        Prerequisite::Command("head"),
        Prerequisite::Command("tail"),
        Prerequisite::Command("tr"),
        Prerequisite::Command("wc"),
        Prerequisite::File("tools/check-ratzilla-knowledge-workflow.sh"),
        Prerequisite::File("tools/check-ratzilla-browser-input-evidence.sh"),
        Prerequisite::File("tools/subwayrat-web-browser-smoke.rs"),
        Prerequisite::File("subwayrat/crates/rat-ratzilla/Trunk.toml"),
    ];
    const SCENARIOS: &[&str] = &[
        "enter",
        "escape",
        "pointer",
        "fixture-dialog",
        "fixture-chrome",
        "fixture-knowledge",
        "fixture-theme",
        "geometry-resize",
        "wheel",
        "drag",
        "drag-cancel",
        "focus",
        "meta",
        "touch-unavailable",
        "composition",
        "repeat",
        "remount",
        "lifecycle",
    ];
    let bundler = env_override("SUBWAYRAT_WEB_BUNDLER").unwrap_or_else(|| "trunk".to_string());
    let browser = env_override("SUBWAYRAT_WEB_BROWSER").unwrap_or_else(|| "chromium".to_string());
    if let Err(code) = preflight(
        root,
        PROFILE,
        "wasm-typecheck",
        "cargo check --target wasm32-unknown-unknown -p ratcore -p rat-canvas -p rat-widgets -p rat-ratzilla",
        REQUIREMENTS,
    ) {
        return code;
    }
    if !command_on_path(&bundler) {
        return blocked_requirement(
            PROFILE,
            "browser-bundle",
            "trunk build --config Trunk.toml",
            &format!("missing-prerequisite:command:{bundler}"),
            &format!("required web bundler is not executable on PATH: {bundler}"),
        );
    }
    if !command_on_path(&browser) {
        return blocked_browser(PROFILE, "browser-smoke", "browser smoke", &browser);
    }

    next!(bash(
        root,
        PROFILE,
        "knowledge-boundary",
        &["tools/check-ratzilla-knowledge-workflow.sh"]
    ));
    let target = target_root(root);
    let target_text = target.to_string_lossy().into_owned();
    let env = [("CARGO_TARGET_DIR", target_text.as_str())];
    next!(cargo_env(
        root,
        PROFILE,
        "wasm-typecheck",
        &[
            "check",
            "--target",
            "wasm32-unknown-unknown",
            "-p",
            "ratcore",
            "-p",
            "rat-canvas",
            "-p",
            "rat-widgets",
            "-p",
            "rat-ratzilla",
        ],
        &env,
    ));
    next!(cargo_env(
        root,
        PROFILE,
        "wasm-link",
        &[
            "build",
            "--target",
            "wasm32-unknown-unknown",
            "-p",
            "rat-ratzilla",
        ],
        &env,
    ));
    next!(cargo(
        root,
        PROFILE,
        "native-smoke",
        &["test", "-p", "rat-ratzilla"]
    ));
    next!(cargo(
        root,
        PROFILE,
        "strict-clippy",
        &[
            "clippy",
            "-p",
            "rat-ratzilla",
            "--all-targets",
            "--no-deps",
            "--",
            "-D",
            "warnings",
        ]
    ));

    let dist = target.join("rat-ratzilla-dist");
    let dist_text = dist.to_string_lossy().into_owned();
    let _ = std::fs::remove_dir_all(&dist);
    let workdir = root.join("subwayrat/crates/rat-ratzilla");
    let bundle_command = format!("{bundler} build --config Trunk.toml --dist {dist_text}");
    let bundle = run_process(
        PROFILE,
        "browser-bundle",
        &workdir,
        &bundler,
        &["build", "--config", "Trunk.toml", "--dist", &dist_text],
    );
    next!(report(PROFILE, "browser-bundle", &bundle_command, bundle));
    if !dist.join("index.html").is_file() {
        return missing_artifact(
            PROFILE,
            "browser-bundle",
            &bundle_command,
            &dist.join("index.html"),
        );
    }

    let smoke_test = target.join("subwayrat-web-browser-smoke-tests");
    let smoke_test_text = smoke_test.to_string_lossy().into_owned();
    next!(rustc(
        root,
        PROFILE,
        "browser-smoke-core",
        &[
            "--edition=2024",
            "--test",
            "tools/subwayrat-web-browser-smoke.rs",
            "-o",
            &smoke_test_text,
        ]
    ));
    next!(report(
        PROFILE,
        "browser-smoke-core",
        &format!("{smoke_test_text} (rustc test runner)"),
        run_process(PROFILE, "browser-smoke-core", root, &smoke_test_text, &[]),
    ));

    let smoke_bin = target.join("subwayrat-web-browser-smoke");
    let smoke_bin_text = smoke_bin.to_string_lossy().into_owned();
    next!(report(
        PROFILE,
        "browser-smoke",
        "rustc --edition=2024 tools/subwayrat-web-browser-smoke.rs -o <binary>",
        run_process(
            PROFILE,
            "browser-smoke",
            root,
            "rustc",
            &[
                "--edition=2024",
                "tools/subwayrat-web-browser-smoke.rs",
                "-o",
                &smoke_bin_text,
            ],
        ),
    ));
    let smoke_artifacts = target.join("rat-ratzilla-browser-smoke");
    let smoke_artifacts_text = smoke_artifacts.to_string_lossy().into_owned();
    let _ = std::fs::remove_dir_all(&smoke_artifacts);
    let smoke_command = format!("{smoke_bin_text} {dist_text} {browser} {smoke_artifacts_text}");
    next!(report(
        PROFILE,
        "browser-smoke",
        &smoke_command,
        run_process(
            PROFILE,
            "browser-smoke",
            root,
            &smoke_bin_text,
            &[&dist_text, &browser, &smoke_artifacts_text],
        ),
    ));
    if !smoke_artifacts.join("browser-smoke-rendered.txt").is_file() {
        return missing_artifact(
            PROFILE,
            "browser-smoke",
            &smoke_command,
            &smoke_artifacts.join("browser-smoke-rendered.txt"),
        );
    }

    let interaction_artifacts = target.join("rat-ratzilla-browser-interaction-smoke");
    let _ = std::fs::remove_dir_all(&interaction_artifacts);
    for scenario in SCENARIOS {
        let scenario_dir = interaction_artifacts.join(scenario);
        let scenario_text = scenario_dir.to_string_lossy().into_owned();
        let mut passed = false;
        for attempt in 1..=3 {
            let _ = std::fs::remove_dir_all(&scenario_dir);
            if run_process(
                PROFILE,
                "browser-interaction-smoke",
                root,
                &smoke_bin_text,
                &[&dist_text, &browser, &scenario_text, scenario],
            )
            .is_ok()
            {
                passed = true;
                break;
            }
            eprintln!("browser interaction retry: scenario={scenario} attempt={attempt}/3");
        }
        if !passed || !scenario_dir.join("browser-smoke-rendered.txt").is_file() {
            let command =
                format!("{smoke_bin_text} {dist_text} {browser} {scenario_text} {scenario}");
            return missing_artifact(
                PROFILE,
                "browser-interaction-smoke",
                &command,
                &scenario_dir.join("browser-smoke-rendered.txt"),
            );
        }
    }
    report(
        PROFILE,
        "browser-interaction-smoke",
        &format!("{smoke_bin_text} <bundle> <browser> <artifact-dir> <scenario> (18 scenarios)"),
        Ok(()),
    );

    let missing_redraw = interaction_artifacts.join("missing-redraw");
    let missing_redraw_text = missing_redraw.to_string_lossy().into_owned();
    let _ = std::fs::remove_dir_all(&missing_redraw);
    let negative = run_process(
        PROFILE,
        "browser-missing-redraw-negative",
        root,
        &smoke_bin_text,
        &[&dist_text, &browser, &missing_redraw_text, "missing-redraw"],
    );
    if negative.is_ok() {
        crate::output::emit_receipt(
            PROFILE,
            "browser-missing-redraw-negative",
            "missing-redraw smoke",
            "fail",
            "missing-redraw-negative-unexpectedly-passed",
            "docs/workspace-validation.md",
        );
        eprintln!(
            "missing-redraw browser negative unexpectedly passed; requested profile={PROFILE} scope=browser-missing-redraw-negative"
        );
        return crate::output::EX_DATAERR;
    }
    if !missing_redraw.join("browser-smoke-rendered.txt").is_file() {
        return missing_artifact(
            PROFILE,
            "browser-missing-redraw-negative",
            "missing-redraw smoke",
            &missing_redraw.join("browser-smoke-rendered.txt"),
        );
    }
    crate::output::emit_receipt(
        PROFILE,
        "browser-missing-redraw-negative",
        "missing-redraw smoke (expected failure)",
        "pass",
        "accepted-state redraw marker absent and detected",
        "docs/workspace-validation.md",
    );
    bash(
        root,
        PROFILE,
        "extended-input-receipt",
        &["tools/check-ratzilla-browser-input-evidence.sh"],
    )
}

fn run_meteorite_showcase_web(root: &Path) -> u8 {
    const PROFILE: &str = "meteorite-showcase-web";
    const REQUIREMENTS: &[Prerequisite] = &[
        Prerequisite::Command("bash"),
        Prerequisite::Command("cargo"),
        Prerequisite::Command("rustc"),
        Prerequisite::Command("rustfmt"),
        Prerequisite::Command("dx"),
        Prerequisite::Command("chromium"),
        Prerequisite::Command("git"),
        Prerequisite::Command("jq"),
        Prerequisite::Command("rg"),
        Prerequisite::Command("awk"),
        Prerequisite::Command("sort"),
        Prerequisite::Command("cmp"),
        Prerequisite::File("tools/check-meteorite-showcase-web.sh"),
    ];
    if let Err(code) = preflight(
        root,
        PROFILE,
        PROFILE,
        "bash tools/check-meteorite-showcase-web.sh",
        REQUIREMENTS,
    ) {
        return code;
    }
    bash(
        root,
        PROFILE,
        "runtime",
        &["tools/check-meteorite-showcase-web.sh"],
    )
}

fn run_meteorite_ratzilla_embedding(root: &Path) -> u8 {
    const PROFILE: &str = "meteorite-ratzilla-embedding";
    const REQUIREMENTS: &[Prerequisite] = &[
        Prerequisite::Command("bash"),
        Prerequisite::Command("cargo"),
        Prerequisite::Command("rustc"),
        Prerequisite::Command("rustfmt"),
        Prerequisite::Command("dx"),
        Prerequisite::Command("jq"),
        Prerequisite::Command("rg"),
        Prerequisite::Command("awk"),
        Prerequisite::Command("sort"),
        Prerequisite::Command("cmp"),
        Prerequisite::Command("sha256sum"),
        Prerequisite::Command("find"),
        Prerequisite::File("tools/check-meteorite-ratzilla-embedding.sh"),
    ];
    if let Err(code) = preflight(
        root,
        PROFILE,
        PROFILE,
        "bash tools/check-meteorite-ratzilla-embedding.sh",
        REQUIREMENTS,
    ) {
        return code;
    }
    let Ok(browser) = require_browser(
        PROFILE,
        "runtime",
        "bash tools/check-meteorite-ratzilla-embedding.sh",
        Some("METEORITE_RATZILLA_BROWSER"),
        "chromium",
    ) else {
        return crate::output::EX_DATAERR;
    };
    bash_env(
        root,
        PROFILE,
        "runtime",
        &["tools/check-meteorite-ratzilla-embedding.sh"],
        &[("METEORITE_RATZILLA_BROWSER", browser.as_str())],
    )
}

fn run_browser_delivery(root: &Path) -> u8 {
    const PROFILE: &str = "browser-delivery";
    const REQUIREMENTS: &[Prerequisite] = &[
        Prerequisite::Command("bash"),
        Prerequisite::Command("cargo"),
        Prerequisite::Command("rustc"),
        Prerequisite::Command("rustfmt"),
        Prerequisite::Command("trunk"),
        Prerequisite::Command("dx"),
        Prerequisite::Command("wasm-bindgen"),
        Prerequisite::Command("chromium"),
        Prerequisite::Command("firefox"),
        Prerequisite::Command("geckodriver"),
        Prerequisite::Command("gzip"),
        Prerequisite::Command("sha256sum"),
        Prerequisite::Command("jq"),
        Prerequisite::Command("rg"),
        Prerequisite::Command("awk"),
        Prerequisite::Command("sort"),
        Prerequisite::Command("find"),
        Prerequisite::Command("cmp"),
        Prerequisite::Command("git"),
        Prerequisite::File("tools/check-browser-delivery-evidence.sh"),
        Prerequisite::File("tools/wasm-opt-o0"),
    ];
    if let Err(code) = preflight(
        root,
        PROFILE,
        "release",
        "bash tools/check-browser-delivery-evidence.sh",
        REQUIREMENTS,
    ) {
        return code;
    }
    if !command_on_path("tools/wasm-opt-o0") {
        return blocked_requirement(
            PROFILE,
            "release",
            "bash tools/check-browser-delivery-evidence.sh",
            "missing-prerequisite:file:tools/wasm-opt-o0",
            "the checked Dioxus O0 optimizer adapter is not executable",
        );
    }
    bash(
        root,
        PROFILE,
        "release-runtime",
        &["tools/check-browser-delivery-evidence.sh"],
    )
}

fn run_iced_showcase(root: &Path) -> u8 {
    const PROFILE: &str = "iced-showcase";
    const REQUIREMENTS: &[Prerequisite] = &[
        Prerequisite::Command("bash"),
        Prerequisite::Command("cargo"),
        Prerequisite::Command("rustfmt"),
        Prerequisite::Command("timeout"),
        Prerequisite::File("tools/check-iced-boundaries.sh"),
        Prerequisite::File("tools/run-iced-native-smoke.sh"),
        Prerequisite::File("tools/run-iced-wayland-smoke.sh"),
        Prerequisite::File("docs/generated/iced/native-smoke-x11-receipt.json"),
    ];
    if let Err(code) = preflight(
        root,
        PROFILE,
        "format",
        "cargo fmt --check -p iced-widgets -p iced-showcase",
        REQUIREMENTS,
    ) {
        return code;
    }
    const XVFB_COMMAND: &str = "bash tools/run-iced-native-smoke.sh <binary> <receipt>";
    let xvfb_override = env_override("ICED_SMOKE_XVFB");
    let has_xvfb = match &xvfb_override {
        Some(path) => command_on_path(path),
        None => command_on_path("nix") || command_on_path("Xvfb"),
    };
    if !has_xvfb {
        return blocked_requirement(
            PROFILE,
            "native-smoke",
            XVFB_COMMAND,
            "missing-prerequisite:command:Xvfb",
            "Xvfb is not resolvable via ICED_SMOKE_XVFB, nix, or PATH",
        );
    }
    let target = target_root(root);
    let target_text = target.to_string_lossy().into_owned();
    let env = [("CARGO_TARGET_DIR", target_text.as_str())];
    next!(cargo_env(
        root,
        PROFILE,
        "format",
        &[
            "fmt",
            "--check",
            "-p",
            "iced-widgets",
            "-p",
            "iced-showcase",
        ],
        &env,
    ));
    next!(cargo_env(
        root,
        PROFILE,
        "tests",
        &[
            "test",
            "-p",
            "iced-widgets",
            "-p",
            "iced-showcase",
            "--all-targets",
        ],
        &env,
    ));
    next!(cargo_env(
        root,
        PROFILE,
        "native-build",
        &["build", "-p", "iced-showcase", "--bin", "iced-showcase"],
        &env,
    ));
    let binary = target.join("debug/iced-showcase");
    let binary_text = binary.to_string_lossy().into_owned();
    let evidence_command = format!("{binary_text} --validate-evidence");
    next!(report(
        PROFILE,
        "evidence",
        &evidence_command,
        run_process(
            PROFILE,
            "evidence",
            root,
            &binary_text,
            &["--validate-evidence"],
        ),
    ));
    next!(bash(
        root,
        PROFILE,
        "dependency-boundary",
        &["tools/check-iced-boundaries.sh"]
    ));
    next!(bash(
        root,
        PROFILE,
        "dependency-boundary-negatives",
        &["tools/check-iced-boundaries.sh", "--self-test"]
    ));
    let receipt = target.join("iced-native-smoke-x11-receipt.json");
    let receipt_text = receipt.to_string_lossy().into_owned();
    next!(bash(
        root,
        PROFILE,
        "native-smoke",
        &[
            "tools/run-iced-native-smoke.sh",
            &binary_text,
            &receipt_text
        ]
    ));
    if std::env::var("ICED_WAYLAND_SMOKE").as_deref() == Ok("1") {
        let wayland_receipt = target.join("iced-native-smoke-wayland-receipt.json");
        let wayland_text = wayland_receipt.to_string_lossy().into_owned();
        bash(
            root,
            PROFILE,
            "wayland-smoke",
            &[
                "tools/run-iced-wayland-smoke.sh",
                &binary_text,
                &wayland_text,
            ],
        )
    } else {
        crate::output::emit_receipt(
            PROFILE,
            "wayland-smoke",
            "bash tools/run-iced-wayland-smoke.sh <binary> <receipt>",
            "blocked",
            "not-requested:ICED_WAYLAND_SMOKE",
            "docs/workspace-validation.md",
        );
        eprintln!(
            "== {PROFILE}: Wayland native render smoke not run; ICED_WAYLAND_SMOKE=1 opens a window on the compositor named by WAYLAND_DISPLAY =="
        );
        0
    }
}

fn run_headless_components(root: &Path) -> u8 {
    const PROFILE: &str = "headless-components";
    const METEORITE_FILES: &[&str] = &[
        "meteorite/crates/met-widgets/src/chrome/accessibility.rs",
        "meteorite/crates/met-widgets/src/tabs.rs",
        "meteorite/crates/met-widgets/src/tabs/behavior.rs",
        "meteorite/crates/met-widgets/src/tabs/behavior/tests.rs",
        "meteorite/crates/met-widgets/examples/meteorite_headless_tabs_receipt.rs",
        "meteorite/crates/met-tree/src/tree.rs",
    ];
    const REQUIREMENTS: &[Prerequisite] = &[
        Prerequisite::Command("bash"),
        Prerequisite::Command("cargo"),
        Prerequisite::Command("rustfmt"),
        Prerequisite::Command("rg"),
        Prerequisite::Command("cmp"),
        Prerequisite::File("tools/check-headless-components.sh"),
    ];
    if let Err(code) = preflight(
        root,
        PROFILE,
        "core-format",
        "cargo fmt --check -p ratcore -p rat-widgets -p rat-tree",
        REQUIREMENTS,
    ) {
        return code;
    }
    next!(cargo(
        root,
        PROFILE,
        "core-format",
        &[
            "fmt",
            "--check",
            "-p",
            "ratcore",
            "-p",
            "rat-widgets",
            "-p",
            "rat-tree",
        ]
    ));
    let mut meteorite_args = vec![
        "--edition",
        "2024",
        "--check",
        "--config",
        "skip_children=true",
    ];
    meteorite_args.extend_from_slice(METEORITE_FILES);
    next!(rustfmt(root, PROFILE, "meteorite-format", &meteorite_args));
    next!(cargo(
        root,
        PROFILE,
        "ratcore-tests",
        &["test", "-p", "ratcore", "shared_behavior::tests"]
    ));
    next!(cargo(
        root,
        PROFILE,
        "meteorite-tests",
        &["test", "-p", "met-widgets", "tabs"]
    ));
    next!(cargo(
        root,
        PROFILE,
        "subwayrat-tests",
        &["test", "-p", "rat-widgets", "tab"]
    ));
    bash(
        root,
        PROFILE,
        "boundaries",
        &["tools/check-headless-components.sh"],
    )
}

fn run_headless_conformance(root: &Path) -> u8 {
    const PROFILE: &str = "headless-conformance";
    const REQUIREMENTS: &[Prerequisite] = &[
        Prerequisite::Command("bash"),
        Prerequisite::Command("cargo"),
        Prerequisite::Command("cmp"),
        Prerequisite::Command("awk"),
        Prerequisite::Command("rg"),
        Prerequisite::File("tools/check-headless-conformance.sh"),
    ];
    if let Err(code) = preflight(
        root,
        PROFILE,
        "verify",
        "bash tools/check-headless-conformance.sh",
        REQUIREMENTS,
    ) {
        return code;
    }
    bash(
        root,
        PROFILE,
        "verify",
        &["tools/check-headless-conformance.sh"],
    )
}

fn run_date_picker_model(root: &Path) -> u8 {
    const PROFILE: &str = "date-picker-model";
    const REQUIREMENTS: &[Prerequisite] = &[
        Prerequisite::Command("bash"),
        Prerequisite::Command("cargo"),
        Prerequisite::Command("rustfmt"),
        Prerequisite::Command("rg"),
        Prerequisite::File("tools/check-date-picker-model.sh"),
    ];
    if let Err(code) = preflight(
        root,
        PROFILE,
        "format",
        "cargo fmt --check -p ratcore -p rat-datepicker -p met-datepicker",
        REQUIREMENTS,
    ) {
        return code;
    }
    next!(cargo(
        root,
        PROFILE,
        "format",
        &[
            "fmt",
            "--check",
            "-p",
            "ratcore",
            "-p",
            "rat-datepicker",
            "-p",
            "met-datepicker",
        ]
    ));
    bash(
        root,
        PROFILE,
        "verification",
        &["tools/check-date-picker-model.sh"],
    )
}

fn run_mounted_tabs_policy(root: &Path) -> u8 {
    const PROFILE: &str = "mounted-tabs-policy";
    const REQUIREMENTS: &[Prerequisite] = &[
        Prerequisite::Command("bash"),
        Prerequisite::Command("cargo"),
        Prerequisite::Command("jq"),
        Prerequisite::Command("rg"),
        Prerequisite::Command("awk"),
        Prerequisite::Command("cmp"),
        Prerequisite::Command("script"),
        Prerequisite::File("tools/check-mounted-tabs-conformance.sh"),
    ];
    if let Err(code) = preflight(
        root,
        PROFILE,
        "policy",
        "bash tools/check-mounted-tabs-conformance.sh policy",
        REQUIREMENTS,
    ) {
        return code;
    }
    bash(
        root,
        PROFILE,
        "policy",
        &["tools/check-mounted-tabs-conformance.sh", "policy"],
    )
}

fn run_mounted_tabs_runtime(root: &Path) -> u8 {
    const PROFILE: &str = "mounted-tabs-runtime";
    const REQUIREMENTS: &[Prerequisite] = &[
        Prerequisite::Command("bash"),
        Prerequisite::Command("cargo"),
        Prerequisite::Command("jq"),
        Prerequisite::Command("perl"),
        Prerequisite::Command("rg"),
        Prerequisite::Command("awk"),
        Prerequisite::Command("cmp"),
        Prerequisite::Command("script"),
        Prerequisite::Command("rustc"),
        Prerequisite::Command("rustfmt"),
        Prerequisite::Command("dx"),
        Prerequisite::Command("chromium"),
        Prerequisite::File("tools/check-mounted-tabs-conformance.sh"),
        Prerequisite::File("tools/check-browser-accessibility-runtime.sh"),
    ];
    if let Err(code) = preflight(
        root,
        PROFILE,
        "runtime",
        "bash tools/check-mounted-tabs-conformance.sh runtime",
        REQUIREMENTS,
    ) {
        return code;
    }
    bash(
        root,
        PROFILE,
        "runtime",
        &["tools/check-mounted-tabs-conformance.sh", "runtime"],
    )
}

fn run_docking_identities(root: &Path) -> u8 {
    const PROFILE: &str = "docking-identities";
    const REQUIREMENTS: &[Prerequisite] = &[
        Prerequisite::Command("bash"),
        Prerequisite::Command("cargo"),
        Prerequisite::Command("rg"),
        Prerequisite::Command("cmp"),
        Prerequisite::File("tools/check-docking-identities.sh"),
    ];
    if let Err(code) = preflight(
        root,
        PROFILE,
        "format",
        "cargo fmt --check -p ratcore -p met-docking",
        REQUIREMENTS,
    ) {
        return code;
    }
    next!(cargo(
        root,
        PROFILE,
        "format",
        &["fmt", "--check", "-p", "ratcore", "-p", "met-docking"]
    ));
    next!(cargo(
        root,
        PROFILE,
        "ratcore-tests",
        &["test", "-p", "ratcore", "arrange_core::tests"]
    ));
    next!(cargo(
        root,
        PROFILE,
        "meteorite-tests",
        &["test", "-p", "met-docking"]
    ));
    bash(
        root,
        PROFILE,
        "boundaries",
        &["tools/check-docking-identities.sh"],
    )
}

fn run_spreadsheet_addresses(root: &Path) -> u8 {
    const PROFILE: &str = "spreadsheet-addresses";
    const REQUIREMENTS: &[Prerequisite] = &[
        Prerequisite::Command("bash"),
        Prerequisite::Command("cargo"),
        Prerequisite::Command("awk"),
        Prerequisite::Command("rg"),
        Prerequisite::Command("sha256sum"),
        Prerequisite::Command("diff"),
        Prerequisite::File("tools/check-spreadsheet-addresses.sh"),
    ];
    if let Err(code) = preflight(
        root,
        PROFILE,
        "format",
        "cargo fmt --check -p rat-spreadsheet -p rat-showcase",
        REQUIREMENTS,
    ) {
        return code;
    }
    next!(cargo(
        root,
        PROFILE,
        "format",
        &[
            "fmt",
            "--check",
            "-p",
            "rat-spreadsheet",
            "-p",
            "rat-showcase",
        ]
    ));
    next!(cargo(
        root,
        PROFILE,
        "tests",
        &["test", "-p", "rat-spreadsheet", "--all-features"]
    ));
    next!(cargo(
        root,
        PROFILE,
        "clippy",
        &[
            "clippy",
            "-p",
            "rat-spreadsheet",
            "--all-features",
            "--all-targets",
            "--",
            "-D",
            "warnings",
        ]
    ));
    next!(cargo(
        root,
        PROFILE,
        "showcase",
        &["check", "-p", "rat-showcase"]
    ));
    bash(
        root,
        PROFILE,
        "evidence",
        &["tools/check-spreadsheet-addresses.sh"],
    )
}

fn run_text_selection(root: &Path) -> u8 {
    const PROFILE: &str = "text-selection";
    const REQUIREMENTS: &[Prerequisite] = &[
        Prerequisite::Command("bash"),
        Prerequisite::Command("cargo"),
        Prerequisite::Command("rg"),
        Prerequisite::Command("awk"),
        Prerequisite::File("tools/check-text-selection.sh"),
    ];
    if let Err(code) = preflight(
        root,
        PROFILE,
        "contract",
        "bash tools/check-text-selection.sh",
        REQUIREMENTS,
    ) {
        return code;
    }
    bash(
        root,
        PROFILE,
        "contract",
        &["tools/check-text-selection.sh"],
    )
}

fn run_prompt_completion(root: &Path) -> u8 {
    const PROFILE: &str = "prompt-completion";
    const REQUIREMENTS: &[Prerequisite] = &[
        Prerequisite::Command("bash"),
        Prerequisite::Command("cargo"),
        Prerequisite::Command("awk"),
        Prerequisite::Command("cmp"),
        Prerequisite::Command("diff"),
        Prerequisite::Command("grep"),
        Prerequisite::Command("rg"),
        Prerequisite::Command("sha256sum"),
        Prerequisite::Command("find"),
        Prerequisite::Command("sort"),
        Prerequisite::File("tools/check-prompt-completion.sh"),
    ];
    if let Err(code) = preflight(
        root,
        PROFILE,
        "format",
        "cargo fmt --check -p ratcore -p rat-fuzzy -p met-command-palette",
        REQUIREMENTS,
    ) {
        return code;
    }
    next!(cargo(
        root,
        PROFILE,
        "format",
        &[
            "fmt",
            "--check",
            "-p",
            "ratcore",
            "-p",
            "rat-fuzzy",
            "-p",
            "met-command-palette",
        ]
    ));
    next!(cargo(
        root,
        PROFILE,
        "ratcore-session",
        &["test", "-p", "ratcore", "interaction_core::tests"]
    ));
    next!(cargo(
        root,
        PROFILE,
        "ratcore-action",
        &["test", "-p", "ratcore", "command_palette"]
    ));
    next!(cargo(
        root,
        PROFILE,
        "subwayrat",
        &["test", "-p", "rat-fuzzy"]
    ));
    next!(cargo(
        root,
        PROFILE,
        "meteorite-palette",
        &["test", "-p", "met-command-palette"]
    ));
    next!(cargo(
        root,
        PROFILE,
        "meteorite-hooks",
        &["test", "-p", "met-hooks"]
    ));
    bash(
        root,
        PROFILE,
        "evidence",
        &["tools/check-prompt-completion.sh"],
    )
}

fn run_host_portability(root: &Path) -> u8 {
    const PROFILE: &str = "host-portability";
    const REQUIREMENTS: &[Prerequisite] = &[
        Prerequisite::Command("bash"),
        Prerequisite::Command("cargo"),
        Prerequisite::Command("jq"),
        Prerequisite::Command("rg"),
        Prerequisite::Command("awk"),
        Prerequisite::Command("sort"),
        Prerequisite::Command("cmp"),
        Prerequisite::File("tools/check-host-portability.sh"),
    ];
    if let Err(code) = preflight(
        root,
        PROFILE,
        "format",
        "cargo fmt --check -p ratcore",
        REQUIREMENTS,
    ) {
        return code;
    }
    next!(cargo(
        root,
        PROFILE,
        "format",
        &["fmt", "--check", "-p", "ratcore"]
    ));
    next!(cargo(
        root,
        PROFILE,
        "tests",
        &["test", "-p", "ratcore", "host_portability"]
    ));
    bash(
        root,
        PROFILE,
        "boundaries",
        &["tools/check-host-portability.sh"],
    )
}

fn run_reusable_host_effects(root: &Path) -> u8 {
    const PROFILE: &str = "reusable-host-effects";
    const REQUIREMENTS: &[Prerequisite] = &[
        Prerequisite::Command("bash"),
        Prerequisite::Command("cargo"),
        Prerequisite::Command("rustfmt"),
        Prerequisite::Command("jq"),
        Prerequisite::Command("rg"),
        Prerequisite::Command("awk"),
        Prerequisite::Command("base64"),
        Prerequisite::File("tools/check-reusable-host-effects.sh"),
        Prerequisite::File("tools/check-host-portability.sh"),
        Prerequisite::File("tools/check-terminal-image-boundary.sh"),
        Prerequisite::File("tools/check-downstream-authority.sh"),
    ];
    if let Err(code) = preflight(
        root,
        PROFILE,
        "format",
        "cargo fmt --check -p rat-selection -p rat-image -p rat-widgets -p rat-diff -p rat-inline -p rat-showcase",
        REQUIREMENTS,
    ) {
        return code;
    }
    next!(cargo(
        root,
        PROFILE,
        "format",
        &[
            "fmt",
            "--check",
            "-p",
            "rat-selection",
            "-p",
            "rat-image",
            "-p",
            "rat-widgets",
            "-p",
            "rat-diff",
            "-p",
            "rat-inline",
            "-p",
            "rat-showcase",
        ]
    ));
    next!(rustfmt(
        root,
        PROFILE,
        "meteorite-format",
        &[
            "--edition",
            "2024",
            "--check",
            "meteorite/crates/met-overlay/src/toast.rs",
            "meteorite/crates/met-widgets/src/searchable_select.rs",
        ]
    ));
    next!(cargo(
        root,
        PROFILE,
        "subwayrat-tests",
        &[
            "test",
            "--locked",
            "-p",
            "rat-selection",
            "-p",
            "rat-image",
            "-p",
            "rat-widgets",
            "-p",
            "rat-diff",
            "-p",
            "rat-inline",
        ]
    ));
    next!(cargo(
        root,
        PROFILE,
        "native-shell",
        &["check", "--locked", "-p", "rat-showcase"]
    ));
    next!(cargo(
        root,
        PROFILE,
        "clippy",
        &[
            "clippy",
            "--locked",
            "-p",
            "rat-selection",
            "-p",
            "rat-widgets",
            "-p",
            "rat-diff",
            "--all-targets",
            "--no-deps",
            "--",
            "-D",
            "warnings",
        ]
    ));
    next!(cargo(
        root,
        PROFILE,
        "meteorite-toast",
        &["test", "--locked", "-p", "met-overlay", "toast"]
    ));
    next!(cargo(
        root,
        PROFILE,
        "meteorite-select",
        &["test", "--locked", "-p", "met-widgets", "searchable_select"]
    ));
    next!(cargo(
        root,
        PROFILE,
        "default",
        &[
            "check",
            "--locked",
            "-p",
            "rat-selection",
            "-p",
            "rat-image",
            "-p",
            "rat-widgets",
            "-p",
            "rat-diff",
        ]
    ));
    next!(cargo(
        root,
        PROFILE,
        "no-default",
        &[
            "check",
            "--locked",
            "--no-default-features",
            "-p",
            "rat-selection",
            "-p",
            "rat-image",
            "-p",
            "rat-widgets",
            "-p",
            "rat-diff",
        ]
    ));
    next!(cargo(
        root,
        PROFILE,
        "wasm-reusable",
        &[
            "check",
            "--locked",
            "--target",
            "wasm32-unknown-unknown",
            "--no-default-features",
            "-p",
            "rat-selection",
            "-p",
            "rat-image",
            "-p",
            "rat-widgets",
            "-p",
            "rat-diff",
        ]
    ));
    next!(cargo(
        root,
        PROFILE,
        "wasm-meteorite",
        &[
            "check",
            "--locked",
            "--target",
            "wasm32-unknown-unknown",
            "-p",
            "met-widgets",
            "-p",
            "met-overlay",
            "--features",
            "met-widgets/web,met-overlay/web",
        ]
    ));
    next!(cargo(
        root,
        PROFILE,
        "windows-rat-image",
        &[
            "check",
            "-Z",
            "build-std=std,panic_abort",
            "--locked",
            "--target",
            "x86_64-pc-windows-msvc",
            "-p",
            "rat-image",
            "--lib",
        ]
    ));
    next!(bash(
        root,
        PROFILE,
        "boundaries",
        &["tools/check-reusable-host-effects.sh"]
    ));
    next!(bash(
        root,
        PROFILE,
        "portability",
        &["tools/check-host-portability.sh"]
    ));
    next!(bash(
        root,
        PROFILE,
        "terminal-image",
        &["tools/check-terminal-image-boundary.sh"]
    ));
    bash(
        root,
        PROFILE,
        "authority",
        &["tools/check-downstream-authority.sh"],
    )
}

fn run_backend_neutral_input(root: &Path) -> u8 {
    const PROFILE: &str = "backend-neutral-input";
    const REQUIREMENTS: &[Prerequisite] = &[
        Prerequisite::Command("bash"),
        Prerequisite::Command("cargo"),
        Prerequisite::Command("jq"),
        Prerequisite::Command("rg"),
        Prerequisite::Command("cmp"),
        Prerequisite::Command("rustfmt"),
        Prerequisite::File("tools/check-backend-neutral-input.sh"),
    ];
    if let Err(code) = preflight(
        root,
        PROFILE,
        "boundaries",
        "bash tools/check-backend-neutral-input.sh",
        REQUIREMENTS,
    ) {
        return code;
    }
    next!(bash(
        root,
        PROFILE,
        "boundaries",
        &["tools/check-backend-neutral-input.sh"]
    ));
    next!(cargo(
        root,
        PROFILE,
        "wasm",
        &[
            "check",
            "--locked",
            "--target",
            "wasm32-unknown-unknown",
            "-p",
            "rat-keymap",
            "-p",
            "rat-tree",
            "-p",
            "rat-leaderkey",
        ]
    ));
    super::run(root, "subwayrat-web")
}

fn run_wasm_library_coverage(root: &Path) -> u8 {
    const PROFILE: &str = "wasm-library-coverage";
    const REQUIREMENTS: &[Prerequisite] = &[
        Prerequisite::Command("bash"),
        Prerequisite::Command("cargo"),
        Prerequisite::Command("awk"),
        Prerequisite::Command("cmp"),
        Prerequisite::Command("rg"),
        Prerequisite::Command("sort"),
        Prerequisite::File("tools/check-wasm-library-coverage.sh"),
    ];
    if let Err(code) = preflight(
        root,
        PROFILE,
        "policy",
        "bash tools/check-wasm-library-coverage.sh",
        REQUIREMENTS,
    ) {
        return code;
    }
    bash(
        root,
        PROFILE,
        "policy",
        &["tools/check-wasm-library-coverage.sh"],
    )
}

fn run_downstream_authority_compat(root: &Path) -> u8 {
    const PROFILE: &str = "downstream-authority-compat";
    const COMMAND: &str =
        "TILE_SOURCE=<clean-pinned-source> bash tools/check-tile-compatibility.sh";
    const REQUIREMENTS: &[Prerequisite] = &[
        Prerequisite::Env("TILE_SOURCE"),
        Prerequisite::Command("bash"),
        Prerequisite::Command("cargo"),
        Prerequisite::Command("git"),
        Prerequisite::Command("rg"),
        Prerequisite::Command("grep"),
        Prerequisite::Command("awk"),
        Prerequisite::Command("cmp"),
        Prerequisite::Command("sha256sum"),
        Prerequisite::Command("tail"),
        Prerequisite::File("tools/check-tile-compatibility.sh"),
    ];
    if let Err(code) = preflight(root, PROFILE, "tile-tui", COMMAND, REQUIREMENTS) {
        return code;
    }
    let source = std::env::var("TILE_SOURCE").unwrap_or_default();
    bash_env(
        root,
        PROFILE,
        "tile-tui",
        &["tools/check-tile-compatibility.sh"],
        &[("TILE_SOURCE", source.as_str())],
    )
}

fn run_terminal_image_boundary(root: &Path) -> u8 {
    const PROFILE: &str = "terminal-image-boundary";
    const REQUIREMENTS: &[Prerequisite] = &[
        Prerequisite::Command("bash"),
        Prerequisite::Command("cargo"),
        Prerequisite::Command("find"),
        Prerequisite::Command("grep"),
        Prerequisite::Command("jq"),
        Prerequisite::Command("rg"),
        Prerequisite::Command("awk"),
        Prerequisite::Command("cmp"),
        Prerequisite::Command("base64"),
        Prerequisite::Command("sha256sum"),
        Prerequisite::Command("sort"),
        Prerequisite::File("tools/check-terminal-image-boundary.sh"),
    ];
    if let Err(code) = preflight(
        root,
        PROFILE,
        "contract",
        "bash tools/check-terminal-image-boundary.sh",
        REQUIREMENTS,
    ) {
        return code;
    }
    bash(
        root,
        PROFILE,
        "contract",
        &["tools/check-terminal-image-boundary.sh"],
    )
}

fn run_terminal_glyph_boundary(root: &Path) -> u8 {
    const PROFILE: &str = "terminal-glyph-boundary";
    const REQUIREMENTS: &[Prerequisite] = &[
        Prerequisite::Command("bash"),
        Prerequisite::Command("cargo"),
        Prerequisite::Command("rg"),
        Prerequisite::File("tools/check-terminal-glyph-boundary.sh"),
    ];
    if let Err(code) = preflight(
        root,
        PROFILE,
        "contract",
        "bash tools/check-terminal-glyph-boundary.sh",
        REQUIREMENTS,
    ) {
        return code;
    }
    next!(bash(
        root,
        PROFILE,
        "contract",
        &["tools/check-terminal-glyph-boundary.sh"]
    ));
    cargo(root, PROFILE, "rat-glyph", &["test", "-p", "rat-glyph"])
}

fn run_arlan_vault_port_catalog(root: &Path) -> u8 {
    const PROFILE: &str = "arlan-vault-port-catalog";
    const REQUIREMENTS: &[Prerequisite] = &[
        Prerequisite::Command("bash"),
        Prerequisite::Command("awk"),
        Prerequisite::Command("jq"),
        Prerequisite::Command("rg"),
        Prerequisite::Command("sha256sum"),
        Prerequisite::File("tools/check-arlan-vault-port-catalog.sh"),
    ];
    if let Err(code) = preflight(
        root,
        PROFILE,
        "contract",
        "bash tools/check-arlan-vault-port-catalog.sh",
        REQUIREMENTS,
    ) {
        return code;
    }
    bash(
        root,
        PROFILE,
        "contract",
        &["tools/check-arlan-vault-port-catalog.sh"],
    )
}

fn run_arlan_vault_batches(root: &Path) -> u8 {
    const PROFILE: &str = "arlan-vault-batches";
    const REQUIREMENTS: &[Prerequisite] = &[
        Prerequisite::Command("bash"),
        Prerequisite::Command("rg"),
        Prerequisite::Command("cut"),
        Prerequisite::File("tools/check-arlan-vault-batches.sh"),
        Prerequisite::File("tools/check-arlan-vault-port-catalog.sh"),
    ];
    if let Err(code) = preflight(
        root,
        PROFILE,
        "contract",
        "bash tools/check-arlan-vault-batches.sh",
        REQUIREMENTS,
    ) {
        return code;
    }
    bash(
        root,
        PROFILE,
        "contract",
        &["tools/check-arlan-vault-batches.sh"],
    )
}

fn run_arlan_vault_showcase(root: &Path) -> u8 {
    const PROFILE: &str = "arlan-vault-showcase";
    const REQUIREMENTS: &[Prerequisite] = &[
        Prerequisite::Command("bash"),
        Prerequisite::Command("cargo"),
        Prerequisite::Command("cut"),
        Prerequisite::Command("jq"),
        Prerequisite::Command("rg"),
        Prerequisite::Command("awk"),
        Prerequisite::Command("cmp"),
        Prerequisite::Command("sha256sum"),
        Prerequisite::Command("sort"),
        Prerequisite::Command("tail"),
        Prerequisite::Command("uniq"),
        Prerequisite::Command("wc"),
        Prerequisite::File("tools/check-arlan-vault-runtime.sh"),
        Prerequisite::File("tools/check-arlan-vault-port-catalog.sh"),
        Prerequisite::File("tools/check-arlan-vault-batches.sh"),
        Prerequisite::File("tools/check-arlan-vault-showcase.sh"),
    ];
    if let Err(code) = preflight(
        root,
        PROFILE,
        "policy",
        "bash tools/check-arlan-vault-runtime.sh policy",
        REQUIREMENTS,
    ) {
        return code;
    }
    bash(
        root,
        PROFILE,
        "policy",
        &["tools/check-arlan-vault-runtime.sh", "policy"],
    )
}

fn run_arlan_vault_runtime(root: &Path) -> u8 {
    const PROFILE: &str = "arlan-vault-runtime";
    const REQUIREMENTS: &[Prerequisite] = &[
        Prerequisite::Command("bash"),
        Prerequisite::Command("cargo"),
        Prerequisite::Command("cut"),
        Prerequisite::Command("find"),
        Prerequisite::Command("jq"),
        Prerequisite::Command("rg"),
        Prerequisite::Command("awk"),
        Prerequisite::Command("cmp"),
        Prerequisite::Command("sha256sum"),
        Prerequisite::Command("sort"),
        Prerequisite::Command("tail"),
        Prerequisite::Command("uniq"),
        Prerequisite::Command("wc"),
        Prerequisite::Command("dx"),
        Prerequisite::Command("chromium"),
        Prerequisite::Command("script"),
        Prerequisite::File("tools/check-arlan-vault-runtime.sh"),
        Prerequisite::File("tools/check-arlan-vault-port-catalog.sh"),
        Prerequisite::File("tools/check-arlan-vault-batches.sh"),
        Prerequisite::File("tools/check-arlan-vault-showcase.sh"),
    ];
    if let Err(code) = preflight(
        root,
        PROFILE,
        "runtime",
        "bash tools/check-arlan-vault-runtime.sh runtime",
        REQUIREMENTS,
    ) {
        return code;
    }
    bash(
        root,
        PROFILE,
        "runtime",
        &["tools/check-arlan-vault-runtime.sh", "runtime"],
    )
}

fn run_component_ir_pilot(root: &Path) -> u8 {
    const PROFILE: &str = "component-ir-pilot";
    const REQUIREMENTS: &[Prerequisite] = &[
        Prerequisite::Command("bash"),
        Prerequisite::Command("cargo"),
        Prerequisite::Command("awk"),
        Prerequisite::Command("cmp"),
        Prerequisite::Command("find"),
        Prerequisite::Command("grep"),
        Prerequisite::Command("jq"),
        Prerequisite::Command("rg"),
        Prerequisite::Command("sha256sum"),
        Prerequisite::Command("tr"),
        Prerequisite::Command("wc"),
        Prerequisite::File("tools/check-component-ir-pilot.sh"),
    ];
    if let Err(code) = preflight(
        root,
        PROFILE,
        "evaluation",
        "bash tools/check-component-ir-pilot.sh",
        REQUIREMENTS,
    ) {
        return code;
    }
    bash(
        root,
        PROFILE,
        "evaluation",
        &["tools/check-component-ir-pilot.sh"],
    )
}

fn run_application_persistence(root: &Path) -> u8 {
    const PROFILE: &str = "application-persistence";
    const REQUIREMENTS: &[Prerequisite] = &[
        Prerequisite::Command("bash"),
        Prerequisite::Command("cargo"),
        Prerequisite::Command("awk"),
        Prerequisite::Command("cmp"),
        Prerequisite::Command("find"),
        Prerequisite::Command("grep"),
        Prerequisite::Command("mktemp"),
        Prerequisite::Command("rg"),
        Prerequisite::Command("sha256sum"),
        Prerequisite::Command("sort"),
        Prerequisite::File("tools/check-application-persistence.sh"),
    ];
    if let Err(code) = preflight(
        root,
        PROFILE,
        "native",
        "bash tools/check-application-persistence.sh",
        REQUIREMENTS,
    ) {
        return code;
    }
    next!(bash(
        root,
        PROFILE,
        "native",
        &["tools/check-application-persistence.sh"]
    ));
    next!(cargo(
        root,
        PROFILE,
        "browser-native",
        &["test", "-p", "met-hooks"]
    ));
    next!(cargo(
        root,
        PROFILE,
        "browser-clippy",
        &[
            "clippy",
            "-p",
            "met-hooks",
            "--all-targets",
            "--",
            "-D",
            "warnings"
        ]
    ));
    cargo(
        root,
        PROFILE,
        "browser-wasm",
        &[
            "check",
            "--locked",
            "-p",
            "met-hooks",
            "--target",
            "wasm32-unknown-unknown",
        ],
    )
}

fn run_browser_persistence_runtime(root: &Path) -> u8 {
    const PROFILE: &str = "browser-persistence-runtime";
    const REQUIREMENTS: &[Prerequisite] = &[
        Prerequisite::Command("bash"),
        Prerequisite::Command("cargo"),
        Prerequisite::Command("rustc"),
        Prerequisite::Command("rustfmt"),
        Prerequisite::Command("dx"),
        Prerequisite::Command("chromium"),
        Prerequisite::Command("git"),
        Prerequisite::Command("jq"),
        Prerequisite::Command("rg"),
        Prerequisite::Command("awk"),
        Prerequisite::Command("sort"),
        Prerequisite::Command("cmp"),
        Prerequisite::Command("sha256sum"),
        Prerequisite::File("tools/check-browser-persistence-runtime.sh"),
    ];
    if let Err(code) = preflight(
        root,
        PROFILE,
        "runtime",
        "bash tools/check-browser-persistence-runtime.sh",
        REQUIREMENTS,
    ) {
        return code;
    }
    bash(
        root,
        PROFILE,
        "runtime",
        &["tools/check-browser-persistence-runtime.sh"],
    )
}

fn run_browser_application_effects(root: &Path) -> u8 {
    const PROFILE: &str = "browser-application-effects";
    const REQUIREMENTS: &[Prerequisite] = &[
        Prerequisite::Command("bash"),
        Prerequisite::Command("cargo"),
        Prerequisite::Command("rustc"),
        Prerequisite::Command("rustfmt"),
        Prerequisite::Command("dx"),
        Prerequisite::Command("chromium"),
        Prerequisite::Command("git"),
        Prerequisite::Command("jq"),
        Prerequisite::Command("rg"),
        Prerequisite::Command("awk"),
        Prerequisite::Command("sort"),
        Prerequisite::Command("cmp"),
        Prerequisite::Command("sha256sum"),
        Prerequisite::File("tools/check-browser-application-effects.sh"),
    ];
    if let Err(code) = preflight(
        root,
        PROFILE,
        "runtime",
        "bash tools/check-browser-application-effects.sh",
        REQUIREMENTS,
    ) {
        return code;
    }
    bash(
        root,
        PROFILE,
        "runtime",
        &["tools/check-browser-application-effects.sh"],
    )
}

fn run_editor_document_view_evaluation(root: &Path) -> u8 {
    const PROFILE: &str = "editor-document-view-evaluation";
    const REQUIREMENTS: &[Prerequisite] = &[
        Prerequisite::Command("bash"),
        Prerequisite::Command("rustfmt"),
        Prerequisite::Command("cargo"),
        Prerequisite::Command("awk"),
        Prerequisite::Command("cmp"),
        Prerequisite::Command("grep"),
        Prerequisite::Command("jq"),
        Prerequisite::Command("rg"),
        Prerequisite::Command("rustc"),
        Prerequisite::Command("sha256sum"),
        Prerequisite::File("tools/editor-document-view-evaluation.rs"),
        Prerequisite::File("tools/check-editor-document-view-evaluation.sh"),
    ];
    if let Err(code) = preflight(
        root,
        PROFILE,
        "format",
        "rustfmt --edition 2024 --check tools/editor-document-view-evaluation.rs",
        REQUIREMENTS,
    ) {
        return code;
    }
    next!(rustfmt(
        root,
        PROFILE,
        "format",
        &[
            "--edition",
            "2024",
            "--check",
            "tools/editor-document-view-evaluation.rs",
        ]
    ));
    bash(
        root,
        PROFILE,
        "evidence",
        &["tools/check-editor-document-view-evaluation.sh"],
    )
}

fn run_component_inspection_evaluation(root: &Path) -> u8 {
    const PROFILE: &str = "component-inspection-evaluation";
    const REQUIREMENTS: &[Prerequisite] = &[
        Prerequisite::Command("bash"),
        Prerequisite::Command("rustfmt"),
        Prerequisite::Command("cargo"),
        Prerequisite::Command("awk"),
        Prerequisite::Command("cmp"),
        Prerequisite::Command("grep"),
        Prerequisite::Command("rg"),
        Prerequisite::Command("rustc"),
        Prerequisite::Command("sha256sum"),
        Prerequisite::File("tools/component-inspection-evaluation.rs"),
        Prerequisite::File("tools/check-component-inspection-evaluation.sh"),
    ];
    if let Err(code) = preflight(
        root,
        PROFILE,
        "format",
        "rustfmt --edition 2024 --check tools/component-inspection-evaluation.rs",
        REQUIREMENTS,
    ) {
        return code;
    }
    next!(rustfmt(
        root,
        PROFILE,
        "format",
        &[
            "--edition",
            "2024",
            "--check",
            "tools/component-inspection-evaluation.rs",
        ]
    ));
    bash(
        root,
        PROFILE,
        "evidence",
        &["tools/check-component-inspection-evaluation.sh"],
    )
}

fn run_accessibility_evals(root: &Path) -> u8 {
    const PROFILE: &str = "accessibility-evals";
    const REQUIREMENTS: &[Prerequisite] = &[
        Prerequisite::Command("bash"),
        Prerequisite::Command("cargo"),
        Prerequisite::Command("awk"),
        Prerequisite::Command("rg"),
        Prerequisite::Command("sort"),
        Prerequisite::File("tools/check-accessibility-evals.sh"),
        Prerequisite::File("tools/check-elm-widget-default.sh"),
        Prerequisite::File("tools/check-gpucanvas-qualification.sh"),
        Prerequisite::File("tools/check-relax-evaluation.sh"),
        Prerequisite::File("tools/check-spreadsheet-formula-lane-evaluation.sh"),
    ];
    if let Err(code) = preflight(
        root,
        PROFILE,
        "evidence",
        "bash tools/check-accessibility-evals.sh",
        REQUIREMENTS,
    ) {
        return code;
    }
    bash(
        root,
        PROFILE,
        "evidence",
        &["tools/check-accessibility-evals.sh"],
    )
}

fn run_showcase_coverage(root: &Path) -> u8 {
    const PROFILE: &str = "showcase-coverage";
    const REQUIREMENTS: &[Prerequisite] = &[
        Prerequisite::Command("bash"),
        Prerequisite::Command("awk"),
        Prerequisite::Command("find"),
        Prerequisite::Command("grep"),
        Prerequisite::Command("mktemp"),
        Prerequisite::Command("sort"),
        Prerequisite::File("tools/check-showcase-components.sh"),
    ];
    if let Err(code) = preflight(
        root,
        PROFILE,
        "workspace",
        "bash tools/check-showcase-components.sh",
        REQUIREMENTS,
    ) {
        return code;
    }
    bash(
        root,
        PROFILE,
        "workspace",
        &["tools/check-showcase-components.sh"],
    )
}

fn run_quality(root: &Path) -> u8 {
    const PROFILE: &str = "quality";
    const REQUIREMENTS: &[Prerequisite] = &[
        Prerequisite::Command("bash"),
        Prerequisite::Command("cargo"),
        Prerequisite::Command("grep"),
        Prerequisite::Command("sed"),
        Prerequisite::Command("sort"),
        Prerequisite::Command("tr"),
        Prerequisite::Command("wc"),
        Prerequisite::File("tools/pre-commit-octet.sh"),
    ];
    if let Err(code) = preflight(
        root,
        PROFILE,
        "workspace",
        "bash tools/pre-commit-octet.sh",
        REQUIREMENTS,
    ) {
        return code;
    }
    if !command_on_path("cargo-octet") && !command_on_path("nix") {
        return blocked_requirement(
            PROFILE,
            "workspace",
            "bash tools/pre-commit-octet.sh",
            "missing-prerequisite:command:cargo-octet",
            "cargo-octet is not on PATH and nix is unavailable for the ratcore devshell",
        );
    }
    bash(root, PROFILE, "workspace", &["tools/pre-commit-octet.sh"])
}
