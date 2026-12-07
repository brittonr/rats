//! Canonical logical-input fixture shared by every Workbench surface.
//!
//! Shells own physical input normalization and effect execution. They do not
//! own this script: each surface dispatches these exact inputs and produces the
//! same [`SurfaceReceipt`].

use crate::dataset::RecordId;
use crate::message::{
    Effect, EffectOutcome, KeyModifier, SurfaceInput, SurfaceKey, SurfaceKeyCode, Transition,
};
use crate::model::{AppModel, DockOrientation, PanelFocus, ThemeId, apply_input};
use crate::receipt::{SurfaceReceipt, model_state, receipt_step};

/// Fixture schema identity.
pub const FIXTURE_SCHEMA: &str = "rats-workbench-fixture-v1";

fn plain(code: SurfaceKeyCode) -> SurfaceKey {
    SurfaceKey::plain(code)
}

fn key(character: char) -> SurfaceKey {
    SurfaceKey::character(character)
}

fn control(character: char) -> SurfaceKey {
    SurfaceKey::new(
        SurfaceKeyCode::Character(character),
        &[KeyModifier::Control],
    )
}

/// The canonical input script.
#[must_use]
pub fn fixture_inputs() -> Vec<SurfaceInput> {
    vec![
        SurfaceInput::Resize {
            columns: 100,
            rows: 30,
        },
        SurfaceInput::Key(plain(SurfaceKeyCode::Tab)),
        SurfaceInput::Key(plain(SurfaceKeyCode::Down)),
        SurfaceInput::Key(key(' ')),
        SurfaceInput::Key(plain(SurfaceKeyCode::Down)),
        SurfaceInput::Key(plain(SurfaceKeyCode::Down)),
        SurfaceInput::Key(plain(SurfaceKeyCode::Tab)),
        SurfaceInput::Key(plain(SurfaceKeyCode::Down)),
        SurfaceInput::Key(plain(SurfaceKeyCode::Down)),
        SurfaceInput::Key(plain(SurfaceKeyCode::Down)),
        SurfaceInput::Key(key('/')),
        SurfaceInput::Text("dock".to_string()),
        SurfaceInput::Key(plain(SurfaceKeyCode::Enter)),
        SurfaceInput::Text("rejected".to_string()),
        SurfaceInput::Key(control('p')),
        SurfaceInput::Text("theme".to_string()),
        SurfaceInput::Key(plain(SurfaceKeyCode::Enter)),
        SurfaceInput::Key(control('p')),
        SurfaceInput::Text("dock".to_string()),
        SurfaceInput::Key(plain(SurfaceKeyCode::Enter)),
        SurfaceInput::EffectCompleted {
            effect: Effect::PersistLayout {
                orientation: DockOrientation::Vertical,
                split_percent: 24,
            },
            outcome: EffectOutcome::Ok,
        },
        SurfaceInput::Key(control('t')),
        SurfaceInput::Key(plain(SurfaceKeyCode::Enter)),
        SurfaceInput::Key(plain(SurfaceKeyCode::Tab)),
        SurfaceInput::Key(plain(SurfaceKeyCode::Tab)),
        SurfaceInput::Key(plain(SurfaceKeyCode::Enter)),
        SurfaceInput::EffectCompleted {
            effect: Effect::ConfirmRecord {
                record: RecordId::new(2),
            },
            outcome: EffectOutcome::Ok,
        },
        SurfaceInput::Key(plain(SurfaceKeyCode::Escape)),
        SurfaceInput::Pointer {
            panel: PanelFocus::Table,
            row: 2,
        },
        SurfaceInput::Resize {
            columns: 60,
            rows: 18,
        },
        SurfaceInput::Key(plain(SurfaceKeyCode::PageDown)),
        SurfaceInput::Key(control('p')),
        SurfaceInput::Text("export".to_string()),
        SurfaceInput::Key(plain(SurfaceKeyCode::Enter)),
        SurfaceInput::EffectCompleted {
            effect: Effect::ExportReceipt,
            outcome: EffectOutcome::Ok,
        },
        SurfaceInput::Key(plain(SurfaceKeyCode::Escape)),
        SurfaceInput::Text("\u{7}".to_string()),
        SurfaceInput::Key(control('p')),
        SurfaceInput::Text("\u{7}".to_string()),
        SurfaceInput::Key(plain(SurfaceKeyCode::Escape)),
        SurfaceInput::Resize { columns: 0, rows: 0 },
        SurfaceInput::Key(control('p')),
        SurfaceInput::Text("theme".to_string()),
        SurfaceInput::Key(plain(SurfaceKeyCode::Enter)),
    ]
}

