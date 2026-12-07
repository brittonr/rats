//! Deterministic Ratatui/Crossterm renderer fixture.
//!
//! The fixture exercises the maintained terminal-output path with supplied
//! wide, combining, emoji, and long-line records. It is test infrastructure:
//! it owns no product state and is driven through a real PTY by
//! `render-pty-integrity`.

use std::io::{BufWriter, IsTerminal as _};

use crossterm::event::{Event, KeyCode, KeyEventKind};
use ratatui::Terminal;
use ratatui::backend::CrosstermBackend;
use ratatui::layout::{Constraint, Layout};
use ratatui::widgets::{Block, Borders, Paragraph, Wrap};

const OUTPUT_BUFFER_BYTES: usize = 64 * 1024;

fn main() -> std::io::Result<()> {
    if !std::io::stdin().is_terminal() || !std::io::stdout().is_terminal() {
        eprintln!("render-integrity-fixture requires an interactive TTY");
        std::process::exit(65);
    }
    let output = BufWriter::with_capacity(OUTPUT_BUFFER_BYTES, std::io::stdout());
    let backend = CrosstermBackend::new(output);
    let mut terminal = Terminal::new(backend)?;
    crossterm::terminal::enable_raw_mode()?;
    let setup = crossterm::execute!(
        terminal.backend_mut(),
        crossterm::terminal::EnterAlternateScreen,
        crossterm::cursor::Hide
    );
    let primary = setup.and_then(|()| run(&mut terminal));
    let show = crossterm::execute!(terminal.backend_mut(), crossterm::cursor::Show);
    let leave = crossterm::execute!(
        terminal.backend_mut(),
        crossterm::terminal::LeaveAlternateScreen
    );
    let raw = crossterm::terminal::disable_raw_mode();
    let flush = terminal.flush();
    primary?;
    show?;
    leave?;
    raw?;
    flush
}

fn run(
    terminal: &mut Terminal<CrosstermBackend<BufWriter<std::io::Stdout>>>,
) -> std::io::Result<()> {
    loop {
        terminal.draw(view)?;
        match crossterm::event::read()? {
            Event::Key(key)
                if key.kind == KeyEventKind::Press
                    && matches!(key.code, KeyCode::Char('q') | KeyCode::Esc) =>
            {
                return Ok(());
            }
            _ => {}
        }
    }
}

fn view(frame: &mut ratatui::Frame<'_>) {
    let area = frame.area();
    let [viewport, wide, combining, emoji, long, records] = Layout::vertical([
        Constraint::Length(1),
        Constraint::Length(1),
        Constraint::Length(1),
        Constraint::Length(1),
        Constraint::Length(4),
        Constraint::Min(2),
    ])
    .areas(area);

    frame.render_widget(
        Paragraph::new(format!("viewport: {}x{}", area.width, area.height)),
        viewport,
    );
    frame.render_widget(Paragraph::new("wide: 你好世界"), wide);
    frame.render_widget(Paragraph::new("combining: e\u{0301} a\u{0308}"), combining);
    frame.render_widget(Paragraph::new("emoji: 🚀🧪"), emoji);
    frame.render_widget(
        Paragraph::new(format!("long: {}wrap-tail", "0123456789 ".repeat(8)))
            .wrap(Wrap { trim: false })
            .block(Block::new().borders(Borders::ALL).title(" Wrapped ")),
        long,
    );
    let rows = (1..=20)
        .map(|index| format!("record-{index:02}"))
        .collect::<Vec<_>>()
        .join("\n");
    frame.render_widget(
        Paragraph::new(rows).block(Block::new().borders(Borders::ALL).title(" Records ")),
        records,
    );
}
