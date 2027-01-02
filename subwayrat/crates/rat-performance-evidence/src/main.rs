use std::env;
use std::fs;
use std::hint::black_box;
use std::path::Path;
use std::time::{Duration, Instant};

use rat_editor::Editor;
use rat_starter::{Action, Message, Model};
use rat_table::{DataTable, DataTableStyle};
use rat_tree::{NodeId, SimpleTree, Tree, TreeState};
use ratatui::Terminal;
use ratatui::backend::TestBackend;
use ratatui::buffer::Buffer;
use ratatui::layout::{Position, Rect};
use ratatui::style::Color;
use ratatui::widgets::{Block, Paragraph, StatefulWidget};
use serde_json::{Value, json};

const WARM_UPS: usize = 2;
const SAMPLES: usize = 9;
const MIN_SAMPLES: usize = 7;
const DISPERSION_LIMIT_PERCENT: u64 = 500;
const SAMPLE_TIMEOUT: Duration = Duration::from_secs(5);
const MAX_SCENARIOS: usize = 16;
const MAX_WORK_UNITS: u64 = 100_000;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum EvidenceRole {
    Pure,
    LinuxTerminal,
}

#[derive(Clone, Copy, Debug)]
struct Scenario {
    id: &'static str,
    action: &'static str,
    dataset: &'static str,
    work_units: u64,
    role: EvidenceRole,
    executes_effects: bool,
}

const NATIVE_SCENARIOS: &[Scenario] = &[
    Scenario {
        id: "core.action-registry-transition",
        action: "materialize Ratcore action-registry projections",
        dataset: "ratcore-actions-1000-v1",
        work_units: 1_000,
        role: EvidenceRole::Pure,
        executes_effects: false,
    },
    Scenario {
        id: "core.replay-script",
        action: "replay a fixed Ratcore tree-navigation script",
        dataset: "ratcore-tree-replay-v1",
        work_units: 1_200,
        role: EvidenceRole::Pure,
        executes_effects: false,
    },
    Scenario {
        id: "collection.table-materialize",
        action: "materialize a large reusable data table",
        dataset: "synthetic-table-2000x6-v1",
        work_units: 12_000,
        role: EvidenceRole::Pure,
        executes_effects: false,
    },
    Scenario {
        id: "terminal.table-render",
        action: "render a large reusable table viewport",
        dataset: "synthetic-table-2000x6-v1",
        work_units: 2_000,
        role: EvidenceRole::LinuxTerminal,
        executes_effects: false,
    },
    Scenario {
        id: "terminal.tree-render",
        action: "materialize and render a large reusable tree",
        dataset: "synthetic-tree-2000-v1",
        work_units: 2_000,
        role: EvidenceRole::LinuxTerminal,
        executes_effects: false,
    },
    Scenario {
        id: "terminal.editor-input-render",
        action: "apply bounded editor input and render selection",
        dataset: "synthetic-editor-512-v1",
        work_units: 512,
        role: EvidenceRole::LinuxTerminal,
        executes_effects: false,
    },
    Scenario {
        id: "terminal.starter-shell",
        action: "accept and render the Linux starter projection",
        dataset: "starter-shell-120x40-v1",
        work_units: 1_000,
        role: EvidenceRole::LinuxTerminal,
        executes_effects: false,
    },
];

fn main() -> Result<(), String> {
    let args: Vec<String> = env::args().collect();
    match args.get(1).map(String::as_str) {
        Some("self-check") if args.len() == 2 => self_check(),
        Some("native") if args.len() == 3 => run_native(Path::new(&args[2])),
        Some("gate-native") if args.len() == 5 => gate_native(
            Path::new(&args[2]),
            Path::new(&args[3]),
            Path::new(&args[4]),
        ),
        Some("evaluate-browser") if args.len() == 4 => {
            evaluate_browser(Path::new(&args[2]), Path::new(&args[3]))
        }
        Some("gate-browser") if args.len() == 5 => gate_browser(
            Path::new(&args[2]),
            Path::new(&args[3]),
            Path::new(&args[4]),
        ),
        Some("telemetry") if args.len() == 4 => {
            run_telemetry(Path::new(&args[2]), Path::new(&args[3]))
        }
        _ => Err("usage: performance-evidence-harness <self-check|native OUT|gate-native CURRENT BASELINE BUDGETS|evaluate-browser SAMPLES OUT|gate-browser CURRENT BASELINE BUDGETS|telemetry BOTTLENECKS_OUT OTLP_OUT>".into()),
    }
}

