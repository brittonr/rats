//! End-to-end component bottleneck & OTLP/JSON trace capture runner for Rats.

use std::env;
use std::fs;
use std::hint::black_box;
use std::path::Path;

use rat_editor::Editor;
use rat_starter::{Action, Message, Model};
use rat_table::{DataTable, DataTableStyle};
use rat_tree::{NodeId, SimpleTree, Tree, TreeState};
use ratatui::Terminal;
use ratatui::backend::TestBackend;
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::Color;
use ratatui::widgets::{Block, Paragraph, StatefulWidget};

fn main() -> Result<(), String> {
    let args: Vec<String> = env::args().collect();
    if args.len() != 3 {
        return Err("usage: e2e_bottlenecks <BOTTLENECKS_JSON_OUT> <OTLP_JSON_OUT>".to_string());
    }
    let bottlenecks_path = Path::new(&args[1]);
    let otlp_path = Path::new(&args[2]);

    let (run_result, handle) = rats_telemetry::capture_scoped(
        "rats-performance-e2e",
        rats_telemetry::MAX_RECORDED_SPANS,
        || -> Result<(), String> {
            for _ in 0..5 {
                {
                    let _s = tracing::info_span!("core.action_registry", component = "ratcore")
                        .entered();
                    black_box(run_action_registry()?);
                }
                {
                    let _s =
                        tracing::info_span!("core.replay_script", component = "ratcore").entered();
                    black_box(run_replay_script()?);
                }
                {
                    let _s = tracing::info_span!(
                        "collection.table_materialize",
                        component = "rat-table"
                    )
                    .entered();
                    black_box(run_table_materialize());
                }
                {
                    let _s = tracing::info_span!(
                        "tui.frame",
                        component = "rat-table",
                        scenario = "table-render"
                    )
                    .entered();
                    black_box(run_table_render()?);
                }
                {
                    let _s = tracing::info_span!(
                        "tui.frame",
                        component = "rat-tree",
                        scenario = "tree-render"
                    )
                    .entered();
                    black_box(run_tree_render());
                }
                {
                    let _s = tracing::info_span!(
                        "tui.frame",
                        component = "rat-editor",
                        scenario = "editor-input-render"
                    )
                    .entered();
                    black_box(run_editor_render()?);
                }
                {
                    let _s = tracing::info_span!(
                        "tui.frame",
                        component = "rat-starter",
                        scenario = "starter-shell"
                    )
                    .entered();
                    black_box(run_starter_shell()?);
                }
            }
            let scene = splat_core::fixture::gaussian_cloud(7, 100_000);
            let camera = splat_core::OrbitCamera::default().camera();
            let viewport = splat_core::Viewport::new(80, 48);
            let options = splat_core::RenderOptions {
                lod: Some(splat_core::LodOptions::for_target(
                    splat_core::LodTarget::Desktop,
                )),
                ..splat_core::RenderOptions::default()
            };
            for _ in 0..3 {
                let image = splat_core::render_scene(&scene, &camera, viewport, &options)
                    .map_err(|err| format!("splat telemetry render failed: {err}"))?;
                black_box(image);
            }
            Ok(())
        },
    );
    run_result?;

    let report = handle.bottleneck_report();
    let report_json = serde_json::to_value(&report)
        .map_err(|err| format!("serialize bottleneck report: {err}"))?;
    write_json(bottlenecks_path, &report_json)?;
    write_json(otlp_path, &handle.to_otlp_json())?;
    Ok(())
}

fn write_json(path: &Path, value: &serde_json::Value) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .map_err(|err| format!("create dir {}: {err}", parent.display()))?;
    }
    let text = serde_json::to_string_pretty(value).map_err(|err| err.to_string())?;
    fs::write(path, format!("{text}\n")).map_err(|err| format!("write {}: {err}", path.display()))
}

fn run_action_registry() -> Result<usize, String> {
    use ratcore::action_registry::{
        ActionDescriptor, ActionSource, ActiveBindingLayer, BindingCatalogBuilder,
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
    Ok(project_menu_items(&views).len())
}

fn run_replay_script() -> Result<String, String> {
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
    Ok(final_hash)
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

fn run_table_materialize() -> u64 {
    let (columns, rows) = table_fixture();
    let table = DataTable::new(columns, rows);
    table.info().row_count
}

fn run_table_render() -> Result<usize, String> {
    let (columns, rows) = table_fixture();
    let table = DataTable::new(columns, rows);
    let backend = TestBackend::new(120, 40);
    let mut terminal = Terminal::new(backend).map_err(|err| err.to_string())?;
    terminal
        .draw(|frame| {
            table.render(
                frame,
                frame.area(),
                Some(Block::bordered().title("Table")),
                &DataTableStyle::default(),
            );
        })
        .map_err(|err| err.to_string())?;
    Ok(terminal.backend().buffer().content.len())
}

fn run_tree_render() -> usize {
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
    buffer.content.len()
}

fn run_editor_render() -> Result<usize, String> {
    let mut editor = Editor::new();
    for index in 0..512 {
        editor.insert_char(char::from(b'a' + (index % 26) as u8));
        if index % 64 == 63 {
            editor.insert_char('\n');
        }
    }
    editor.set_cursor(3, 17);
    let backend = TestBackend::new(120, 40);
    let mut terminal = Terminal::new(backend).map_err(|err| err.to_string())?;
    terminal
        .draw(|frame| {
            rat_editor::render_editor(frame, &editor, frame.area(), "> ", Color::Cyan, "Prompt");
        })
        .map_err(|err| err.to_string())?;
    Ok(terminal.backend().buffer().content.len())
}

fn run_starter_shell() -> Result<u64, String> {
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
    let mut terminal = Terminal::new(backend).map_err(|err| err.to_string())?;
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
        .map_err(|err| err.to_string())?;
    Ok(accepted)
}
