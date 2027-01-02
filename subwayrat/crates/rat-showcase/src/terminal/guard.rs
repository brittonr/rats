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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum AcquiredCapability {
    RawMode,
    AlternateScreen,
    HiddenCursor,
    MouseCapture,
}

impl AcquiredCapability {
    const fn label(self) -> &'static str {
        match self {
            Self::RawMode => "raw mode",
            Self::AlternateScreen => "alternate screen",
            Self::HiddenCursor => "cursor",
            Self::MouseCapture => "mouse capture",
        }
    }

    fn acquire<O: LifecycleOps>(self, ops: &mut O) -> std::io::Result<()> {
        match self {
            Self::RawMode => ops.enable_raw_mode(),
            Self::AlternateScreen => ops.enter_alternate_screen(),
            Self::HiddenCursor => ops.hide_cursor(),
            Self::MouseCapture => ops.enable_mouse_capture(),
        }
    }

    fn release<O: LifecycleOps>(self, ops: &mut O) -> std::io::Result<()> {
        match self {
            Self::RawMode => ops.disable_raw_mode(),
            Self::AlternateScreen => ops.leave_alternate_screen(),
            Self::HiddenCursor => ops.show_cursor(),
            Self::MouseCapture => ops.disable_mouse_capture(),
        }
    }
}

/// Fixed-capacity LIFO acquisition stack guaranteeing reverse-order restoration by construction.
#[derive(Debug, Default)]
struct CapabilityStack {
    slots: [Option<AcquiredCapability>; CAPABILITY_COUNT],
    len: usize,
}

impl CapabilityStack {
    fn contains(&self, capability: AcquiredCapability) -> bool {
        self.slots[..self.len].contains(&Some(capability))
    }

    fn push(&mut self, capability: AcquiredCapability) {
        if self.contains(capability) {
            return;
        }
        debug_assert!(self.len < CAPABILITY_COUNT);
        if self.len < CAPABILITY_COUNT {
            self.slots[self.len] = Some(capability);
            self.len += 1;
        }
    }

    fn pop(&mut self) -> Option<AcquiredCapability> {
        if self.len == 0 {
            return None;
        }
        self.len -= 1;
        self.slots[self.len].take()
    }
}

pub(super) struct LifecycleGuard<O: LifecycleOps> {
    ops: O,
    acquired: CapabilityStack,
}

impl<O: LifecycleOps> LifecycleGuard<O> {
    pub(super) fn new(ops: O) -> Self {
        Self {
            ops,
            acquired: CapabilityStack::default(),
        }
    }

    fn acquire(&mut self, capability: AcquiredCapability) -> std::io::Result<()> {
        if self.acquired.contains(capability) {
            return Ok(());
        }
        capability.acquire(&mut self.ops)?;
        self.acquired.push(capability);
        Ok(())
    }

    pub(super) fn acquire_raw_mode(&mut self) -> std::io::Result<()> {
        self.acquire(AcquiredCapability::RawMode)
    }

    pub(super) fn acquire_alternate_screen(&mut self) -> std::io::Result<()> {
        self.acquire(AcquiredCapability::AlternateScreen)
    }

    pub(super) fn acquire_hidden_cursor(&mut self) -> std::io::Result<()> {
        self.acquire(AcquiredCapability::HiddenCursor)
    }

    pub(super) fn acquire_mouse_capture(&mut self) -> std::io::Result<()> {
        self.acquire(AcquiredCapability::MouseCapture)
    }

    pub(super) fn cleanup(&mut self) -> CleanupReport {
        let mut report = CleanupReport::default();
        while let Some(capability) = self.acquired.pop() {
            if let Err(error) = capability.release(&mut self.ops) {
                report.push(capability.label(), error);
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