fn self_check() -> Result<(), String> {
    validate_inventory(NATIVE_SCENARIOS)?;
    let invalid = Scenario {
        id: "",
        action: "",
        dataset: "",
        work_units: 0,
        role: EvidenceRole::Pure,
        executes_effects: true,
    };
    if validate_inventory(&[invalid]).is_ok() {
        return Err("malformed scenario seed passed".into());
    }
    if evaluate_samples(&[10, 11, 12], 100).is_ok() {
        return Err("undersampled timing seed passed".into());
    }
    if evaluate_samples(&[1, 1, 1, 1, 1, 1, 1000], 2_000).is_ok() {
        return Err("high-dispersion timing seed passed".into());
    }
    if evaluate_samples(&[10, 10, 10, 10, 10, 10, 10], 9).is_ok() {
        return Err("over-budget timing seed passed".into());
    }
    println!("performance scenario/protocol failure seeds passed");
    Ok(())
}

fn validate_inventory(scenarios: &[Scenario]) -> Result<(), String> {
    if scenarios.is_empty() || scenarios.len() > MAX_SCENARIOS {
        return Err("scenario inventory is empty or unbounded".into());
    }
    let mut ids = std::collections::BTreeSet::new();
    for scenario in scenarios {
        if scenario.id.is_empty()
            || scenario.action.is_empty()
            || scenario.dataset.is_empty()
            || scenario.work_units == 0
            || scenario.work_units > MAX_WORK_UNITS
            || scenario.executes_effects
            || !ids.insert(scenario.id)
        {
            return Err(format!("invalid performance scenario: {}", scenario.id));
        }
    }
    Ok(())
}

fn run_telemetry(bottlenecks_path: &Path, otlp_path: &Path) -> Result<(), String> {
    validate_inventory(NATIVE_SCENARIOS)?;
    let (run_result, handle) =
        rats_telemetry::capture_scoped("rats-performance-e2e", rats_telemetry::MAX_RECORDED_SPANS, || -> Result<(), String> {
            for _ in 0..5 {
                {
                    let _s = tracing::info_span!("core.action_registry", component = "ratcore").entered();
                    let _ = black_box(action_registry_transition()?);
                }
                {
                    let _s = tracing::info_span!("core.replay_script", component = "ratcore").entered();
                    let _ = black_box(replay_script()?);
                }
                {
                    let _s = tracing::info_span!("collection.table_materialize", component = "rat-table").entered();
                    let _ = black_box(table_materialize()?);
                }
                {
                    let _s = tracing::info_span!("tui.frame", component = "rat-table", scenario = "table-render").entered();
                    let _ = black_box(table_render()?);
                }
                {
                    let _s = tracing::info_span!("tui.frame", component = "rat-tree", scenario = "tree-render").entered();
                    let _ = black_box(tree_render()?);
                }
                {
                    let _s = tracing::info_span!("tui.frame", component = "rat-editor", scenario = "editor-input-render").entered();
                    let _ = black_box(editor_input_render()?);
                }
                {
                    let _s = tracing::info_span!("tui.frame", component = "rat-starter", scenario = "starter-shell").entered();
                    let _ = black_box(starter_shell_render()?);
                }
            }
            // Also capture splat-core e2e component breakdown (100k Gaussian cloud @ 80x48).
            let scene = splat_core::fixture::gaussian_cloud(7, 100_000);
            let camera = splat_core::OrbitCamera::default().camera();
            let viewport = splat_core::Viewport::new(80, 48);
            let options = splat_core::RenderOptions {
                lod: Some(splat_core::LodOptions::for_target(splat_core::LodTarget::Desktop)),
                ..splat_core::RenderOptions::default()
            };
            for _ in 0..3 {
                let image = splat_core::render_scene(&scene, &camera, viewport, &options)
                    .map_err(|err| format!("splat telemetry render failed: {err}"))?;
                black_box(image);
            }
            Ok(())
        });
    run_result?;
    let report = handle.bottleneck_report();
    let report_json =
        serde_json::to_value(&report).map_err(|err| format!("serialize bottleneck report: {err}"))?;
    write_json(bottlenecks_path, &report_json)?;
    write_json(otlp_path, &handle.to_otlp_json())?;
    Ok(())
}

