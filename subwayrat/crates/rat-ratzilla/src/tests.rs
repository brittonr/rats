use super::*;
use ratatui::Terminal;
use ratatui::backend::TestBackend;
use ratcore::pointer_input_routing::PointerModifiers;

#[test]
fn evidence_names_web_shell_widgets_and_unsupported_paths() {
    let evidence = evidence();

    assert!(
        evidence
            .rendered_widget_ids
            .contains(&"chrome.shell".to_string())
    );
    assert!(
        evidence
            .rendered_widget_ids
            .contains(&"theme.tokens".to_string())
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
fn evidence_separates_typecheck_link_bundle_and_native_smoke() {
    let evidence = evidence();

    assert!(evidence.checks.iter().any(|check| {
        check.kind == WebRendererCheckKind::WebShowcase
            && check.command.contains("cargo check")
            && check.status == WebRendererCheckStatus::Passed
    }));
    assert!(evidence.checks.iter().any(|check| {
        check.kind == WebRendererCheckKind::WebShowcaseLink
            && check.command.contains("cargo build")
            && check.status == WebRendererCheckStatus::Passed
    }));
    assert!(evidence.checks.iter().any(|check| {
        check.kind == WebRendererCheckKind::BrowserBundle
            && check.command.contains("Trunk.toml")
            && check.status == WebRendererCheckStatus::Passed
    }));
    assert!(evidence.checks.iter().any(|check| {
        check.kind == WebRendererCheckKind::NativeShowcase
            && check.package == "rat-ratzilla"
            && check.command.contains("cargo test")
            && check.status == WebRendererCheckStatus::Passed
    }));
}

#[test]
fn failed_link_evidence_keeps_critical_section_blocker() {
    let evidence = build_subwayrat_web_renderer_evidence(
        vec![
            WebRendererCheck::new(
                WebRendererCheckKind::WebShowcaseLink,
                "rat-ratzilla",
                "cargo build --target wasm32-unknown-unknown -p rat-ratzilla",
                WebRendererCheckStatus::Failed,
            )
            .with_blocker("missing wasm critical-section backend"),
        ],
        Vec::new(),
        Vec::new(),
    );

    let link_check = evidence
        .checks
        .iter()
        .find(|check| check.kind == WebRendererCheckKind::WebShowcaseLink)
        .expect("failed link check is recorded");

    assert_eq!(link_check.status, WebRendererCheckStatus::Failed);
    assert_eq!(
        link_check.blocker.as_deref(),
        Some("missing wasm critical-section backend")
    );
}

#[test]
fn ratzilla_mouse_modifiers_preserve_exposed_backend_flags() {
    let modifiers = ratzilla_mouse_modifiers(true, true, true);

    assert_eq!(
        modifiers,
        PointerModifiers {
            ctrl: true,
            alt: true,
            shift: true,
            meta: false,
        }
    );
}

#[test]
fn ratzilla_mouse_modifiers_keep_unexposed_meta_false() {
    let modifiers = ratzilla_mouse_modifiers(false, false, false);

    assert_eq!(
        modifiers,
        PointerModifiers {
            ctrl: false,
            alt: false,
            shift: false,
            meta: false,
        }
    );
}

#[test]
fn input_outcome_updates_pointer_modifier_summary() {
    let modifiers = ratzilla_mouse_modifiers(true, false, true);
    let mut state = WebShowcaseState::default();

    apply_input_outcome(
        &mut state,
        WebInputOutcome {
            action_id: Some("pointer.route".to_string()),
            diagnostic: None,
            pointer_modifiers: Some(modifiers),
        },
    );

    assert_eq!(state.last_pointer_modifiers, Some(modifiers));
    assert_eq!(
        pointer_modifier_summary(state.last_pointer_modifiers),
        "Ctrl+Shift"
    );
}

#[test]
fn selected_widget_rejects_out_of_range_index() {
    let model = default_model();
    let state = WebShowcaseState {
        selected_widget: model.widget_ids.len(),
        ..WebShowcaseState::default()
    };

    assert_eq!(selected_widget_id(&model, &state), None);
    assert_eq!(selected_fixture_row(&model, &state), None);
}

#[test]
fn default_model_uses_shared_fixture_navigation() {
    let model = default_model();
    let state = WebShowcaseState::default();
    let selected = selected_fixture_row(&model, &state).expect("shared fixture row is selected");

    assert!(model.widget_ids.contains(&"chrome.shell".to_string()));
    assert_eq!(selected.fixture_id, "chrome.shell");
    assert_eq!(selected.label, "Chrome shell");
    assert!(
        selected
            .evidence_text
            .contains("docs/subwayrat-web-renderer.md")
    );
    assert!(selected.launch_context.contains("trunk serve"));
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
    assert!(rendered.contains("chrome.shell"));
    assert!(rendered.contains("Chrome shell"));
}
