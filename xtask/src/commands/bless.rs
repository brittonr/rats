//! `cargo xtask bless [--check] [snapshot|replay|visual|all]`.
//!
//! Registration seam for generated-view regeneration. Target-independent
//! semantic and replay views are written from checked policy; visual captures
//! are never written from a runner whose exact target differs from the
//! artifact binding. `bless` never writes host-portability receipts.

use std::fs;
use std::path::Path;
use std::process::Command;

use ratcore::generated_views::{GeneratedView, VISUAL_MANIFEST_PATH, VisualGoldenBinding};
use rats_verify::host_portability::plan_golden_bless;

use super::CommandSpec as RegisteredCommand;
use crate::context::Context;
use crate::output::{EX_DATAERR, EX_USAGE};
use crate::portability;

const VISUAL_MANIFEST_SCHEMA: &str = "iced.visual-manifest.v1";

/// Command registration.
pub const SPEC: RegisteredCommand = RegisteredCommand {
    name: "bless",
    description: "regenerate generated views, or verify them with --check",
    run,
};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Selection {
    All,
    Snapshot,
    Replay,
    Visual,
    PublicApi,
}

impl Selection {
    fn includes_snapshot(self) -> bool {
        matches!(self, Self::All | Self::Snapshot)
    }

    fn includes_replay(self) -> bool {
        matches!(self, Self::All | Self::Replay)
    }

    fn includes_visual(self) -> bool {
        matches!(self, Self::All | Self::Visual)
    }

    fn includes_public_api(self) -> bool {
        matches!(self, Self::All | Self::PublicApi)
    }
}

fn run(context: &Context, args: &[String]) -> u8 {
    let mut check = false;
    let mut selection = Selection::All;
    let mut selection_given = false;
    for argument in args {
        match argument.as_str() {
            "--check" => {
                if check {
                    eprintln!("bless: --check may be passed once");
                    return EX_USAGE;
                }
                check = true;
            }
            "all" | "snapshot" | "replay" | "visual" | "public-api" => {
                if selection_given {
                    eprintln!("bless: pass one generated-view selection");
                    return EX_USAGE;
                }
                selection = match argument.as_str() {
                    "snapshot" => Selection::Snapshot,
                    "replay" => Selection::Replay,
                    "visual" => Selection::Visual,
                    "public-api" => Selection::PublicApi,
                    _ => Selection::All,
                };
                selection_given = true;
            }
            flag => {
                eprintln!("bless: unknown argument: {flag}");
                eprintln!(
                    "usage: cargo xtask bless [--check] [snapshot|replay|visual|public-api|all]"
                );
                return EX_USAGE;
            }
        }
    }

    let root = context.root();
    let host = match portability::host_target(root) {
        Ok(host) => host,
        Err(error) => {
            eprintln!("bless: {error}");
            return EX_DATAERR;
        }
    };

    let mut views: Vec<GeneratedView> = Vec::new();
    if selection.includes_snapshot() {
        views.extend(rats_verify::generated_views::built_in_semantic_views());
    }
    if selection.includes_replay() {
        views.extend(rats_verify::generated_views::built_in_replay_views());
    }

    let manifest = if selection.includes_visual() {
        match load_visual_manifest(root) {
            Ok(manifest) => Some(manifest),
            Err(error) => {
                eprintln!("bless: {error}");
                return EX_DATAERR;
            }
        }
    } else {
        None
    };
    let bindings = manifest
        .as_ref()
        .map(|manifest| {
            manifest
                .entries
                .iter()
                .map(|entry| VisualGoldenBinding {
                    path: entry.artifact_path.clone(),
                    target_triple: entry.binding.target_triple.clone(),
                })
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    let plan = plan_golden_bless(&host, views, &bindings);

    if check {
        let mut code = check_views(root, &plan, manifest.as_ref(), selection);
        if selection.includes_public_api() {
            let api_code = crate::publication::bless_api(root, true);
            if api_code != 0 && code == 0 {
                code = api_code;
            }
        }
        return code;
    }

    if selection.includes_visual() && !plan.visual_target_matches() {
        for refusal in &plan.visual_refusals {
            eprintln!(
                "bless: refusing visual golden {}: bound to {} but runner is {}",
                refusal.path, refusal.bound_target, refusal.host_target
            );
        }
        return EX_DATAERR;
    }
    if selection.includes_visual() {
        if let Err(error) = regenerate_visuals(root) {
            eprintln!("bless: {error}");
            return EX_DATAERR;
        }
    }
    for view in &plan.views {
        if let Err(error) = portability::write_view(root, &view.path, &view.bytes) {
            eprintln!("bless: {error}");
            return EX_DATAERR;
        }
    }
    if selection.includes_public_api() {
        let code = crate::publication::bless_api(root, false);
        if code != 0 {
            return code;
        }
    }
    println!(
        "bless: wrote {} target-independent views{}{}",
        plan.views.len(),
        if selection.includes_visual() {
            " and regenerated visual captures"
        } else {
            ""
        },
        if plan.views.is_empty() && !selection.includes_visual() {
            " (nothing selected)"
        } else {
            ""
        }
    );
    0
}

fn check_views(
    root: &Path,
    plan: &rats_verify::host_portability::GoldenBlessPlan,
    manifest: Option<&VisualManifest>,
    selection: Selection,
) -> u8 {
    let mut failures = Vec::new();
    for view in &plan.views {
        match fs::read(root.join(&view.path)) {
            Ok(bytes) if bytes == view.bytes => {}
            Ok(_) => failures.push(format!("{} differs from generated bytes", view.path)),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                failures.push(format!("{} is missing", view.path));
            }
            Err(error) => failures.push(format!("{} cannot be read: {error}", view.path)),
        }
    }
    let mut visual_count = 0;
    if selection.includes_visual() {
        if let Some(manifest) = manifest {
            visual_count = manifest.entries.len();
            for entry in &manifest.entries {
                let path = root.join(&entry.artifact_path);
                match fs::read(&path) {
                    Ok(bytes) => {
                        let actual = ratcore::hash::blake3_hex(&bytes);
                        if actual != entry.blake3 {
                            failures.push(format!(
                                "{} bytes {} differ from manifest {}",
                                entry.artifact_path, actual, entry.blake3
                            ));
                        }
                    }
                    Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                        failures.push(format!("{} is missing", entry.artifact_path));
                    }
                    Err(error) => failures.push(format!(
                        "{} cannot be read: {error}",
                        entry.artifact_path
                    )),
                }
            }
        }
    }
    if failures.is_empty() {
        println!(
            "bless --check: {} target-independent views and {} visual artifacts match",
            plan.views.len(),
            visual_count
        );
        0
    } else {
        for failure in &failures {
            eprintln!("bless: drift: {failure}");
        }
        EX_DATAERR
    }
}