fn run_native(path: &Path) -> Result<(), String> {
    validate_inventory(NATIVE_SCENARIOS)?;
    let mut reports = Vec::new();
    for scenario in NATIVE_SCENARIOS {
        let report = match scenario.id {
            "core.action-registry-transition" => measure(*scenario, action_registry_transition),
            "core.replay-script" => measure(*scenario, replay_script),
            "collection.table-materialize" => measure(*scenario, table_materialize),
            "terminal.table-render" => measure(*scenario, table_render),
            "terminal.tree-render" => measure(*scenario, tree_render),
            "terminal.editor-input-render" => measure(*scenario, editor_input_render),
            "terminal.starter-shell" => measure(*scenario, starter_shell_render),
            _ => return Err(format!("missing scenario adapter: {}", scenario.id)),
        }?;
        reports.push(report);
    }
    let report = json!({
        "schema": "rats.performance.native.v1",
        "status": "pass",
        "profile": "release",
        "runner": env::var("RATS_RUNNER").unwrap_or_else(|_| "linux-x86_64".into()),
        "rustc": env::var("RATS_RUSTC").unwrap_or_else(|_| "unknown".into()),
        "source_hash": required_env("RATS_SOURCE_HASH")?,
        "warm_ups": WARM_UPS,
        "sample_count": SAMPLES,
        "statistic": "median-and-p95-microseconds",
        "dispersion_limit_percent": DISPERSION_LIMIT_PERCENT,
        "sample_timeout_ms": SAMPLE_TIMEOUT.as_millis(),
        "scenarios": reports,
        "non_claims": ["not another host or build profile", "not effects, PTY lifecycle, browser, GPU, battery, network, or downstream evidence", "not superiority over another framework"]
    });
    write_json(path, &report)
}

fn measure<F>(scenario: Scenario, mut workload: F) -> Result<Value, String>
where
    F: FnMut() -> Result<(u64, String), String>,
{
    let mut expected_hash = None;
    for _ in 0..WARM_UPS {
        let (_, output) = workload()?;
        expected_hash = Some(hash(output.as_bytes()));
    }
    let mut samples = Vec::with_capacity(SAMPLES);
    let mut accepted_work = 0;
    for _ in 0..SAMPLES {
        let started = Instant::now();
        let (accepted, output) = workload()?;
        black_box(&output);
        let elapsed = started.elapsed();
        if elapsed > SAMPLE_TIMEOUT {
            return Err(format!("scenario timed out: {}", scenario.id));
        }
        let output_hash = hash(output.as_bytes());
        if expected_hash.as_ref() != Some(&output_hash) {
            return Err(format!(
                "semantic output changed while timing: {}",
                scenario.id
            ));
        }
        accepted_work = accepted;
        samples.push(
            u64::try_from(elapsed.as_micros())
                .unwrap_or(u64::MAX)
                .max(1),
        );
    }
    let statistics = evaluate_samples(&samples, u64::MAX)?;
    Ok(json!({
        "id": scenario.id,
        "action": scenario.action,
        "dataset": scenario.dataset,
        "scenario_hash": scenario_hash(&scenario),
        "evidence_role": format!("{:?}", scenario.role).to_ascii_lowercase(),
        "work_units": scenario.work_units,
        "accepted_work": accepted_work,
        "semantic_hash": expected_hash.expect("warm-up hash"),
        "samples_us": samples,
        "median_us": statistics.0,
        "p95_us": statistics.1,
        "dispersion_percent": statistics.2,
        "status": "pass"
    }))
}

