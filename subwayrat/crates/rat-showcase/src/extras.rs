//! Examples for the subwayrat components that are not covered by the older tabs.
//!
//! Each pane renders a real library widget with deterministic demo state:
//! `rat-fuzzy`, `rat-backlinks`, `rat-leaderkey`, `rat-capture`,
//! `rat-streaming`, and `rat-nodegraph`. None of these components own
//! application state; the showcase only supplies the caller-owned facts each
//! widget reads.

use rat_widgets::WidgetTheme;
use rat_widgets::notification_paint::NotificationStackWidget;
use ratatui::Frame;
use ratatui::layout::{Constraint, Direction, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::widgets::{Block, Borders, Paragraph};
use ratcore::notification_activity_center::{
    NotificationId, NotificationSeverity, ToastItemProjection,
};

use rat_backlinks::{Backlink, BacklinksPanel, BacklinksState, BacklinksStyle};
use rat_capture::{CaptureOverlay, CaptureState, CaptureStyle, CaptureTemplate};
use rat_diff::DiffView;
use rat_fuzzy::{
    Action as FuzzyAction, FuzzyCandidate, FuzzyFinder, FuzzyState, FuzzyStyle,
    handle_action as fuzzy_handle_action,
};
use rat_leaderkey::{
    HiddenSet, LeaderAction, LeaderMenu, MenuContribution, MenuPlacement, build_from_items,
};
use rat_nodegraph::layout::{LayoutConfig, auto_layout};
use rat_nodegraph::model::{Graph, PortSpec};
use rat_nodegraph::view::{NodeGraphState, NodeGraphWidget};
use rat_streaming::StreamingOutput;
use rat_streaming::streaming_render::{render_streaming_lines, render_streaming_stats};

/// Leader-menu action carried by the showcase demo.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DemoLeaderAction {
    OpenFile,
    SaveFile,
    ToggleTheme,
}

/// Caller-owned state for the extras tab.
pub struct ExtrasState {
    fuzzy_source: Vec<FuzzyCandidate>,
    fuzzy: FuzzyState,
    backlinks: BacklinksState,
    leader: LeaderMenu<DemoLeaderAction>,
    capture: CaptureState,
    stream: StreamingOutput,
    nodegraph: NodeGraphState,
    toasts: Vec<ToastItemProjection>,
    diff: DiffView,
}

impl ExtrasState {
    pub fn new() -> Self {
        let fuzzy_source = fuzzy_candidates();
        let mut fuzzy = FuzzyState::new();
        fuzzy_handle_action(&mut fuzzy, FuzzyAction::Open, &fuzzy_source);
        for character in "ma".chars() {
            fuzzy_handle_action(&mut fuzzy, FuzzyAction::TypeChar(character), &fuzzy_source);
        }

        let mut backlinks = BacklinksState::new();
        let links = backlink_fixture();
        backlinks.set_target("showcase", "rat-backlinks", &links);

        let mut leader = leader_menu();
        leader.open();

        let mut capture = CaptureState::new();
        capture.open(vec![
            CaptureTemplate::new("Note"),
            CaptureTemplate::new("Task"),
        ]);

        let mut stream = StreamingOutput::new();
        for line in streaming_lines() {
            stream.push_line(line);
        }

        let nodegraph = NodeGraphState::new(nodegraph_fixture(), 40, 12);
        let toasts = toast_fixture();
        let diff = DiffView::from_contents(
            "src/main.rs",
            "fn draw() {\n    render_tabs();\n}\n",
            "fn draw() {\n    render_tabs();\n    render_extras();\n}\n",
        )
        .expect("diff fixture is valid");

        Self {
            fuzzy_source,
            fuzzy,
            backlinks,
            leader,
            capture,
            stream,
            nodegraph,
            toasts,
            diff,
        }
    }

    /// Draws the search, backlink, streaming, and node-graph panes.
    pub fn draw_data(&mut self, frame: &mut Frame, area: Rect, theme: &WidgetTheme) {
        let [left_top, left_bottom, right_top, right_bottom] = quad(area);
        let fuzzy_block = pane(" FuzzyFinder · rat-fuzzy ", theme);
        self.fuzzy
            .set_viewport_height(fuzzy_block.inner(left_top).height as usize);
        frame.render_stateful_widget(
            FuzzyFinder::new(&self.fuzzy_source, FuzzyStyle::default()).block(fuzzy_block),
            left_top,
            &mut self.fuzzy,
        );

        // The widget appends its own `Backlinks: …` title, so this block stays untitled.
        let backlinks_block = pane_bare(theme);
        frame.render_stateful_widget(
            BacklinksPanel::new(BacklinksStyle::default()).block(backlinks_block),
            left_bottom,
            &mut self.backlinks,
        );

        let stream_block = pane(" StreamingOutput · rat-streaming ", theme);
        let stream_inner = stream_block.inner(right_top);
        frame.render_widget(stream_block, right_top);
        let visible_height = usize::from(stream_inner.height.saturating_sub(1));
        let border_style = Style::default().fg(theme.primary);
        let mut lines = render_streaming_lines(&mut self.stream, visible_height, border_style);
        lines.push(render_streaming_stats(&self.stream, border_style));
        frame.render_widget(Paragraph::new(lines), stream_inner);

        let graph_block = pane(" NodeGraphWidget · rat-nodegraph ", theme);
        let graph_inner = graph_block.inner(right_bottom);
        frame.render_widget(graph_block, right_bottom);
        self.nodegraph.set_viewport(graph_inner);
        frame.render_stateful_widget(NodeGraphWidget::default(), graph_inner, &mut self.nodegraph);
    }

