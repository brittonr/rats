use super::*;
use crate::message::{KeyModifier, SurfaceKeyCode};
use crate::projection::project;
use crate::receipt::model_state;

fn press(code: SurfaceKeyCode) -> SurfaceInput {
    SurfaceInput::Key(SurfaceKey::plain(code))
}

fn ctrl(character: char) -> SurfaceInput {
    SurfaceInput::Key(SurfaceKey::new(
        SurfaceKeyCode::Character(character),
        &[KeyModifier::Control],
    ))
}

#[test]
fn initial_model_projects_the_builtin_dataset() {
    let model = AppModel::new();
    assert_eq!(model.dataset().records().len(), 12);
    assert_eq!(model.query().matches.len(), 12);
    assert_eq!(model.table().viewport.cursor(), 0);
    assert_eq!(model.revision(), 0);
    assert_eq!(model.focus(), PanelFocus::Table);
    assert_eq!(model.theme(), ThemeId::Dark);
}

#[test]
fn query_filter_uses_ratcore_query_and_keeps_the_window_bounded() {
    let mut model = AppModel::new();
    assert!(apply_input(&mut model, press(SurfaceKeyCode::Escape).clone()).accepted);
    let _ = apply_input(&mut model, press(SurfaceKeyCode::Tab));
    let _ = apply_input(&mut model, press(SurfaceKeyCode::Tab));
    assert_eq!(model.focus(), PanelFocus::Table);
    let _ = apply_input(&mut model, SurfaceInput::Key(SurfaceKey::character('/')));
    let transition = apply_input(&mut model, SurfaceInput::Text("dock".to_string()));
    assert!(transition.accepted);
    assert_eq!(model.query().matches.len(), 1);
    let view = project(&model);
    assert_eq!(view.table.total, 1);
    assert_eq!(view.table.rows.len(), 1);
    assert_eq!(view.table.rows[0].title, "Docking split");
    assert_eq!(view.table.rows[0].id, RecordId::new(2));
}

#[test]
fn control_characters_are_rejected_without_state_change() {
    let mut model = AppModel::new();
    let _ = apply_input(&mut model, SurfaceInput::Key(SurfaceKey::character('/')));
    let before = model_state(&model);
    let transition = apply_input(&mut model, SurfaceInput::Text("\u{7}".to_string()));
    assert!(!transition.accepted);
    assert_eq!(model_state(&model), before);
}

#[test]
fn tree_expansion_and_selection_follow_the_shared_tree_model() {
    let mut model = AppModel::new();
    let _ = apply_input(&mut model, press(SurfaceKeyCode::Tab));
    assert_eq!(model.focus(), PanelFocus::Tree);
    let initial_rows = model.visible_tree_rows().len();
    let transition = apply_input(&mut model, SurfaceInput::Key(SurfaceKey::character(' ')));
    assert!(transition.accepted);
    assert!(model.visible_tree_rows().len() > initial_rows);
    let expanded = model.tree().expanded.iter().map(|node| node.get()).collect::<Vec<_>>();
    assert_eq!(expanded, vec![100]);
}

#[test]
fn dialog_activation_emits_a_confirm_effect_and_closes() {
    let mut model = AppModel::new();
    let transition = apply_input(&mut model, press(SurfaceKeyCode::Enter));
    assert!(transition.accepted);
    assert!(model.dialog().is_open());
    assert_eq!(model.focus(), PanelFocus::Dialog);
    let transition = apply_input(&mut model, press(SurfaceKeyCode::Enter));
    assert!(transition.accepted);
    assert_eq!(
        transition.effects,
        vec![Effect::ConfirmRecord {
            record: RecordId::new(1)
        }]
    );
    assert!(!model.dialog().is_open());
    assert_eq!(model.pending_effects(), &[Effect::ConfirmRecord {
        record: RecordId::new(1)
    }]);
    let transition = apply_input(
        &mut model,
        SurfaceInput::EffectCompleted {
            effect: Effect::ConfirmRecord {
                record: RecordId::new(1),
            },
            outcome: EffectOutcome::Ok,
        },
    );
    assert!(transition.accepted);
    assert!(model.pending_effects().is_empty());
}