/// Runs the fixture through a surface dispatch closure.
pub fn run_fixture<F>(mut dispatch: F) -> SurfaceReceipt
where
    F: FnMut(&mut AppModel, SurfaceInput) -> Transition,
{
    let mut model = AppModel::new();
    let initial = model_state(&model);
    let mut steps = Vec::new();
    for (index, input) in fixture_inputs().into_iter().enumerate() {
        let transition = dispatch(&mut model, input.clone());
        steps.push(receipt_step(index + 1, &input.encode(), &transition, &model));
    }
    SurfaceReceipt { initial, steps }
}

/// Runs the fixture through the model's own dispatch.
#[must_use]
pub fn reference_receipt() -> SurfaceReceipt {
    run_fixture(apply_input)
}

/// Verifies the fixture's expected terminal model values.
#[must_use]
pub fn expected_terminal_state() -> (ThemeId, DockOrientation, usize) {
    (
        ThemeId::Light,
        DockOrientation::Vertical,
        AppModel::new().dataset().records().len(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::projection::project;

    #[test]
    fn fixture_exercises_every_workbench_family() {
        let receipt = reference_receipt();
        let text = receipt.render();
        assert!(text.contains("theme=light"));
        assert!(text.contains("theme=dark"));
        assert!(text.contains("dock=vertical"));
        assert!(text.contains("palette=open:1"));
        assert!(text.contains("dialog=open:1"));
        assert!(text.contains("query=text:dock"));
        assert!(text.contains("tree="));
        assert!(text.contains("resize=60x18"));
    }

    #[test]
    fn palette_theme_command_changes_only_the_theme() {
        let mut model = AppModel::new();
        let before = project(&model);
        for input in [
            SurfaceInput::Key(control('p')),
            SurfaceInput::Text("theme".to_string()),
            SurfaceInput::Key(plain(SurfaceKeyCode::Enter)),
        ] {
            let transition = apply_input(&mut model, input);
            assert!(transition.accepted);
        }
        let after = project(&model);
        assert_ne!(before.theme.id, after.theme.id);
        assert_eq!(before.table, after.table);
        assert_eq!(before.dialog, after.dialog);
        assert_eq!(before.tree, after.tree);
    }

    #[test]
    fn rejected_inputs_leave_the_model_identical() {
        let mut model = AppModel::new();
        let before = model_state(&model);
        let transition = apply_input(&mut model, SurfaceInput::Text("x".to_string()));
        assert!(!transition.accepted);
        assert_eq!(model_state(&model), before);
        assert_eq!(model.revision(), 0);
    }

    #[test]
    fn resize_to_zero_is_accepted_and_projects_no_panels() {
        let mut model = AppModel::new();
        let transition = apply_input(
            &mut model,
            SurfaceInput::Resize {
                columns: 0,
                rows: 0,
            },
        );
        assert!(transition.accepted);
        assert!(project(&model).dock.panels.is_empty());
    }

    #[test]
    fn pointer_rows_outside_the_visible_window_are_rejected() {
        let mut model = AppModel::new();
        let transition = apply_input(
            &mut model,
            SurfaceInput::Pointer {
                panel: PanelFocus::Table,
                row: 99,
            },
        );
        assert!(!transition.accepted);
        assert_eq!(transition.diagnostics[0].code(), crate::message::DiagnosticCode::PointerOutOfRange);
    }

    #[test]
    fn fixture_ends_on_the_expected_theme_and_dock() {
        let mut model = AppModel::new();
        for input in fixture_inputs() {
            let _ = apply_input(&mut model, input);
        }
        let (theme, dock, _) = expected_terminal_state();
        assert_eq!(model.theme(), theme);
        assert_eq!(model.docking().orientation, dock);
        assert!(model.pending_effects().is_empty());
    }
}