#[derive(serde::Deserialize)]
struct VisualManifest {
    schema: String,
    entries: Vec<VisualEntry>,
}

#[derive(serde::Deserialize)]
struct VisualEntry {
    artifact_path: String,
    blake3: String,
    binding: VisualBinding,
}

#[derive(serde::Deserialize)]
struct VisualBinding {
    target_triple: String,
}

fn load_visual_manifest(root: &Path) -> Result<VisualManifest, String> {
    let path = root.join(VISUAL_MANIFEST_PATH);
    let text = fs::read_to_string(&path)
        .map_err(|error| format!("cannot read {VISUAL_MANIFEST_PATH}: {error}"))?;
    let manifest: VisualManifest = serde_json::from_str(&text)
        .map_err(|error| format!("cannot parse {VISUAL_MANIFEST_PATH}: {error}"))?;
    if manifest.schema != VISUAL_MANIFEST_SCHEMA {
        return Err(format!(
            "{VISUAL_MANIFEST_PATH} has schema {} instead of {VISUAL_MANIFEST_SCHEMA}",
            manifest.schema
        ));
    }
    for entry in &manifest.entries {
        if entry.artifact_path.is_empty()
            || !entry.artifact_path.ends_with(".iced-visual.png")
            || entry.blake3.len() != 64
            || !entry
                .blake3
                .bytes()
                .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
            || entry.binding.target_triple.is_empty()
        {
            return Err(format!(
                "{VISUAL_MANIFEST_PATH} has a malformed visual entry: {}",
                entry.artifact_path
            ));
        }
    }
    Ok(manifest)
}

fn regenerate_visuals(root: &Path) -> Result<(), String> {
    println!("bless: regenerating Iced visual captures");
    run_cargo(root, &["--generate-evidence"])?;
    println!("bless: validating regenerated Iced evidence");
    run_cargo(root, &["--validate-evidence"])
}

fn run_cargo(root: &Path, args: &[&str]) -> Result<(), String> {
    let status = Command::new("cargo")
        .args([
            "run",
            "--locked",
            "-p",
            "iced-showcase",
            "--bin",
            "iced-showcase",
            "--",
        ])
        .args(args)
        .current_dir(root)
        .status()
        .map_err(|error| format!("cannot run iced-showcase: {error}"))?;
    if status.success() {
        Ok(())
    } else {
        Err(format!(
            "iced-showcase {} exited with status {}",
            args.join(" "),
            status.code().unwrap_or(-1)
        ))
    }
}
