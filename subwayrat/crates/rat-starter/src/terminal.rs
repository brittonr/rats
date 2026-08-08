//! Renderer-owned Crossterm adapter and terminal lifecycle.

use std::io::{IsTerminal, Stdout};

use crossterm::event::{Event, KeyCode, KeyEventKind};
use rat_starter::{Action, Effect, EffectOutcome, Message, Model, update};
use ratatui::layout::{Constraint, Layout};
use ratatui::widgets::{Block, Borders, Paragraph};

pub(super) fn run() -> std::io::Result<()> {
    if !std::io::stdin().is_terminal() || !std::io::stdout().is_terminal() {
        return Err(std::io::Error::other(
            "rat-starter requires an interactive TTY",
        ));
    }

    let backend = ratatui::backend::CrosstermBackend::new(std::io::stdout());
    let mut terminal = ratatui::Terminal::new(backend)?;
    let mut lifecycle = LifecycleGuard::new(CrosstermOps);
    let primary = acquire_terminal(&mut lifecycle).and_then(|()| drive(&mut terminal));
    let cleanup = lifecycle.cleanup();
    finish_run(primary, cleanup)
}

fn drive(terminal: &mut Terminal) -> std::io::Result<()> {
    let size = terminal.size()?;
    let mut model = Model {
        columns: size.width,
        rows: size.height,
        ..Model::default()
    };
    let mut should_redraw = true;

    while model.running {
        if should_redraw {
            terminal.draw(|frame| view(frame, &model))?;
        }
        let message = normalize(crossterm::event::read()?);
        let transition = update(&model, message);
        let next_redraw = transition.should_redraw;
        model = transition.model;
        let effect_redraw = apply_effects(&mut model, transition.effects);
        should_redraw = next_redraw || effect_redraw;
    }
    Ok(())
}

fn apply_effects(model: &mut Model, effects: Vec<Effect>) -> bool {
    let mut should_redraw = false;
    for effect in effects {
        let Effect::AcknowledgeCount(requested_count) = effect;
        let transition = update(
            model,
            Message::EffectResult {
                requested_count,
                outcome: EffectOutcome::Acknowledged,
            },
        );
        should_redraw |= transition.should_redraw;
        *model = transition.model;
    }
    should_redraw
}

fn normalize(event: Event) -> Message {
    match event {
        Event::Key(key) if key.kind == KeyEventKind::Press => Message::Action(match key.code {
            KeyCode::Char('i' | '+') | KeyCode::Up => Action::Increment,
            KeyCode::Char('r') => Action::Reset,
            KeyCode::Char('a') => Action::Acknowledge,
            KeyCode::Char('q') | KeyCode::Esc => Action::Quit,
            _ => Action::Unsupported,
        }),
        Event::Resize(columns, rows) => Message::Resize { columns, rows },
        _ => Message::Action(Action::Unsupported),
    }
}

fn view(frame: &mut ratatui::Frame<'_>, model: &Model) {
    let [title, body, status] = Layout::vertical([
        Constraint::Length(1),
        Constraint::Min(3),
        Constraint::Length(1),
    ])
    .areas(frame.area());
    let title_model = rat_chrome::TitleBarModel::new("Rats Linux starter")
        .with_indicators([format!("{}x{}", model.columns, model.rows)]);
    rat_chrome::render_title_bar(
        frame,
        title,
        &title_model,
        &rat_chrome::TitleBarStyle::default(),
    );

    let acknowledged = model
        .last_acknowledged
        .map_or_else(|| "none".to_string(), |value| value.to_string());
    let body_text = format!(
        "Count: {}\nAcknowledged: {}\n\nPress i/+ to increment, r to reset, a to acknowledge, q to quit.",
        model.count, acknowledged
    );
    frame.render_widget(
        Paragraph::new(body_text).block(Block::new().borders(Borders::ALL).title(" Starter ")),
        body,
    );
    frame.render_widget(
        Paragraph::new("Linux terminal path • effects stay declarative"),
        status,
    );
}