fn evaluate_samples(samples: &[u64], ceiling: u64) -> Result<(u64, u64, u64), String> {
    if samples.len() < MIN_SAMPLES {
        return Err("insufficient timing samples".into());
    }
    let mut sorted = samples.to_vec();
    sorted.sort_unstable();
    let median = sorted[sorted.len() / 2];
    let p95_index = (sorted.len() * 95).div_ceil(100).saturating_sub(1);
    let p95 = sorted[p95_index];
    let minimum = sorted[0];
    let dispersion = p95.saturating_sub(minimum).saturating_mul(100) / median.max(1);
    if dispersion > DISPERSION_LIMIT_PERCENT {
        return Err(format!("timing dispersion is excessive: {dispersion}%"));
    }
    if p95 > ceiling {
        return Err(format!("p95 {p95} exceeds ceiling {ceiling}"));
    }
    Ok((median, p95, dispersion))
}

fn action_registry_transition() -> Result<(u64, String), String> {
    use ratcore::action_registry::{
        ActiveBindingLayer, ActionDescriptor, ActionSource, BindingCatalogBuilder,
        RendererKeyCapabilities, accept_binding_catalog, build_registry,
        project_binding_command_views, project_menu_items,
    };

    let actions = (0..1_000)
        .map(|index| {
            ActionDescriptor::new(
                format!("action.{index:04}"),
                format!("Action {index:04}"),
                ActionSource::new("performance-fixture"),
            )
            .with_category(format!("group-{}", index % 10))
        })
        .collect();
    let registry = build_registry(actions);
    if !registry.is_valid() {
        return Err("fixed Ratcore action registry failed validation".into());
    }
    let catalog = accept_binding_catalog(
        BindingCatalogBuilder::application_defaults(1).candidate(),
        &registry.snapshot,
        None,
    )
    .snapshot
    .ok_or("fixed Ratcore binding catalog failed validation")?;
    let active = catalog
        .activate(
            1,
            vec![ActiveBindingLayer::new(
                ratcore::action_registry::APPLICATION_DEFAULT_LAYER_ID,
                1,
            )],
        )
        .map_err(|issues| format!("fixed Ratcore active layers failed: {issues:?}"))?;
    let views = project_binding_command_views(
        &catalog,
        &registry.snapshot,
        &active,
        &RendererKeyCapabilities::subwayrat(),
    );
    let menu = project_menu_items(&views);
    let first = menu.first().ok_or("missing first action projection")?;
    let last = menu.last().ok_or("missing last action projection")?;
    Ok((
        menu.len() as u64,
        format!("{}:{}:{}", menu.len(), first.label, last.label),
    ))
}

fn replay_script() -> Result<(u64, String), String> {
    use rats_verify::interaction_replay::{
        ReplayTreeNode, TreeReplayTarget, run_replay, tree_navigation_replay_script,
    };

    let script = tree_navigation_replay_script();
    let mut final_hash = String::new();
    for _ in 0..400 {
        let mut target = TreeReplayTarget::new(vec![
            ReplayTreeNode::new("src").with_child(ReplayTreeNode::new("src/lib.rs")),
            ReplayTreeNode::new("README.md"),
        ])
        .map_err(|_| "fixed Ratcore replay tree was rejected".to_string())?;
        let report = run_replay(&script, &mut target);
        if !report.is_success() {
            return Err("fixed Ratcore replay failed its semantic oracle".into());
        }
        final_hash = report.state_hash;
    }
    Ok((1_200, final_hash))
}

fn table_fixture() -> (Vec<String>, Vec<Vec<String>>) {
    let columns = (0..6).map(|column| format!("column-{column}")).collect();
    let rows = (0..2_000)
        .map(|row| {
            (0..6)
                .map(|column| format!("r{row:04}-c{column}"))
                .collect()
        })
        .collect();
    (columns, rows)
}

fn table_materialize() -> Result<(u64, String), String> {
    let (columns, rows) = table_fixture();
    let table = DataTable::new(columns, rows);
    let info = table.info();
    Ok((
        info.row_count,
        format!("{}:{}", info.row_count, info.column_count),
    ))
}

