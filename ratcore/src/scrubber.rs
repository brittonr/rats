//! Shared scrubber drag state.
//!
//! A scrubber reports pointer movement as preview positions without changing
//! the committed value. Only a release commits, exactly once, and only when a
//! drag was open. Cancellation clears the drag and commits nothing. The
//! committed value itself stays with the caller: this model answers what each
//! input means and the caller applies a typed commit intent to every declared
//! target, such as the page and the narration position when they are linked.

/// One pointer input delivered to a scrubber.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ScrubberInput {
    /// The pointer moved to this fraction, starting a drag when none is open.
    Preview(f32),
    /// The pointer was released at this fraction.
    Release(f32),
    /// The gesture was cancelled, lost focus, or a host state replaced it.
    Cancel,
}

/// Typed result of one scrubber input.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ScrubberIntent {
    /// Draw this preview fraction; the committed value does not change.
    Preview {
        /// Fraction between zero and one.
        fraction: f32,
    },
    /// Commit this fraction exactly once to every declared target.
    Commit {
        /// Fraction between zero and one.
        fraction: f32,
    },
}

/// Drag state shared by host scrubbers.
///
/// The model stores no committed value. Callers draw
/// [`Self::display`] with the value they own, so a stale scrubber cannot
/// overwrite the page or audio position.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Scrubber {
    preview: Option<f32>,
    dragging: bool,
}

impl Scrubber {
    /// Creates an idle scrubber.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            preview: None,
            dragging: false,
        }
    }

    /// Returns the open preview fraction, if a drag is active.
    #[must_use]
    pub const fn preview(&self) -> Option<f32> {
        self.preview
    }

    /// Returns whether a drag is open.
    #[must_use]
    pub const fn is_dragging(&self) -> bool {
        self.dragging
    }

    /// Returns the fraction to draw: the preview while dragging, otherwise
    /// the caller-owned committed value.
    #[must_use]
    pub fn display(&self, committed: f32) -> f32 {
        self.preview.unwrap_or(committed)
    }

    /// Applies one pointer input.
    ///
    /// A preview starts or continues a drag. A release commits only when a
    /// drag is open and the fraction is finite; the drag closes either way.
    /// Cancellation always closes the drag and returns [`None`].
    #[must_use]
    pub fn input(&mut self, input: ScrubberInput) -> Option<ScrubberIntent> {
        match input {
            ScrubberInput::Preview(fraction) => {
                let fraction = checked_fraction(fraction)?;
                self.dragging = true;
                self.preview = Some(fraction);
                Some(ScrubberIntent::Preview { fraction })
            }
            ScrubberInput::Release(fraction) => {
                let open = self.dragging;
                self.dragging = false;
                self.preview = None;
                if !open {
                    return None;
                }
                let fraction = checked_fraction(fraction)?;
                Some(ScrubberIntent::Commit { fraction })
            }
            ScrubberInput::Cancel => {
                self.dragging = false;
                self.preview = None;
                None
            }
        }
    }

    /// Closes any open drag without committing.
    pub fn cancel(&mut self) {
        self.dragging = false;
        self.preview = None;
    }
}

fn checked_fraction(fraction: f32) -> Option<f32> {
    fraction.is_finite().then(|| fraction.clamp(0.0, 1.0))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dragging_previews_without_committing_and_release_commits_once() {
        let mut scrubber = Scrubber::new();
        assert_eq!(
            scrubber.input(ScrubberInput::Preview(0.7)),
            Some(ScrubberIntent::Preview { fraction: 0.7 })
        );
        assert_eq!(scrubber.preview(), Some(0.7));
        assert!(scrubber.is_dragging());
        assert_eq!(scrubber.display(0.3), 0.7);
        assert_eq!(
            scrubber.input(ScrubberInput::Preview(0.5)),
            Some(ScrubberIntent::Preview { fraction: 0.5 })
        );
        assert_eq!(scrubber.display(0.3), 0.5);
        assert_eq!(
            scrubber.input(ScrubberInput::Release(0.5)),
            Some(ScrubberIntent::Commit { fraction: 0.5 })
        );
        assert_eq!(scrubber.preview(), None);
        assert_eq!(scrubber.display(0.3), 0.3);
        assert_eq!(scrubber.input(ScrubberInput::Release(0.5)), None);
    }

    #[test]
    fn cancellation_and_non_finite_releases_commit_nothing() {
        let mut scrubber = Scrubber::new();
        let _ = scrubber.input(ScrubberInput::Preview(0.9));
        assert_eq!(scrubber.input(ScrubberInput::Cancel), None);
        assert!(!scrubber.is_dragging());
        assert_eq!(scrubber.preview(), None);
        assert_eq!(scrubber.input(ScrubberInput::Release(0.9)), None);

        let _ = scrubber.input(ScrubberInput::Preview(0.9));
        assert_eq!(scrubber.input(ScrubberInput::Release(f32::NAN)), None);
        assert!(!scrubber.is_dragging());
        assert_eq!(scrubber.input(ScrubberInput::Release(0.9)), None);
    }

    #[test]
    fn previews_are_clamped_and_non_finite_previews_are_ignored() {
        let mut scrubber = Scrubber::new();
        assert_eq!(
            scrubber.input(ScrubberInput::Preview(-0.4)),
            Some(ScrubberIntent::Preview { fraction: 0.0 })
        );
        assert_eq!(
            scrubber.input(ScrubberInput::Preview(1.4)),
            Some(ScrubberIntent::Preview { fraction: 1.0 })
        );
        assert_eq!(scrubber.input(ScrubberInput::Preview(f32::INFINITY)), None);
        assert_eq!(scrubber.preview(), Some(1.0));
    }
}
