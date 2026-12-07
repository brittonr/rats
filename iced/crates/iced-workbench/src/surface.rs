//! Iced-owned physical normalization and the shared dispatch entry point.

use iced::keyboard::{self, key::Named};
use rats_workbench::message::{KeyModifier, SurfaceInput, SurfaceKey, SurfaceKeyCode, Transition};
use rats_workbench::model::AppModel;
use rats_workbench::{apply_input, reference_receipt, run_fixture, run_trace};

/// Dispatches one normalized input through the one Workbench model.
#[must_use]
pub fn dispatch(model: &mut AppModel, input: SurfaceInput) -> Transition {
    apply_input(model, input)
}

/// Normalizes an Iced keyboard event.
#[must_use]
pub fn normalize_key_event(event: &keyboard::Event) -> Option<SurfaceInput> {
    let keyboard::Event::KeyPressed {
        key, modifiers, text, ..
    } = event
    else {
        return None;
    };
    let modifiers = normalize_modifiers(*modifiers);
    let code = match key.as_ref() {
        keyboard::Key::Character(character) => {
            let character = character.to_ascii_lowercase();
            if modifiers.is_empty()
                && !matches!(character.as_str(), " " | "/")
                && let Some(text) = text.clone().filter(|text| !text.is_empty())
                && !text.chars().any(char::is_control)
            {
                return Some(SurfaceInput::Text(text.to_string()));
            }
            let character = character.chars().next()?;
            SurfaceKeyCode::Character(character)
        }
        keyboard::Key::Named(named) => match named {
            Named::Enter => SurfaceKeyCode::Enter,
            Named::Escape => SurfaceKeyCode::Escape,
            Named::Tab if modifiers.contains(&KeyModifier::Shift) => {
                let modifiers = modifiers
                    .iter()
                    .copied()
                    .filter(|modifier| *modifier != KeyModifier::Shift)
                    .collect::<Vec<_>>();
                return Some(SurfaceInput::Key(SurfaceKey::new(
                    SurfaceKeyCode::BackTab,
                    &modifiers,
                )));
            }
            Named::Tab => SurfaceKeyCode::Tab,
            Named::ArrowUp => SurfaceKeyCode::Up,
            Named::ArrowDown => SurfaceKeyCode::Down,
            Named::ArrowLeft => SurfaceKeyCode::Left,
            Named::ArrowRight => SurfaceKeyCode::Right,
            Named::Home => SurfaceKeyCode::Home,
            Named::End => SurfaceKeyCode::End,
            Named::PageUp => SurfaceKeyCode::PageUp,
            Named::PageDown => SurfaceKeyCode::PageDown,
            Named::Backspace => SurfaceKeyCode::Backspace,
            Named::Delete => SurfaceKeyCode::Delete,
            _ => return None,
        },
        keyboard::Key::Unidentified => return None,
    };
    Some(SurfaceInput::Key(SurfaceKey::new(code, &modifiers)))
}

fn normalize_modifiers(modifiers: keyboard::Modifiers) -> Vec<KeyModifier> {
    let mut mapped = Vec::new();
    if modifiers.contains(keyboard::Modifiers::CTRL) {
        mapped.push(KeyModifier::Control);
    }
    if modifiers.contains(keyboard::Modifiers::ALT) {
        mapped.push(KeyModifier::Alt);
    }
    if modifiers.contains(keyboard::Modifiers::SHIFT) {
        mapped.push(KeyModifier::Shift);
    }
    if modifiers.contains(keyboard::Modifiers::LOGO) {
        mapped.push(KeyModifier::Meta);
    }
    mapped
}

/// Returns the fixture receipt through this shell's dispatch path.
#[must_use]
pub fn surface_receipt() -> rats_workbench::SurfaceReceipt {
    run_fixture(dispatch)
}

/// Returns the canonical model receipt.
#[must_use]
pub fn model_reference() -> rats_workbench::SurfaceReceipt {
    reference_receipt()
}

/// Returns the cross-surface trace through the Iced projection.
#[must_use]
pub fn surface_trace() -> (String, Vec<String>) {
    run_trace(dispatch, |model| {
        visible_row_labels(&model.view()).join(",")
    })
}

