//! Shared terminal plumbing for the mounted-family PTY fixtures.
//!
//! Each family fixture owns its production adapter, key mapping, paint, and
//! facts. This module only opens the real terminal, reads physical keys, draws,
//! and restores the terminal exactly like the mounted-tabs PTY harness.

use std::io;
use std::time::Duration;

use crossterm::event::{self, Event, KeyCode, KeyEventKind};
use crossterm::execute;
use crossterm::terminal::{
    EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode,
};
use ratatui::Frame;
use ratatui::Terminal;
use ratatui::backend::CrosstermBackend;

/// Maximum wait for one physical key.
pub const TIMEOUT: Duration = Duration::from_secs(5);

/// Opens the alternate screen and raw mode on the real terminal.
pub fn open_terminal() -> Result<Terminal<CrosstermBackend<io::Stdout>>, &'static str> {
    enable_raw_mode().map_err(|_| "raw-mode-enable")?;
    let mut output = io::stdout();
    if execute!(output, EnterAlternateScreen).is_err() {
        let _ = disable_raw_mode();
        return Err("alternate-screen-enter");
    }
    Terminal::new(CrosstermBackend::new(output)).map_err(|_| "terminal-open")
}

/// Restores the terminal after the fixture, including on a failed drive.
pub fn close_terminal(
    terminal: &mut Terminal<CrosstermBackend<io::Stdout>>,
) -> Result<(), &'static str> {
    let leave = execute!(terminal.backend_mut(), LeaveAlternateScreen)
        .map_err(|_| "alternate-screen-leave");
    let raw = disable_raw_mode().map_err(|_| "raw-mode-disable");
    let cursor = terminal.show_cursor().map_err(|_| "cursor-restore");
    leave?;
    raw?;
    cursor
}

/// Draws one accepted frame through the fixture's production renderer.
pub fn draw(
    terminal: &mut Terminal<CrosstermBackend<io::Stdout>>,
    render: impl FnOnce(&mut Frame),
) -> Result<(), &'static str> {
    terminal
        .draw(render)
        .map(|_| ())
        .map_err(|_| "frame-render")
}

/// Reads one physical key press from the terminal, or `None` on timeout.
pub fn read_key() -> Result<Option<KeyCode>, &'static str> {
    loop {
        if !event::poll(TIMEOUT).map_err(|_| "event-poll")? {
            return Ok(None);
        }
        let Event::Key(key) = event::read().map_err(|_| "event-read")? else {
            continue;
        };
        if key.kind == KeyEventKind::Release {
            continue;
        }
        return Ok(Some(key.code));
    }
}
