mod terminal_ide;

use rat_spreadsheet::CellAddr;
use ratatui::layout::Rect;
use rats_verify::showcase_fixtures::built_in_fixture_parity_summary;

use crate::App;
use crate::interaction_surface;
use crate::tab_shell;
use crate::tabs::overview::parity_showcase_lines;
use crate::tabs::{draw, tree_pane_height};

const SURFACE_VIEWPORT: interaction_surface::ViewportFacts = interaction_surface::ViewportFacts {
    width: 80,
    height: 24,
};

#[test]
fn terminal_ide_tab_is_discoverable() {
    assert_eq!(
        tab_shell::TAB_REGISTRY[tab_shell::PARITY_TAB_INDEX].label(),
        "Parity"
    );
    assert_eq!(
        tab_shell::TAB_REGISTRY[tab_shell::TERMINAL_IDE_TAB_INDEX].label(),
        "Terminal IDE",
    );
    assert_eq!(
        tab_shell::TAB_REGISTRY[tab_shell::CHROME_TAB_INDEX].label(),
        "Chrome"
    );
}

#[cfg(feature = "typst")]
#[test]
fn typst_tab_compiles_on_activation_and_paints_cached_status() {
    let mut app = App::new();
    app.switch_tab(tab_shell::TYPST_TAB_INDEX);
    assert_eq!(app.typst.page_indices(), (0, 2));

    let buffer = draw_committed(&mut app, 80, 24);
    let painted: String = buffer.content().iter().map(|cell| cell.symbol()).collect();
    assert!(painted.contains("typst: page 1/2"));
    assert!(painted.contains("text placeholder"));
}

#[test]
fn parity_tab_lines_show_shared_fixture_status() {
    let summary = built_in_fixture_parity_summary();

    let lines = parity_showcase_lines(&summary);

    assert!(lines.iter().any(|line| line.contains("dialog.basic")));
    assert!(lines.iter().any(|line| line.contains("Subwayrat")));
    assert!(lines.iter().any(|line| line.contains("Meteorite")));
    assert!(
        lines
            .iter()
            .any(|line| line.contains("docs/generated/components/dialog-basic.md"))
    );
    assert!(lines.iter().any(|line| line.contains("Edge states")));
    assert!(lines.iter().any(|line| line.contains("invalid-input")));
    assert!(lines.iter().any(|line| line.contains("responsive layout")));
}

#[test]
fn startup_pointer_input_before_any_surface_is_ignored() {
    let mut app = App::new();

    app.handle_mouse_click(5, 5);
    app.handle_pointer_drag(5, 5);
    app.handle_pointer_release(5, 5);

    assert!(app.interaction.committed().is_none());
    assert_eq!(app.focus, 0);
    assert_eq!(app.tab_bar.active_index(), 0);
}

#[test]
fn routed_activation_from_a_stale_generation_has_no_effect() {
    let mut app = App::new();
    let mut candidate = interaction_surface::SurfaceCandidate::new(SURFACE_VIEWPORT);
    candidate.push_widget_region("widgets.slider", Rect::new(2, 4, 40, 3));
    assert!(matches!(
        app.interaction.commit(candidate),
        interaction_surface::CommitOutcome::Committed { .. }
    ));
    let proposal = match app.interaction.route_activation(5, 5) {
        interaction_surface::SurfaceRouteOutcome::Routed(proposal) => proposal,
        other => panic!("expected a routed proposal: {other:?}"),
    };
    assert_eq!(proposal.target_id.as_str(), "widgets.slider");

    // A later successful draw replaces the surface and removes the target.
    let mut candidate = interaction_surface::SurfaceCandidate::new(SURFACE_VIEWPORT);
    candidate.push_widget_region("widgets.grid", Rect::new(2, 4, 40, 3));
    assert!(matches!(
        app.interaction.commit(candidate),
        interaction_surface::CommitOutcome::Committed { .. }
    ));

    let focus_before = app.focus;
    app.apply_routed_activation(&proposal, 5, 5);
    assert_eq!(
        app.focus, focus_before,
        "a stale-generation proposal produced an application effect"
    );
}

#[test]
fn extras_tab_paints_the_search_and_graph_components() {
    let mut app = App::new();
    app.switch_tab(tab_shell::EXTRAS_TAB_INDEX);
    let buffer = draw_committed(&mut app, 120, 30);
    let painted: String = buffer.content().iter().map(|cell| cell.symbol()).collect();
    for expected in [
        "FuzzyFinder",
        "Backlinks: rat-backlinks",
        "StreamingOutput",
        "NodeGraphWidget",
        "src/main.rs",
    ] {
        assert!(
            painted.contains(expected),
            "extras tab is missing {expected:?}"
        );
    }
}

#[test]
fn overlays_tab_paints_the_menu_capture_toast_and_diff_components() {
    let mut app = App::new();
    app.switch_tab(tab_shell::OVERLAYS_TAB_INDEX);
    let buffer = draw_committed(&mut app, 120, 30);
    let painted: String = buffer.content().iter().map(|cell| cell.symbol()).collect();
    for expected in [
        "LeaderMenu",
        "find file",
        "CaptureOverlay",
        "Select Template",
        "NotificationStackWidget",
        "Build finished",
        "DiffView",
        "render_extras",
    ] {
        assert!(
            painted.contains(expected),
            "overlays tab is missing {expected:?}"
        );
    }
}

