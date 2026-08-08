//! Terminal-owned mounted-tabs animation runtime.

use std::ops::Range;

use ratcore::animation_parity::{
    AnimationMotionPreference, AnimationReducedMotionPolicy, AnimationRuntimeResult,
    AnimationRuntimeSlot, AnimationSurfaceGeneration, AnimationTime, NormalizedAnimationProgress,
    shared_animation_state_hash,
};
use ratcore::headless_components::{TabsTransition, TabsTransitionEvent};

/// Terminal visual mechanism selected by this adapter.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TerminalAnimationEffect {
    /// Region-bounded highlight supplied to the terminal effect layer.
    TachyonFxHighlight,
    /// Immediate renderer-owned fallback.
    Snap,
}

/// Stable terminal adapter diagnostic.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TerminalAnimationDiagnostic {
    /// The requested semantic effect has no available terminal capability.
    MissingCapability,
    /// Shared output did not contain a supported sample.
    UnsupportedSample,
}

/// Renderer projection for one terminal frame.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TerminalAnimationFrame {
    /// Stable target identity used for renderer lookup.
    pub target_id: String,
    /// Renderer-neutral progress copied from the shared sample.
    pub progress: NormalizedAnimationProgress,
    /// Terminal-owned mechanism.
    pub effect: TerminalAnimationEffect,
    /// Optional closed fallback classification.
    pub diagnostic: Option<TerminalAnimationDiagnostic>,
    /// Hash computed before terminal projection.
    pub shared_state_hash: u64,
}

/// One mounted terminal surface's animation slot and capabilities.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SubwayTabsAnimationRuntime {
    slot: AnimationRuntimeSlot,
    tachyonfx_highlight: bool,
}

impl SubwayTabsAnimationRuntime {
    /// Creates a runtime without acquiring a clock or terminal handle.
    #[must_use]
    pub const fn new(generation: AnimationSurfaceGeneration, tachyonfx_highlight: bool) -> Self {
        Self {
            slot: AnimationRuntimeSlot::new(generation),
            tachyonfx_highlight,
        }
    }

    /// Sets the shared policy used when the shell reports reduced motion.
    pub fn set_reduced_motion_policy(&mut self, policy: AnimationReducedMotionPolicy) {
        self.slot.set_reduced_motion_policy(policy);
    }

    /// Observes one already-applied tabs transition. Only an accepted commit starts animation.
    #[must_use]
    pub fn observe_transition(
        &mut self,
        transition: &TabsTransition,
        generation: AnimationSurfaceGeneration,
        time: AnimationTime,
        motion: AnimationMotionPreference,
    ) -> (AnimationRuntimeResult, Option<TerminalAnimationFrame>) {
        let target = transition.events.iter().find_map(|event| match event {
            TabsTransitionEvent::SelectionCommitted(id) => Some(id.as_str()),
            _ => None,
        });
        self.start_target(target, generation, time, motion)
    }

    /// Adapter seam for a caller that already extracted an accepted target.
    #[must_use]
    pub fn start_target(
        &mut self,
        target: Option<&str>,
        generation: AnimationSurfaceGeneration,
        time: AnimationTime,
        motion: AnimationMotionPreference,
    ) -> (AnimationRuntimeResult, Option<TerminalAnimationFrame>) {
        let result = self
            .slot
            .start_after_commit(target, generation, time, motion);
        let frame = self.project(&result);
        (result, frame)
    }

    /// Advances from terminal-event-loop logical time.
    #[must_use]
    pub fn tick(
        &mut self,
        generation: AnimationSurfaceGeneration,
        time: AnimationTime,
    ) -> (AnimationRuntimeResult, Option<TerminalAnimationFrame>) {
        let result = self.slot.tick(generation, time);
        let frame = self.project(&result);
        (result, frame)
    }

    /// Cancels player work during target removal or terminal teardown.
    #[must_use]
    pub fn cleanup(&mut self, time: AnimationTime) -> AnimationRuntimeResult {
        self.slot.cleanup(time)
    }

    fn project(&self, result: &AnimationRuntimeResult) -> Option<TerminalAnimationFrame> {
        let outcome = result.outcome.as_ref()?;
        let hash = shared_animation_state_hash(outcome);
        let sample = outcome.samples.first()?;
        let supported = sample.effect_family == "highlight" && self.tachyonfx_highlight;
        Some(TerminalAnimationFrame {
            target_id: sample.target_id.as_str().to_owned(),
            progress: if supported {
                sample.progress
            } else {
                NormalizedAnimationProgress::FULL
            },
            effect: if supported {
                TerminalAnimationEffect::TachyonFxHighlight
            } else {
                TerminalAnimationEffect::Snap
            },
            diagnostic: (!supported).then_some(if sample.effect_family == "highlight" {
                TerminalAnimationDiagnostic::MissingCapability
            } else {
                TerminalAnimationDiagnostic::UnsupportedSample
            }),
            shared_state_hash: hash,
        })
    }
}

/// Applies a frame only to a supplied tab-region range.
///
/// This small buffer seam is also used by mounted PTY tests to prove that
/// adjacent cells are not changed by animation projection.
pub fn apply_terminal_animation_region(
    cells: &mut [u8],
    region: Range<usize>,
    frame: &TerminalAnimationFrame,
) {
    let end = region.end.min(cells.len());
    let start = region.start.min(end);
    let value = u8::try_from(frame.progress.get() / 100).unwrap_or(100);
    cells[start..end].fill(value);
}

#[cfg(test)]
mod tests {
    use super::*;
    use ratcore::animation_parity::AnimationRuntimeStatus;

    #[test]
    fn accepted_target_ticks_and_only_mutates_supplied_region() {
        let generation = AnimationSurfaceGeneration::new(4);
        let mut runtime = SubwayTabsAnimationRuntime::new(generation, true);
        let (started, _) = runtime.start_target(
            Some("tab.history"),
            generation,
            AnimationTime::from_millis(0),
            AnimationMotionPreference::FullMotion,
        );
        assert_eq!(started.status, AnimationRuntimeStatus::Started);
        let (_, frame) = runtime.tick(generation, AnimationTime::from_millis(80));
        let frame = frame.expect("midpoint frame");
        let mut cells = [9_u8; 8];
        apply_terminal_animation_region(&mut cells, 2..6, &frame);
        assert_eq!(&cells[..2], &[9, 9]);
        assert_eq!(&cells[6..], &[9, 9]);
        assert_ne!(&cells[2..6], &[9, 9, 9, 9]);
    }

    #[test]
    fn capability_fallback_and_cleanup_are_closed() {
        let generation = AnimationSurfaceGeneration::new(9);
        let mut runtime = SubwayTabsAnimationRuntime::new(generation, false);
        let (_, frame) = runtime.start_target(
            Some("tab.history"),
            generation,
            AnimationTime::from_millis(0),
            AnimationMotionPreference::FullMotion,
        );
        assert_eq!(
            frame.expect("fallback frame").diagnostic,
            Some(TerminalAnimationDiagnostic::MissingCapability)
        );
        let _ = runtime.cleanup(AnimationTime::from_millis(1));
        let (late, frame) = runtime.tick(generation, AnimationTime::from_millis(2));
        assert_eq!(late.status, AnimationRuntimeStatus::TargetRemoved);
        assert!(frame.is_none());
    }
}
