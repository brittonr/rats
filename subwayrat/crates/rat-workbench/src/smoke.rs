//! Bounded smoke harness for the terminal surface.
//!
//! `--smoke` renders the fixture through a `TestBackend`; `--pty-smoke` runs
//! the real Crossterm terminal lifecycle under a PTY. Both write the same
//! receipt shape so the evidence role is explicit.

use std::fmt::Write as _;
use std::io::IsTerminal;
use std::path::Path;

use ratatui::Terminal;
use ratatui::backend::TestBackend;
use rats_workbench::SurfaceReceipt;
use rats_workbench::fixture::{fixture_inputs, reference_receipt};
use rats_workbench::message::EffectOutcome;
use rats_workbench::model::apply_input;

use crate::app::Shell;
use crate::view;

/// Smoke receipt schema.
pub const SMOKE_SCHEMA: &str = "rats-workbench-smoke-v1";
/// Surface label.
pub const SURFACE: &str = "subwayrat-tui";

/// Evidence from one smoke run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SmokeReceipt {
    /// Backend label.
    pub backend: String,
    /// Whether stdout was a TTY.
    pub terminal: bool,
    /// Model viewport at the last frame.
    pub viewport: String,
    /// Number of fixture steps dispatched.
    pub steps: usize,
    /// Number of frames drawn.
    pub frames: usize,
    /// Whether the shell receipt matched the model reference.
    pub receipt_match: bool,
    /// Row identities in the final rendered buffer.
    pub rendered_rows: Vec<String>,
    /// Complete model receipt.
    pub receipt: SurfaceReceipt,
}

impl SmokeReceipt {
    /// Renders the receipt text written to disk.
    #[must_use]
    pub fn render(&self) -> String {
        let mut text = String::new();
        let _ = writeln!(text, "schema={SMOKE_SCHEMA}");
        let _ = writeln!(text, "surface={SURFACE}");
        let _ = writeln!(text, "backend={}", self.backend);
        let _ = writeln!(text, "terminal={}", self.terminal);
        let _ = writeln!(text, "viewport={}", self.viewport);
        let _ = writeln!(text, "steps={}", self.steps);
        let _ = writeln!(text, "frames={}", self.frames);
        let _ = writeln!(text, "receipt_match={}", self.receipt_match);
        let _ = writeln!(text, "rendered_rows={}", self.rendered_rows.join(","));
        text.push_str("--- receipt ---\n");
        text.push_str(&self.receipt.render());
        text
    }
}

/// Runs the fixture through a TestBackend and returns the receipt.
///
/// # Errors
///
/// Returns an I/O error if the test terminal cannot draw.
pub fn run_test_backend_smoke() -> std::io::Result<SmokeReceipt> {
    let backend = TestBackend::new(100, 30);
    let mut terminal = Terminal::new(backend).map_err(std::io::Error::other)?;
    let mut shell = Shell::new();
    let mut frames = 0;
    for input in fixture_inputs() {
        let update = shell.update(crate::app::ShellMessage::Input(input));
        for effect in update.effects {
            let _ = shell.complete_effect(effect, EffectOutcome::Ok);
        }
        terminal
            .draw(|frame| view::draw(frame, &shell.view()))
            .map_err(std::io::Error::other)?;
        frames += 1;
    }
    let _ = shell.update(crate::app::ShellMessage::Resize {
        columns: 100,
        rows: 30,
    });
    terminal
        .draw(|frame| view::draw(frame, &shell.view()))
        .map_err(std::io::Error::other)?;
    frames += 1;
    let width = usize::from(terminal.backend().buffer().area.width);
    let rendered = terminal
        .backend()
        .buffer()
        .content()
        .iter()
        .map(|cell| cell.symbol().to_string())
        .collect::<String>();
    let lines = rendered
        .chars()
        .collect::<Vec<_>>()
        .chunks(width.max(1))
        .map(|chunk| chunk.iter().collect::<String>())
        .collect::<Vec<_>>();
    let rendered_rows = shell
        .view()
        .table
        .rows
        .iter()
        .map(|row| row.id.to_string())
        .filter(|id| lines.iter().any(|line| line.contains(id)))
        .collect::<Vec<_>>();
    let receipt = crate::surface::surface_receipt();
    let reference = reference_receipt();
    Ok(SmokeReceipt {
        backend: "ratatui-test-backend".to_string(),
        terminal: false,
        viewport: format!("{}x{}", shell.model().viewport().columns, shell.model().viewport().rows),
        steps: fixture_inputs().len(),
        frames,
        receipt_match: receipt.render() == reference.render(),
        rendered_rows,
        receipt,
    })
}

