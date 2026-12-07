#[cfg(target_arch = "wasm32")]
fn main() -> std::io::Result<()> {
    rat_workbench::web::run_standalone()
}

#[cfg(not(target_arch = "wasm32"))]
fn main() {
    let code = match native::run() {
        Ok(()) => 0,
        Err(error) => {
            eprintln!("rat-workbench: {error}");
            1
        }
    };
    std::process::exit(code);
}

#[cfg(not(target_arch = "wasm32"))]
mod native {
    use std::io::{IsTerminal, Stdout};
    use std::path::PathBuf;
    use std::time::Duration;

    use crossterm::event::{Event, KeyCode, KeyEventKind, KeyModifiers};
    use crossterm::terminal::{EnterAlternateScreen, LeaveAlternateScreen};
    use rat_workbench::app::{Shell, ShellMessage};
    use rat_workbench::smoke::{run_pty_smoke, run_test_backend_smoke};
    use rat_workbench::surface::normalize_key;
    use rat_workbench::view;
    use ratatui::Terminal;
    use ratatui::backend::CrosstermBackend;
    use rats_workbench::message::EffectOutcome;

    pub(super) fn run() -> std::io::Result<()> {
        let args = std::env::args().skip(1).collect::<Vec<_>>();
        match args.as_slice() {
            [] => run_interactive(),
            [flag, path] if flag == "--smoke" => {
                let receipt = run_test_backend_smoke()?;
                std::fs::write(PathBuf::from(path), receipt.render())?;
                if receipt.receipt_match {
                    Ok(())
                } else {
                    Err(std::io::Error::other("smoke receipt mismatch"))
                }
            }
            [flag, receipt, path]
                if receipt == "--receipt" && (flag == "--smoke" || flag == "--pty-smoke") =>
            {
                if flag == "--smoke" {
                    let receipt = run_test_backend_smoke()?;
                    std::fs::write(PathBuf::from(path), receipt.render())?;
                    if receipt.receipt_match {
                        return Ok(());
                    }
                    return Err(std::io::Error::other("smoke receipt mismatch"));
                }
                let receipt = run_pty_smoke(&PathBuf::from(path))?;
                if receipt.receipt_match {
                    Ok(())
                } else {
                    Err(std::io::Error::other("PTY receipt mismatch"))
                }
            }
            _ => Err(std::io::Error::other(
                "usage: rat-workbench [--smoke|--pty-smoke] [--receipt PATH]",
            )),
        }
    }

    struct TerminalGuard;

    impl TerminalGuard {
        fn enter() -> std::io::Result<Self> {
            crossterm::terminal::enable_raw_mode()?;
            crossterm::execute!(std::io::stdout(), EnterAlternateScreen, crossterm::cursor::Hide)?;
            Ok(Self)
        }
    }

    impl Drop for TerminalGuard {
        fn drop(&mut self) {
            let _ = crossterm::execute!(
                std::io::stdout(),
                LeaveAlternateScreen,
                crossterm::cursor::Show
            );
            let _ = crossterm::terminal::disable_raw_mode();
        }
    }

    fn run_interactive() -> std::io::Result<()> {
        if !std::io::stdin().is_terminal() || !std::io::stdout().is_terminal() {
            return Err(std::io::Error::other("rat-workbench requires an interactive TTY"));
        }
        let _guard = TerminalGuard::enter()?;
        let backend = CrosstermBackend::<Stdout>::new(std::io::stdout());
        let mut terminal = Terminal::new(backend)?;
        let size = terminal.size()?;
        let mut shell = Shell::sized(size.width, size.height);
        while !shell.should_quit() {
            terminal.draw(|frame| view::draw(frame, &shell.view()))?;
            if !crossterm::event::poll(Duration::from_millis(250))? {
                continue;
            }
            match crossterm::event::read()? {
                Event::Key(key)
                    if key.kind == KeyEventKind::Press
                        && key.code == KeyCode::Char('q')
                        && key.modifiers.contains(KeyModifiers::CONTROL) =>
                {
                    let _ = shell.update(ShellMessage::Quit);
                }
                Event::Key(key) if key.kind == KeyEventKind::Press => {
                    if let Some(input) = normalize_key(key) {
                        let update = shell.update(ShellMessage::Input(input));
                        for effect in update.effects {
                            let _ = shell.complete_effect(effect, EffectOutcome::Ok);
                        }
                    }
                }
                Event::Resize(columns, rows) => {
                    let _ = shell.update(ShellMessage::Resize { columns, rows });
                }
                _ => {}
            }
        }
        Ok(())
    }
}