fn table_render() -> Result<(u64, String), String> {
    let (columns, rows) = table_fixture();
    let table = DataTable::new(columns, rows);
    let backend = TestBackend::new(120, 40);
    let mut terminal = Terminal::new(backend).map_err(|error| error.to_string())?;
    terminal
        .draw(|frame| {
            table.render(
                frame,
                frame.area(),
                Some(Block::bordered().title("Table")),
                &DataTableStyle::default(),
            )
        })
        .map_err(|error| error.to_string())?;
    Ok((2_000, buffer_text(terminal.backend().buffer())))
}

fn tree_render() -> Result<(u64, String), String> {
    let nodes = (0..2_000)
        .map(|node| {
            (
                NodeId::new(node),
                (node != 0).then_some(NodeId::new(0)),
                format!("node-{node:04}"),
            )
        })
        .collect();
    let tree = SimpleTree::new(nodes);
    let mut state = TreeState::new(&tree);
    let area = Rect::new(0, 0, 120, 40);
    let mut buffer = Buffer::empty(area);
    StatefulWidget::render(
        Tree::new(&tree).block(Block::bordered().title("Tree")),
        area,
        &mut buffer,
        &mut state,
    );
    Ok((2_000, buffer_text(&buffer)))
}

fn editor_input_render() -> Result<(u64, String), String> {
    let mut editor = Editor::new();
    for index in 0..512 {
        editor.insert_char(char::from(b'a' + (index % 26) as u8));
        if index % 64 == 63 {
            editor.insert_char('\n');
        }
    }
    editor.set_cursor(3, 17);
    let backend = TestBackend::new(120, 40);
    let mut terminal = Terminal::new(backend).map_err(|error| error.to_string())?;
    terminal
        .draw(|frame| {
            rat_editor::render_editor(frame, &editor, frame.area(), "> ", Color::Cyan, "Prompt")
        })
        .map_err(|error| error.to_string())?;
    Ok((512, buffer_text(terminal.backend().buffer())))
}

fn starter_shell_render() -> Result<(u64, String), String> {
    let mut model = Model::default();
    let mut accepted = 0;
    for index in 0..1_000 {
        let message = if index % 100 == 0 {
            Message::Resize {
                columns: model.columns,
                rows: model.rows,
            }
        } else if index % 100 == 1 {
            Message::Resize {
                columns: if model.columns == 120 { 121 } else { 120 },
                rows: 40,
            }
        } else {
            Message::Action(Action::Increment)
        };
        let transition = rat_starter::update(&model, message);
        accepted += u64::from(transition.should_redraw);
        model = transition.model;
        if model.count == 999 {
            model = rat_starter::update(&model, Message::Action(Action::Reset)).model;
        }
    }
    let backend = TestBackend::new(120, 40);
    let mut terminal = Terminal::new(backend).map_err(|error| error.to_string())?;
    terminal
        .draw(|frame| {
            frame.render_widget(
                Paragraph::new(format!(
                    "Rats starter\nCount: {}\nSize: {}x{}",
                    model.count, model.columns, model.rows
                ))
                .block(Block::bordered().title("Starter")),
                frame.area(),
            );
        })
        .map_err(|error| error.to_string())?;
    Ok((accepted, buffer_text(terminal.backend().buffer())))
}

fn buffer_text(buffer: &Buffer) -> String {
    let mut output = String::new();
    for row in 0..buffer.area.height {
        for column in 0..buffer.area.width {
            if let Some(cell) = buffer.cell(Position::new(column, row)) {
                output.push_str(cell.symbol());
            }
        }
        output.push('\n');
    }
    output
}