type Terminal = ratatui::Terminal<ratatui::backend::CrosstermBackend<Stdout>>;

trait LifecycleOps {
    fn enable_raw_mode(&mut self) -> std::io::Result<()>;
    fn disable_raw_mode(&mut self) -> std::io::Result<()>;
    fn enter_alternate_screen(&mut self) -> std::io::Result<()>;
    fn leave_alternate_screen(&mut self) -> std::io::Result<()>;
    fn hide_cursor(&mut self) -> std::io::Result<()>;
    fn show_cursor(&mut self) -> std::io::Result<()>;
}

struct CrosstermOps;

impl LifecycleOps for CrosstermOps {
    fn enable_raw_mode(&mut self) -> std::io::Result<()> {
        crossterm::terminal::enable_raw_mode()
    }

    fn disable_raw_mode(&mut self) -> std::io::Result<()> {
        crossterm::terminal::disable_raw_mode()
    }

    fn enter_alternate_screen(&mut self) -> std::io::Result<()> {
        crossterm::execute!(std::io::stdout(), crossterm::terminal::EnterAlternateScreen)
    }

    fn leave_alternate_screen(&mut self) -> std::io::Result<()> {
        crossterm::execute!(std::io::stdout(), crossterm::terminal::LeaveAlternateScreen)
    }

    fn hide_cursor(&mut self) -> std::io::Result<()> {
        crossterm::execute!(std::io::stdout(), crossterm::cursor::Hide)
    }

    fn show_cursor(&mut self) -> std::io::Result<()> {
        crossterm::execute!(std::io::stdout(), crossterm::cursor::Show)
    }
}

struct LifecycleGuard<O: LifecycleOps> {
    ops: O,
    raw_mode: bool,
    alternate_screen: bool,
    cursor_hidden: bool,
}

impl<O: LifecycleOps> LifecycleGuard<O> {
    fn new(ops: O) -> Self {
        Self {
            ops,
            raw_mode: false,
            alternate_screen: false,
            cursor_hidden: false,
        }
    }

    fn acquire_raw_mode(&mut self) -> std::io::Result<()> {
        self.ops.enable_raw_mode()?;
        self.raw_mode = true;
        Ok(())
    }

    fn acquire_alternate_screen(&mut self) -> std::io::Result<()> {
        self.ops.enter_alternate_screen()?;
        self.alternate_screen = true;
        Ok(())
    }

    fn acquire_hidden_cursor(&mut self) -> std::io::Result<()> {
        self.ops.hide_cursor()?;
        self.cursor_hidden = true;
        Ok(())
    }

    fn cleanup(&mut self) -> Vec<String> {
        let mut errors = Vec::with_capacity(3);
        if self.cursor_hidden {
            self.cursor_hidden = false;
            if let Err(error) = self.ops.show_cursor() {
                errors.push(format!("cursor: {error}"));
            }
        }
        if self.alternate_screen {
            self.alternate_screen = false;
            if let Err(error) = self.ops.leave_alternate_screen() {
                errors.push(format!("alternate screen: {error}"));
            }
        }
        if self.raw_mode {
            self.raw_mode = false;
            if let Err(error) = self.ops.disable_raw_mode() {
                errors.push(format!("raw mode: {error}"));
            }
        }
        errors
    }
}

impl<O: LifecycleOps> Drop for LifecycleGuard<O> {
    fn drop(&mut self) {
        let _cleanup = self.cleanup();
    }
}

fn acquire_terminal<O: LifecycleOps>(lifecycle: &mut LifecycleGuard<O>) -> std::io::Result<()> {
    lifecycle.acquire_raw_mode()?;
    lifecycle.acquire_alternate_screen()?;
    lifecycle.acquire_hidden_cursor()
}

