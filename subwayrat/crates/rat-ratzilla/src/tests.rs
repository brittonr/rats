use super::*;
use ratatui::Terminal;
use ratatui::backend::TestBackend;

#[test]
fn evidence_names_web_shell_widgets_and_unsupported_paths() {
    let evidence = evidence();

    assert!(
        evidence
            .rendered_widget_ids
            .contains(&WIDGET_SPINNER.to_string())
    );
    assert!(
        evidence
            .rendered_widget_ids
            .contains(&WIDGET_PROGRESS.to_string())
    );
    assert!(
        evidence
            .unsupported_native_paths
            .iter()
            .any(|path| path.contains("raw-mode"))
    );
    assert!(!evidence.evidence_hash.is_empty());
}

#[test]
fn selected_widget_rejects_out_of_range_index() {
    let model = default_model();
    let state = WebShowcaseState {
        selected_widget: model.widget_ids.len(),
        ..WebShowcaseState::default()
    };

    assert_eq!(selected_widget_id(&model, &state), None);
}

#[test]
fn render_smoke_names_ratzilla_shell() {
    let backend = TestBackend::new(RENDER_WIDTH, RENDER_HEIGHT);
    let mut terminal = Terminal::new(backend).unwrap();
    let model = default_model();
    let state = WebShowcaseState::default();

    terminal
        .draw(|frame| render(frame, &model, &state))
        .unwrap();
    let rendered = format!("{:?}", terminal.backend().buffer());

    assert!(rendered.contains("Ratzilla"));
    assert!(rendered.contains(WIDGET_SPINNER));
}
