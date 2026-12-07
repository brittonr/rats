//! Deterministic Ratatui/Crossterm retention fixture.
//!
//! This drives the maintained `rat-streaming` retention surface through a real
//! PTY: bounded head/tail retention, omission notices, auto-follow, scroll
//! state, and incremental streaming updates. Content is supplied by the
//! fixture; it owns no product state and makes no claim about an embedded
//! subprocess terminal.

use std::io::{BufWriter, IsTerminal as _};

use crossterm::event::{Event, KeyCode, KeyEventKind};
use rat_streaming::{
    StreamingConfig, StreamingOutput, render_streaming_lines, render_streaming_stats,
};
use ratatui::Terminal;
use ratatui::backend::CrosstermBackend;
use ratatui::layout::{Constraint, Layout};
use ratatui::style::{Color, Style};
use ratatui::widgets::{Block, Borders, Paragraph};

const OUTPUT_BUFFER_BYTES: usize = 64 * 1024;
const HEAD_LINES: usize = 8;
const TAIL_LINES: usize = 8;
const VISIBLE_LINES: usize = 10;

fn main() -> std::io::Result<()> {
    if !std::io::stdin().is_terminal() || !std::io::stdout().is_terminal() {
        eprintln!("render-retention-fixture requires an interactive TTY");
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
    let mut state = RetentionState::new();
    loop {
        terminal.draw(|frame| view(frame, &mut state))?;
        match crossterm::event::read()? {
            Event::Key(key) if key.kind == KeyEventKind::Press => {
                if !state.handle(key.code) {
                    return Ok(());
                }
            }
            _ => {}
        }
    }
}

/// Supplied streaming state: one bounded output buffer plus the record cursor.
struct RetentionState {
    stream: StreamingOutput,
    next_record: usize,
}

impl RetentionState {
    fn new() -> Self {
        let config = StreamingConfig {
            max_lines: HEAD_LINES + TAIL_LINES,
            head_lines: HEAD_LINES,
            tail_lines: TAIL_LINES,
            visible_lines: VISIBLE_LINES,
        };
        let mut state = Self {
            stream: StreamingOutput::with_config(config),
            next_record: 1,
        };
        state.append_chunk(12);
        state
    }

    fn append_chunk(&mut self, count: usize) {
        for _ in 0..count {
            self.stream
                .push_line(&format!("record-{:03}", self.next_record));
            self.next_record += 1;
        }
    }

    /// Applies one scripted input event. Returns `false` to exit.
    fn handle(&mut self, code: KeyCode) -> bool {
        match code {
            KeyCode::Char('q') | KeyCode::Esc => return false,
            KeyCode::Char('n') => self.append_chunk(8),
            KeyCode::Char('k') | KeyCode::Up => self.stream.scroll_up(4, VISIBLE_LINES),
            KeyCode::Char('j') | KeyCode::Down => self.stream.scroll_down(4, VISIBLE_LINES),
            KeyCode::Char('g') => self.stream.scroll_to_top(),
            KeyCode::Char('f') | KeyCode::End => self.stream.scroll_to_bottom(),
            _ => {}
        }
        true
    }
}

fn view(frame: &mut ratatui::Frame<'_>, state: &mut RetentionState) {
    let area = frame.area();
    let [status, body] = Layout::vertical([Constraint::Length(2), Constraint::Min(2)]).areas(area);
    frame.render_widget(
        Paragraph::new(format!(
            "retention: records={} omitted={} auto={}\nkeys: n=stream k=up j=down f=follow g=top q=quit",
            state.stream.total_lines(),
            state.stream.omitted(),
            state.stream.auto_follow(),
        )),
        status,
    );
    let block = Block::new().borders(Borders::ALL).title(" Streaming ");
    let inner = block.inner(body);
    frame.render_widget(block, body);
    let style = Style::default().fg(Color::DarkGray);
    let lines = render_streaming_lines(&mut state.stream, VISIBLE_LINES, style);
    let stats = render_streaming_stats(&state.stream, style);
    let [records, footer] = Layout::vertical([
        Constraint::Length(VISIBLE_LINES as u16),
        Constraint::Length(1),
    ])
    .areas(inner);
    frame.render_widget(Paragraph::new(lines), records);
    frame.render_widget(Paragraph::new(stats), footer);
}
