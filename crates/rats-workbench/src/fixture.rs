//! Canonical logical-input fixture shared by every Workbench surface.
//!
//! Shells own physical input normalization and effect execution. They do not
//! own this script: each surface dispatches these exact inputs and produces the
//! same [`SurfaceReceipt`].

use crate::dataset::RecordId;
use crate::message::{
    Effect, EffectOutcome, KeyModifier, SurfaceInput, SurfaceKey, SurfaceKeyCode, Transition,
    encode_diagnostics,
};
use crate::model::{AppModel, DockOrientation, PanelFocus, ThemeId, apply_input};
use crate::projection::project;
use crate::receipt::{SurfaceReceipt, encode_effects, model_state, receipt_step};

/// Fixture schema identity.
pub const FIXTURE_SCHEMA: &str = "rats-workbench-fixture-v1";

/// Replay fixture subject identity.
pub const TRACE_SUBJECT: &str = "workbench";

/// Replay fixture subject version.
pub const TRACE_VERSION: &str = "v1";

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

/// Returns the record identities painted by the model projection.
#[must_use]
pub fn rendered_row_ids(model: &AppModel) -> String {
    project(model)
        .table
        .rows
        .iter()
        .map(|row| row.id.to_string())
        .collect::<Vec<_>>()
        .join(",")
}

/// Canonical observation for the initial model and one surface projection.
#[must_use]
pub fn observation(model: &AppModel, rendered: &str) -> String {
    format!("state={} rendered={rendered}", model_state(model))
}

/// Canonical reference observation without a shell-local projection.
#[must_use]
pub fn reference_observation(model: &AppModel) -> String {
    observation(model, &rendered_row_ids(model))
}

/// Canonical observation for one dispatched input.
#[must_use]
pub fn step_observation(
    input: &SurfaceInput,
    transition: &Transition,
    model: &AppModel,
    rendered: &str,
) -> String {
    format!(
        "input={} accepted={} diagnostics={} effects={} state={} rendered={}",
        input.encode(),
        transition.accepted,
        encode_diagnostics(&transition.diagnostics),
        encode_effects(&transition.effects),
        model_state(model),
        rendered
    )
}

/// Runs the canonical fixture through one shell dispatch and observation path.
pub fn run_trace<F, G>(mut dispatch: F, observe: G) -> (String, Vec<String>)
where
    F: FnMut(&mut AppModel, SurfaceInput) -> Transition,
    G: Fn(&AppModel) -> String,
{
    let mut model = AppModel::new();
    let initial = observation(&model, &observe(&model));
    let mut steps = Vec::with_capacity(fixture_inputs().len());
    for input in fixture_inputs() {
        let transition = dispatch(&mut model, input.clone());
        steps.push(step_observation(
            &input,
            &transition,
            &model,
            &observe(&model),
        ));
    }
    (initial, steps)
}

/// Returns the canonical model trace without a shell-local projection.
#[must_use]
pub fn reference_trace() -> (String, Vec<String>) {
    run_trace(apply_input, rendered_row_ids)
}

/// Returns the encoded canonical inputs, one per replay step.
#[must_use]
pub fn encoded_fixture_inputs() -> Vec<String> {
    fixture_inputs()
        .iter()
        .map(SurfaceInput::encode)
        .collect()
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

    #[test]
    fn canonical_trace_is_deterministic_and_covers_every_input() {
        let (initial, steps) = reference_trace();
        assert_eq!(initial, reference_observation(&AppModel::new()));
        assert_eq!(rendered_row_ids(&AppModel::new()), "r01,r02,r03,r04,r05,r06,r07,r08");
        assert_eq!(
            (initial.clone(), steps.clone()),
            reference_trace()
        );
        assert_eq!(steps.len(), fixture_inputs().len());
        assert!(initial.starts_with("state=rev=0"));
        assert!(initial.contains("rendered=r01,r02,r03"));
        assert!(steps[0].starts_with("input=resize:100x30 accepted=true"));
        assert!(steps[0].contains("rendered="));
    }

    #[test]
    fn encoded_inputs_match_the_receipt_inputs() {
        let receipt = reference_receipt();
        let encoded = encoded_fixture_inputs();
        assert_eq!(encoded.len(), receipt.steps.len());
        for (index, step) in receipt.steps.iter().enumerate() {
            assert_eq!(step.input, encoded[index], "step={}", index + 1);
        }
    }
}