fn evaluate_browser(samples_path: &Path, output_path: &Path) -> Result<(), String> {
    let input = fs::read_to_string(samples_path).map_err(|error| error.to_string())?;
    let mut startup = Vec::new();
    let mut first_render = Vec::new();
    let mut interaction = Vec::new();
    for (index, line) in input.lines().enumerate() {
        if index == 0 {
            if line != "scenario\tstartup_ms\tfirst_render_ms\tinteraction_ms\taccepted" {
                return Err("invalid browser sample header".into());
            }
            continue;
        }
        let fields: Vec<&str> = line.split('\t').collect();
        if fields.len() != 5 || fields[4] != "accepted" {
            return Err(format!(
                "browser marker missing at sample line {}",
                index + 1
            ));
        }
        startup.push(parse_millis(fields[1])?);
        first_render.push(parse_millis(fields[2])?);
        if fields[0] == "interaction" {
            interaction.push(parse_millis(fields[3])?);
        }
    }
    let startup_stats = evaluate_samples(&startup, u64::MAX)?;
    let render_stats = evaluate_samples(&first_render, u64::MAX)?;
    let interaction_stats = evaluate_samples(&interaction, u64::MAX)?;
    let browser = required_env("RATS_BROWSER")?;
    let runner = required_env("RATS_RUNNER")?;
    let source_hash = required_env("RATS_SOURCE_HASH")?;
    let bundle_hash = required_env("RATS_BUNDLE_HASH")?;
    let scenarios = vec![
        browser_record(
            "browser.startup",
            "navigation to Trunk application start",
            &startup,
            startup_stats,
            5_000,
        ),
        browser_record(
            "browser.first-accepted-render",
            "navigation to first non-empty accepted grid",
            &first_render,
            render_stats,
            5_000,
        ),
        browser_record(
            "browser.accepted-interaction",
            "Enter dispatch to first accepted DOM mutation",
            &interaction,
            interaction_stats,
            2_000,
        ),
    ];
    let report = json!({
        "schema": "rats.performance.browser.v1",
        "status": "pass",
        "profile": "release",
        "browser": browser,
        "runner": runner,
        "source_hash": source_hash,
        "bundle_hash": bundle_hash,
        "sample_count_minimum": MIN_SAMPLES,
        "statistic": "median-and-p95-milliseconds",
        "dispersion_limit_percent": DISPERSION_LIMIT_PERCENT,
        "timeout_ms": 30_000,
        "scenarios": scenarios,
        "non_claims": ["not another browser, OS, device, bundle, profile, or physical-input path", "not GPU, battery, network, accessibility, security, effects, downstream, or superiority evidence"]
    });
    write_json(output_path, &report)
}

fn browser_record(
    id: &str,
    action: &str,
    samples: &[u64],
    stats: (u64, u64, u64),
    ceiling_ms: u64,
) -> Value {
    json!({
        "id": id,
        "action": action,
        "dataset": "rat-ratzilla-release-fixture-v1",
        "scenario_hash": hash(format!("{id}:rat-ratzilla-release-fixture-v1").as_bytes()),
        "evidence_role": "chromium",
        "samples_ms": samples,
        "median_ms": stats.0,
        "p95_ms": stats.1,
        "dispersion_percent": stats.2,
        "ceiling_ms": ceiling_ms,
        "accepted_marker": true,
        "status": "pass"
    })
}

fn parse_millis(value: &str) -> Result<u64, String> {
    let millis: f64 = value
        .parse()
        .map_err(|_| format!("invalid millisecond sample: {value}"))?;
    if !millis.is_finite() || millis <= 0.0 || millis > 30_000.0 {
        return Err(format!("invalid millisecond sample: {value}"));
    }
    Ok(millis.ceil() as u64)
}

fn gate_native(current: &Path, baseline: &Path, budgets: &Path) -> Result<(), String> {
    gate_report(
        current,
        baseline,
        budgets,
        "median_us",
        "ceiling_us",
        "rats.performance.native.v1",
    )
}

fn gate_browser(current: &Path, baseline: &Path, budgets: &Path) -> Result<(), String> {
    gate_report(
        current,
        baseline,
        budgets,
        "median_ms",
        "ceiling_ms",
        "rats.performance.browser.v1",
    )
}

fn gate_report(
    current: &Path,
    baseline: &Path,
    budgets: &Path,
    measurement: &str,
    ceiling_column: &str,
    schema: &str,
) -> Result<(), String> {
    let current = read_json(current)?;
    let baseline = read_json(baseline)?;
    let ceilings = read_budgets(budgets, ceiling_column)?;
    gate_values(&current, &baseline, &ceilings, measurement, schema)?;
    println!("performance report passed reviewed immutable baseline and budgets");
    Ok(())
}