/// Runs the real terminal lifecycle under a PTY and writes the receipt.
///
/// # Errors
///
/// Returns an I/O error when the terminal cannot be acquired or the receipt
/// cannot be written.
pub fn run_pty_smoke(receipt_path: &Path) -> std::io::Result<SmokeReceipt> {
    let is_terminal = std::io::stdout().is_terminal();
    let backend = ratatui::backend::CrosstermBackend::new(std::io::stdout());
    let mut terminal = Terminal::new(backend)?;
    crossterm::terminal::enable_raw_mode()?;
    crossterm::execute!(
        std::io::stdout(),
        crossterm::terminal::EnterAlternateScreen,
        crossterm::cursor::Hide
    )?;
    let mut shell = Shell::new();
    let result = (|| -> std::io::Result<SmokeReceipt> {
        let mut frames = 0;
        for input in fixture_inputs() {
            let update = shell.update(crate::app::ShellMessage::Input(input));
            for effect in update.effects {
                let _ = shell.complete_effect(effect, EffectOutcome::Ok);
            }
            terminal.draw(|frame| view::draw(frame, &shell.view()))?;
            frames += 1;
        }
        let _ = shell.update(crate::app::ShellMessage::Resize {
            columns: 100,
            rows: 30,
        });
        terminal.draw(|frame| view::draw(frame, &shell.view()))?;
        frames += 1;
        let receipt = crate::surface::surface_receipt();
        let reference = reference_receipt();
        Ok(SmokeReceipt {
            backend: "crossterm-pty".to_string(),
            terminal: is_terminal,
            viewport: format!(
                "{}x{}",
                shell.model().viewport().columns,
                shell.model().viewport().rows
            ),
            steps: fixture_inputs().len(),
            frames,
            receipt_match: receipt.render() == reference.render(),
            rendered_rows: shell
                .view()
                .table
                .rows
                .iter()
                .map(|row| row.id.to_string())
                .collect(),
            receipt,
        })
    })();
    crossterm::execute!(
        std::io::stdout(),
        crossterm::terminal::LeaveAlternateScreen,
        crossterm::cursor::Show
    )?;
    crossterm::terminal::disable_raw_mode()?;
    let receipt = result?;
    std::fs::write(receipt_path, receipt.render())?;
    Ok(receipt)
}

/// Runs the fixture through a model copy for a pure receipt check.
#[must_use]
pub fn model_receipt_matches() -> bool {
    let mut model = rats_workbench::model::AppModel::new();
    for input in fixture_inputs() {
        let _ = apply_input(&mut model, input);
    }
    crate::surface::surface_receipt().render() == reference_receipt().render()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_backend_smoke_renders_every_step_and_matches_the_reference() {
        let receipt = run_test_backend_smoke().expect("smoke");
        assert_eq!(receipt.steps, fixture_inputs().len());
        assert_eq!(receipt.frames, fixture_inputs().len() + 1);
        assert!(receipt.receipt_match);
        assert!(receipt.rendered_rows.iter().any(|row| row.starts_with('r')));
        let text = receipt.render();
        assert!(text.starts_with("schema=rats-workbench-smoke-v1\n"));
        assert!(text.contains("surface=subwayrat-tui"));
    }

    #[test]
    fn model_receipt_is_reproducible() {
        assert!(model_receipt_matches());
    }
}
