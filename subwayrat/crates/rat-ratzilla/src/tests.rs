use super::*;
use ratatui::Terminal;
use ratatui::backend::TestBackend;
use ratcore::pointer_input_routing::PointerModifiers;
use ratcore::subwayrat_web_renderer::{EmbeddedRatzillaDiagnosticCode, embedded_mount_key};

const FIXTURE_CHROME_SHELL: &str = "chrome.shell";
const FIXTURE_CHROME_LABEL: &str = "Chrome shell";
const EMBED_HOST_ID: &str = "meteorite-ratzilla-host";
const MISSING_HOST_ID: &str = "";
const MISSING_FIXTURE_ID: &str = "missing.fixture";
const ZERO_EMBEDDED_SIZE: u32 = 0;
const UNSUPPORTED_BACKEND: &str = "canvas";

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

    let model = default_model();
    apply_input_outcome(
        &model,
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
fn knowledge_fixture_routes_normalized_keyboard_actions_to_typed_intents() {
    let model = default_model();
    let mut state = WebShowcaseState {
        selected_widget: model
            .widget_ids
            .iter()
            .position(|fixture_id| fixture_id == FIXTURE_KNOWLEDGE)
            .expect("knowledge fixture"),
        ..WebShowcaseState::default()
    };

    let next = ratcore::subwayrat_web_renderer::adapt_ratzilla_key_input(
        &ratcore::subwayrat_web_renderer::RatzillaKeyInput::new("ArrowDown", Vec::new()),
    );
    apply_input_outcome(&model, &mut state, next);
    assert_eq!(state.knowledge.intent_marker(), "select:other");

    let activate = ratcore::subwayrat_web_renderer::adapt_ratzilla_key_input(
        &ratcore::subwayrat_web_renderer::RatzillaKeyInput::new("Enter", Vec::new()),
    );
    apply_input_outcome(&model, &mut state, activate);
    assert_eq!(state.knowledge.intent_marker(), "activate:other");
    assert_eq!(state.knowledge.authorized_effects, 0);
    assert_eq!(state.accepted_transitions, 2);
}

#[test]
fn embedded_mount_plan_accepts_shared_browser_fixture() {
    let model = default_model();

    assert!(
        model.embedded_plan.is_accepted(),
        "diagnostics: {:?}",
        model.embedded_plan.diagnostics
    );
    assert_eq!(model.embedded_plan.host_id, EMBED_HOST_ID);
    assert_eq!(model.embedded_plan.fixture_id, FIXTURE_CHROME_SHELL);
    assert_eq!(
        model
            .embedded_plan
            .fixture_facts
            .as_ref()
            .expect("fixture facts")
            .label,
        FIXTURE_CHROME_LABEL
    );
}

#[test]
fn embedded_mount_plan_reports_fail_closed_diagnostics() {
    let model = default_model();
    let descriptor = EmbeddedRatzillaMountDescriptor::new(
        MISSING_HOST_ID,
        MISSING_FIXTURE_ID,
        ZERO_EMBEDDED_SIZE,
        EMBEDDED_HOST_HEIGHT,
    )
    .with_backend(UNSUPPORTED_BACKEND);
    let active = vec![embedded_mount_key(MISSING_HOST_ID)];

    let plan = evaluate_embedded_mount(&descriptor, &model.fixture_rows, &active);

    assert!(!plan.is_accepted());
    assert!(
        plan.diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == EmbeddedRatzillaDiagnosticCode::MissingHostId)
    );
    assert!(plan
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == EmbeddedRatzillaDiagnosticCode::UnsupportedBackend));
    assert!(
        plan.diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == EmbeddedRatzillaDiagnosticCode::ZeroSizedHost)
    );
    assert!(
        plan.diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == EmbeddedRatzillaDiagnosticCode::DuplicateMountKey)
    );
    assert!(plan
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == EmbeddedRatzillaDiagnosticCode::UnsupportedFixture));
}

#[test]
fn default_model_uses_shared_fixture_navigation() {
    let model = default_model();
    let state = WebShowcaseState::default();
    let selected = selected_fixture_row(&model, &state).expect("shared fixture row is selected");

    assert!(model.widget_ids.contains(&FIXTURE_CHROME_SHELL.to_string()));
    assert_eq!(selected.fixture_id, FIXTURE_CHROME_SHELL);
    assert_eq!(selected.label, FIXTURE_CHROME_LABEL);
    assert!(
        selected
            .evidence_text
            .contains("docs/subwayrat-web-renderer.md")
    );
    assert!(selected.launch_context.contains("nix run .#rat-ratzilla"));
}