    /// Draws the leader-menu, capture, notification, and diff panes.
    pub fn draw_overlays(&mut self, frame: &mut Frame, area: Rect, theme: &WidgetTheme) {
        let [left_top, left_bottom, right_top, right_bottom] = quad(area);
        let leader_block = pane(" LeaderMenu · rat-leaderkey ", theme);
        let leader_inner = leader_block.inner(left_top);
        frame.render_widget(leader_block, left_top);
        self.leader.render(frame, leader_inner);

        let capture_block = pane(" CaptureOverlay · rat-capture ", theme);
        let capture_inner = capture_block.inner(left_bottom);
        frame.render_widget(capture_block, left_bottom);
        let mut capture = CaptureOverlay::new(CaptureStyle::default());
        capture.width_pct = 0.95;
        capture.height_pct = 0.95;
        frame.render_stateful_widget(capture, capture_inner, &mut self.capture);

        let stack_block = pane(" NotificationStackWidget · rat-widgets ", theme);
        let stack_inner = stack_block.inner(right_top);
        frame.render_widget(stack_block, right_top);
        frame.render_widget(
            &NotificationStackWidget::new(&self.toasts).with_theme(theme.clone()),
            stack_inner,
        );

        let diff_block = pane(" DiffView · rat-diff ", theme);
        let diff_inner = diff_block.inner(right_bottom);
        frame.render_widget(diff_block, right_bottom);
        self.diff.draw(frame, diff_inner, Color::Rgb(160, 160, 160));
    }
}

impl Default for ExtrasState {
    fn default() -> Self {
        Self::new()
    }
}

fn pane(title: &'static str, theme: &WidgetTheme) -> Block<'static> {
    Block::default()
        .title(ratatui::text::Span::styled(
            title,
            Style::default()
                .fg(theme.primary)
                .add_modifier(Modifier::BOLD),
        ))
        .borders(Borders::ALL)
        .border_style(Style::default().fg(theme.border_normal))
}

fn pane_bare(theme: &WidgetTheme) -> Block<'static> {
    Block::default()
        .borders(Borders::ALL)
        .border_style(Style::default().fg(theme.border_normal))
}

/// Splits one area into equal quadrants: left column first, then right.
fn quad(area: Rect) -> [Rect; 4] {
    let columns = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(50), Constraint::Percentage(50)])
        .split(area);
    let left = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Percentage(50), Constraint::Percentage(50)])
        .split(columns[0]);
    let right = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Percentage(50), Constraint::Percentage(50)])
        .split(columns[1]);
    [left[0], left[1], right[0], right[1]]
}

fn fuzzy_candidates() -> Vec<FuzzyCandidate> {
    [
        ("main", "src/main.rs", "binary"),
        ("extras", "src/extras.rs", "module"),
        ("markdown", "src/markdown.rs", "module"),
        ("manifest", "Cargo.toml", "manifest"),
        ("readme", "README.md", "docs"),
    ]
    .into_iter()
    .map(|(id, text, context)| FuzzyCandidate {
        id: id.to_string(),
        text: text.to_string(),
        context: Some(context.to_string()),
        icon: None,
    })
    .collect()
}

fn backlink_fixture() -> Vec<Backlink> {
    vec![
        Backlink {
            source_file: "docs/design.md".into(),
            source_heading: Some("Widgets".into()),
            source_line: 12,
            context_before: "The panel collects".into(),
            context_line: "references to [[showcase]]".into(),
            context_after: "from every note.".into(),
            link_text: "showcase".into(),
        },
        Backlink {
            source_file: "docs/design.md".into(),
            source_heading: Some("Widgets".into()),
            source_line: 48,
            context_before: "Each renderer owns".into(),
            context_line: "its own [[showcase]] adapter.".into(),
            context_after: String::new(),
            link_text: "showcase".into(),
        },
        Backlink {
            source_file: "notes/plan.md".into(),
            source_heading: None,
            source_line: 3,
            context_before: String::new(),
            context_line: "Update the [[showcase]] coverage list.".into(),
            context_after: String::new(),
            link_text: "showcase".into(),
        },
    ]
}

