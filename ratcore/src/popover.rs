//! Renderer-neutral anchored peek popover state model.
//!
//! Tracks whether a floating inspection portal is open, its header metadata,
//! and whether its optional secondary comparison view (such as a revision diff)
//! is currently expanded.

/// Pure caller-owned state for an anchored inspection popover.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PopoverState {
    is_open: bool,
    title: String,
    subtitle: Option<String>,
    show_secondary: bool,
}

impl PopoverState {
    /// Creates a closed popover state.
    #[must_use]
    pub const fn closed() -> Self {
        Self {
            is_open: false,
            title: String::new(),
            subtitle: None,
            show_secondary: false,
        }
    }

    /// Creates an open popover with a title and optional subtitle.
    #[must_use]
    pub fn open_with(title: impl Into<String>, subtitle: Option<String>) -> Self {
        Self {
            is_open: true,
            title: title.into(),
            subtitle,
            show_secondary: false,
        }
    }

    /// Opens or updates the popover, resetting `show_secondary` to `false`.
    pub fn open(&mut self, title: impl Into<String>, subtitle: Option<String>) {
        self.is_open = true;
        self.title = title.into();
        self.subtitle = subtitle;
        self.show_secondary = false;
    }

    /// Closes the popover and collapses the secondary comparison view.
    pub fn close(&mut self) {
        self.is_open = false;
        self.show_secondary = false;
    }

    /// Toggles the optional secondary view (for example a diff comparison).
    pub fn toggle_secondary(&mut self) {
        if self.is_open {
            self.show_secondary = !self.show_secondary;
        }
    }

    /// Returns `true` when the popover is open.
    #[must_use]
    pub const fn is_open(&self) -> bool {
        self.is_open
    }

    /// Returns the popover header title.
    #[must_use]
    pub fn title(&self) -> &str {
        &self.title
    }

    /// Returns the optional popover subtitle.
    #[must_use]
    pub fn subtitle(&self) -> Option<&str> {
        self.subtitle.as_deref()
    }

    /// Returns `true` when the secondary comparison slot is expanded.
    #[must_use]
    pub const fn shows_secondary(&self) -> bool {
        self.show_secondary
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn open_toggle_and_close_preserve_invariants() {
        let mut pop = PopoverState::closed();
        assert!(!pop.is_open());
        pop.toggle_secondary();
        assert!(!pop.shows_secondary());

        pop.open("Cited Passage", Some("rev a1b2c3".to_owned()));
        assert!(pop.is_open());
        assert_eq!(pop.title(), "Cited Passage");
        assert_eq!(pop.subtitle(), Some("rev a1b2c3"));
        pop.toggle_secondary();
        assert!(pop.shows_secondary());

        pop.close();
        assert!(!pop.is_open());
        assert!(!pop.shows_secondary());
    }
}
