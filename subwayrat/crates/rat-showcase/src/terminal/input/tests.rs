use super::*;
use ratcore::action_registry::{KeyModifier, LogicalKey};

#[test]
fn key_resize_and_mouse_events_normalize_before_update() {
    let observed_at = std::time::Instant::now();
    let key = crossterm::event::KeyEvent::new(
        crossterm::event::KeyCode::Char('q'),
        crossterm::event::KeyModifiers::CONTROL | crossterm::event::KeyModifiers::SHIFT,
    );
    let key_message = normalize_event(crossterm::event::Event::Key(key), observed_at);
    let resize_message = normalize_event(crossterm::event::Event::Resize(120, 40), observed_at);
    let mouse_message = normalize_event(
        crossterm::event::Event::Mouse(crossterm::event::MouseEvent {
            kind: crossterm::event::MouseEventKind::Down(crossterm::event::MouseButton::Left),
            column: 8,
            row: 5,
            modifiers: crossterm::event::KeyModifiers::NONE,
        }),
        observed_at,
    );

    let crate::application::Message::Input {
        input: crate::application::Input::Key(key),
        observed_at: actual_observed,
    } = key_message
    else {
        panic!("accepted terminal press must become logical application input");
    };
    assert_eq!(actual_observed, observed_at);
    assert_eq!(key.code, crate::application::KeyCode::Char('q'));
    assert_eq!(key.logical_stroke.key(), &LogicalKey::Character('q'));
    assert_eq!(
        key.logical_stroke.modifiers(),
        &[KeyModifier::Control, KeyModifier::Shift]
    );
    assert_eq!(
        resize_message,
        crate::application::Message::Resize {
            columns: 120,
            rows: 40,
        }
    );
    assert_eq!(
        mouse_message,
        crate::application::Message::Input {
            input: crate::application::Input::Pointer(
                crate::application::PointerInput::PrimaryDown { column: 8, row: 5 },
            ),
            observed_at,
        }
    );
}

#[test]
fn release_repeat_unknown_and_unavailable_modifier_are_typed_non_passing_inputs() {
    let observed_at = std::time::Instant::now();
    let release = crossterm::event::KeyEvent::new_with_kind(
        crossterm::event::KeyCode::Char('x'),
        crossterm::event::KeyModifiers::NONE,
        crossterm::event::KeyEventKind::Release,
    );
    let repeat = crossterm::event::KeyEvent::new_with_kind(
        crossterm::event::KeyCode::Char('x'),
        crossterm::event::KeyModifiers::NONE,
        crossterm::event::KeyEventKind::Repeat,
    );
    let unknown = crossterm::event::KeyEvent::new(
        crossterm::event::KeyCode::Media(crossterm::event::MediaKeyCode::Play),
        crossterm::event::KeyModifiers::NONE,
    );
    let unavailable = crossterm::event::KeyEvent::new(
        crossterm::event::KeyCode::Char('x'),
        crossterm::event::KeyModifiers::META,
    );

    for (event, code) in [
        (
            release,
            crate::application::InputDiagnosticCode::ReleaseExcluded,
        ),
        (
            repeat,
            crate::application::InputDiagnosticCode::RepeatExcluded,
        ),
        (
            unknown,
            crate::application::InputDiagnosticCode::UnsupportedKey,
        ),
        (
            unavailable,
            crate::application::InputDiagnosticCode::UnsupportedModifier,
        ),
    ] {
        assert_eq!(
            normalize_event(crossterm::event::Event::Key(event), observed_at),
            crate::application::Message::UnsupportedInput(crate::application::InputDiagnostic {
                code
            })
        );
    }
}

#[test]
fn backtab_is_logical_shift_tab_and_unsupported_pointer_is_ignored() {
    let observed_at = std::time::Instant::now();
    let backtab = crossterm::event::KeyEvent::new(
        crossterm::event::KeyCode::BackTab,
        crossterm::event::KeyModifiers::NONE,
    );
    let moved = crossterm::event::MouseEvent {
        kind: crossterm::event::MouseEventKind::Moved,
        column: 1,
        row: 2,
        modifiers: crossterm::event::KeyModifiers::NONE,
    };

    let crate::application::Message::Input {
        input: crate::application::Input::Key(key),
        ..
    } = normalize_event(crossterm::event::Event::Key(backtab), observed_at)
    else {
        panic!("backtab is representable");
    };
    assert_eq!(key.logical_stroke.key(), &LogicalKey::Tab);
    assert_eq!(key.logical_stroke.modifiers(), &[KeyModifier::Shift]);
    assert_eq!(
        normalize_event(crossterm::event::Event::Mouse(moved), observed_at),
        crate::application::Message::IgnoredInput
    );
}
