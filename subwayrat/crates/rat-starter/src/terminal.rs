//! Renderer-owned Crossterm adapter and terminal lifecycle.

use std::io::{BufWriter, IsTerminal, Stdout};

use crossterm::event::{Event, KeyCode, KeyEventKind};
use rat_starter::{Action, Effect, EffectOutcome, Message, Model, update};
use rat_widgets::theme::{ColorCapabilitySnapshot, ProjectedTheme, ThemeRole};
use ratatui::layout::{Constraint, Layout};
use ratatui::widgets::{Block, Borders, Paragraph};

mod coalesce;

const OUTPUT_BUFFER_BYTES: usize = 64 * 1024;
const ACTION_INCREMENT: &str = "starter.increment";
const ACTION_RESET: &str = "starter.reset";
const ACTION_ACKNOWLEDGE: &str = "starter.acknowledge";
const ACTION_SAVE: &str = "workspace.save";
const ACTION_QUIT: &str = "starter.quit";

pub(super) fn run() -> std::io::Result<()> {
    if !std::io::stdin().is_terminal() || !std::io::stdout().is_terminal() {
        return Err(std::io::Error::other(
            "rat-starter requires an interactive TTY",
        ));
    }

    let output = BufWriter::with_capacity(OUTPUT_BUFFER_BYTES, std::io::stdout());
    let backend = ratatui::backend::CrosstermBackend::new(output);
    let mut terminal = ratatui::Terminal::new(backend)?;
    let mut lifecycle = LifecycleGuard::new(CrosstermOps);
    let primary = acquire_terminal(&mut lifecycle).and_then(|()| drive(&mut terminal));
    let flush = terminal.flush();
    let cleanup = lifecycle.cleanup();
    finish_run(primary.and(flush), cleanup)
}

fn drive(terminal: &mut Terminal) -> std::io::Result<()> {
    let mut source = coalesce::CrosstermSource;
    let colors = observe_color_capability();
    drive_with(terminal, &mut source, colors, std::time::Instant::now)
}

