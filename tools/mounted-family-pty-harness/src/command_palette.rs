//! CommandPalette mounted fixture over the production terminal palette adapter.

use crossterm::event::KeyCode;
use rat_widgets::command_palette::{
    TerminalCommandPalette, TerminalPaletteKey, TerminalPaletteOutcome,
};
use rat_widgets::theme::WidgetTheme;
use ratcore::action_registry::ActionId;
use ratcore::command_palette::{
    CommandPaletteCandidate, CommandPaletteDiagnosticCode, CommandPaletteNavigationPolicy,
};
use ratcore::hash::blake3_hex;
use ratcore::headless_components::{CoreTenFamily, MountedFamilyPtyReceipt};
use ratatui::widgets::Paragraph;

use crate::harness;

const FACTS: &[&str] = &[
    "mounted",
    "query-filtered",
    "disabled-activation-refused",
    "selection-moved",
    "activation-committed",
    "closed",
];
const MAX_EVENTS: usize = 20;
const COMMITTED: &str = "action.settings";

struct Fixture {
    palette: TerminalCommandPalette,
    query_filtered: bool,
    disabled_activation_refused: bool,
    selection_moved: bool,
    committed: Option<String>,
    closed: bool,
    frames: usize,
}

impl Fixture {
    fn new() -> Result<Self, &'static str> {
        let candidates = vec![
            CommandPaletteCandidate::enabled("action.open", "Open file"),
            CommandPaletteCandidate::disabled(
                "action.build",
                "Build project",
                "build is running",
            ),
            CommandPaletteCandidate::enabled("action.settings", "Open settings"),
        ];
        let (palette, diagnostics) = TerminalCommandPalette::build(
            candidates,
            CommandPaletteNavigationPolicy::Clamp,
            true,
        );
        if !diagnostics.is_empty() {
            return Err("fixture-diagnostics");
        }
        Ok(Self {
            palette,
            query_filtered: false,
            disabled_activation_refused: false,
            selection_moved: false,
            committed: None,
            closed: false,
            frames: 0,
        })
    }

    fn render(&mut self, frame: &mut ratatui::Frame) {
        self.frames = self.frames.saturating_add(1);
        if self.palette.model().is_open() {
            self.palette
                .render(frame, frame.area(), &WidgetTheme::default());
        } else {
            frame.render_widget(Paragraph::new("palette closed"), frame.area());
        }
    }

    fn handle(&mut self, key: KeyCode) -> Result<(), &'static str> {
        let palette_key = match key {
            KeyCode::Char(character) => TerminalPaletteKey::Character(character),
            KeyCode::Backspace => TerminalPaletteKey::Backspace,
            KeyCode::Up => TerminalPaletteKey::Up,
            KeyCode::Down => TerminalPaletteKey::Down,
            KeyCode::Enter => TerminalPaletteKey::Enter,
            KeyCode::Esc => TerminalPaletteKey::Escape,
            _ => return Ok(()),
        };
        let Some(transition) = self.palette.handle_key(palette_key) else {
            return Ok(());
        };
        match key {
            KeyCode::Char('d') => {
                if self.palette.model().query() == "build"
                    && self.palette.model().matches().len() == 1
                    && !self.palette.model().candidates()[self.palette.model().matches()[0]
                        .candidate_index()]
                    .is_enabled()
                {
                    self.query_filtered = true;
                }
            }
            KeyCode::Enter => {
                if !transition.accepted
                    && transition
                        .diagnostics
                        .iter()
                        .any(|diagnostic| diagnostic.code == CommandPaletteDiagnosticCode::DisabledAction)
                {
                    self.disabled_activation_refused =
                        self.palette.model().is_open() && self.palette.model().query() == "build";
                } else if transition.accepted
                    && let Some(TerminalPaletteOutcome::Selected(action)) = self.palette.outcome()
                {
                    self.committed = Some(action.as_str().to_string());
                    self.closed = !self.palette.model().is_open();
                }
            }
            KeyCode::Down => {
                if self.palette.model().query() == "open"
                    && self.palette.model().active_action_id().map(ActionId::as_str)
                        == Some(COMMITTED)
                {
                    self.selection_moved = true;
                }
            }
            _ => {}
        }
        Ok(())
    }

    fn validate(&self) -> Result<(), &'static str> {
        if !self.query_filtered
            || !self.disabled_activation_refused
            || !self.selection_moved
            || self.committed.as_deref() != Some(COMMITTED)
            || !self.closed
            || self.palette.model().is_open()
            || self.frames < 8
        {
            return Err("final-state-mismatch");
        }
        Ok(())
    }

    fn receipt(&self) -> Result<MountedFamilyPtyReceipt, &'static str> {
        self.validate()?;
        let observation = format!(
            "command-palette|filtered={}|disabled_refused={}|moved={}|committed={}|closed={}",
            self.query_filtered,
            self.disabled_activation_refused,
            self.selection_moved,
            self.committed.as_deref().unwrap_or("none"),
            self.closed,
        );
        MountedFamilyPtyReceipt::new(
            CoreTenFamily::CommandPalette,
            FACTS,
            blake3_hex(observation.as_bytes()),
            &[],
            true,
        )
        .map_err(|_| "receipt-invalid")
    }
}

pub fn run() -> Result<MountedFamilyPtyReceipt, &'static str> {
    let mut fixture = Fixture::new()?;
    let mut terminal = harness::open_terminal()?;
    let result = drive(&mut terminal, &mut fixture);
    harness::close_terminal(&mut terminal)?;
    result?;
    fixture.receipt()
}

fn drive(
    terminal: &mut ratatui::Terminal<ratatui::backend::CrosstermBackend<std::io::Stdout>>,
    fixture: &mut Fixture,
) -> Result<(), &'static str> {
    harness::draw(terminal, |frame| fixture.render(frame))?;
    for _ in 0..MAX_EVENTS {
        let Some(key) = harness::read_key()? else {
            return Err("event-timeout");
        };
        if key == KeyCode::Char('q') {
            fixture.validate()?;
            return Ok(());
        }
        fixture.handle(key)?;
        harness::draw(terminal, |frame| fixture.render(frame))?;
    }
    Err("event-capacity")
}

pub fn self_test() -> Result<(), &'static str> {
    let fixture = Fixture::new()?;
    if !fixture.palette.model().is_open() || fixture.palette.model().matches().len() != 3 {
        return Err("self-test-fixture");
    }
    Ok(())
}
