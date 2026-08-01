//! Conversion from physical Crossterm events to application-owned messages.

pub(super) fn normalize_event(
    event: crossterm::event::Event,
    observed_at: std::time::Instant,
) -> crate::application::Message {
    match event {
        crossterm::event::Event::Key(key) if key.kind == crossterm::event::KeyEventKind::Press => {
            normalize_key(key).map_or(crate::application::Message::IgnoredInput, |key| {
                crate::application::Message::Input {
                    input: crate::application::Input::Key(key),
                    observed_at,
                }
            })
        }
        crossterm::event::Event::Mouse(mouse) => normalize_mouse(mouse, observed_at),
        crossterm::event::Event::Resize(columns, rows) => {
            crate::application::Message::Resize { columns, rows }
        }
        crossterm::event::Event::FocusGained
        | crossterm::event::Event::FocusLost
        | crossterm::event::Event::Key(_)
        | crossterm::event::Event::Paste(_) => crate::application::Message::IgnoredInput,
    }
}

fn normalize_key(event: crossterm::event::KeyEvent) -> Option<crate::application::KeyInput> {
    let code = match event.code {
        crossterm::event::KeyCode::Backspace => crate::application::KeyCode::Backspace,
        crossterm::event::KeyCode::Enter => crate::application::KeyCode::Enter,
        crossterm::event::KeyCode::Left => crate::application::KeyCode::Left,
        crossterm::event::KeyCode::Right => crate::application::KeyCode::Right,
        crossterm::event::KeyCode::Up => crate::application::KeyCode::Up,
        crossterm::event::KeyCode::Down => crate::application::KeyCode::Down,
        crossterm::event::KeyCode::Home => crate::application::KeyCode::Home,
        crossterm::event::KeyCode::End => crate::application::KeyCode::End,
        crossterm::event::KeyCode::PageUp => crate::application::KeyCode::PageUp,
        crossterm::event::KeyCode::PageDown => crate::application::KeyCode::PageDown,
        crossterm::event::KeyCode::Tab => crate::application::KeyCode::Tab,
        crossterm::event::KeyCode::BackTab => crate::application::KeyCode::BackTab,
        crossterm::event::KeyCode::Delete => crate::application::KeyCode::Delete,
        crossterm::event::KeyCode::Insert => crate::application::KeyCode::Insert,
        crossterm::event::KeyCode::F(number) => crate::application::KeyCode::F(number),
        crossterm::event::KeyCode::Char(value) => crate::application::KeyCode::Char(value),
        crossterm::event::KeyCode::Esc => crate::application::KeyCode::Esc,
        _ => return None,
    };
    Some(crate::application::KeyInput {
        code,
        modifiers: normalize_modifiers(event.modifiers),
    })
}

fn normalize_modifiers(
    modifiers: crossterm::event::KeyModifiers,
) -> crate::application::KeyModifiers {
    let mut normalized = crate::application::KeyModifiers::empty();
    for (source, target) in [
        (
            crossterm::event::KeyModifiers::SHIFT,
            crate::application::KeyModifiers::SHIFT,
        ),
        (
            crossterm::event::KeyModifiers::CONTROL,
            crate::application::KeyModifiers::CONTROL,
        ),
        (
            crossterm::event::KeyModifiers::ALT,
            crate::application::KeyModifiers::ALT,
        ),
        (
            crossterm::event::KeyModifiers::SUPER,
            crate::application::KeyModifiers::SUPER,
        ),
        (
            crossterm::event::KeyModifiers::HYPER,
            crate::application::KeyModifiers::HYPER,
        ),
        (
            crossterm::event::KeyModifiers::META,
            crate::application::KeyModifiers::META,
        ),
    ] {
        if modifiers.contains(source) {
            normalized.insert(target);
        }
    }
    normalized
}

fn normalize_mouse(
    event: crossterm::event::MouseEvent,
    observed_at: std::time::Instant,
) -> crate::application::Message {
    let pointer = match event.kind {
        crossterm::event::MouseEventKind::Down(crossterm::event::MouseButton::Left) => {
            crate::application::PointerInput::PrimaryDown {
                column: event.column,
                row: event.row,
            }
        }
        crossterm::event::MouseEventKind::ScrollDown => {
            crate::application::PointerInput::ScrollDown
        }
        crossterm::event::MouseEventKind::ScrollUp => crate::application::PointerInput::ScrollUp,
        _ => return crate::application::Message::IgnoredInput,
    };
    crate::application::Message::Input {
        input: crate::application::Input::Pointer(pointer),
        observed_at,
    }
}

#[cfg(test)]
#[path = "input/tests.rs"]
mod tests;
