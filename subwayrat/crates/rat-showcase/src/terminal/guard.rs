//! Idempotent terminal capability acquisition and restoration.

pub(super) trait LifecycleOps {
    fn enable_raw_mode(&mut self) -> std::io::Result<()>;
    fn disable_raw_mode(&mut self) -> std::io::Result<()>;
    fn enter_alternate_screen(&mut self) -> std::io::Result<()>;
    fn leave_alternate_screen(&mut self) -> std::io::Result<()>;
    fn hide_cursor(&mut self) -> std::io::Result<()>;
    fn show_cursor(&mut self) -> std::io::Result<()>;
    fn enable_mouse_capture(&mut self) -> std::io::Result<()>;
    fn disable_mouse_capture(&mut self) -> std::io::Result<()>;
}

pub(super) struct CrosstermOps;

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

    fn enable_mouse_capture(&mut self) -> std::io::Result<()> {
        crossterm::execute!(std::io::stdout(), crossterm::event::EnableMouseCapture)
    }

    fn disable_mouse_capture(&mut self) -> std::io::Result<()> {
        crossterm::execute!(std::io::stdout(), crossterm::event::DisableMouseCapture)
    }
}

const CAPABILITY_COUNT: usize = 4;

#[derive(Debug, PartialEq, Eq)]
pub(super) struct CleanupReport {
    errors: Vec<String>,
}

impl Default for CleanupReport {
    fn default() -> Self {
        Self {
            errors: Vec::with_capacity(CAPABILITY_COUNT),
        }
    }
}

impl CleanupReport {
    fn push(&mut self, capability: &str, error: std::io::Error) {
        self.errors.push(format!("{capability}: {error}"));
    }

    pub(super) fn is_clean(&self) -> bool {
        self.errors.is_empty()
    }

    fn summary(&self) -> String {
        self.errors.join("; ")
    }
}

pub(super) struct LifecycleGuard<O: LifecycleOps> {
    ops: O,
    has_raw_mode: bool,
    has_alternate_screen: bool,
    is_cursor_hidden: bool,
    has_mouse_capture: bool,
}

impl<O: LifecycleOps> LifecycleGuard<O> {
    pub(super) fn new(ops: O) -> Self {
        Self {
            ops,
            has_raw_mode: false,
            has_alternate_screen: false,
            is_cursor_hidden: false,
            has_mouse_capture: false,
        }
    }

    pub(super) fn acquire_raw_mode(&mut self) -> std::io::Result<()> {
        self.ops.enable_raw_mode()?;
        self.has_raw_mode = true;
        Ok(())
    }

    pub(super) fn acquire_alternate_screen(&mut self) -> std::io::Result<()> {
        self.ops.enter_alternate_screen()?;
        self.has_alternate_screen = true;
        Ok(())
    }

    pub(super) fn acquire_hidden_cursor(&mut self) -> std::io::Result<()> {
        self.ops.hide_cursor()?;
        self.is_cursor_hidden = true;
        Ok(())
    }

    pub(super) fn acquire_mouse_capture(&mut self) -> std::io::Result<()> {
        self.ops.enable_mouse_capture()?;
        self.has_mouse_capture = true;
        Ok(())
    }

    pub(super) fn cleanup(&mut self) -> CleanupReport {
        let mut report = CleanupReport::default();
        if self.has_mouse_capture {
            self.has_mouse_capture = false;
            if let Err(error) = self.ops.disable_mouse_capture() {
                report.push("mouse capture", error);
            }
        }
        if self.is_cursor_hidden {
            self.is_cursor_hidden = false;
            if let Err(error) = self.ops.show_cursor() {
                report.push("cursor", error);
            }
        }
        if self.has_alternate_screen {
            self.has_alternate_screen = false;
            if let Err(error) = self.ops.leave_alternate_screen() {
                report.push("alternate screen", error);
            }
        }
        if self.has_raw_mode {
            self.has_raw_mode = false;
            if let Err(error) = self.ops.disable_raw_mode() {
                report.push("raw mode", error);
            }
        }
        report
    }
}

impl<O: LifecycleOps> Drop for LifecycleGuard<O> {
    fn drop(&mut self) {
        let _cleanup_report = self.cleanup();
    }
}

pub(super) fn finish_run<T>(
    primary: std::io::Result<T>,
    cleanup: CleanupReport,
) -> std::io::Result<T> {
    match (primary, cleanup.is_clean()) {
        (Ok(value), true) => Ok(value),
        (Ok(_), false) => Err(std::io::Error::other(format!(
            "terminal cleanup failed: {}",
            cleanup.summary()
        ))),
        (Err(primary), true) => Err(primary),
        (Err(primary), false) => {
            let kind = primary.kind();
            Err(std::io::Error::new(
                kind,
                format!(
                    "{primary}; terminal cleanup also failed: {}",
                    cleanup.summary()
                ),
            ))
        }
    }
}

#[cfg(test)]
#[path = "guard/tests.rs"]
mod tests;