#[test]
fn datepicker_tab_paints_the_repeater_example() {
    let mut app = App::new();
    app.switch_tab(11);
    let buffer = draw_committed(&mut app, 100, 24);
    let painted: String = buffer.content().iter().map(|cell| cell.symbol()).collect();
    assert!(painted.contains("Repeater"), "repeater pane missing");
    assert!(painted.contains("+2w"), "repeater value missing");
}

#[test]
fn routed_activation_is_rejected_when_current_authority_changed() {
    let mut app = App::new();
    let mut candidate = interaction_surface::SurfaceCandidate::new(SURFACE_VIEWPORT);
    candidate.push_widget_region("widgets.slider", Rect::new(2, 4, 40, 3));
    assert!(matches!(
        app.interaction.commit(candidate),
        interaction_surface::CommitOutcome::Committed { .. }
    ));
    let proposal = match app.interaction.route_activation(5, 5) {
        interaction_surface::SurfaceRouteOutcome::Routed(proposal) => proposal,
        other => panic!("expected a routed proposal: {other:?}"),
    };

    // The surface still validates the proposal, but the application
    // switched tabs without a redraw: old visible geometry must not
    // focus a target the current tab does not own.
    app.switch_tab(2);
    let focus_before = app.focus;
    assert!(
        !app.apply_routed_activation(&proposal, 5, 5),
        "a target the current tab no longer owns must be rejected"
    );
    assert_eq!(
        app.focus, focus_before,
        "old visible enabled state overrode current authority"
    );
    assert_eq!(app.tab_bar.active_index(), 2);
}

/// Draws the app and commits the retained frame, as the terminal loop does after a draw.
fn draw_committed(app: &mut App, width: u16, height: u16) -> ratatui::buffer::Buffer {
    crate::application::update(
        app,
        crate::application::Message::Resize {
            columns: width,
            rows: height,
        },
    );
    let backend = ratatui::backend::TestBackend::new(width, height);
    let mut terminal = ratatui::Terminal::new(backend).expect("test terminal");
    let mut drawn = None;
    terminal
        .draw(|frame| drawn = Some(draw(frame, app)))
        .expect("draw");
    let candidate = drawn.expect("a successful draw returns its candidate");
    assert!(matches!(
        app.interaction.commit(candidate),
        interaction_surface::CommitOutcome::Committed { .. }
    ));
    terminal.backend().buffer().clone()
}

/// First column of `needle` on buffer row `row`.
fn column_of(buffer: &ratatui::buffer::Buffer, row: u16, needle: &str) -> Option<u16> {
    let line: String = (0..buffer.area.width)
        .map(|x| buffer[(x, row)].symbol().to_string())
        .collect();
    // Border glyphs are multi-byte, so count characters, not bytes, before the match.
    line.find(needle)
        .and_then(|byte| u16::try_from(line[..byte].chars().count()).ok())
}

#[test]
fn clicking_a_painted_tab_label_selects_that_tab() {
    for width in [80u16, 120, 160] {
        let mut checked = 0;
        for (index, tab) in tab_shell::TAB_REGISTRY.iter().enumerate() {
            let mut app = App::new();
            let buffer = draw_committed(&mut app, width, 24);
            // Row 1 is the tab bar; only the tabs the bar has room for are painted.
            let Some(column) = column_of(&buffer, 1, &format!(" {} ", tab.label())) else {
                continue;
            };
            // Click the middle of the label, not its padding.
            app.handle_mouse_click(
                column + 1 + u16::try_from(tab.label().len() / 2).unwrap(),
                1,
            );
            assert_eq!(
                app.tab_bar.active_index(),
                index,
                "width {width}: clicked {:?}",
                tab.label()
            );
            checked += 1;
        }
        assert!(
            checked >= 2,
            "width {width}: too few labels were painted to test"
        );
    }
}

/// Position (column, row) of the first cell of `needle` anywhere in the buffer.
fn position_of(buffer: &ratatui::buffer::Buffer, needle: &str) -> Option<(u16, u16)> {
    (0..buffer.area.height)
        .find_map(|row| column_of(buffer, row, needle).map(|column| (column, row)))
}

#[test]
fn tree_keys_report_the_pane_height_the_tree_tab_draws() {
    for (width, height) in [(80u16, 24u16), (120, 40), (100, 13)] {
        let mut app = App::new();
        app.switch_tab(7);
        let buffer = draw_committed(&mut app, width, height);

        // The tree pane's block draws its side border on column 0 for every
        // inner row, so counting those rows measures the drawn pane.
        let drawn_rows = (0..height)
            .filter(|&y| buffer[(0, y)].symbol() == "│")
            .count();
        assert_eq!(
            drawn_rows,
            tree_pane_height(app.viewport),
            "{width}x{height}: key handling and drawing must report one pane height"
        );
    }
}

#[test]
fn clicking_a_painted_spreadsheet_cell_selects_that_cell() {
    let mut app = App::new();
    app.switch_tab(3);
    let buffer = draw_committed(&mut app, 120, 30);

    // Data cell A3 ("Widget B") and column header E1 ("Q3"): the columns differ in width, and
    // the block border and the chrome rows sit above the grid.
    for (text, column, row) in [("Widget B", 0, 2), ("Q3", 4, 0)] {
        let (x, y) = position_of(&buffer, text).expect("cell text is painted");
        app.handle_mouse_click(x, y);
        assert_eq!(
            app.sheet_state.cursor.position,
            CellAddr::from_zero_based_u64(column, row).expect("valid address"),
            "clicked {text:?} at ({x}, {y})"
        );
    }
}
