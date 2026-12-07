//! Crossterm-owned physical normalization and the shared dispatch entry point.

use rats_workbench::message::{
    KeyModifier, SurfaceInput, SurfaceKey, SurfaceKeyCode, Transition,
};
use rats_workbench::model::AppModel;
use rats_workbench::{apply_input, reference_receipt, run_fixture, run_trace};

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

/// Dispatches one normalized input through the one Workbench model.
#[must_use]
pub fn dispatch(model: &mut AppModel, input: SurfaceInput) -> Transition {
    apply_input(model, input)
}

/// Normalizes a Crossterm key event to model input.
///
/// Text characters become [`SurfaceInput::Text`] unless the stroke is bound to
/// a command. The shell never inspects focus or filters data here.
#[must_use]
pub fn normalize_key(event: KeyEvent) -> Option<SurfaceInput> {
    let modifiers = key_modifiers(event.modifiers);
    let code = match event.code {
        KeyCode::Char(character) => {
            let character = character.to_ascii_lowercase();
            if modifiers.is_empty() && !matches!(character, ' ' | '/') {
                return Some(SurfaceInput::Text(character.to_string()));
            }
            SurfaceKeyCode::Character(character)
        }
        KeyCode::Enter => SurfaceKeyCode::Enter,
        KeyCode::Esc => SurfaceKeyCode::Escape,
        KeyCode::Tab => SurfaceKeyCode::Tab,
        KeyCode::BackTab => SurfaceKeyCode::BackTab,
        KeyCode::Up => SurfaceKeyCode::Up,
        KeyCode::Down => SurfaceKeyCode::Down,
        KeyCode::Left => SurfaceKeyCode::Left,
        KeyCode::Right => SurfaceKeyCode::Right,
        KeyCode::Home => SurfaceKeyCode::Home,
        KeyCode::End => SurfaceKeyCode::End,
        KeyCode::PageUp => SurfaceKeyCode::PageUp,
        KeyCode::PageDown => SurfaceKeyCode::PageDown,
        KeyCode::Backspace => SurfaceKeyCode::Backspace,
        KeyCode::Delete => SurfaceKeyCode::Delete,
        _ => return None,
    };
    Some(SurfaceInput::Key(SurfaceKey::new(code, &modifiers)))
}

fn key_modifiers(modifiers: KeyModifiers) -> Vec<KeyModifier> {
    let mut mapped = Vec::new();
    if modifiers.contains(KeyModifiers::CONTROL) {
        mapped.push(KeyModifier::Control);
    }
    if modifiers.contains(KeyModifiers::ALT) {
        mapped.push(KeyModifier::Alt);
    }
    if modifiers.contains(KeyModifiers::SHIFT) {
        mapped.push(KeyModifier::Shift);
    }
    if modifiers.contains(KeyModifiers::SUPER) {
        mapped.push(KeyModifier::Meta);
    }
    mapped
}

/// Returns the fixture receipt produced by this shell's dispatch path.
#[must_use]
pub fn surface_receipt() -> rats_workbench::SurfaceReceipt {
    run_fixture(dispatch)
}

/// Returns the canonical model reference receipt.
#[must_use]
pub fn model_reference() -> rats_workbench::SurfaceReceipt {
    reference_receipt()
}

/// Returns the cross-surface trace through the terminal projection.
#[must_use]
pub fn surface_trace() -> (String, Vec<String>) {
    run_trace(dispatch, |model| {
        crate::view::painted_record_ids(&model.view()).join(",")
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tui_receipt_is_byte_identical_to_the_model_reference() {
        let receipt = surface_receipt();
        assert_eq!(receipt.steps.len(), rats_workbench::fixture_inputs().len());
        if let Err(difference) =
            rats_workbench::compare_receipts("rat-workbench", &receipt, &model_reference())
        {
            panic!("{difference}");
        }
    }

    #[test]
    fn terminal_trace_observes_the_shared_projection() {
        let (initial, steps) = surface_trace();
        let (reference_initial, reference_steps) = rats_workbench::reference_trace();
        assert_eq!(initial, reference_initial);
        assert_eq!(steps, reference_steps);
    }

    #[test]
    fn crossterm_keys_normalize_to_the_canonical_binding_inputs() {
        for (event, expected) in [
            (
                KeyEvent::new(KeyCode::Char('p'), KeyModifiers::CONTROL),
                SurfaceInput::Key(SurfaceKey::new(
                    SurfaceKeyCode::Character('p'),
                    &[KeyModifier::Control],
                )),
            ),
            (
                KeyEvent::new(KeyCode::Down, KeyModifiers::empty()),
                SurfaceInput::Key(SurfaceKey::plain(SurfaceKeyCode::Down)),
            ),
            (
                KeyEvent::new(KeyCode::Enter, KeyModifiers::empty()),
                SurfaceInput::Key(SurfaceKey::plain(SurfaceKeyCode::Enter)),
            ),
            (
                KeyEvent::new(KeyCode::Esc, KeyModifiers::empty()),
                SurfaceInput::Key(SurfaceKey::plain(SurfaceKeyCode::Escape)),
            ),
            (
                KeyEvent::new(KeyCode::Char(' '), KeyModifiers::empty()),
                SurfaceInput::Key(SurfaceKey::character(' ')),
            ),
            (
                KeyEvent::new(KeyCode::Char('/'), KeyModifiers::empty()),
                SurfaceInput::Key(SurfaceKey::character('/')),
            ),
            (
                KeyEvent::new(KeyCode::Char('d'), KeyModifiers::empty()),
                SurfaceInput::Text("d".to_string()),
            ),
        ] {
            assert_eq!(normalize_key(event), Some(expected));
        }
    }

    #[test]
    fn every_fixture_key_survives_crossterm_normalization() {
        for input in rats_workbench::fixture_inputs() {
            let SurfaceInput::Key(key) = &input else {
                continue;
            };
            let code = match key.code() {
                SurfaceKeyCode::Character(character) => KeyCode::Char(character),
                SurfaceKeyCode::Enter => KeyCode::Enter,
                SurfaceKeyCode::Escape => KeyCode::Esc,
                SurfaceKeyCode::Tab => KeyCode::Tab,
                SurfaceKeyCode::BackTab => KeyCode::BackTab,
                SurfaceKeyCode::Up => KeyCode::Up,
                SurfaceKeyCode::Down => KeyCode::Down,
                SurfaceKeyCode::Left => KeyCode::Left,
                SurfaceKeyCode::Right => KeyCode::Right,
                SurfaceKeyCode::Home => KeyCode::Home,
                SurfaceKeyCode::End => KeyCode::End,
                SurfaceKeyCode::PageUp => KeyCode::PageUp,
                SurfaceKeyCode::PageDown => KeyCode::PageDown,
                SurfaceKeyCode::Backspace => KeyCode::Backspace,
                SurfaceKeyCode::Delete => KeyCode::Delete,
            };
            let modifiers = key
                .modifiers()
                .iter()
                .fold(KeyModifiers::empty(), |modifiers, modifier| {
                    modifiers
                        | match modifier {
                            KeyModifier::Control => KeyModifiers::CONTROL,
                            KeyModifier::Alt => KeyModifiers::ALT,
                            KeyModifier::Shift => KeyModifiers::SHIFT,
                            KeyModifier::Meta => KeyModifiers::SUPER,
                        }
                });
            assert_eq!(
                normalize_key(KeyEvent::new(code, modifiers)),
                Some(input.clone()),
                "{}",
                key.encode()
            );
        }
    }
}