fn leader_menu() -> LeaderMenu<DemoLeaderAction> {
    let contributions = vec![
        MenuContribution {
            key: 'f',
            label: "find file".into(),
            action: LeaderAction::Action(DemoLeaderAction::OpenFile),
            placement: MenuPlacement::Root,
            priority: 10,
            source: "showcase".into(),
        },
        MenuContribution {
            key: 's',
            label: "save file".into(),
            action: LeaderAction::Action(DemoLeaderAction::SaveFile),
            placement: MenuPlacement::Root,
            priority: 10,
            source: "showcase".into(),
        },
        MenuContribution {
            key: 't',
            label: "theme".into(),
            action: LeaderAction::Submenu("theme".into()),
            placement: MenuPlacement::Root,
            priority: 10,
            source: "showcase".into(),
        },
        MenuContribution {
            key: 'd',
            label: "toggle dark mode".into(),
            action: LeaderAction::Action(DemoLeaderAction::ToggleTheme),
            placement: MenuPlacement::Submenu("theme".into()),
            priority: 10,
            source: "showcase".into(),
        },
    ];
    let (menu, _conflicts) = build_from_items(contributions, &HiddenSet::new());
    menu
}

fn streaming_lines() -> Vec<&'static str> {
    vec![
        "$ cargo run -p rat-showcase",
        "   Compiling rat-showcase v0.1.0",
        "    Finished dev profile in 0.42s",
        "     Running target/debug/rat-showcase",
        "streaming output keeps a bounded head and tail,",
        "so long command logs stay cheap to paint.",
        "the footer reports follow and omitted rows.",
    ]
}

fn nodegraph_fixture() -> Graph {
    let mut graph = Graph::new();
    let source = graph.add_node("Source", &[], &[PortSpec::new("out", "text")]);
    let filter = graph.add_node(
        "Filter",
        &[PortSpec::new("in", "text")],
        &[PortSpec::new("out", "text")],
    );
    let sink = graph.add_node("Sink", &[PortSpec::new("in", "text")], &[]);

    let source_port = graph
        .node(source)
        .expect("fixture source node exists")
        .output_ports[0]
        .id;
    let filter_in = graph
        .node(filter)
        .expect("fixture filter node exists")
        .input_ports[0]
        .id;
    let filter_out = graph
        .node(filter)
        .expect("fixture filter node exists")
        .output_ports[0]
        .id;
    let sink_port = graph
        .node(sink)
        .expect("fixture sink node exists")
        .input_ports[0]
        .id;
    graph
        .add_edge(source_port, filter_in)
        .expect("fixture edge is valid");
    graph
        .add_edge(filter_out, sink_port)
        .expect("fixture edge is valid");

    let layout = LayoutConfig {
        h_spacing: 2,
        node_width: 12,
        node_height: 4,
        ..LayoutConfig::default()
    };
    auto_layout(&mut graph, &layout);
    graph
}

fn toast_fixture() -> Vec<ToastItemProjection> {
    vec![
        ToastItemProjection {
            notification_id: NotificationId::new("toast-1"),
            title: "Build finished".into(),
            severity: NotificationSeverity::Success,
            action_ids: Vec::new(),
        },
        ToastItemProjection {
            notification_id: NotificationId::new("toast-2"),
            title: "Two files changed".into(),
            severity: NotificationSeverity::Info,
            action_ids: Vec::new(),
        },
    ]
}

#[cfg(test)]
mod tests {
    use super::ExtrasState;
    use rat_widgets::WidgetTheme;
    use ratatui::Terminal;
    use ratatui::backend::TestBackend;

    fn draw(width: u16, height: u16, overlays: bool) -> String {
        let mut terminal = Terminal::new(TestBackend::new(width, height)).expect("test terminal");
        let mut state = ExtrasState::new();
        let theme = WidgetTheme::default();
        terminal
            .draw(|frame| {
                if overlays {
                    state.draw_overlays(frame, frame.area(), &theme);
                } else {
                    state.draw_data(frame, frame.area(), &theme);
                }
            })
            .expect("extras draw");
        let buffer = terminal.backend().buffer().clone();
        buffer
            .content()
            .iter()
            .map(|cell| cell.symbol())
            .collect::<String>()
    }

    #[test]
    fn every_extras_pane_paints_its_own_widget() {
        let painted = format!("{}{}", draw(120, 36, false), draw(120, 36, true));
        for expected in [
            "FuzzyFinder",
            "Backlinks: rat-backlinks",
            "LeaderMenu",
            "CaptureOverlay",
            "StreamingOutput",
            "NodeGraphWidget",
            "DiffView",
            "NotificationStackWidget",
            "src/main.rs",
            "Select Template",
            "Finished dev profile",
            "Build finished",
        ] {
            assert!(
                painted.contains(expected),
                "extras frame is missing {expected:?}"
            );
        }
    }

    #[test]
    fn extras_draw_survives_a_small_frame() {
        let painted = format!("{}{}", draw(20, 8, false), draw(20, 8, true));
        assert!(!painted.trim().is_empty());
    }
}
