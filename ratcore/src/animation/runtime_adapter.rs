//! Renderer-neutral state used by renderer-owned animation runtime adapters.
//!
//! The caller supplies logical time, mounted-surface generations, accepted tab
//! identities, and motion preference. This module never acquires time or host
//! handles and never performs renderer effects.

use super::{
    AnimationClip, AnimationDuration, AnimationId, AnimationMotionPreference, AnimationPlayer,
    AnimationPlayerInput, AnimationPlayerOutcome, AnimationReducedMotionPolicy, AnimationTargetId,
    AnimationTime, reduce_animation_player,
};

/// Generation of one mounted renderer surface.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct AnimationSurfaceGeneration(u64);

impl AnimationSurfaceGeneration {
    /// Creates a generation supplied by the renderer lifecycle owner.
    #[must_use]
    pub const fn new(value: u64) -> Self {
        Self(value)
    }

    /// Returns the caller-owned generation value.
    #[must_use]
    pub const fn get(self) -> u64 {
        self.0
    }
}

/// Stable classification for one runtime-slot operation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AnimationRuntimeStatus {
    /// No accepted selection commit was present.
    Ignored,
    /// A player started after an accepted commit.
    Started,
    /// An active player was cancelled and replaced.
    Replaced,
    /// A logical tick was accepted.
    Advanced,
    /// The supplied generation did not identify this surface.
    StaleGeneration,
    /// The mounted target or shell was removed.
    TargetRemoved,
    /// No active player could accept the operation.
    Inactive,
    /// Cleanup cancelled pending work.
    CleanedUp,
}

/// Result from a clockless runtime slot operation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AnimationRuntimeResult {
    /// Stable operation classification.
    pub status: AnimationRuntimeStatus,
    /// Shared outcome, when Ratcore evaluated a player input.
    pub outcome: Option<AnimationPlayerOutcome>,
}