#[test]
fn fixture_registry_matches_catalog_and_rejects_malformed_entries() {
    let model = default_model();
    assert!(registry_issues(&model, FIXTURE_IMPLEMENTATIONS).is_empty());

    let duplicate = [FIXTURE_IMPLEMENTATIONS[0], FIXTURE_IMPLEMENTATIONS[0]];
    let duplicate_issues = registry_issues(&model, &duplicate);
    assert!(
        duplicate_issues
            .iter()
            .any(|issue| issue.contains("duplicate"))
    );
    assert!(
        duplicate_issues
            .iter()
            .any(|issue| issue.contains("no implementation"))
    );

    let unknown = [FixtureImplementation {
        fixture_id: "native.only",
        adapter: FixtureAdapter::Chrome,
        supports_activation: false,
        native_only: true,
        claims_complete: true,
        has_render_evidence: true,
        has_interaction_evidence: false,
        evidence: "",
    }];
    let unknown_issues = registry_issues(&model, &unknown);
    for expected in [
        "outside browser catalog",
        "no evidence",
        "native-only",
        "complete fixture evidence lacks render or interaction proof",
    ] {
        assert!(
            unknown_issues.iter().any(|issue| issue.contains(expected)),
            "missing registry issue: {expected}: {unknown_issues:?}"
        );
    }

    let mut unsupported = model.clone();
    unsupported.fixture_rows[0].support_status = "unsupported".to_string();
    assert!(
        registry_issues(&unsupported, FIXTURE_IMPLEMENTATIONS)
            .iter()
            .any(|issue| issue.contains("unsupported catalog status"))
    );
    assert!(model.rejected_fixture_candidates.is_empty());
}

#[test]
fn typed_fixture_transitions_accept_and_reject_atomically() {
    let model = default_model();
    let mut state = WebShowcaseState {
        selected_widget: model
            .widget_ids
            .iter()
            .position(|fixture_id| fixture_id == FIXTURE_DIALOG)
            .expect("dialog fixture"),
        ..WebShowcaseState::default()
    };
    assert_eq!(
        apply_fixture_message(
            &model,
            &mut state,
            FixtureMessage::Activate { generation: 1 }
        ),
        FixtureTransition::Accepted
    );
    assert!(!state.dialog_open);
    assert_eq!(state.accepted_transitions, 1);
    assert_eq!(
        apply_fixture_message(&model, &mut state, FixtureMessage::Cancel { generation: 1 }),
        FixtureTransition::Accepted
    );
    assert!(state.dialog_open);
    assert_eq!(
        apply_fixture_message(
            &model,
            &mut state,
            FixtureMessage::SelectNext { generation: 1 }
        ),
        FixtureTransition::Accepted
    );
    assert_eq!(
        apply_fixture_message(
            &model,
            &mut state,
            FixtureMessage::SelectPrevious { generation: 1 }
        ),
        FixtureTransition::Accepted
    );

    assert_eq!(
        apply_fixture_message(
            &model,
            &mut state,
            FixtureMessage::PointerSelect {
                column: FIXTURE_HIT_COLUMN_START,
                row: FIXTURE_HIT_ROW_START,
                generation: 1,
            }
        ),
        FixtureTransition::Accepted
    );

    let accepted = state.clone();
    assert_eq!(
        apply_fixture_message(
            &model,
            &mut state,
            FixtureMessage::Select {
                index: 99,
                generation: 1
            }
        ),
        FixtureTransition::Rejected
    );
    assert_eq!(state.selected_widget, accepted.selected_widget);
    assert_eq!(state.dialog_open, accepted.dialog_open);
    assert_eq!(state.accepted_transitions, accepted.accepted_transitions);

    let unknown = state.clone();
    assert_eq!(
        apply_fixture_message(
            &model,
            &mut state,
            FixtureMessage::SelectById {
                fixture_id: "unknown.fixture",
                generation: 1,
            }
        ),
        FixtureTransition::Rejected
    );
    assert_eq!(state.selected_widget, unknown.selected_widget);
    assert_eq!(state.accepted_transitions, unknown.accepted_transitions);

    let outside_hit_geometry = state.clone();
    assert_eq!(
        apply_fixture_message(
            &model,
            &mut state,
            FixtureMessage::PointerSelect {
                column: 0,
                row: 0,
                generation: 1,
            }
        ),
        FixtureTransition::Rejected
    );
    assert_eq!(state.selected_widget, outside_hit_geometry.selected_widget);
    assert_eq!(
        state.accepted_transitions,
        outside_hit_geometry.accepted_transitions
    );

    let stale = state.clone();
    assert_eq!(
        apply_fixture_message(
            &model,
            &mut state,
            FixtureMessage::SelectNext { generation: 0 }
        ),
        FixtureTransition::Rejected
    );
    assert_eq!(state.selected_widget, stale.selected_widget);
    assert_eq!(state.accepted_transitions, stale.accepted_transitions);

    state.fixture_interactions_enabled = false;
    let disabled = state.clone();
    assert_eq!(
        apply_fixture_message(
            &model,
            &mut state,
            FixtureMessage::Activate { generation: 1 }
        ),
        FixtureTransition::Rejected
    );
    assert_eq!(state.dialog_open, disabled.dialog_open);
    assert_eq!(state.accepted_transitions, disabled.accepted_transitions);
    assert_eq!(
        state.last_diagnostic.as_deref(),
        Some("selected fixture action is disabled")
    );

    state.fixture_interactions_enabled = true;
    assert_eq!(
        apply_fixture_message(
            &model,
            &mut state,
            FixtureMessage::Invalidate {
                generation: 1,
                next_generation: 2,
            }
        ),
        FixtureTransition::Accepted
    );
    assert_eq!(state.fixture_generation, 2);
    let invalid_generation = state.clone();
    assert_eq!(
        apply_fixture_message(
            &model,
            &mut state,
            FixtureMessage::Invalidate {
                generation: 2,
                next_generation: 2,
            }
        ),
        FixtureTransition::Rejected
    );
    assert_eq!(
        state.fixture_generation,
        invalid_generation.fixture_generation
    );
    assert_eq!(state.selected_widget, invalid_generation.selected_widget);
}