fn finish_run(primary: std::io::Result<()>, cleanup: Vec<String>) -> std::io::Result<()> {
    match (primary, cleanup.is_empty()) {
        (Ok(()), true) => Ok(()),
        (Err(error), true) => Err(error),
        (Ok(()), false) => Err(std::io::Error::other(format!(
            "terminal cleanup failed: {}",
            cleanup.join("; ")
        ))),
        (Err(primary), false) => Err(std::io::Error::new(
            primary.kind(),
            format!(
                "{primary}; terminal cleanup also failed: {}",
                cleanup.join("; ")
            ),
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn physical_input_normalizes_before_update() {
        let message = normalize(Event::Key(crossterm::event::KeyEvent::new(
            KeyCode::Char('i'),
            crossterm::event::KeyModifiers::NONE,
        )));
        assert_eq!(message, Message::Action(Action::Increment));
    }

    #[test]
    fn unsupported_input_is_explicit() {
        assert_eq!(
            normalize(Event::FocusLost),
            Message::Action(Action::Unsupported)
        );
    }

    #[test]
    fn effect_adapter_returns_a_typed_message() {
        let mut model = Model {
            count: 4,
            ..Model::default()
        };
        assert!(apply_effects(&mut model, vec![Effect::AcknowledgeCount(4)]));
        assert_eq!(model.last_acknowledged, Some(4));
    }

    #[derive(Default)]
    struct Recorder {
        steps: Vec<&'static str>,
        fail_on: Vec<&'static str>,
    }

    impl Recorder {
        fn step(&mut self, name: &'static str) -> std::io::Result<()> {
            self.steps.push(name);
            if self.fail_on.contains(&name) {
                Err(std::io::Error::other(name))
            } else {
                Ok(())
            }
        }
    }

    impl LifecycleOps for Recorder {
        fn enable_raw_mode(&mut self) -> std::io::Result<()> {
            self.step("enable-raw")
        }

        fn disable_raw_mode(&mut self) -> std::io::Result<()> {
            self.step("disable-raw")
        }

        fn enter_alternate_screen(&mut self) -> std::io::Result<()> {
            self.step("enter-screen")
        }

        fn leave_alternate_screen(&mut self) -> std::io::Result<()> {
            self.step("leave-screen")
        }

        fn hide_cursor(&mut self) -> std::io::Result<()> {
            self.step("hide-cursor")
        }

        fn show_cursor(&mut self) -> std::io::Result<()> {
            self.step("show-cursor")
        }
    }

    #[test]
    fn partial_setup_failure_restores_acquired_capabilities() {
        let recorder = Recorder {
            fail_on: vec!["enter-screen"],
            ..Recorder::default()
        };
        let mut lifecycle = LifecycleGuard::new(recorder);
        assert!(acquire_terminal(&mut lifecycle).is_err());
        assert!(lifecycle.cleanup().is_empty());
        assert_eq!(
            lifecycle.ops.steps,
            vec!["enable-raw", "enter-screen", "disable-raw"]
        );
    }

    #[test]
    fn cleanup_continues_and_primary_error_stays_first() {
        let recorder = Recorder {
            fail_on: vec!["show-cursor", "leave-screen"],
            ..Recorder::default()
        };
        let mut lifecycle = LifecycleGuard::new(recorder);
        acquire_terminal(&mut lifecycle).expect("setup should pass");
        let cleanup = lifecycle.cleanup();
        assert_eq!(cleanup.len(), 2);
        assert!(
            lifecycle
                .ops
                .steps
                .ends_with(&["show-cursor", "leave-screen", "disable-raw"])
        );
        let error = finish_run(Err(std::io::Error::other("primary")), cleanup)
            .expect_err("combined failure");
        assert!(error.to_string().starts_with("primary;"));
    }

    #[test]
    fn transition_type_keeps_shell_contract_visible() {
        let transition: rat_starter::Transition =
            update(&Model::default(), Message::Action(Action::Unsupported));
        assert!(!transition.should_redraw);
    }
}
