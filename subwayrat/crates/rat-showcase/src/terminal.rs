//! Crossterm terminal lifecycle and event-loop shell.

const TICK_RATE_MS: u64 = 50;

type Tui = ratatui::Terminal<ratatui::backend::CrosstermBackend<std::io::Stdout>>;

pub(crate) fn run_interactive() -> std::io::Result<()> {
    crossterm::terminal::enable_raw_mode()?;
    crossterm::execute!(
        std::io::stdout(),
        crossterm::terminal::EnterAlternateScreen,
        crossterm::event::EnableMouseCapture
    )?;

    let backend = ratatui::backend::CrosstermBackend::new(std::io::stdout());
    let mut tui = ratatui::Terminal::new(backend)?;
    let mut app = crate::App::new();
    crate::init_tiler(&mut app);
    let tick_rate = std::time::Duration::from_millis(TICK_RATE_MS);
    run_loop(&mut tui, &mut app, tick_rate)?;

    crossterm::terminal::disable_raw_mode()?;
    crossterm::execute!(
        std::io::stdout(),
        crossterm::terminal::LeaveAlternateScreen,
        crossterm::event::DisableMouseCapture
    )?;
    Ok(())
}

fn run_loop(
    tui: &mut Tui,
    app: &mut crate::App,
    tick_rate: std::time::Duration,
) -> std::io::Result<()> {
    debug_assert!(!tick_rate.is_zero());
    debug_assert!(!crate::tab_shell::TAB_REGISTRY.is_empty());
    while app.running {
        tui.draw(|frame| crate::draw(frame, app))?;
        if crossterm::event::poll(tick_rate)? {
            dispatch_event(app, crossterm::event::read()?);
        }
        app.tick();
    }
    Ok(())
}

fn dispatch_event(app: &mut crate::App, event: crossterm::event::Event) {
    match event {
        crossterm::event::Event::Key(key) if key.kind == crossterm::event::KeyEventKind::Press => {
            app.handle_key(key.code, key.modifiers);
        }
        crossterm::event::Event::Mouse(mouse) => dispatch_mouse_event(app, mouse),
        _ => {}
    }
}

fn dispatch_mouse_event(app: &mut crate::App, mouse: crossterm::event::MouseEvent) {
    match mouse.kind {
        crossterm::event::MouseEventKind::Down(crossterm::event::MouseButton::Left) => {
            app.handle_mouse_click(mouse.column, mouse.row);
        }
        crossterm::event::MouseEventKind::ScrollDown => app.handle_scroll(true),
        crossterm::event::MouseEventKind::ScrollUp => app.handle_scroll(false),
        _ => {}
    }
}