#[test]
fn an_invalidation_that_skips_generations_keeps_the_knowledge_fixture_usable() {
    let model = default_model();
    let selected_widget = model
        .widget_ids
        .iter()
        .position(|fixture_id| fixture_id == FIXTURE_KNOWLEDGE)
        .expect("knowledge fixture is in the catalog");
    let mut state = WebShowcaseState {
        selected_widget,
        ..WebShowcaseState::default()
    };

    let invalidated = apply_fixture_message(
        &model,
        &mut state,
        FixtureMessage::Invalidate {
            generation: 1,
            next_generation: 3,
        },
    );
    let activated = apply_fixture_message(
        &model,
        &mut state,
        FixtureMessage::Activate { generation: 3 },
    );

    assert_eq!(invalidated, FixtureTransition::Accepted);
    assert_eq!(
        activated,
        FixtureTransition::Accepted,
        "{:?}",
        state.last_diagnostic
    );
}

#[test]
fn each_catalog_fixture_renders_unique_real_component_content() {
    let model = default_model();
    let cases = [
        (FIXTURE_DIALOG, "Actual rat-chrome dialog viewport"),
        (FIXTURE_CHROME, "Chrome command idle"),
        (FIXTURE_KNOWLEDGE, "knowledge.workflow"),
        (FIXTURE_THEME, "Primary token"),
    ];
    for (fixture_id, expected) in cases {
        let selected_widget = model
            .widget_ids
            .iter()
            .position(|candidate| candidate == fixture_id)
            .expect("fixture in catalog");
        let state = WebShowcaseState {
            selected_widget,
            ..WebShowcaseState::default()
        };
        let backend = TestBackend::new(RENDER_WIDTH, RENDER_HEIGHT);
        let mut terminal = Terminal::new(backend).unwrap();
        terminal
            .draw(|frame| render(frame, &model, &state))
            .unwrap();
        let rendered = format!("{:?}", terminal.backend().buffer());
        assert!(
            rendered.contains(expected),
            "fixture={fixture_id}: {rendered}"
        );
        assert!(rendered.contains("impl=real"));
    }
}

#[test]
fn empty_tiny_disabled_malformed_and_closed_states_render_without_panicking() {
    let model = default_model();
    for selected_widget in 0..model.widget_ids.len() {
        let state = WebShowcaseState {
            selected_widget,
            fixture_interactions_enabled: false,
            ..WebShowcaseState::default()
        };
        for (width, height) in [(0, 0), (1, 1), (12, 5), (RENDER_WIDTH, RENDER_HEIGHT)] {
            let backend = TestBackend::new(width, height);
            let mut terminal = Terminal::new(backend).unwrap();
            terminal
                .draw(|frame| render(frame, &model, &state))
                .unwrap();
            if width == RENDER_WIDTH && height == RENDER_HEIGHT {
                assert!(format!("{:?}", terminal.backend().buffer()).contains("enabled=off"));
            }
        }
    }

    let malformed = WebShowcaseState {
        selected_widget: usize::MAX,
        ..WebShowcaseState::default()
    };
    let backend = TestBackend::new(RENDER_WIDTH, RENDER_HEIGHT);
    let mut terminal = Terminal::new(backend).unwrap();
    terminal
        .draw(|frame| render(frame, &model, &malformed))
        .unwrap();
    assert!(format!("{:?}", terminal.backend().buffer()).contains("no selected fixture"));

    let mut closed = WebShowcaseState {
        selected_widget: model
            .widget_ids
            .iter()
            .position(|fixture_id| fixture_id == FIXTURE_DIALOG)
            .expect("dialog fixture"),
        ..WebShowcaseState::default()
    };
    closed.dialog_open = false;
    let backend = TestBackend::new(RENDER_WIDTH, RENDER_HEIGHT);
    let mut terminal = Terminal::new(backend).unwrap();
    terminal
        .draw(|frame| render(frame, &model, &closed))
        .unwrap();
    assert!(format!("{:?}", terminal.backend().buffer()).contains("Dialog accepted: closed"));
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
    assert!(rendered.contains("embed=true"));
    assert!(rendered.contains(FIXTURE_CHROME_SHELL));
    assert!(rendered.contains(FIXTURE_CHROME_LABEL));
}
