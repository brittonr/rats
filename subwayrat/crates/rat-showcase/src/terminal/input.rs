//! Crossterm extraction and logical-key normalization owned by the terminal shell.

use crate::application::{
    InputDiagnostic, InputDiagnosticCode, KeyCode, KeyInput, KeyModifiers, Message,
};
use ratcore::action_registry::{
    KeyAdapterDiagnosticCode, RendererKeyCapabilities, RendererKeyInput,
    normalize_renderer_key_input,
};

/// Maximum physical events handled in one coalesced batch.
pub(super) const MAX_COALESCED_EVENTS: usize = 64;

/// Drains physical events that are already queued, bounded by a wall-clock
/// budget and an event count. The first event of the logical batch is read by
/// the caller.
pub(super) fn drain_ready_events<P, R, N>(
    mut poll: P,
    mut read: R,
    mut now: N,
    budget: std::time::Duration,
    max_events: usize,
) -> std::io::Result<Vec<crossterm::event::Event>>
where
    P: FnMut(std::time::Duration) -> std::io::Result<bool>,
    R: FnMut() -> std::io::Result<crossterm::event::Event>,
    N: FnMut() -> std::time::Instant,
{
    debug_assert!(max_events > 0);
    let started = now();
    let mut events = Vec::new();
    while events.len() < max_events {
        if now().saturating_duration_since(started) >= budget {
            break;
        }
        if !poll(std::time::Duration::ZERO)? {
            break;
        }
        events.push(read()?);
    }
    Ok(events)
}

pub(super) fn normalize_event(
    event: crossterm::event::Event,
    observed_at: std::time::Instant,
) -> Message {
    match event {
        crossterm::event::Event::Key(key) => match key.kind {
            crossterm::event::KeyEventKind::Release => Message::UnsupportedInput(InputDiagnostic {
                code: InputDiagnosticCode::ReleaseExcluded,
            }),
            crossterm::event::KeyEventKind::Press | crossterm::event::KeyEventKind::Repeat => {
                normalize_key(key).map_or_else(Message::UnsupportedInput, |key| Message::Input {
                    input: crate::application::Input::Key(key),
                    observed_at,
                })
            }
        },
        crossterm::event::Event::Mouse(mouse) => normalize_mouse(mouse, observed_at),
        crossterm::event::Event::Resize(columns, rows) => Message::Resize { columns, rows },
        crossterm::event::Event::FocusGained
        | crossterm::event::Event::FocusLost
        | crossterm::event::Event::Paste(_) => Message::IgnoredInput,
    }
}

fn normalize_key(event: crossterm::event::KeyEvent) -> Result<KeyInput, InputDiagnostic> {
    let (code, key_label, implicit_shift) = terminal_key(event.code);
    let (mut modifiers, mut modifier_names) = terminal_modifiers(event.modifiers);
    if implicit_shift && !modifiers.contains(KeyModifiers::SHIFT) {
        modifiers.insert(KeyModifiers::SHIFT);
        modifier_names.push("Shift".to_string());
    }

    let input = RendererKeyInput {
        key: key_label,
        modifiers: modifier_names,
        composing: false,
        repeat: event.kind == crossterm::event::KeyEventKind::Repeat,
        location: None,
    };
    let logical_stroke = normalize_renderer_key_input(
        &input,
        &RendererKeyCapabilities::subwayrat(),
    )
    .map_err(|diagnostics| InputDiagnostic {
        code: diagnostics
            .first()
            .map_or(
                InputDiagnosticCode::MalformedStroke,
                |diagnostic| match diagnostic.code {
                    KeyAdapterDiagnosticCode::UnsupportedKey => InputDiagnosticCode::UnsupportedKey,
                    KeyAdapterDiagnosticCode::UnsupportedModifier => {
                        InputDiagnosticCode::UnsupportedModifier
                    }
                    KeyAdapterDiagnosticCode::CompositionExcluded => {
                        InputDiagnosticCode::CompositionExcluded
                    }
                    KeyAdapterDiagnosticCode::RepeatExcluded => InputDiagnosticCode::RepeatExcluded,
                    KeyAdapterDiagnosticCode::MalformedStroke => {
                        InputDiagnosticCode::MalformedStroke
                    }
                },
            ),
    })?;
    let code = code.ok_or(InputDiagnostic {
        code: InputDiagnosticCode::UnsupportedKey,
    })?;

    Ok(KeyInput {
        code,
        modifiers,
        logical_stroke,
    })
}