/// Compares a current report with the accepted baseline and reviewed ceilings.
fn gate_values(
    current: &Value,
    baseline: &Value,
    ceilings: &std::collections::BTreeMap<String, u64>,
    measurement: &str,
    schema: &str,
) -> Result<(), String> {
    if current.get("schema").and_then(Value::as_str) != Some(schema)
        || baseline.get("schema").and_then(Value::as_str) != Some(schema)
    {
        return Err("report schema mismatch".into());
    }
    for identity in ["profile", "runner", "rustc", "browser", "bundle_hash"] {
        if baseline.get(identity).is_some() && current.get(identity) != baseline.get(identity) {
            return Err(format!(
                "stale tool, runner, profile, or bundle identity: {identity}"
            ));
        }
    }
    let baseline_rows = rows_by_id(baseline)?;
    // Every scenario the baseline accepted and the budgets cover must be measured again: a
    // report that dropped one (or all) of them is not a passing report.
    let current_rows = rows_by_id(current)?;
    for id in baseline_rows.keys().chain(ceilings.keys()) {
        if !current_rows.contains_key(id) {
            return Err(format!("scenario missing from the current report: {id}"));
        }
    }
    for row in current
        .get("scenarios")
        .and_then(Value::as_array)
        .ok_or("missing current scenarios")?
    {
        let id = row
            .get("id")
            .and_then(Value::as_str)
            .ok_or("missing scenario id")?;
        let accepted = baseline_rows
            .get(id)
            .ok_or_else(|| format!("missing accepted baseline: {id}"))?;
        if row.get("scenario_hash") != accepted.get("scenario_hash")
            || row.get("semantic_hash").is_some()
                && row.get("semantic_hash") != accepted.get("semantic_hash")
        {
            return Err(format!("stale scenario or semantic output: {id}"));
        }
        let value = row
            .get(measurement)
            .and_then(Value::as_u64)
            .ok_or("missing measurement")?;
        let ceiling = ceilings
            .get(id)
            .copied()
            .ok_or_else(|| format!("missing reviewed budget: {id}"))?;
        if value > ceiling {
            return Err(format!(
                "scenario {id} measurement {value} exceeds budget {ceiling}"
            ));
        }
        if row.get("status").and_then(Value::as_str) != Some("pass")
            || row.get("accepted_marker").is_some()
                && row.get("accepted_marker").and_then(Value::as_bool) != Some(true)
        {
            return Err(format!(
                "scenario is not passing or lacks an accepted marker: {id}"
            ));
        }
    }
    Ok(())
}

fn rows_by_id(report: &Value) -> Result<std::collections::BTreeMap<String, Value>, String> {
    let mut rows = std::collections::BTreeMap::new();
    for row in report
        .get("scenarios")
        .and_then(Value::as_array)
        .ok_or("missing scenarios")?
    {
        let id = row
            .get("id")
            .and_then(Value::as_str)
            .ok_or("missing id")?
            .to_string();
        if rows.insert(id, row.clone()).is_some() {
            return Err("duplicate scenario id".into());
        }
    }
    Ok(rows)
}

fn read_budgets(
    path: &Path,
    ceiling_column: &str,
) -> Result<std::collections::BTreeMap<String, u64>, String> {
    let input = fs::read_to_string(path).map_err(|error| error.to_string())?;
    let mut lines = input.lines();
    let header: Vec<&str> = lines.next().ok_or("empty budgets")?.split('\t').collect();
    let ceiling_index = header
        .iter()
        .position(|column| *column == ceiling_column)
        .ok_or("missing ceiling column")?;
    let mut result = std::collections::BTreeMap::new();
    for line in lines {
        let fields: Vec<&str> = line.split('\t').collect();
        let id = fields.first().ok_or("missing budget id")?.to_string();
        let ceiling = fields
            .get(ceiling_index)
            .ok_or("missing ceiling")?
            .parse()
            .map_err(|_| "invalid ceiling")?;
        if result.insert(id, ceiling).is_some() {
            return Err("duplicate budget".into());
        }
    }
    Ok(result)
}

fn scenario_hash(scenario: &Scenario) -> String {
    hash(
        format!(
            "{}:{}:{}:{}:{:?}",
            scenario.id, scenario.action, scenario.dataset, scenario.work_units, scenario.role
        )
        .as_bytes(),
    )
}

fn hash(bytes: &[u8]) -> String {
    blake3::hash(bytes).to_hex().to_string()
}

