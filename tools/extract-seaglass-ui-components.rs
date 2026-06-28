#!/usr/bin/env -S nix develop path:./meteorite -c cargo -q -Zscript
//! Loop Seaglass UI components into the Rats/Meteorite workspace.
//!
//! The executable shell reads/writes files. The routing, argument parsing, and
//! source conversion logic are pure so the migration policy is testable without
//! touching either checkout.

use std::env;
use std::fmt;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

const EX_USAGE: u8 = 64;
const EX_DATAERR: u8 = 65;
const SUCCESS: u8 = 0;

const DEFAULT_STAGE_DIR: &str = "target/seaglass-ui-extract";
const SEAGLASS_COMPONENT_DIR: &str = "seaglass-ui/src/components";
const SIBLING_SEAGLASS_DIR: &str = "seaglass/seaglass-ui/src/components";
const SIBLING_RATS_DIR: &str = "rats";
const RATS_MARKER_DIR: &str = "meteorite/crates/met-widgets";
const ROOT_MANIFEST: &str = "Cargo.toml";
const SOURCE_EXTENSION: &str = "rs";
const ROUTE_STATUS_PRESENT: &str = "present";
const ROUTE_STATUS_AUTO: &str = "auto";
const ROUTE_STATUS_MANUAL: &str = "manual";
const ROUTE_STATUS_STAGED: &str = "staged";
const ROUTE_STATUS_APPLIED: &str = "applied";
const ROUTE_STATUS_SKIPPED: &str = "skipped";
const BLOCKER_SEAGLASS_MODEL: &str = "depends on Seaglass model crates";
const BLOCKER_PRIMITIVE_OWNER: &str = "depends on Seaglass primitive owner modules";
const BLOCKER_WEB_PLATFORM: &str = "depends on web platform APIs";
const GENERATED_HEADER: &str =
    "//! Ported from Seaglass by tools/extract-seaglass-ui-components.rs.\n\n";