fn terminal_key(code: crossterm::event::KeyCode) -> (Option<KeyCode>, String, bool) {
    match code {
        crossterm::event::KeyCode::Backspace => {
            (Some(KeyCode::Backspace), "Backspace".to_string(), false)
        }
        crossterm::event::KeyCode::Enter => (Some(KeyCode::Enter), "Enter".to_string(), false),
        crossterm::event::KeyCode::Left => (Some(KeyCode::Left), "Left".to_string(), false),
        crossterm::event::KeyCode::Right => (Some(KeyCode::Right), "Right".to_string(), false),
        crossterm::event::KeyCode::Up => (Some(KeyCode::Up), "Up".to_string(), false),
        crossterm::event::KeyCode::Down => (Some(KeyCode::Down), "Down".to_string(), false),
        crossterm::event::KeyCode::Home => (Some(KeyCode::Home), "Home".to_string(), false),
        crossterm::event::KeyCode::End => (Some(KeyCode::End), "End".to_string(), false),
        crossterm::event::KeyCode::PageUp => (Some(KeyCode::PageUp), "PageUp".to_string(), false),
        crossterm::event::KeyCode::PageDown => {
            (Some(KeyCode::PageDown), "PageDown".to_string(), false)
        }
        crossterm::event::KeyCode::Tab => (Some(KeyCode::Tab), "Tab".to_string(), false),
        crossterm::event::KeyCode::BackTab => (Some(KeyCode::BackTab), "Tab".to_string(), true),
        crossterm::event::KeyCode::Delete => (Some(KeyCode::Delete), "Delete".to_string(), false),
        crossterm::event::KeyCode::Insert => (Some(KeyCode::Insert), "Insert".to_string(), false),
        crossterm::event::KeyCode::F(number) => {
            (Some(KeyCode::F(number)), format!("F{number}"), false)
        }
        crossterm::event::KeyCode::Char(value) => {
            (Some(KeyCode::Char(value)), value.to_string(), false)
        }
        crossterm::event::KeyCode::Esc => (Some(KeyCode::Esc), "Escape".to_string(), false),
        unsupported => (None, format!("{unsupported:?}"), false),
    }
}

fn terminal_modifiers(modifiers: crossterm::event::KeyModifiers) -> (KeyModifiers, Vec<String>) {
    let mut normalized = KeyModifiers::empty();
    let mut names = Vec::new();
    for (source, target, name) in [
        (
            crossterm::event::KeyModifiers::SHIFT,
            KeyModifiers::SHIFT,
            "Shift",
        ),
        (
            crossterm::event::KeyModifiers::CONTROL,
            KeyModifiers::CONTROL,
            "Control",
        ),
        (
            crossterm::event::KeyModifiers::ALT,
            KeyModifiers::ALT,
            "Alt",
        ),
        (
            crossterm::event::KeyModifiers::SUPER,
            KeyModifiers::SUPER,
            "Super",
        ),
        (
            crossterm::event::KeyModifiers::HYPER,
            KeyModifiers::HYPER,
            "Hyper",
        ),
        (
            crossterm::event::KeyModifiers::META,
            KeyModifiers::META,
            "Meta",
        ),
    ] {
        if modifiers.contains(source) {
            normalized.insert(target);
            names.push(name.to_string());
        }
    }
    (normalized, names)
}

fn normalize_mouse(
    event: crossterm::event::MouseEvent,
    observed_at: std::time::Instant,
) -> Message {
    let pointer = match event.kind {
        crossterm::event::MouseEventKind::Down(crossterm::event::MouseButton::Left) => {
            crate::application::PointerInput::PrimaryDown {
                column: event.column,
                row: event.row,
            }
        }
        crossterm::event::MouseEventKind::Up(crossterm::event::MouseButton::Left) => {
            crate::application::PointerInput::PrimaryUp {
                column: event.column,
                row: event.row,
            }
        }
        crossterm::event::MouseEventKind::Drag(crossterm::event::MouseButton::Left) => {
            crate::application::PointerInput::DragUpdate {
                column: event.column,
                row: event.row,
            }
        }
        crossterm::event::MouseEventKind::ScrollDown => {
            crate::application::PointerInput::ScrollDown
        }
        crossterm::event::MouseEventKind::ScrollUp => crate::application::PointerInput::ScrollUp,
        _ => return Message::IgnoredInput,
    };
    Message::Input {
        input: crate::application::Input::Pointer(pointer),
        observed_at,
    }
}

#[cfg(test)]
#[path = "input/tests.rs"]
mod tests;
