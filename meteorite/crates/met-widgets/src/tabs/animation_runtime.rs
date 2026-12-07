//! Browser-owned mounted-tabs animation runtime.

use ratcore::animation_parity::AnimationMotionPreference;
use ratcore::animation_parity::AnimationReducedMotionPolicy;
use ratcore::animation_parity::AnimationRuntimeResult;
use ratcore::animation_parity::AnimationRuntimeSlot;
use ratcore::animation_parity::AnimationSurfaceGeneration;
use ratcore::animation_parity::AnimationTime;
use ratcore::animation_parity::NormalizedAnimationProgress;
use ratcore::animation_parity::shared_animation_state_hash;
use ratcore::headless_components::TabsTransition;
use ratcore::headless_components::TabsTransitionEvent;

/// Stable browser adapter diagnostic.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BrowserAnimationDiagnostic {
    /// CSS variables/classes are unavailable for this target.
    MissingCapability,
    /// Shared output did not contain a supported semantic sample.
    UnsupportedSample,
}

/// Renderer-owned CSS projection for one mounted target.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BrowserAnimationFrame {
    /// Stable DOM lookup identity. Ratcore does not perform the lookup.
    pub target_id: String,
    /// Renderer-owned class applied by the Dioxus component.
    pub class_name: String,
    /// Renderer-owned CSS custom-property value.
    pub progress_variable: String,
    /// Shared progress retained for deterministic mounted tests.
    pub progress: NormalizedAnimationProgress,
    /// Optional closed fallback classification.
    pub diagnostic: Option<BrowserAnimationDiagnostic>,
    /// Hash computed before CSS projection.
    pub shared_state_hash: u64,
}

/// One mounted browser surface's animation slot and CSS capability.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MeteoriteTabsAnimationRuntime {
    slot: AnimationRuntimeSlot,
    css_highlight: bool,
}

impl MeteoriteTabsAnimationRuntime {
    /// Creates a runtime without storing DOM nodes, callbacks, or tasks.
    #[must_use]
    pub const fn new(generation: AnimationSurfaceGeneration, css_highlight: bool) -> Self {
        Self {
            slot: AnimationRuntimeSlot::new(generation),
            css_highlight,
        }
    }

    /// Sets the shared policy used when the shell reports reduced motion.
    pub fn set_reduced_motion_policy(&mut self, policy: AnimationReducedMotionPolicy) {
        self.slot.set_reduced_motion_policy(policy);
    }

    /// Observes an already-applied transition. Proposals and rejections are ignored.
    #[must_use]
    pub fn observe_transition(
        &mut self,
        transition: &TabsTransition,
        generation: AnimationSurfaceGeneration,
        time: AnimationTime,
        motion: AnimationMotionPreference,
    ) -> (AnimationRuntimeResult, Option<BrowserAnimationFrame>) {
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
    ) -> (AnimationRuntimeResult, Option<BrowserAnimationFrame>) {
        let result = self.slot.start_after_commit(target, generation, time, motion);
        let frame = self.project(&result);
        (result, frame)
    }

    /// Advances from browser/framework logical time. DOM events never complete the player.
    #[must_use]
    pub fn tick(
        &mut self,
        generation: AnimationSurfaceGeneration,
        time: AnimationTime,
    ) -> (AnimationRuntimeResult, Option<BrowserAnimationFrame>) {
        let result = self.slot.tick(generation, time);
        let frame = self.project(&result);
        (result, frame)
    }

    /// Cancels player and pending-frame semantics during unmount or target removal.
    #[must_use]
    pub fn cleanup(&mut self, time: AnimationTime) -> AnimationRuntimeResult {
        self.slot.cleanup(time)
    }

    fn project(&self, result: &AnimationRuntimeResult) -> Option<BrowserAnimationFrame> {
        let outcome = result.outcome.as_ref()?;
        let hash = shared_animation_state_hash(outcome);
        let sample = outcome.samples.first()?;
        let supported = sample.effect_family == "highlight" && self.css_highlight;
        let progress = if supported {
            sample.progress
        } else {
            NormalizedAnimationProgress::FULL
        };
        Some(BrowserAnimationFrame {
            target_id: sample.target_id.as_str().to_owned(),
            class_name: if supported {
                "met-tab-animation-highlight"
            } else {
                "met-tab-animation-snap"
            }
            .to_owned(),
            progress_variable: format!("{}", progress.get()),
            progress,
            diagnostic: (!supported).then_some(if sample.effect_family == "highlight" {
                BrowserAnimationDiagnostic::MissingCapability
            } else {
                BrowserAnimationDiagnostic::UnsupportedSample
            }),
            shared_state_hash: hash,
        })
    }
}

#[cfg(test)]
mod tests {
    use ratcore::animation_parity::AnimationRuntimeStatus;

    use super::*;

    #[test]
    fn browser_frames_follow_shared_completion_not_dom_events() {
        let generation = AnimationSurfaceGeneration::new(4);
        let mut runtime = MeteoriteTabsAnimationRuntime::new(generation, true);
        let (started, start_frame) = runtime.start_target(
            Some("tab.history"),
            generation,
            AnimationTime::from_millis(0),
            AnimationMotionPreference::FullMotion,
        );
        assert_eq!(started.status, AnimationRuntimeStatus::Started);
        assert_eq!(start_frame.expect("start frame").progress.get(), 0);
        let (completed, frame) = runtime.tick(generation, AnimationTime::from_millis(160));
        assert_eq!(
            completed.outcome.as_ref().expect("completion").player.phase,
            ratcore::animation_parity::AnimationPlayerPhase::Completed
        );
        assert_eq!(frame.expect("completion frame").progress, NormalizedAnimationProgress::FULL);
    }

    #[test]
    fn reduced_motion_and_unmount_fail_closed() {
        let generation = AnimationSurfaceGeneration::new(2);
        let mut runtime = MeteoriteTabsAnimationRuntime::new(generation, false);
        let (_, frame) = runtime.start_target(
            Some("tab.one"),
            generation,
            AnimationTime::from_millis(10),
            AnimationMotionPreference::FullMotion,
        );
        assert_eq!(frame.expect("fallback").diagnostic, Some(BrowserAnimationDiagnostic::MissingCapability));
        let _ = runtime.cleanup(AnimationTime::from_millis(11));
        let (late, frame) = runtime.tick(generation, AnimationTime::from_millis(12));
        assert_eq!(late.status, AnimationRuntimeStatus::TargetRemoved);
        assert!(frame.is_none());
    }
}