/// Returns the semantic row labels painted by the Iced view.
#[must_use]
pub fn visible_row_labels(view: &rats_workbench::projection::WorkbenchView) -> Vec<String> {
    view.table
        .rows
        .iter()
        .map(|row| row.id.to_string())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn key_pressed(key: keyboard::Key, modifiers: keyboard::Modifiers, text: Option<&str>) -> keyboard::Event {
        keyboard::Event::KeyPressed {
            key: key.clone(),
            modified_key: key,
            physical_key: keyboard::key::Physical::Unidentified(
                keyboard::key::NativeCode::Unidentified,
            ),
            location: keyboard::Location::Standard,
            modifiers,
            text: text.map(|text| text.to_string().into()),
            repeat: false,
        }
    }

    #[test]
    fn iced_receipt_is_byte_identical_to_the_model_reference() {
        let receipt = surface_receipt();
        assert_eq!(receipt.steps.len(), rats_workbench::fixture_inputs().len());
        if let Err(difference) =
            rats_workbench::compare_receipts("iced-workbench", &receipt, &model_reference())
        {
            panic!("{difference}");
        }
    }

    #[test]
    fn iced_trace_observes_the_shared_projection() {
        assert_eq!(surface_trace(), rats_workbench::reference_trace());
    }

    #[test]
    fn iced_control_keys_normalize_to_canonical_strokes() {
        let event = key_pressed(
            keyboard::Key::Character("p".into()),
            keyboard::Modifiers::CTRL,
            None,
        );
        assert_eq!(
            normalize_key_event(&event),
            Some(SurfaceInput::Key(SurfaceKey::new(
                SurfaceKeyCode::Character('p'),
                &[KeyModifier::Control],
            )))
        );
        let event = key_pressed(
            keyboard::Key::Named(Named::ArrowDown),
            keyboard::Modifiers::default(),
            None,
        );
        assert_eq!(
            normalize_key_event(&event),
            Some(SurfaceInput::Key(SurfaceKey::plain(SurfaceKeyCode::Down)))
        );
        let event = key_pressed(
            keyboard::Key::Character("d".into()),
            keyboard::Modifiers::default(),
            Some("d"),
        );
        assert_eq!(
            normalize_key_event(&event),
            Some(SurfaceInput::Text("d".to_string()))
        );
    }

    #[test]
    fn shift_tab_normalizes_to_backtab() {
        let event = key_pressed(
            keyboard::Key::Named(Named::Tab),
            keyboard::Modifiers::SHIFT,
            None,
        );
        assert_eq!(
            normalize_key_event(&event),
            Some(SurfaceInput::Key(SurfaceKey::plain(SurfaceKeyCode::BackTab)))
        );
    }

    #[test]
    fn every_fixture_key_survives_iced_normalization() {
        for input in rats_workbench::fixture_inputs() {
            let SurfaceInput::Key(key) = &input else {
                continue;
            };
            let key_value = match key.code() {
                SurfaceKeyCode::Character(character) => {
                    keyboard::Key::Character(character.to_string().into())
                }
                SurfaceKeyCode::Enter => keyboard::Key::Named(Named::Enter),
                SurfaceKeyCode::Escape => keyboard::Key::Named(Named::Escape),
                SurfaceKeyCode::Tab | SurfaceKeyCode::BackTab => {
                    keyboard::Key::Named(Named::Tab)
                }
                SurfaceKeyCode::Up => keyboard::Key::Named(Named::ArrowUp),
                SurfaceKeyCode::Down => keyboard::Key::Named(Named::ArrowDown),
                SurfaceKeyCode::Left => keyboard::Key::Named(Named::ArrowLeft),
                SurfaceKeyCode::Right => keyboard::Key::Named(Named::ArrowRight),
                SurfaceKeyCode::Home => keyboard::Key::Named(Named::Home),
                SurfaceKeyCode::End => keyboard::Key::Named(Named::End),
                SurfaceKeyCode::PageUp => keyboard::Key::Named(Named::PageUp),
                SurfaceKeyCode::PageDown => keyboard::Key::Named(Named::PageDown),
                SurfaceKeyCode::Backspace => keyboard::Key::Named(Named::Backspace),
                SurfaceKeyCode::Delete => keyboard::Key::Named(Named::Delete),
            };
            let mut modifiers = keyboard::Modifiers::default();
            for modifier in key.modifiers() {
                modifiers |= match modifier {
                    KeyModifier::Control => keyboard::Modifiers::CTRL,
                    KeyModifier::Alt => keyboard::Modifiers::ALT,
                    KeyModifier::Shift => keyboard::Modifiers::SHIFT,
                    KeyModifier::Meta => keyboard::Modifiers::LOGO,
                };
            }
            let event = key_pressed(key_value, modifiers, None);
            assert_eq!(normalize_key_event(&event), Some(input.clone()), "{}", key.encode());
        }
    }
}
