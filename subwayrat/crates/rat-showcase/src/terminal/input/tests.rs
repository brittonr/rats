use super::*;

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

    assert_eq!(
        key_message,
        crate::application::Message::Input {
            input: crate::application::Input::Key(crate::application::KeyInput {
                code: crate::application::KeyCode::Char('q'),
                modifiers: {
                    let mut value = crate::application::KeyModifiers::empty();
                    value.insert(crate::application::KeyModifiers::CONTROL);
                    value.insert(crate::application::KeyModifiers::SHIFT);
                    value
                },
            }),
            observed_at,
        }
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
fn release_and_unsupported_pointer_events_are_ignored() {
    let observed_at = std::time::Instant::now();
    let release = crossterm::event::KeyEvent::new_with_kind(
        crossterm::event::KeyCode::Char('x'),
        crossterm::event::KeyModifiers::NONE,
        crossterm::event::KeyEventKind::Release,
    );
    let moved = crossterm::event::MouseEvent {
        kind: crossterm::event::MouseEventKind::Moved,
        column: 1,
        row: 2,
        modifiers: crossterm::event::KeyModifiers::NONE,
    };

    assert_eq!(
        normalize_event(crossterm::event::Event::Key(release), observed_at),
        crate::application::Message::IgnoredInput
    );
    assert_eq!(
        normalize_event(crossterm::event::Event::Mouse(moved), observed_at),
        crate::application::Message::IgnoredInput
    );
}