#[test]
fn dock_toggle_emits_persist_layout_and_completion_clears_it() {
    let mut model = AppModel::new();
    let transition = apply_input(&mut model, ctrl('d'));
    assert!(transition.accepted);
    assert_eq!(model.docking().orientation, DockOrientation::Vertical);
    assert_eq!(
        transition.effects,
        vec![Effect::PersistLayout {
            orientation: DockOrientation::Vertical,
            split_percent: 24
        }]
    );
    let effect = transition.effects[0].clone();
    let transition = apply_input(
        &mut model,
        SurfaceInput::EffectCompleted {
            effect: effect.clone(),
            outcome: EffectOutcome::Ok,
        },
    );
    assert!(transition.accepted);
    assert!(model.pending_effects().is_empty());
    let transition = apply_input(
        &mut model,
        SurfaceInput::EffectCompleted {
            effect,
            outcome: EffectOutcome::Ok,
        },
    );
    assert!(!transition.accepted);
    assert_eq!(transition.diagnostics[0].code(), DiagnosticCode::UnknownEffect);
}

#[test]
fn pointer_selection_translates_visible_rows_to_result_indices() {
    let mut model = AppModel::new();
    let _ = apply_input(&mut model, press(SurfaceKeyCode::PageDown));
    let start = model.table().viewport.scroll_offset();
    assert!(start > 0);
    let transition = apply_input(
        &mut model,
        SurfaceInput::Pointer {
            panel: PanelFocus::Table,
            row: 1,
        },
    );
    assert!(transition.accepted);
    assert_eq!(
        model.table().viewport.cursor(),
        start.saturating_add(1)
    );
    assert_eq!(model.focus(), PanelFocus::Table);
}

#[test]
fn palette_theme_command_leaves_table_and_dialog_state_untouched() {
    let mut model = AppModel::new();
    let before = project(&model);
    for input in [ctrl('p'), SurfaceInput::Text("theme".to_string()), press(SurfaceKeyCode::Enter)] {
        assert!(apply_input(&mut model, input).accepted);
    }
    let after = project(&model);
    assert_eq!(after.theme.id, ThemeId::Light);
    assert_eq!(before.table, after.table);
    assert_eq!(before.dialog, after.dialog);
    assert_eq!(before.tree, after.tree);
    assert_eq!(before.query, after.query);
}

#[test]
fn every_palette_command_resolves_to_a_model_action() {
    for spec in crate::bindings::COMMANDS {
        let id = ratcore::action_registry::ActionId::new(spec.command.action_id());
        assert_eq!(
            crate::bindings::WorkbenchCommand::from_action_id(&id),
            Some(spec.command)
        );
    }
}

#[test]
fn subscriptions_report_pending_effects() {
    let mut model = AppModel::new();
    assert!(subscriptions(&model).is_empty());
    let _ = apply_input(&mut model, ctrl('d'));
    assert_eq!(
        subscriptions(&model),
        vec![Subscription::Execute(Effect::PersistLayout {
            orientation: DockOrientation::Vertical,
            split_percent: 24
        })]
    );
}

#[test]
fn rejected_messages_preserve_revision_and_state() {
    let mut model = AppModel::new();
    let before = model_state(&model);
    let transition = update(&mut model, AppMessage::Text("x".to_string()));
    assert!(!transition.accepted);
    assert_eq!(model_state(&model), before);
    assert_eq!(model.revision(), 0);
}

#[test]
fn table_projection_rows_are_exactly_the_model_window() {
    let mut model = AppModel::new();
    for _ in 0..20 {
        let _ = apply_input(&mut model, press(SurfaceKeyCode::Down));
    }
    let view = project(&model);
    let expected = model
        .query()
        .matches
        .iter()
        .skip(view.table.visible_start)
        .take(view.table.visible_end - view.table.visible_start)
        .map(|index| model.dataset().records()[*index].id())
        .collect::<Vec<_>>();
    let actual = view
        .table
        .rows
        .iter()
        .map(|row| row.id)
        .collect::<Vec<_>>();
    assert_eq!(actual, expected);
}
