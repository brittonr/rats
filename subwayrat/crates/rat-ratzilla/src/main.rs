#[cfg(target_arch = "wasm32")]
fn main() -> std::io::Result<()> {
    wasm::run()
}

#[cfg(not(target_arch = "wasm32"))]
fn main() {
    let _ = rat_ratzilla::evidence();
}

#[cfg(target_arch = "wasm32")]
mod wasm {
    use std::cell::RefCell;
    use std::rc::Rc;

    use ratcore::subwayrat_web_renderer::{
        RatzillaKeyInput, RatzillaMouseInput, WebGridBounds, adapt_ratzilla_key_input,
        adapt_ratzilla_mouse_input,
    };
    use ratzilla::event::{KeyCode, KeyEvent, MouseButton, MouseEvent, MouseEventKind};
    use ratzilla::ratatui::Terminal;
    use ratzilla::{DomBackend, WebRenderer};

    const GRID_WIDTH: i32 = 80;
    const GRID_HEIGHT: i32 = 24;
    const PRIMARY_BUTTON: i32 = 0;
    const SECONDARY_BUTTON: i32 = 1;
    const MIDDLE_BUTTON: i32 = 2;
    const UNKNOWN_BUTTON: i32 = 7;
    const NO_BUTTON: i32 = -1;

    pub(super) fn run() -> std::io::Result<()> {
        let model = Rc::new(rat_ratzilla::default_model());
        let state = Rc::new(RefCell::new(rat_ratzilla::WebShowcaseState::default()));
        let backend = DomBackend::new()?;
        let mut terminal = Terminal::new(backend)?;

        terminal.on_key_event({
            let state = state.clone();
            move |event| {
                let outcome = adapt_key_event(event);
                rat_ratzilla::apply_input_outcome(&mut state.borrow_mut(), outcome);
            }
        })?;

        terminal.on_mouse_event({
            let state = state.clone();
            move |event| {
                let outcome = adapt_mouse_event(event);
                rat_ratzilla::apply_input_outcome(&mut state.borrow_mut(), outcome);
            }
        })?;

        terminal.draw_web(move |frame| {
            rat_ratzilla::render(frame, &model, &state.borrow());
        });
        Ok(())
    }

    fn adapt_key_event(event: KeyEvent) -> ratcore::subwayrat_web_renderer::WebInputOutcome {
        adapt_ratzilla_key_input(&RatzillaKeyInput::new(
            key_label(&event.code),
            modifiers(&event),
        ))
    }

    fn adapt_mouse_event(event: MouseEvent) -> ratcore::subwayrat_web_renderer::WebInputOutcome {
        let input = RatzillaMouseInput::new(
            i32::from(event.col),
            i32::from(event.row),
            mouse_button_number(&event.kind),
        )
        .with_kind(mouse_kind(&event.kind))
        .with_modifiers(rat_ratzilla::ratzilla_mouse_modifiers(
            event.ctrl,
            event.alt,
            event.shift,
        ));
        adapt_ratzilla_mouse_input(input, WebGridBounds::new(GRID_WIDTH, GRID_HEIGHT))
    }

    fn mouse_kind(kind: &MouseEventKind) -> ratcore::pointer_input_routing::RatzillaMouseKind {
        match kind {
            MouseEventKind::ButtonDown(_) => {
                ratcore::pointer_input_routing::RatzillaMouseKind::ButtonDown
            }
            MouseEventKind::ButtonUp(_) => {
                ratcore::pointer_input_routing::RatzillaMouseKind::ButtonUp
            }
            MouseEventKind::SingleClick(_) => {
                ratcore::pointer_input_routing::RatzillaMouseKind::SingleClick
            }
            MouseEventKind::DoubleClick(_) => {
                ratcore::pointer_input_routing::RatzillaMouseKind::DoubleClick
            }
            MouseEventKind::Moved => ratcore::pointer_input_routing::RatzillaMouseKind::Moved,
            MouseEventKind::Entered => ratcore::pointer_input_routing::RatzillaMouseKind::Entered,
            MouseEventKind::Exited => ratcore::pointer_input_routing::RatzillaMouseKind::Exited,
            MouseEventKind::Unidentified => {
                ratcore::pointer_input_routing::RatzillaMouseKind::Unidentified(
                    "ratzilla-unidentified".to_string(),
                )
            }
        }
    }

    fn mouse_button_number(kind: &MouseEventKind) -> i32 {
        match kind {
            MouseEventKind::ButtonDown(button)
            | MouseEventKind::ButtonUp(button)
            | MouseEventKind::SingleClick(button)
            | MouseEventKind::DoubleClick(button) => button_number(*button),
            MouseEventKind::Moved | MouseEventKind::Entered | MouseEventKind::Exited => NO_BUTTON,
            MouseEventKind::Unidentified => UNKNOWN_BUTTON,
        }
    }

    fn modifiers(event: &KeyEvent) -> Vec<String> {
        let mut modifiers = Vec::new();
        if event.ctrl {
            modifiers.push("Control".to_string());
        }
        if event.alt {
            modifiers.push("Alt".to_string());
        }
        if event.shift {
            modifiers.push("Shift".to_string());
        }
        modifiers
    }

    fn key_label(code: &KeyCode) -> String {
        match code {
            KeyCode::Enter => "Enter".to_string(),
            KeyCode::Esc => "Escape".to_string(),
            KeyCode::Char(value) => value.to_string(),
            KeyCode::F(value) => format!("F{value}"),
            other => format!("{other:?}"),
        }
    }

    fn button_number(button: MouseButton) -> i32 {
        match button {
            MouseButton::Left => PRIMARY_BUTTON,
            MouseButton::Right => SECONDARY_BUTTON,
            MouseButton::Middle => MIDDLE_BUTTON,
            MouseButton::Back | MouseButton::Forward | MouseButton::Unidentified => UNKNOWN_BUTTON,
        }
    }
}