impl AnimationRuntimeResult {
    fn without_outcome(status: AnimationRuntimeStatus) -> Self {
        Self {
            status,
            outcome: None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum RuntimeSlotState {
    MountedIdle,
    MountedActive(AnimationPlayer),
    Unmounted(Option<AnimationPlayer>),
}

/// Shared clockless player slot owned as a value by one renderer adapter.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AnimationRuntimeSlot {
    generation: AnimationSurfaceGeneration,
    state: RuntimeSlotState,
    reduced_motion: AnimationReducedMotionPolicy,
}

impl AnimationRuntimeSlot {
    /// Creates an empty slot for one mounted surface generation.
    #[must_use]
    pub const fn new(generation: AnimationSurfaceGeneration) -> Self {
        Self {
            generation,
            state: RuntimeSlotState::MountedIdle,
            reduced_motion: AnimationReducedMotionPolicy::FullMotion,
        }
    }

    /// Sets the clip policy used by subsequent accepted commits.
    pub fn set_reduced_motion_policy(&mut self, policy: AnimationReducedMotionPolicy) {
        self.reduced_motion = policy;
    }

    /// Returns this slot's mounted generation.
    #[must_use]
    pub const fn generation(&self) -> AnimationSurfaceGeneration {
        self.generation
    }

    /// Returns the current player without exposing host resources.
    #[must_use]
    pub const fn player(&self) -> Option<&AnimationPlayer> {
        match &self.state {
            RuntimeSlotState::MountedIdle => None,
            RuntimeSlotState::MountedActive(player) => Some(player),
            RuntimeSlotState::Unmounted(player) => player.as_ref(),
        }
    }

    /// Starts presentation only for an accepted selected target.
    ///
    /// `None` represents a proposal, rejection, or unrelated transition and is
    /// ignored. A new accepted commit cancels and replaces the current player.
    #[must_use]
    pub fn start_after_commit(
        &mut self,
        accepted_target: Option<&str>,
        generation: AnimationSurfaceGeneration,
        time: AnimationTime,
        motion: AnimationMotionPreference,
    ) -> AnimationRuntimeResult {
        if generation != self.generation {
            return AnimationRuntimeResult::without_outcome(
                AnimationRuntimeStatus::StaleGeneration,
            );
        }
        let replaced = match &self.state {
            RuntimeSlotState::Unmounted(_) => {
                return AnimationRuntimeResult::without_outcome(
                    AnimationRuntimeStatus::TargetRemoved,
                );
            }
            RuntimeSlotState::MountedIdle => false,
            RuntimeSlotState::MountedActive(_) => true,
        };
        let Some(target) = accepted_target else {
            return AnimationRuntimeResult::without_outcome(AnimationRuntimeStatus::Ignored);
        };
        let Ok(target_id) = AnimationTargetId::try_new(target) else {
            return AnimationRuntimeResult::without_outcome(AnimationRuntimeStatus::Ignored);
        };
        let Ok(animation_id) =
            AnimationId::try_new(format!("tabs.selection.{}.{}", generation.get(), target))
        else {
            return AnimationRuntimeResult::without_outcome(AnimationRuntimeStatus::Ignored);
        };
        let Ok(duration) = AnimationDuration::try_millis(160) else {
            return AnimationRuntimeResult::without_outcome(AnimationRuntimeStatus::Ignored);
        };
        let Ok(clip) = AnimationClip::new(animation_id, target_id, "highlight", duration) else {
            return AnimationRuntimeResult::without_outcome(AnimationRuntimeStatus::Ignored);
        };
        let clip = clip.with_reduced_motion(self.reduced_motion);

        if let RuntimeSlotState::MountedActive(current) = &self.state {
            let _cancelled =
                reduce_animation_player(current, AnimationPlayerInput::Cancel { time });
        }
        let outcome = reduce_animation_player(
            &AnimationPlayer::new(clip),
            AnimationPlayerInput::Start {
                time,
                motion_preference: motion,
            },
        );
        self.state = RuntimeSlotState::MountedActive(outcome.player.clone());
        AnimationRuntimeResult {
            status: if replaced {
                AnimationRuntimeStatus::Replaced
            } else {
                AnimationRuntimeStatus::Started
            },
            outcome: Some(outcome),
        }
    }

    /// Advances from caller-supplied logical time.
    #[must_use]
    pub fn tick(
        &mut self,
        generation: AnimationSurfaceGeneration,
        time: AnimationTime,
    ) -> AnimationRuntimeResult {
        if generation != self.generation {
            return AnimationRuntimeResult::without_outcome(
                AnimationRuntimeStatus::StaleGeneration,
            );
        }
        let player = match &self.state {
            RuntimeSlotState::Unmounted(_) => {
                return AnimationRuntimeResult::without_outcome(
                    AnimationRuntimeStatus::TargetRemoved,
                );
            }
            RuntimeSlotState::MountedIdle => {
                return AnimationRuntimeResult::without_outcome(AnimationRuntimeStatus::Inactive);
            }
            RuntimeSlotState::MountedActive(player) => player,
        };
        let outcome = reduce_animation_player(player, AnimationPlayerInput::Tick { time });
        self.state = RuntimeSlotState::MountedActive(outcome.player.clone());
        AnimationRuntimeResult {
            status: AnimationRuntimeStatus::Advanced,
            outcome: Some(outcome),
        }
    }

    /// Cancels the player and rejects all late work for this target.
    #[must_use]
    pub fn cleanup(&mut self, time: AnimationTime) -> AnimationRuntimeResult {
        let outcome = match &self.state {
            RuntimeSlotState::Unmounted(_) => {
                return AnimationRuntimeResult::without_outcome(
                    AnimationRuntimeStatus::TargetRemoved,
                );
            }
            RuntimeSlotState::MountedIdle => None,
            RuntimeSlotState::MountedActive(player) => Some(reduce_animation_player(
                player,
                AnimationPlayerInput::Cancel { time },
            )),
        };
        let retained_player = outcome.as_ref().map(|value| value.player.clone());
        self.state = RuntimeSlotState::Unmounted(retained_player);
        AnimationRuntimeResult {
            status: AnimationRuntimeStatus::CleanedUp,
            outcome,
        }
    }
}

/// Hashes only renderer-neutral player state and one transition outcome.
///
/// Renderer labels, CSS, terminal cells, host handles, and artifact paths are
/// not accepted by this function and therefore cannot affect this hash.
#[must_use]
pub fn shared_animation_state_hash(outcome: &AnimationPlayerOutcome) -> u64 {
    let mut hasher = Fnv1a64::new();
    hasher.update_fmt(format_args!(
        "{}|{}|{:?}|{}|{}|{:?}|{:?}",
        outcome.player.clip.animation_id.as_str(),
        outcome.player.clip.target_id.as_str(),
        outcome.player.phase,
        outcome.player.accepted_time().as_millis(),
        outcome.player.completed_iterations(),
        outcome.events,
        outcome.schedule_intent,
    ));
    for sample in &outcome.samples {
        hasher.update_fmt(format_args!(
            "|{}|{}|{}|{:?}|{}",
            sample.target_id.as_str(),
            sample.progress.get(),
            sample.iteration,
            sample.direction,
            sample.effect_family,
        ));
    }
    for diagnostic in &outcome.diagnostics {
        hasher.update_fmt(format_args!(
            "|{:?}|{}|{}",
            diagnostic.code, diagnostic.animation_id, diagnostic.subject,
        ));
    }
    hasher.finish()
}

struct Fnv1a64(u64);

impl Fnv1a64 {
    const fn new() -> Self {
        Self(0xcbf2_9ce4_8422_2325)
    }

    fn update_bytes(&mut self, bytes: &[u8]) {
        for &byte in bytes {
            self.0 = (self.0 ^ u64::from(byte)).wrapping_mul(0x0000_0100_0000_01b3);
        }
    }

    fn update_fmt(&mut self, args: std::fmt::Arguments<'_>) {
        let formatted = std::fmt::format(args);
        self.update_bytes(formatted.as_bytes());
    }

    const fn finish(self) -> u64 {
        self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn commit_is_required_and_replacement_is_bounded() {
        let generation = AnimationSurfaceGeneration::new(7);
        let mut slot = AnimationRuntimeSlot::new(generation);
        assert_eq!(
            slot.start_after_commit(
                None,
                generation,
                AnimationTime::from_millis(0),
                AnimationMotionPreference::FullMotion
            )
            .status,
            AnimationRuntimeStatus::Ignored
        );
        let first = slot.start_after_commit(
            Some("tab.one"),
            generation,
            AnimationTime::from_millis(0),
            AnimationMotionPreference::FullMotion,
        );
        let second = slot.start_after_commit(
            Some("tab.two"),
            generation,
            AnimationTime::from_millis(20),
            AnimationMotionPreference::FullMotion,
        );
        assert_eq!(first.status, AnimationRuntimeStatus::Started);
        assert_eq!(second.status, AnimationRuntimeStatus::Replaced);
        assert_eq!(
            slot.player()
                .expect("replacement player")
                .clip
                .target_id
                .as_str(),
            "tab.two"
        );
    }

    #[test]
    fn cleanup_makes_late_ticks_safe() {
        let generation = AnimationSurfaceGeneration::new(1);
        let mut slot = AnimationRuntimeSlot::new(generation);
        let _ = slot.start_after_commit(
            Some("tab.one"),
            generation,
            AnimationTime::from_millis(0),
            AnimationMotionPreference::FullMotion,
        );
        assert_eq!(
            slot.cleanup(AnimationTime::from_millis(5)).status,
            AnimationRuntimeStatus::CleanedUp
        );
        assert_eq!(
            slot.tick(generation, AnimationTime::from_millis(10)).status,
            AnimationRuntimeStatus::TargetRemoved
        );
    }

    #[test]
    fn stale_generation_and_regressing_time_preserve_player() {
        let generation = AnimationSurfaceGeneration::new(5);
        let mut slot = AnimationRuntimeSlot::new(generation);
        let _ = slot.start_after_commit(
            Some("tab.one"),
            generation,
            AnimationTime::from_millis(10),
            AnimationMotionPreference::FullMotion,
        );
        let before = slot.player().expect("active player").clone();
        assert_eq!(
            slot.tick(
                AnimationSurfaceGeneration::new(4),
                AnimationTime::from_millis(20)
            )
            .status,
            AnimationRuntimeStatus::StaleGeneration
        );
        assert_eq!(slot.player(), Some(&before));
        let regressed = slot.tick(generation, AnimationTime::from_millis(9));
        assert_eq!(
            regressed
                .outcome
                .as_ref()
                .expect("diagnostic outcome")
                .diagnostics[0]
                .code,
            super::super::AnimationDiagnosticCode::TimeRegression
        );
        assert_eq!(slot.player(), Some(&before));
    }

    #[test]
    fn hash_is_equal_for_equal_shared_outcomes() {
        let generation = AnimationSurfaceGeneration::new(2);
        let mut left = AnimationRuntimeSlot::new(generation);
        let mut right = AnimationRuntimeSlot::new(generation);
        let left = left
            .start_after_commit(
                Some("tab.one"),
                generation,
                AnimationTime::from_millis(0),
                AnimationMotionPreference::FullMotion,
            )
            .outcome
            .expect("left outcome");
        let right = right
            .start_after_commit(
                Some("tab.one"),
                generation,
                AnimationTime::from_millis(0),
                AnimationMotionPreference::FullMotion,
            )
            .outcome
            .expect("right outcome");
        assert_eq!(
            shared_animation_state_hash(&left),
            shared_animation_state_hash(&right)
        );
        assert!(!left.diagnostics.iter().any(|diagnostic| diagnostic.code
            == super::super::AnimationDiagnosticCode::MissingAdapterSupport));
    }

    #[test]
    fn every_reduced_motion_policy_is_evaluated_by_shared_core() {
        for policy in [
            AnimationReducedMotionPolicy::FullMotion,
            AnimationReducedMotionPolicy::Snap,
            AnimationReducedMotionPolicy::Shorten,
            AnimationReducedMotionPolicy::Simplify,
            AnimationReducedMotionPolicy::Noop,
        ] {
            let generation = AnimationSurfaceGeneration::new(3);
            let mut slot = AnimationRuntimeSlot::new(generation);
            slot.set_reduced_motion_policy(policy);
            let result = slot.start_after_commit(
                Some("tab.motion"),
                generation,
                AnimationTime::from_millis(0),
                AnimationMotionPreference::ReducedMotion,
            );
            let outcome = result.outcome.expect("shared motion outcome");
            if policy == AnimationReducedMotionPolicy::Noop {
                assert_eq!(outcome.diagnostics.len(), 1);
                assert_eq!(
                    outcome.diagnostics[0].code,
                    super::super::AnimationDiagnosticCode::ReducedMotionNoop
                );
            } else {
                assert!(outcome.is_valid());
            }
        }
    }
}