const FLAG_WITH_VALUE_WIDTH: usize = 2;
const FLAG_VALUE_OFFSET: usize = 1;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Command {
    Inventory,
    Next,
    Loop,
    Stage,
    Apply,
    Help,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum WriteMode {
    DryRun,
    Stage,
    Apply,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum RouteKind {
    Present,
    Auto,
    Manual,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum LibUpdate {
    None,
    LayoutPanel,
    WidgetsSearchableSelectCore,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Route {
    component: &'static str,
    target_crate: &'static str,
    target_file: &'static str,
    kind: RouteKind,
    note: &'static str,
    lib_update: LibUpdate,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Config {
    command: Command,
    write_mode: WriteMode,
    component: Option<String>,
    rats_root: Option<PathBuf>,
    source_dir: Option<PathBuf>,
    stage_dir: PathBuf,
    force: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct AppError {
    code: u8,
    message: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct ConvertedSource {
    contents: String,
    blockers: Vec<&'static str>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct OperationReport {
    component: String,
    target_crate: String,
    target: String,
    status: String,
    note: String,
}

const ROUTES: &[Route] = &[
    Route {
        component: "alert",
        target_crate: "met-widgets",
        target_file: "meteorite/crates/met-widgets/src/alert.rs",
        kind: RouteKind::Present,
        note: "converted widget already exists",
        lib_update: LibUpdate::None,
    },
    Route {
        component: "badge",
        target_crate: "met-widgets",
        target_file: "meteorite/crates/met-widgets/src/badge.rs",
        kind: RouteKind::Present,
        note: "converted widget already exists",
        lib_update: LibUpdate::None,
    },
    Route {
        component: "button",
        target_crate: "met-widgets",
        target_file: "meteorite/crates/met-widgets/src/button.rs",
        kind: RouteKind::Present,
        note: "converted widget already exists",
        lib_update: LibUpdate::None,
    },
    Route {
        component: "card",
        target_crate: "met-widgets",
        target_file: "meteorite/crates/met-widgets/src/card.rs",
        kind: RouteKind::Present,
        note: "converted widget already exists",
        lib_update: LibUpdate::None,
    },
    Route {
        component: "context_menu",
        target_crate: "met-overlay",
        target_file: "meteorite/crates/met-overlay/src/context_menu.rs",
        kind: RouteKind::Present,
        note: "overlay wrapper already exists",
        lib_update: LibUpdate::None,
    },
    Route {
        component: "data_table",
        target_crate: "met-table",
        target_file: "meteorite/crates/met-table/src/table.rs",
        kind: RouteKind::Present,
        note: "ported as table::DataTable",
        lib_update: LibUpdate::None,
    },
    Route {
        component: "divider",
        target_crate: "met-widgets",
        target_file: "meteorite/crates/met-widgets/src/divider.rs",
        kind: RouteKind::Present,
        note: "converted widget already exists",
        lib_update: LibUpdate::None,
    },
    Route {
        component: "form",
        target_crate: "met-widgets",
        target_file: "meteorite/crates/met-widgets/src/form.rs",
        kind: RouteKind::Present,
        note: "converted widget already exists",
        lib_update: LibUpdate::None,
    },
    Route {
        component: "form_field",
        target_crate: "met-widgets",
        target_file: "meteorite/crates/met-widgets/src/form_field.rs",
        kind: RouteKind::Present,
        note: "converted widget already exists",
        lib_update: LibUpdate::None,
    },
    Route {
        component: "grid",
        target_crate: "met-layout",
        target_file: "meteorite/crates/met-layout/src/grid.rs",
        kind: RouteKind::Present,
        note: "layout primitive already exists",
        lib_update: LibUpdate::None,
    },
    Route {
        component: "icon",
        target_crate: "met-widgets",
        target_file: "meteorite/crates/met-widgets/src/icon.rs",
        kind: RouteKind::Present,
        note: "converted widget already exists",
        lib_update: LibUpdate::None,
    },
    Route {
        component: "input",
        target_crate: "met-widgets",
        target_file: "meteorite/crates/met-widgets/src/input.rs",
        kind: RouteKind::Present,
        note: "converted widget already exists",
        lib_update: LibUpdate::None,
    },
    Route {
        component: "loader",
        target_crate: "met-widgets",
        target_file: "meteorite/crates/met-widgets/src/loader.rs",
        kind: RouteKind::Present,
        note: "converted widget already exists",
        lib_update: LibUpdate::None,
    },
    Route {
        component: "modal",
        target_crate: "met-overlay",
        target_file: "meteorite/crates/met-overlay/src/modal.rs",
        kind: RouteKind::Present,
        note: "overlay wrapper already exists",
        lib_update: LibUpdate::None,
    },
    Route {
        component: "panel",
        target_crate: "met-layout",
        target_file: "meteorite/crates/met-layout/src/panel.rs",
        kind: RouteKind::Auto,
        note: "portable Dioxus layout shell",
        lib_update: LibUpdate::LayoutPanel,
    },
    Route {
        component: "parameter_input",
        target_crate: "met-widgets",
        target_file: "meteorite/crates/met-widgets/src/parameter_input.rs",
        kind: RouteKind::Manual,
        note: "requires a Meteorite-owned parameter schema before applying",
        lib_update: LibUpdate::None,
    },
    Route {
        component: "popover",
        target_crate: "met-overlay",
        target_file: "meteorite/crates/met-overlay/src/popover.rs",
        kind: RouteKind::Present,
        note: "overlay wrapper already exists",
        lib_update: LibUpdate::None,
    },
    Route {
        component: "searchable_select",
        target_crate: "met-widgets",
        target_file: "meteorite/crates/met-widgets/src/searchable_select.rs",
        kind: RouteKind::Present,
        note: "converted widget already exists",
        lib_update: LibUpdate::None,
    },
    Route {
        component: "searchable_select_core",
        target_crate: "met-widgets",
        target_file: "meteorite/crates/met-widgets/src/searchable_select_core.rs",
        kind: RouteKind::Auto,
        note: "pure filtering/selection core",
        lib_update: LibUpdate::WidgetsSearchableSelectCore,
    },
    Route {
        component: "select",
        target_crate: "met-widgets",
        target_file: "meteorite/crates/met-widgets/src/select.rs",
        kind: RouteKind::Present,
        note: "converted widget already exists",
        lib_update: LibUpdate::None,
    },
    Route {
        component: "shortcuts_overlay",
        target_crate: "met-overlay",
        target_file: "meteorite/crates/met-overlay/src/shortcuts.rs",
        kind: RouteKind::Present,
        note: "ported as shortcuts overlay",
        lib_update: LibUpdate::None,
    },
    Route {
        component: "spinner",
        target_crate: "met-widgets",
        target_file: "meteorite/crates/met-widgets/src/spinner.rs",
        kind: RouteKind::Present,
        note: "converted widget already exists",
        lib_update: LibUpdate::None,
    },
    Route {
        component: "stack",
        target_crate: "met-layout",
        target_file: "meteorite/crates/met-layout/src/stack.rs",
        kind: RouteKind::Present,
        note: "layout primitive already exists",
        lib_update: LibUpdate::None,
    },
    Route {
        component: "status_badge",
        target_crate: "met-widgets",
        target_file: "meteorite/crates/met-widgets/src/status_badge.rs",
        kind: RouteKind::Present,
        note: "converted widget already exists",
        lib_update: LibUpdate::None,
    },
    Route {
        component: "tabs",
        target_crate: "met-widgets",
        target_file: "meteorite/crates/met-widgets/src/tabs.rs",
        kind: RouteKind::Present,
        note: "converted widget already exists",
        lib_update: LibUpdate::None,
    },
    Route {
        component: "theme_switcher",
        target_crate: "met-widgets",
        target_file: "meteorite/crates/met-widgets/src/theme_switcher.rs",
        kind: RouteKind::Manual,
        note: "requires Meteorite theme-switcher primitive design",
        lib_update: LibUpdate::None,
    },
    Route {
        component: "toast",
        target_crate: "met-overlay",
        target_file: "meteorite/crates/met-overlay/src/toast.rs",
        kind: RouteKind::Present,
        note: "overlay primitive re-export already exists",
        lib_update: LibUpdate::None,
    },
    Route {
        component: "tooltip",
        target_crate: "met-overlay",
        target_file: "meteorite/crates/met-overlay/src/tooltip.rs",
        kind: RouteKind::Present,
        note: "overlay wrapper already exists",
        lib_update: LibUpdate::None,
    },
];

fn main() -> ExitCode {
    let args = env::args().skip(1).collect::<Vec<String>>();
    match run(args, env::current_dir()) {
        Ok(output) => {
            print!("{output}");
            ExitCode::from(SUCCESS)
        }
        Err(error) => {
            eprintln!("{}", error.message);
            ExitCode::from(error.code)
        }
    }
}

fn run(args: Vec<String>, cwd_result: io::Result<PathBuf>) -> Result<String, AppError> {
    let cwd = cwd_result
        .map_err(|err| AppError::data(format!("cannot read current directory: {err}")))?;
    let config = parse_args(&args)?;
    if config.command == Command::Help {
        return Ok(usage());
    }

    let rats_root = resolve_rats_root(config.rats_root.as_deref(), &cwd)?;
    let source_dir = resolve_source_dir(config.source_dir.as_deref(), &rats_root, &cwd)?;
    match config.command {
        Command::Inventory => Ok(render_inventory(&rats_root, &source_dir)),
        Command::Next => Ok(render_next(
            &rats_root,
            &source_dir,
            config.component.as_deref(),
        )),
        Command::Loop | Command::Stage | Command::Apply => {
            execute_loop(&rats_root, &source_dir, &config)
        }
        Command::Help => Ok(usage()),
    }
}

fn parse_args(args: &[String]) -> Result<Config, AppError> {
    let mut index = 0usize;
    let command = if let Some(first) = args.first() {
        match first.as_str() {
            "inventory" => {
                index += 1;
                Command::Inventory
            }
            "next" => {
                index += 1;
                Command::Next
            }
            "loop" => {
                index += 1;
                Command::Loop
            }
            "stage" => {
                index += 1;
                Command::Stage
            }
            "apply" => {
                index += 1;
                Command::Apply
            }
            "help" | "--help" | "-h" => {
                index += 1;
                Command::Help
            }
            other if other.starts_with('-') => Command::Inventory,
            other => {
                return Err(AppError::usage(format!(
                    "unknown command '{other}'\n\n{}",
                    usage()
                )));
            }
        }
    } else {
        Command::Inventory
    };

    let mut write_mode = match command {
        Command::Stage => WriteMode::Stage,
        Command::Apply => WriteMode::Apply,
        _ => WriteMode::DryRun,
    };
    let mut component = None;
    let mut rats_root = None;
    let mut source_dir = None;
    let mut stage_dir = PathBuf::from(DEFAULT_STAGE_DIR);
    let mut force = false;

    while let Some(arg) = args.get(index) {
        match arg.as_str() {
            "--stage" => {
                write_mode = WriteMode::Stage;
                index += 1;
            }
            "--apply" => {
                write_mode = WriteMode::Apply;
                index += 1;
            }
            "--dry-run" => {
                write_mode = WriteMode::DryRun;
                index += 1;
            }
            "--force" => {
                force = true;
                index += 1;
            }
            "--component" => {
                let value = required_value(args, index, "--component")?;
                component = Some(value.to_string());
                index += FLAG_WITH_VALUE_WIDTH;
            }
            "--rats-root" => {
                let value = required_value(args, index, "--rats-root")?;
                rats_root = Some(PathBuf::from(value));
                index += FLAG_WITH_VALUE_WIDTH;
            }
            "--source" => {
                let value = required_value(args, index, "--source")?;
                source_dir = Some(PathBuf::from(value));
                index += FLAG_WITH_VALUE_WIDTH;
            }
            "--stage-dir" => {
                let value = required_value(args, index, "--stage-dir")?;
                stage_dir = PathBuf::from(value);
                index += FLAG_WITH_VALUE_WIDTH;
            }
            other => {
                return Err(AppError::usage(format!(
                    "unknown option '{other}'\n\n{}",
                    usage()
                )));
            }
        }
    }

    Ok(Config {
        command,
        write_mode,
        component,
        rats_root,
        source_dir,
        stage_dir,
        force,
    })
}

fn required_value<'a>(args: &'a [String], index: usize, flag: &str) -> Result<&'a str, AppError> {
    let value_index = index + FLAG_VALUE_OFFSET;
    match args.get(value_index) {
        Some(value) if !value.starts_with('-') => Ok(value.as_str()),
        _ => Err(AppError::usage(format!("{flag} requires a value"))),
    }
}

fn usage() -> String {
    "Usage:\n  tools/extract-seaglass-ui-components inventory [--rats-root PATH] [--source PATH]\n  tools/extract-seaglass-ui-components next [--component NAME]\n  tools/extract-seaglass-ui-components loop [--dry-run|--stage|--apply] [--component NAME] [--force]\n  tools/extract-seaglass-ui-components stage [--component NAME]\n  tools/extract-seaglass-ui-components apply --component NAME [--force]\n\nDefault source is the sibling Seaglass checkout; default target is the sibling/current Rats checkout.\n".to_string()
}

fn resolve_rats_root(explicit: Option<&Path>, cwd: &Path) -> Result<PathBuf, AppError> {
    if let Some(path) = explicit {
        return require_rats_root(path);
    }
    if let Some(root) = find_rats_root(cwd) {
        return Ok(root);
    }
    if let Some(parent) = cwd.parent() {
        let sibling = parent.join(SIBLING_RATS_DIR);
        if is_rats_root(&sibling) {
            return Ok(sibling);
        }
    }
    Err(AppError::data(
        "cannot locate Rats root; pass --rats-root ../rats".to_string(),
    ))
}

fn require_rats_root(path: &Path) -> Result<PathBuf, AppError> {
    if is_rats_root(path) {
        Ok(path.to_path_buf())
    } else {
        Err(AppError::data(format!(
            "not a Rats root: {}",
            path.display()
        )))
    }
}

fn find_rats_root(start: &Path) -> Option<PathBuf> {
    let mut current = Some(start);
    while let Some(path) = current {
        if is_rats_root(path) {
            return Some(path.to_path_buf());
        }
        current = path.parent();
    }
    None
}

fn is_rats_root(path: &Path) -> bool {
    path.join(ROOT_MANIFEST).is_file() && path.join(RATS_MARKER_DIR).is_dir()
}

fn resolve_source_dir(
    explicit: Option<&Path>,
    rats_root: &Path,
    cwd: &Path,
) -> Result<PathBuf, AppError> {
    if let Some(path) = explicit {
        return require_source_dir(path);
    }
    if cwd.join(SEAGLASS_COMPONENT_DIR).is_dir() {
        return Ok(cwd.join(SEAGLASS_COMPONENT_DIR));
    }
    if let Some(parent) = rats_root.parent() {
        let sibling = parent.join(SIBLING_SEAGLASS_DIR);
        if sibling.is_dir() {
            return Ok(sibling);
        }
    }
    Err(AppError::data(
        "cannot locate Seaglass component directory; pass --source ../seaglass/seaglass-ui/src/components".to_string(),
    ))
}

fn require_source_dir(path: &Path) -> Result<PathBuf, AppError> {
    if path.is_dir() {
        Ok(path.to_path_buf())
    } else {
        Err(AppError::data(format!(
            "not a Seaglass component directory: {}",
            path.display()
        )))
    }
}

fn render_inventory(rats_root: &Path, source_dir: &Path) -> String {
    let mut rows = Vec::new();
    for route in ROUTES {
        let source_exists = source_path(source_dir, route).is_file();
        let target_exists = rats_root.join(route.target_file).is_file();
        let status = route_status(route, source_exists, target_exists);
        rows.push(OperationReport {
            component: route.component.to_string(),
            target_crate: route.target_crate.to_string(),
            target: route.target_file.to_string(),
            status,
            note: route.note.to_string(),
        });
    }
    render_reports(&rows)
}

fn render_next(rats_root: &Path, source_dir: &Path, component: Option<&str>) -> String {
    let routes = selected_routes(component);
    let Some(route) = routes
        .into_iter()
        .find(|route| next_candidate(rats_root, source_dir, route))
    else {
        return "No pending auto-apply candidates. Manual routes can still be staged for review.\n"
            .to_string();
    };
    format!(
        "Next candidate: {} -> {} ({})\nRun: tools/extract-seaglass-ui-components apply --component {}\n",
        route.component, route.target_file, route.note, route.component
    )
}

fn next_candidate(rats_root: &Path, source_dir: &Path, route: &Route) -> bool {
    route.kind == RouteKind::Auto
        && source_path(source_dir, route).is_file()
        && !rats_root.join(route.target_file).is_file()
}

fn selected_routes(component: Option<&str>) -> Vec<&'static Route> {
    match component {
        Some(name) => ROUTES
            .iter()
            .filter(|route| route.component == name)
            .collect(),
        None => ROUTES.iter().collect(),
    }
}

fn route_status(route: &Route, source_exists: bool, target_exists: bool) -> String {
    if !source_exists {
        return "source-missing".to_string();
    }
    match route.kind {
        RouteKind::Present => {
            if target_exists {
                ROUTE_STATUS_PRESENT.to_string()
            } else {
                "target-missing".to_string()
            }
        }
        RouteKind::Auto => {
            if target_exists {
                "auto-present".to_string()
            } else {
                ROUTE_STATUS_AUTO.to_string()
            }
        }
        RouteKind::Manual => ROUTE_STATUS_MANUAL.to_string(),
    }
}

fn execute_loop(rats_root: &Path, source_dir: &Path, config: &Config) -> Result<String, AppError> {
    let routes = selected_routes(config.component.as_deref());
    if routes.is_empty() {
        let component = config.component.as_deref().unwrap_or("<none>");
        return Err(AppError::usage(format!("unknown component '{component}'")));
    }
    if config.command == Command::Apply && config.component.is_none() {
        return Err(AppError::usage(
            "apply requires --component NAME; use loop --apply to apply every auto candidate"
                .to_string(),
        ));
    }

    let mut reports = Vec::new();
    for route in routes {
        let report = execute_route(rats_root, source_dir, config, route)?;
        reports.push(report);
    }
    Ok(render_reports(&reports))
}

fn execute_route(
    rats_root: &Path,
    source_dir: &Path,
    config: &Config,
    route: &Route,
) -> Result<OperationReport, AppError> {
    let source = source_path(source_dir, route);
    if !source.is_file() {
        return Ok(report(
            route,
            "source-missing",
            source.display().to_string(),
        ));
    }

    match route.kind {
        RouteKind::Present => Ok(report(route, ROUTE_STATUS_SKIPPED, route.note.to_string())),
        RouteKind::Manual => execute_manual_route(rats_root, source_dir, config, route),
        RouteKind::Auto => execute_auto_route(rats_root, source_dir, config, route),
    }
}

fn execute_manual_route(
    rats_root: &Path,
    source_dir: &Path,
    config: &Config,
    route: &Route,
) -> Result<OperationReport, AppError> {
    if config.write_mode == WriteMode::Apply {
        return Ok(report(
            route,
            ROUTE_STATUS_SKIPPED,
            "manual route: stage first, design target-owned model, then apply by hand".to_string(),
        ));
    }
    if config.write_mode == WriteMode::Stage {
        let converted = converted_source(source_dir, route)?;
        let target = stage_path(rats_root, &config.stage_dir, route);
        write_new_or_forced(&target, &converted.contents, config.force)?;
        return Ok(report(
            route,
            ROUTE_STATUS_STAGED,
            format!(
                "{}; blockers: {}",
                target.display(),
                join_blockers(&converted.blockers)
            ),
        ));
    }
    Ok(report(route, ROUTE_STATUS_MANUAL, route.note.to_string()))
}

fn execute_auto_route(
    rats_root: &Path,
    source_dir: &Path,
    config: &Config,
    route: &Route,
) -> Result<OperationReport, AppError> {
    let converted = converted_source(source_dir, route)?;
    if !converted.blockers.is_empty() {
        return Ok(report(
            route,
            ROUTE_STATUS_SKIPPED,
            format!(
                "unexpected blockers: {}",
                join_blockers(&converted.blockers)
            ),
        ));
    }

    match config.write_mode {
        WriteMode::DryRun => Ok(report(route, ROUTE_STATUS_AUTO, route.note.to_string())),
        WriteMode::Stage => {
            let target = stage_path(rats_root, &config.stage_dir, route);
            write_new_or_forced(&target, &converted.contents, config.force)?;
            Ok(report(
                route,
                ROUTE_STATUS_STAGED,
                target.display().to_string(),
            ))
        }
        WriteMode::Apply => {
            let target = rats_root.join(route.target_file);
            write_new_or_forced(&target, &converted.contents, config.force)?;
            apply_lib_update(rats_root, route.lib_update)?;
            Ok(report(
                route,
                ROUTE_STATUS_APPLIED,
                target.display().to_string(),
            ))
        }
    }
}

fn report(route: &Route, status: &str, note: String) -> OperationReport {
    OperationReport {
        component: route.component.to_string(),
        target_crate: route.target_crate.to_string(),
        target: route.target_file.to_string(),
        status: status.to_string(),
        note,
    }
}

fn source_path(source_dir: &Path, route: &Route) -> PathBuf {
    source_dir.join(format!("{}.{}", route.component, SOURCE_EXTENSION))
}

fn stage_path(rats_root: &Path, stage_dir: &Path, route: &Route) -> PathBuf {
    let stage_root = if stage_dir.is_absolute() {
        stage_dir.to_path_buf()
    } else {
        rats_root.join(stage_dir)
    };
    stage_root.join(route.target_file)
}

fn converted_source(source_dir: &Path, route: &Route) -> Result<ConvertedSource, AppError> {
    let path = source_path(source_dir, route);
    let source = fs::read_to_string(&path)
        .map_err(|err| AppError::data(format!("cannot read source {}: {err}", path.display())))?;
    Ok(convert_source(route, &source))
}

fn convert_source(route: &Route, source: &str) -> ConvertedSource {
    let mut text = source.replace("crate::components::", "crate::");
    if route.component == "panel" {
        text = convert_panel_classes(&text);
    }
    let contents = format!("{GENERATED_HEADER}{text}");
    ConvertedSource {
        contents,
        blockers: detect_blockers(source),
    }
}

fn convert_panel_classes(source: &str) -> String {
    source
        .replace(
            "use dioxus::prelude::*;\n",
            "use dioxus::prelude::*;\n\nconst PANEL_CLASS: &str = \"met-panel\";\nconst PANEL_SHADOW_CLASS: &str = \"met-panel-shadow\";\n\nfn panel_classes(has_shadow: bool, class: &str) -> String {\n    let mut classes = vec![PANEL_CLASS];\n    if has_shadow {\n        classes.push(PANEL_SHADOW_CLASS);\n    }\n    if !class.is_empty() {\n        classes.push(class);\n    }\n    classes.join(\" \")\n}\n",
        )
        .replace("shadow-print", "met-panel-shadow")
        .replace(
            "let shadow_class = if props.has_shadow { \"met-panel-shadow\" } else { \"\" };",
            "let classes = panel_classes(props.has_shadow, &props.class);",
        )
        .replace(
            "class: \"panel {shadow_class} {props.class}\"",
            "class: \"{classes}\"",
        )
        .replace("panel-header", "met-panel-header")
        .replace("panel-title", "met-panel-title")
        .replace("panel-body", "met-panel-body")
}

fn detect_blockers(source: &str) -> Vec<&'static str> {
    let mut blockers = Vec::new();
    if source.contains("seaglass_") || source.contains("seaglass-") {
        blockers.push(BLOCKER_SEAGLASS_MODEL);
    }
    if source.contains("crate::primitives") {
        blockers.push(BLOCKER_PRIMITIVE_OWNER);
    }
    if source.contains("web_sys") || source.contains("wasm_bindgen") || source.contains("js_sys") {
        blockers.push(BLOCKER_WEB_PLATFORM);
    }
    blockers
}

fn join_blockers(blockers: &[&str]) -> String {
    if blockers.is_empty() {
        return "none".to_string();
    }
    blockers.join(", ")
}

fn write_new_or_forced(path: &Path, contents: &str, force: bool) -> Result<(), AppError> {
    if path.exists() && !force {
        return Err(AppError::data(format!(
            "refusing to overwrite {}; pass --force to replace it",
            path.display()
        )));
    }
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|err| {
            AppError::data(format!(
                "cannot create directory {}: {err}",
                parent.display()
            ))
        })?;
    }
    fs::write(path, contents)
        .map_err(|err| AppError::data(format!("cannot write {}: {err}", path.display())))
}

fn apply_lib_update(rats_root: &Path, update: LibUpdate) -> Result<(), AppError> {
    match update {
        LibUpdate::None => Ok(()),
        LibUpdate::LayoutPanel => {
            let path = rats_root.join("meteorite/crates/met-layout/src/lib.rs");
            update_lib_file(
                &path,
                &[
                    InsertRule::after("pub mod grid;", "pub mod panel;"),
                    InsertRule::after("pub use grid::Grid;", "pub use panel::Panel;"),
                ],
            )
        }
        LibUpdate::WidgetsSearchableSelectCore => {
            let path = rats_root.join("meteorite/crates/met-widgets/src/lib.rs");
            update_lib_file(
                &path,
                &[
                    InsertRule::after(
                        "pub mod searchable_select;",
                        "pub mod searchable_select_core;",
                    ),
                    InsertRule::after(
                        "pub use searchable_select::SearchableSelect;",
                        "pub use searchable_select_core::{\n    filter_options as filter_search_options, preferred_enter_selection, should_show_dropdown,\n};",
                    ),
                ],
            )
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct InsertRule<'a> {
    anchor: &'a str,
    insertion: &'a str,
}

impl<'a> InsertRule<'a> {
    fn after(anchor: &'a str, insertion: &'a str) -> Self {
        Self { anchor, insertion }
    }
}

fn update_lib_file(path: &Path, rules: &[InsertRule<'_>]) -> Result<(), AppError> {
    let original = fs::read_to_string(path)
        .map_err(|err| AppError::data(format!("cannot read {}: {err}", path.display())))?;
    let updated = apply_insert_rules(&original, rules)?;
    if updated != original {
        fs::write(path, updated)
            .map_err(|err| AppError::data(format!("cannot write {}: {err}", path.display())))?;
    }
    Ok(())
}

fn apply_insert_rules(source: &str, rules: &[InsertRule<'_>]) -> Result<String, AppError> {
    let mut result = source.to_string();
    for rule in rules {
        result = insert_after_once(&result, rule.anchor, rule.insertion)?;
    }
    Ok(result)
}

fn insert_after_once(source: &str, anchor: &str, insertion: &str) -> Result<String, AppError> {
    if source.contains(insertion) {
        return Ok(source.to_string());
    }
    let mut output = String::new();
    let mut inserted = false;
    for line in source.lines() {
        output.push_str(line);
        output.push('\n');
        if line.trim() == anchor && !inserted {
            output.push_str(insertion);
            output.push('\n');
            inserted = true;
        }
    }
    if inserted {
        Ok(output)
    } else {
        Err(AppError::data(format!(
            "missing insertion anchor '{anchor}'"
        )))
    }
}

fn render_reports(reports: &[OperationReport]) -> String {
    let mut output = String::from(
        "| component | target crate | status | target/note |\n| --- | --- | --- | --- |\n",
    );
    for report in reports {
        output.push_str("| ");
        output.push_str(&escape_cell(&report.component));
        output.push_str(" | ");
        output.push_str(&escape_cell(&report.target_crate));
        output.push_str(" | ");
        output.push_str(&escape_cell(&report.status));
        output.push_str(" | ");
        output.push_str(&escape_cell(&format!(
            "{} — {}",
            report.target, report.note
        )));
        output.push_str(" |\n");
    }
    output
}

fn escape_cell(value: &str) -> String {
    value.replace('|', "\\|").replace('\n', "<br>")
}

impl AppError {
    fn usage(message: String) -> Self {
        Self {
            code: EX_USAGE,
            message,
        }
    }

    fn data(message: String) -> Self {
        Self {
            code: EX_DATAERR,
            message,
        }
    }
}

impl fmt::Display for RouteKind {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let text = match self {
            RouteKind::Present => ROUTE_STATUS_PRESENT,
            RouteKind::Auto => ROUTE_STATUS_AUTO,
            RouteKind::Manual => ROUTE_STATUS_MANUAL,
        };
        formatter.write_str(text)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const PANEL_SOURCE: &str = r#"use dioxus::prelude::*;

#[component]
pub fn Panel(props: PanelProps) -> Element {
    let shadow_class = if props.has_shadow { "shadow-print" } else { "" };
    rsx! {
        div {
            class: "panel {shadow_class} {props.class}",
            div { class: "panel-header", h3 { class: "panel-title", "Title" } }
            div { class: "panel-body", {props.children} }
        }
    }
}
"#;

    #[test]
    fn parse_inventory_defaults_to_dry_run() {
        let config = parse_args(&[]).expect("empty args should parse");

        assert_eq!(config.command, Command::Inventory);
        assert_eq!(config.write_mode, WriteMode::DryRun);
    }

    #[test]
    fn parse_apply_component_sets_apply_mode() {
        let args = vec![
            "apply".to_string(),
            "--component".to_string(),
            "panel".to_string(),
        ];
        let config = parse_args(&args).expect("apply args should parse");

        assert_eq!(config.command, Command::Apply);
        assert_eq!(config.write_mode, WriteMode::Apply);
        assert_eq!(config.component.as_deref(), Some("panel"));
    }

    #[test]
    fn parse_unknown_option_is_negative_case() {
        let args = vec!["inventory".to_string(), "--bogus".to_string()];
        let error = parse_args(&args).expect_err("unknown option must fail");

        assert_eq!(error.code, EX_USAGE);
        assert!(error.message.contains("unknown option"));
    }

    #[test]
    fn selected_route_finds_known_component() {
        let routes = selected_routes(Some("panel"));

        assert_eq!(routes.len(), 1usize);
        assert_eq!(routes[0].component, "panel");
        assert_eq!(routes[0].kind, RouteKind::Auto);
    }

    #[test]
    fn selected_route_rejects_unknown_component() {
        let routes = selected_routes(Some("unknown"));

        assert!(routes.is_empty());
    }

    #[test]
    fn panel_conversion_renames_classes() {
        let route = selected_routes(Some("panel"))[0];
        let converted = convert_source(route, PANEL_SOURCE);

        assert!(converted.contents.contains("met-panel-shadow"));
        assert!(converted.contents.contains("panel_classes"));
        assert!(converted.contents.contains("class: \"{classes}\""));
        assert!(converted.contents.contains("met-panel-header"));
        assert!(converted.blockers.is_empty());
    }

    #[test]
    fn blocker_detection_flags_seaglass_dependencies() {
        let source = "use seaglass_registry_model::ParameterDef;";
        let blockers = detect_blockers(source);

        assert_eq!(blockers, vec![BLOCKER_SEAGLASS_MODEL]);
    }

    #[test]
    fn insert_after_once_adds_missing_line() {
        let source = "pub mod grid;\npub mod sidebar;\n";
        let updated =
            insert_after_once(source, "pub mod grid;", "pub mod panel;").expect("anchor exists");

        assert_eq!(updated, "pub mod grid;\npub mod panel;\npub mod sidebar;\n");
    }

    #[test]
    fn insert_after_once_is_idempotent() {
        let source = "pub mod grid;\npub mod panel;\n";
        let updated = insert_after_once(source, "pub mod grid;", "pub mod panel;")
            .expect("already inserted is ok");

        assert_eq!(updated, source);
    }

    #[test]
    fn insert_after_once_reports_missing_anchor() {
        let source = "pub mod sidebar;\n";
        let error = insert_after_once(source, "pub mod grid;", "pub mod panel;")
            .expect_err("missing anchor must fail");

        assert_eq!(error.code, EX_DATAERR);
        assert!(error.message.contains("missing insertion anchor"));
    }
}