fn required_env(name: &str) -> Result<String, String> {
    env::var(name).map_err(|_| format!("missing required environment identity: {name}"))
}

fn read_json(path: &Path) -> Result<Value, String> {
    let input = fs::read_to_string(path).map_err(|error| error.to_string())?;
    serde_json::from_str(&input).map_err(|error| error.to_string())
}

fn write_json(path: &Path, value: &Value) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|error| error.to_string())?;
    }
    let mut output = serde_json::to_string_pretty(value).map_err(|error| error.to_string())?;
    output.push('\n');
    fs::write(path, output).map_err(|error| error.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inventory_is_bounded_unique_and_effect_free() {
        validate_inventory(NATIVE_SCENARIOS).expect("inventory");
    }

    #[test]
    fn inventory_rejects_missing_duplicate_unbounded_and_effect_work() {
        let base = NATIVE_SCENARIOS[0];
        let mut invalid = base;
        invalid.id = "";
        assert!(validate_inventory(&[invalid]).is_err());
        assert!(validate_inventory(&[base, base]).is_err());
        invalid = base;
        invalid.work_units = MAX_WORK_UNITS + 1;
        assert!(validate_inventory(&[invalid]).is_err());
        invalid = base;
        invalid.executes_effects = true;
        assert!(validate_inventory(&[invalid]).is_err());
    }

    #[test]
    fn protocol_rejects_low_samples_noise_and_budget_failure() {
        assert!(evaluate_samples(&[1, 1, 1], 100).is_err());
        assert!(evaluate_samples(&[1, 1, 1, 1, 1, 1, 1_000], 2_000).is_err());
        assert!(evaluate_samples(&[10; 7], 9).is_err());
    }

    #[test]
    fn protocol_accepts_stable_bounded_samples() {
        assert_eq!(
            evaluate_samples(&[9, 10, 10, 10, 11, 11, 11], 12),
            Ok((10, 11, 20))
        );
    }

    #[test]
    fn invalid_and_repaired_data_are_not_timed_as_accepted_work() {
        let model = Model::default();
        let invalid = rat_starter::update(
            &model,
            Message::Resize {
                columns: 0,
                rows: 24,
            },
        );
        assert!(!invalid.should_redraw);
        assert_eq!(invalid.model, model);
        let repaired = rat_starter::update(
            &model,
            Message::Resize {
                columns: 80,
                rows: 25,
            },
        );
        assert!(repaired.should_redraw);
    }

    #[test]
    fn browser_samples_require_marker_and_finite_values() {
        assert!(parse_millis("0").is_err());
        assert!(parse_millis("NaN").is_err());
        assert!(parse_millis("30001").is_err());
        assert_eq!(parse_millis("12.1"), Ok(13));
    }

    #[test]
    fn output_hashes_are_stable() {
        assert_eq!(hash(b"fixed"), hash(b"fixed"));
        assert_ne!(hash(b"fixed"), hash(b"changed"));
    }

    fn native_report(ids: &[&str]) -> Value {
        let scenarios: Vec<Value> = ids
            .iter()
            .map(|id| {
                json!({
                    "id": id,
                    "scenario_hash": "scenario",
                    "semantic_hash": "semantic",
                    "median_us": 1,
                    "status": "pass",
                })
            })
            .collect();
        json!({ "schema": "rats.performance.native.v1", "scenarios": scenarios })
    }

    #[test]
    fn gate_rejects_a_report_missing_accepted_scenarios() {
        let baseline = native_report(&["a", "b"]);
        let ceilings =
            std::collections::BTreeMap::from([("a".to_string(), 10), ("b".to_string(), 10)]);
        let gate = |current: &Value| {
            gate_values(
                current,
                &baseline,
                &ceilings,
                "median_us",
                "rats.performance.native.v1",
            )
        };

        assert_eq!(gate(&native_report(&["a", "b"])), Ok(()));
        // A scenario the baseline and the budgets cover but the report lacks is not "passing".
        assert!(
            gate(&native_report(&["a"])).is_err(),
            "a report missing scenario b passed"
        );
        assert!(gate(&native_report(&[])).is_err(), "an empty report passed");
    }
}