fn drive_with<B, S, C>(
    terminal: &mut ratatui::Terminal<B>,
    source: &mut S,
    colors: ColorCapabilitySnapshot,
    mut now: C,
) -> std::io::Result<()>
where
    B: ratatui::backend::Backend,
    B::Error: std::error::Error + Send + Sync + 'static,
    S: coalesce::EventSource,
    C: FnMut() -> std::time::Instant,
{
    let size = terminal.size().map_err(std::io::Error::other)?;
    let mut model = Model {
        columns: size.width,
        rows: size.height,
        ..Model::default()
    };
    let mut should_redraw = true;
    let mut input = StarterInput::new();

    while model.running {
        if should_redraw {
            terminal
                .draw(|frame| view(frame, &model, colors))
                .map_err(std::io::Error::other)?;
        }
        let first = source.read()?;
        let pending = coalesce::drain_pending(
            source,
            coalesce::BATCH_BUDGET,
            coalesce::MAX_BATCH_EVENTS,
            &mut now,
        )?;
        let mut redraw = false;
        for event in std::iter::once(first).chain(pending) {
            let transition = update(&model, message_for(&mut input, event));
            redraw |= transition.should_redraw;
            model = transition.model;
            redraw |= apply_effects(&mut model, transition.effects);
            if !model.running {
                break;
            }
        }
        should_redraw = redraw;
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

fn message_for(input: &mut StarterInput, event: Event) -> Message {
    match event {
        Event::Key(key) if key.kind == KeyEventKind::Press => input.message_for(key),
        Event::Key(_) => Message::Action(Action::Unsupported),
        Event::Resize(columns, rows) => Message::Resize { columns, rows },
        _ => Message::Action(Action::Unsupported),
    }
}

struct StarterInput {
    authority: ratcore::action_registry::CatalogInput,
}

impl StarterInput {
    fn new() -> Self {
        let actions = vec![
            ratcore::action_registry::ActionDescriptor::new(
                ACTION_INCREMENT,
                "Increment",
                ratcore::action_registry::ActionSource::new("starter"),
            )
            .with_category("starter"),
            ratcore::action_registry::ActionDescriptor::new(
                ACTION_RESET,
                "Reset",
                ratcore::action_registry::ActionSource::new("starter"),
            )
            .with_category("starter"),
            ratcore::action_registry::ActionDescriptor::new(
                ACTION_ACKNOWLEDGE,
                "Acknowledge",
                ratcore::action_registry::ActionSource::new("starter"),
            )
            .with_category("starter"),
            ratcore::action_registry::ActionDescriptor::new(
                ACTION_SAVE,
                "Save workspace",
                ratcore::action_registry::ActionSource::new("starter"),
            )
            .with_category("workspace"),
            ratcore::action_registry::ActionDescriptor::new(
                ACTION_QUIT,
                "Quit",
                ratcore::action_registry::ActionSource::new("starter"),
            )
            .with_category("starter"),
        ];
        let layer = ratcore::action_registry::APPLICATION_DEFAULT_LAYER_ID;
        let defaults = ratcore::action_registry::BindingCatalogBuilder::application_defaults(1)
            .bind(layer, ACTION_INCREMENT, "i")
            .expect("increment binding")
            .bind(layer, ACTION_INCREMENT, "+")
            .expect("increment plus binding")
            .bind(layer, ACTION_INCREMENT, "Up")
            .expect("increment up binding")
            .bind(layer, ACTION_RESET, "r")
            .expect("reset binding")
            .bind(layer, ACTION_ACKNOWLEDGE, "a")
            .expect("acknowledge binding")
            .bind(layer, ACTION_SAVE, "Ctrl+s")
            .expect("save binding")
            .bind(layer, ACTION_QUIT, "q")
            .expect("quit binding")
            .bind(layer, ACTION_QUIT, "Escape")
            .expect("escape binding");
        let authority = ratcore::action_registry::CatalogInput::new(
            actions,
            defaults,
            1,
            ratcore::action_registry::ActionRendererAdapter::Subwayrat,
        )
        .expect("built-in starter input catalog is valid");
        Self { authority }
    }

    fn message_for(&mut self, key: crossterm::event::KeyEvent) -> Message {
        let facts = key_facts(key);
        let stroke = match ratcore::action_registry::normalize_renderer_key_input(
            &facts,
            &ratcore::action_registry::RendererKeyCapabilities::subwayrat(),
        ) {
            Ok(stroke) => stroke,
            Err(_) => return Message::Action(Action::Unsupported),
        };
        match self.authority.push_stroke(&stroke) {
            ratcore::action_registry::CatalogInputOutcome::Invoked { action_id, .. } => {
                Message::Action(action_for(&action_id))
            }
            _ => Message::Action(Action::Unsupported),
        }
    }

    #[cfg(test)]
    fn rebind(&mut self, action_id: &str, label: &str) {
        let binding = self
            .authority
            .catalog()
            .bindings()
            .iter()
            .find(|binding| binding.action_id.as_str() == action_id)
            .expect("action has a default binding")
            .id
            .clone();
        let sequence =
            ratcore::action_registry::parse_key_sequence(label).expect("test sequence is valid");
        let outcome = self.authority.rebind(&binding, sequence);
        assert!(outcome.accepted, "{:?}", outcome.diagnostics);
    }
}

fn action_for(action_id: &ratcore::action_registry::ActionId) -> Action {
    match action_id.as_str() {
        ACTION_INCREMENT => Action::Increment,
        ACTION_RESET => Action::Reset,
        ACTION_ACKNOWLEDGE => Action::Acknowledge,
        ACTION_SAVE => Action::SaveWorkspace,
        ACTION_QUIT => Action::Quit,
        _ => Action::Unsupported,
    }
}

fn key_facts(key: crossterm::event::KeyEvent) -> ratcore::action_registry::RendererKeyInput {
    let label = match key.code {
        KeyCode::Char(character) => character.to_string(),
        KeyCode::Enter => "Enter".to_string(),
        KeyCode::Esc => "Escape".to_string(),
        KeyCode::Tab => "Tab".to_string(),
        KeyCode::Backspace => "Backspace".to_string(),
        KeyCode::Delete => "Delete".to_string(),
        KeyCode::Up => "Up".to_string(),
        KeyCode::Down => "Down".to_string(),
        KeyCode::Left => "Left".to_string(),
        KeyCode::Right => "Right".to_string(),
        KeyCode::Home => "Home".to_string(),
        KeyCode::End => "End".to_string(),
        KeyCode::PageUp => "PageUp".to_string(),
        KeyCode::PageDown => "PageDown".to_string(),
        KeyCode::F(number) => format!("F{number}"),
        other => format!("{other:?}"),
    };
    let mut modifiers = Vec::new();
    if key
        .modifiers
        .contains(crossterm::event::KeyModifiers::CONTROL)
    {
        modifiers.push("Ctrl".to_string());
    }
    if key.modifiers.contains(crossterm::event::KeyModifiers::ALT) {
        modifiers.push("Alt".to_string());
    }
    if key
        .modifiers
        .contains(crossterm::event::KeyModifiers::SHIFT)
    {
        modifiers.push("Shift".to_string());
    }
    ratcore::action_registry::RendererKeyInput::new(label, modifiers)
}

fn view(frame: &mut ratatui::Frame<'_>, model: &Model, colors: ColorCapabilitySnapshot) {
    let theme = ProjectedTheme::project(&rat_widgets::WidgetTheme::default(), colors);
    let [title, body, status] = Layout::vertical([
        Constraint::Length(1),
        Constraint::Min(3),
        Constraint::Length(2),
    ])
    .areas(frame.area());
    let title_model = rat_chrome::TitleBarModel::new("Rats Linux starter")
        .with_indicators([format!("{}x{}", model.columns, model.rows)]);
    let title_style = rat_chrome::TitleBarStyle {
        background: theme.style(ThemeRole::Surface),
        label: theme.style(ThemeRole::Text),
        indicator: theme.style(ThemeRole::TextMuted),
        focused_indicator: theme.style(ThemeRole::BorderFocused),
    };
    rat_chrome::render_title_bar(frame, title, &title_model, &title_style);

    let acknowledged = model
        .last_acknowledged
        .map_or_else(|| "none".to_string(), |value| value.to_string());
    let body_text = format!(
        "Count: {}\nAcknowledged: {}\n\nPress i/+ to increment, r to reset, a to acknowledge, q to quit.",
        model.count, acknowledged
    );
    frame.render_widget(
        Paragraph::new(body_text)
            .style(theme.style(ThemeRole::Text))
            .block(
                Block::new()
                    .borders(Borders::ALL)
                    .border_style(theme.style(ThemeRole::BorderNormal))
                    .title(" Starter "),
            ),
        body,
    );
    frame.render_widget(
        Paragraph::new(status_text(colors)).style(theme.style(ThemeRole::TextMuted)),
        status,
    );
}

fn status_text(colors: ColorCapabilitySnapshot) -> String {
    format!(
        "Linux terminal path • colour: {}\ncues: focus [*] error [!] selection [>]",
        colors.label(),
    )
}

/// The application shell owns the one-time environment observation.
fn observe_color_capability() -> ColorCapabilitySnapshot {
    let no_color = std::env::var_os("NO_COLOR").is_some_and(|value| !value.is_empty());
    let colorterm = std::env::var("COLORTERM").ok();
    let term = std::env::var("TERM").ok();
    ColorCapabilitySnapshot::from_terminal_facts(no_color, colorterm.as_deref(), term.as_deref())
}

type Terminal = ratatui::Terminal<ratatui::backend::CrosstermBackend<BufWriter<Stdout>>>;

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
        let message = message_for(
            &mut StarterInput::new(),
            Event::Key(crossterm::event::KeyEvent::new(
                KeyCode::Char('i'),
                crossterm::event::KeyModifiers::NONE,
            )),
        );
        assert_eq!(message, Message::Action(Action::Increment));
    }

    #[test]
    fn unsupported_input_is_explicit() {
        assert_eq!(
            message_for(&mut StarterInput::new(), Event::FocusLost),
            Message::Action(Action::Unsupported)
        );
    }

    #[test]
    fn two_stroke_rebinding_runs_through_the_catalog_and_retires_the_old_key() {
        let mut input = StarterInput::new();
        input.rebind(ACTION_INCREMENT, "g i");

        assert_eq!(
            input.message_for(crossterm::event::KeyEvent::new(
                KeyCode::Char('i'),
                crossterm::event::KeyModifiers::NONE,
            )),
            Message::Action(Action::Unsupported)
        );
        assert_eq!(
            input.message_for(crossterm::event::KeyEvent::new(
                KeyCode::Char('g'),
                crossterm::event::KeyModifiers::NONE,
            )),
            Message::Action(Action::Unsupported)
        );
        assert_eq!(
            input.message_for(crossterm::event::KeyEvent::new(
                KeyCode::Char('i'),
                crossterm::event::KeyModifiers::NONE,
            )),
            Message::Action(Action::Increment)
        );
    }

    #[test]
    fn workspace_save_is_dispatched_from_the_shared_catalog() {
        let mut input = StarterInput::new();
        assert_eq!(
            input.message_for(crossterm::event::KeyEvent::new(
                KeyCode::Char('s'),
                crossterm::event::KeyModifiers::CONTROL,
            )),
            Message::Action(Action::SaveWorkspace)
        );
    }

    #[test]
    fn two_stroke_workspace_save_rebinding_retires_the_old_chord() {
        let mut input = StarterInput::new();
        input.rebind(ACTION_SAVE, "g s");

        let old = input.message_for(crossterm::event::KeyEvent::new(
            KeyCode::Char('s'),
            crossterm::event::KeyModifiers::CONTROL,
        ));
        assert_eq!(old, Message::Action(Action::Unsupported));
        let after_old = update(&Model::default(), old);
        assert!(!after_old.model.saved);

        assert_eq!(
            input.message_for(crossterm::event::KeyEvent::new(
                KeyCode::Char('g'),
                crossterm::event::KeyModifiers::NONE,
            )),
            Message::Action(Action::Unsupported)
        );
        let invoked = input.message_for(crossterm::event::KeyEvent::new(
            KeyCode::Char('s'),
            crossterm::event::KeyModifiers::NONE,
        ));
        assert_eq!(invoked, Message::Action(Action::SaveWorkspace));
        assert!(update(&Model::default(), invoked).model.saved);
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

    struct ScriptedSource {
        queue: std::collections::VecDeque<Event>,
        pending_polls: usize,
    }

    impl coalesce::EventSource for ScriptedSource {
        fn poll(&mut self, _timeout: std::time::Duration) -> std::io::Result<bool> {
            if self.pending_polls == 0 {
                return Ok(false);
            }
            self.pending_polls = self.pending_polls.saturating_sub(1);
            Ok(!self.queue.is_empty())
        }

        fn read(&mut self) -> std::io::Result<Event> {
            Ok(self.queue.pop_front().expect("scripted event"))
        }
    }

    fn press(character: char) -> Event {
        Event::Key(crossterm::event::KeyEvent::new(
            KeyCode::Char(character),
            crossterm::event::KeyModifiers::NONE,
        ))
    }

    #[test]
    fn pending_event_batch_stops_at_event_and_time_budgets() {
        let mut source = ScriptedSource {
            queue: (0..10).map(|_| press('i')).collect(),
            pending_polls: 10,
        };
        let events =
            coalesce::drain_pending(&mut source, std::time::Duration::from_millis(16), 4, || {
                std::time::Instant::now()
            })
            .expect("drain");
        assert_eq!(events.len(), 4);

        let mut source = ScriptedSource {
            queue: (0..10).map(|_| press('i')).collect(),
            pending_polls: 10,
        };
        let mut tick = 0_u64;
        let events = coalesce::drain_pending(
            &mut source,
            std::time::Duration::from_millis(12),
            64,
            || {
                tick = tick.saturating_add(5);
                std::time::Instant::now() + std::time::Duration::from_millis(tick)
            },
        )
        .expect("drain");
        assert_eq!(events.len(), 2);
    }

    #[test]
    fn idle_source_does_not_block_the_batch() {
        let mut source = ScriptedSource {
            queue: std::collections::VecDeque::new(),
            pending_polls: 10,
        };
        let events = coalesce::drain_pending(
            &mut source,
            std::time::Duration::from_millis(16),
            64,
            || std::time::Instant::now(),
        )
        .expect("drain");
        assert!(events.is_empty());
    }

    #[test]
    fn queued_events_produce_one_draw_not_one_per_event() {
        let mut queue = std::collections::VecDeque::new();
        for _ in 0..8 {
            queue.push_back(press('i'));
        }
        queue.push_back(press('q'));
        let mut source = ScriptedSource {
            queue,
            pending_polls: 7,
        };
        let backend = CountingBackend::default();
        let mut terminal = ratatui::Terminal::new(backend).expect("test terminal");
        drive_with(
            &mut terminal,
            &mut source,
            ColorCapabilitySnapshot::from_terminal_facts(false, Some("truecolor"), None),
            std::time::Instant::now,
        )
        .expect("drive");
        assert_eq!(terminal.backend().draws, 2);
    }

    #[test]
    fn no_color_status_keeps_non_colour_cues_visible() {
        let colors = ColorCapabilitySnapshot::from_terminal_facts(true, Some("truecolor"), None);
        let status = status_text(colors);
        assert!(status.contains("colour: none (NO_COLOR)"));
        assert!(status.contains("focus [*]"));
        assert!(status.contains("error [!]"));
        assert!(status.contains("selection [>]"));
        let theme = ProjectedTheme::project(&rat_widgets::WidgetTheme::default(), colors);
        assert_eq!(
            theme.role(ThemeRole::BorderFocused).color,
            ratatui::style::Color::Reset
        );
        assert!(
            theme
                .role(ThemeRole::BorderFocused)
                .modifiers
                .contains(ratatui::style::Modifier::UNDERLINED)
        );
    }

    struct CountingBackend {
        draws: usize,
        columns: u16,
        rows: u16,
        cursor: ratatui::layout::Position,
    }

    impl Default for CountingBackend {
        fn default() -> Self {
            Self {
                draws: 0,
                columns: 80,
                rows: 24,
                cursor: ratatui::layout::Position::new(0, 0),
            }
        }
    }

    impl ratatui::backend::Backend for CountingBackend {
        type Error = std::io::Error;

        fn draw<'a, I>(&mut self, _content: I) -> std::io::Result<()>
        where
            I: Iterator<Item = (u16, u16, &'a ratatui::buffer::Cell)>,
        {
            self.draws = self.draws.saturating_add(1);
            Ok(())
        }

        fn hide_cursor(&mut self) -> std::io::Result<()> {
            Ok(())
        }

        fn show_cursor(&mut self) -> std::io::Result<()> {
            Ok(())
        }

        fn get_cursor_position(&mut self) -> std::io::Result<ratatui::layout::Position> {
            Ok(self.cursor)
        }

        fn set_cursor_position<P: Into<ratatui::layout::Position>>(
            &mut self,
            position: P,
        ) -> std::io::Result<()> {
            self.cursor = position.into();
            Ok(())
        }

        fn clear(&mut self) -> std::io::Result<()> {
            Ok(())
        }

        fn clear_region(
            &mut self,
            _clear_type: ratatui::backend::ClearType,
        ) -> std::io::Result<()> {
            Ok(())
        }

        fn size(&self) -> std::io::Result<ratatui::layout::Size> {
            Ok(ratatui::layout::Size::new(self.columns, self.rows))
        }

        fn window_size(&mut self) -> std::io::Result<ratatui::backend::WindowSize> {
            Ok(ratatui::backend::WindowSize {
                columns_rows: ratatui::layout::Size::new(self.columns, self.rows),
                pixels: ratatui::layout::Size::new(0, 0),
            })
        }

        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }
}
