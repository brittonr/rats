//! Back-stack projection over the focus graph's modal frames.
//!
//! Open surfaces are already ordered by [`crate::focus::FocusGraph`] as
//! [`ModalFrame`] entries, bottom first. This module reads that order and
//! answers what one Back input closes. It stores no frames, no copies, and no
//! parallel stack: the caller commits the intent and then leaves the matching
//! modal frame or closes the root surface.

use crate::focus::{FocusScopeId, ModalFrame};

/// Typed intent produced by one Back input.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BackIntent {
    /// Close the named modal surface, which is the current top frame.
    CloseSurface {
        /// Scope that must be left when the caller commits this intent.
        scope: FocusScopeId,
    },
    /// No modal frame remains; close the root surface, such as the reader.
    CloseRoot,
}

impl BackIntent {
    /// Returns the modal scope this intent closes, if any.
    #[must_use]
    pub fn scope(&self) -> Option<&FocusScopeId> {
        match self {
            Self::CloseSurface { scope } => Some(scope),
            Self::CloseRoot => None,
        }
    }

    /// Returns true when the intent closes the root surface.
    #[must_use]
    pub const fn is_root(&self) -> bool {
        matches!(self, Self::CloseRoot)
    }
}

/// Returns the intent for the next Back input over `frames`.
///
/// The projection reads the existing frame order; the top frame is the last
/// entry. With no open modal surface, Back closes the root surface.
#[must_use]
pub fn next_back(frames: &[ModalFrame]) -> BackIntent {
    frames
        .last()
        .map_or(BackIntent::CloseRoot, |frame| BackIntent::CloseSurface {
            scope: frame.scope.clone(),
        })
}

/// Stale or mismatched Back commit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BackStackError {
    /// A root intent arrived while a modal surface is still open.
    RootIntentWithOpenSurface,
    /// A surface intent named a scope that is not the current top frame.
    SurfaceIntentMismatch,
    /// A surface intent arrived with no open modal surface.
    NoOpenSurface,
}

impl BackStackError {
    /// Stable diagnostic code.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::RootIntentWithOpenSurface => "root-intent-with-open-surface",
            Self::SurfaceIntentMismatch => "surface-intent-mismatch",
            Self::NoOpenSurface => "no-open-surface",
        }
    }
}

/// Verifies one caller-committed intent against the current frames and returns
/// the remaining frame order.
///
/// This is a read-only check: the caller owns the focus graph and performs the
/// matching `leave_modal` or root close. A stale intent is rejected rather than
/// closing a different surface.
///
/// # Errors
///
/// Returns [`BackStackError`] when the intent no longer matches the top frame.
pub fn committed<'a>(
    frames: &'a [ModalFrame],
    intent: &BackIntent,
) -> Result<&'a [ModalFrame], BackStackError> {
    match intent {
        BackIntent::CloseRoot => {
            if frames.is_empty() {
                Ok(frames)
            } else {
                Err(BackStackError::RootIntentWithOpenSurface)
            }
        }
        BackIntent::CloseSurface { scope } => {
            let Some((top, remaining)) = frames.split_last() else {
                return Err(BackStackError::NoOpenSurface);
            };
            if &top.scope == scope {
                Ok(remaining)
            } else {
                Err(BackStackError::SurfaceIntentMismatch)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::focus::FocusScopeId;

    fn frame(scope: &str) -> ModalFrame {
        ModalFrame {
            scope: FocusScopeId::new(scope),
            saved_focus: None,
        }
    }

    #[test]
    fn back_closes_display_then_contents_then_the_root() {
        let mut frames = vec![frame("contents"), frame("display")];
        let first = next_back(&frames);
        assert_eq!(first.scope().map(FocusScopeId::as_str), Some("display"));
        frames = committed(&frames, &first)
            .expect("display is current")
            .to_vec();
        let second = next_back(&frames);
        assert_eq!(second.scope().map(FocusScopeId::as_str), Some("contents"));
        frames = committed(&frames, &second)
            .expect("contents is current")
            .to_vec();
        let third = next_back(&frames);
        assert!(third.is_root());
        assert_eq!(committed(&frames, &third), Ok(&[][..]));
    }

    #[test]
    fn a_stale_surface_intent_does_not_close_the_wrong_surface() {
        let frames = vec![frame("contents"), frame("display")];
        let stale = BackIntent::CloseSurface {
            scope: FocusScopeId::new("contents"),
        };
        assert_eq!(
            committed(&frames, &stale),
            Err(BackStackError::SurfaceIntentMismatch)
        );
        assert_eq!(committed(&[], &stale), Err(BackStackError::NoOpenSurface));
        assert_eq!(
            committed(&frames, &BackIntent::CloseRoot),
            Err(BackStackError::RootIntentWithOpenSurface)
        );
    }

    #[test]
    fn an_empty_frame_order_reports_the_root_intent() {
        assert_eq!(next_back(&[]), BackIntent::CloseRoot);
        assert_eq!(committed(&[], &BackIntent::CloseRoot), Ok(&[][..]));
    }

    #[test]
    fn projection_does_not_mutate_the_frame_order() {
        let frames = vec![frame("contents"), frame("display")];
        let before = frames.clone();
        let _ = next_back(&frames);
        let _ = committed(&frames, &next_back(&frames)).expect("current intent");
        assert_eq!(frames, before);
    }
}
