//! Default-off "on twos" motion treatment.
//!
//! The treatment holds ornamental overlay and disclosure motion on an explicit
//! 12-pose-per-second clock while pointer-driven positions (menu highlights,
//! slider thumbs, drag offsets) keep updating every frame. It is opt-in: the
//! default resolution is host styling, and the reduced-motion preference jumps
//! straight to the settled end state. Nothing here owns clocks, styles or
//! effects; callers advance elapsed time and apply the returned poses.

/// Declared pose clock frequency for the treatment.
pub const POSE_CLOCK_FPS: u32 = 12;
/// Exact duration of twelve poses, in milliseconds.
pub const ONE_SECOND_MS: u32 = 1_000;
/// Largest pose count this module builds for one direction.
pub const MAX_POSES_PER_DIRECTION: u32 = 16;

/// Duration of `poses` clock slots at [`POSE_CLOCK_FPS`].
///
/// Integer division matches the pose index calculation, so sampling every
/// millisecond never yields an index beyond the declared pose count.
#[must_use]
pub const fn pose_duration_ms(poses: u32) -> u32 {
    poses * ONE_SECOND_MS / POSE_CLOCK_FPS
}

/// First millisecond held by pose `index`.
///
/// The ceiling keeps `pose_started_ms(index) * POSE_CLOCK_FPS / 1_000 == index`
/// so sampling at every declared pose start always observes that pose.
#[must_use]
pub const fn pose_started_ms(index: u32) -> u32 {
    (index * ONE_SECOND_MS + POSE_CLOCK_FPS - 1) / POSE_CLOCK_FPS
}

/// One supported component with an on-twos story.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum MotionComponent {
    /// Dialog overlay and its dithered backdrop.
    Dialog,
    /// Popover anchored to its trigger.
    Popover,
    /// Menu that unrolls before its items whip in.
    Menu,
    /// Tooltip anchored to a small control.
    Tooltip,
    /// Switch and checkbox thumb travel.
    Switch,
    /// Tabs with one keyframe per drawing.
    Tabs,
    /// Accordion panel overshoot.
    Accordion,
    /// Slider with a per-frame thumb and stepped grab/bubble.
    Slider,
    /// Toast entering and leaving with exaggerated poses.
    Toast,
}

impl MotionComponent {
    /// Stable story label.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Dialog => "dialog",
            Self::Popover => "popover",
            Self::Menu => "menu",
            Self::Tooltip => "tooltip",
            Self::Switch => "switch",
            Self::Tabs => "tabs",
            Self::Accordion => "accordion",
            Self::Slider => "slider",
            Self::Toast => "toast",
        }
    }

    /// Whether the component's positions must track the pointer every frame.
    #[must_use]
    pub const fn tracks_pointer_every_frame(self) -> bool {
        matches!(self, Self::Menu | Self::Slider)
    }

    /// Whether entry and exit must avoid opacity fades.
    #[must_use]
    pub const fn forbids_opacity_fades(self) -> bool {
        matches!(
            self,
            Self::Dialog | Self::Popover | Self::Menu | Self::Tooltip | Self::Toast
        )
    }

    /// Declared motion budget from the reference recording.
    #[must_use]
    pub const fn budget(self) -> PoseBudget {
        match self {
            Self::Dialog => PoseBudget::new(self, 5, 3),
            Self::Popover => PoseBudget::new(self, 4, 2),
            Self::Menu => PoseBudget::new(self, 4, 2).with_item_poses(1),
            Self::Tooltip => PoseBudget::new(self, 4, 2),
            Self::Switch => PoseBudget::new(self, 3, 2),
            Self::Tabs => PoseBudget::new(self, 1, 1),
            Self::Accordion => PoseBudget::new(self, 3, 2),
            Self::Slider => PoseBudget::new(self, 2, 1),
            Self::Toast => PoseBudget::new(self, 4, 2),
        }
    }
}

/// Declared pose counts for one component.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PoseBudget {
    /// Component this budget describes.
    pub component: MotionComponent,
    /// Drawings held while entering.
    pub enter_poses: u32,
    /// Drawings held while exiting.
    pub exit_poses: u32,
    /// Additional drawings applied per menu/list item.
    pub item_poses: u32,
}

impl PoseBudget {
    /// Builds a budget for `component`.
    #[must_use]
    pub const fn new(component: MotionComponent, enter_poses: u32, exit_poses: u32) -> Self {
        Self {
            component,
            enter_poses,
            exit_poses,
            item_poses: 0,
        }
    }

    /// Adds a per-item stagger drawing count.
    #[must_use]
    pub const fn with_item_poses(mut self, item_poses: u32) -> Self {
        self.item_poses = item_poses;
        self
    }

    /// Duration of the entry hold.
    #[must_use]
    pub const fn enter_duration_ms(self) -> u32 {
        pose_duration_ms(self.enter_poses)
    }

    /// Duration of the exit hold.
    #[must_use]
    pub const fn exit_duration_ms(self) -> u32 {
        pose_duration_ms(self.exit_poses)
    }

    /// Total declared ornamental duration.
    #[must_use]
    pub const fn total_duration_ms(self) -> u32 {
        self.enter_duration_ms() + self.exit_duration_ms()
    }
}

/// Caller-resolved treatment for one mount.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MotionTreatment {
    /// Host styling decides; no on-twos pose is applied.
    HostDefault,
    /// The declared 12-pose-per-second treatment is active.
    OnTwos,
    /// Reduced motion: jump to the settled end state without posing.
    Instant,
}

impl MotionTreatment {
    /// Stable label for evidence and story copy.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::HostDefault => "host-default",
            Self::OnTwos => "on-twos",
            Self::Instant => "instant",
        }
    }

    /// Whether the pose clock runs for this treatment.
    #[must_use]
    pub const fn runs_pose_clock(self) -> bool {
        matches!(self, Self::OnTwos)
    }
}

/// Resolves the opt-in flag against the platform reduced-motion preference.
///
/// Reduced motion always wins: an explicitly requested treatment still jumps
/// to its end state and never runs the pose clock.
#[must_use]
pub const fn resolve_treatment(requested: bool, reduced_motion: bool) -> MotionTreatment {
    if reduced_motion {
        MotionTreatment::Instant
    } else if requested {
        MotionTreatment::OnTwos
    } else {
        MotionTreatment::HostDefault
    }
}

/// Direction of one animated transition.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MotionDirection {
    /// Mounting or opening.
    Enter,
    /// Unmounting or closing.
    Exit,
}

/// One exaggerated held pose.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Pose {
    /// Scale in thousandths (`1_000` is unscaled).
    pub scale_permille: u16,
    /// Horizontal offset in pixels.
    pub translate_x_px: i16,
    /// Vertical offset in pixels.
    pub translate_y_px: i16,
}

impl Pose {
    /// The settled, fully composed pose.
    pub const SETTLED: Self = Self {
        scale_permille: 1_000,
        translate_x_px: 0,
        translate_y_px: 0,
    };
}

impl Default for Pose {
    fn default() -> Self {
        Self::SETTLED
    }
}

/// A sampled pose and the clock slot it occupies.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PoseSample {
    /// Zero-based pose index.
    pub index: u32,
    /// Exaggerated transform for this drawing.
    pub pose: Pose,
    /// First millisecond this drawing is held.
    pub started_ms: u32,
    /// How long this drawing is held at [`POSE_CLOCK_FPS`].
    pub hold_ms: u32,
}

/// Bounded deterministic pose track.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PoseTrack {
    poses: Vec<Pose>,
}

impl PoseTrack {
    /// Builds an empty track (host default).
    #[must_use]
    pub fn empty() -> Self {
        Self { poses: Vec::new() }
    }

    /// Builds the declared track for one budget, direction and treatment.
    #[must_use]
    pub fn for_budget(
        budget: PoseBudget,
        direction: MotionDirection,
        treatment: MotionTreatment,
    ) -> Self {
        match treatment {
            MotionTreatment::HostDefault => Self::empty(),
            MotionTreatment::Instant => Self {
                poses: vec![Pose::SETTLED],
            },
            MotionTreatment::OnTwos => {
                let count = match direction {
                    MotionDirection::Enter => budget.enter_poses,
                    MotionDirection::Exit => budget.exit_poses,
                };
                Self {
                    poses: build_poses(direction, count),
                }
            }
        }
    }

    /// Number of held drawings.
    #[must_use]
    pub fn len(&self) -> usize {
        self.poses.len()
    }

    /// Whether the track holds no drawings.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.poses.is_empty()
    }

    /// Declared duration in milliseconds.
    #[must_use]
    pub fn duration_ms(&self) -> u32 {
        u32::try_from(self.poses.len()).map_or(0, pose_duration_ms)
    }

    /// Samples the drawing held at `elapsed_ms`.
    ///
    /// Returns `None` before any drawing or once the track has finished.
    #[must_use]
    pub fn sample(&self, elapsed_ms: u32) -> Option<PoseSample> {
        let count = u32::try_from(self.poses.len()).ok()?;
        if count == 0 || elapsed_ms >= pose_duration_ms(count) {
            return None;
        }
        let index = elapsed_ms * POSE_CLOCK_FPS / ONE_SECOND_MS;
        let pose = self.poses.get(usize::try_from(index).ok()?)?;
        let started_ms = pose_started_ms(index);
        let next_started_ms = if index + 1 == count {
            pose_duration_ms(count)
        } else {
            pose_started_ms(index + 1)
        };
        Some(PoseSample {
            index,
            pose: *pose,
            started_ms,
            hold_ms: next_started_ms - started_ms,
        })
    }
}

fn build_poses(direction: MotionDirection, count: u32) -> Vec<Pose> {
    let count = count.min(MAX_POSES_PER_DIRECTION);
    match count {
        0 => Vec::new(),
        1 => vec![Pose::SETTLED],
        _ => (0..count)
            .map(|index| pose_for(direction, index, count))
            .collect(),
    }
}

fn pose_for(direction: MotionDirection, index: u32, count: u32) -> Pose {
    let last = count - 1;
    let penultimate = count.saturating_sub(2);
    match direction {
        MotionDirection::Enter => {
            if index == 0 {
                Pose {
                    scale_permille: 680,
                    translate_x_px: 0,
                    translate_y_px: 18,
                }
            } else if index == 1 {
                Pose {
                    scale_permille: 1_160,
                    translate_x_px: 0,
                    translate_y_px: -8,
                }
            } else if index == last {
                Pose::SETTLED
            } else if index == penultimate {
                Pose {
                    scale_permille: 940,
                    translate_x_px: 0,
                    translate_y_px: 3,
                }
            } else {
                Pose {
                    scale_permille: 1_050,
                    translate_x_px: 0,
                    translate_y_px: -3,
                }
            }
        }
        MotionDirection::Exit => {
            if index == last {
                Pose {
                    scale_permille: 620,
                    translate_x_px: 0,
                    translate_y_px: 22,
                }
            } else if index == 0 {
                Pose::SETTLED
            } else if index == 1 {
                Pose {
                    scale_permille: 1_080,
                    translate_x_px: 0,
                    translate_y_px: -5,
                }
            } else {
                Pose {
                    scale_permille: 860,
                    translate_x_px: 0,
                    translate_y_px: 9,
                }
            }
        }
    }
}

/// Resolved motion plan for one component mount.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MotionPlan {
    /// Component being animated.
    pub component: MotionComponent,
    /// Resolved treatment.
    pub treatment: MotionTreatment,
    /// Declared budget, retained even when the treatment is off.
    pub budget: PoseBudget,
    /// Entry track (empty unless the treatment is active or instant).
    pub enter: PoseTrack,
    /// Exit track (empty unless the treatment is active or instant).
    pub exit: PoseTrack,
}

impl MotionPlan {
    /// Resolves one mount from the opt-in flag and reduced-motion preference.
    #[must_use]
    pub fn resolve(component: MotionComponent, requested: bool, reduced_motion: bool) -> Self {
        let treatment = resolve_treatment(requested, reduced_motion);
        let budget = component.budget();
        Self {
            component,
            treatment,
            budget,
            enter: PoseTrack::for_budget(budget, MotionDirection::Enter, treatment),
            exit: PoseTrack::for_budget(budget, MotionDirection::Exit, treatment),
        }
    }

    /// Whether pointer-driven positions track every frame under this plan.
    #[must_use]
    pub const fn pointer_tracks_every_frame(&self) -> bool {
        self.component.tracks_pointer_every_frame()
    }

    /// Per-item stagger for menus; zero for other components.
    #[must_use]
    pub const fn item_stagger_ms(&self) -> u32 {
        self.budget.item_poses * ONE_SECOND_MS / POSE_CLOCK_FPS
    }

    /// Samples the active direction.
    #[must_use]
    pub fn sample(&self, direction: MotionDirection, elapsed_ms: u32) -> Option<PoseSample> {
        match direction {
            MotionDirection::Enter => self.enter.sample(elapsed_ms),
            MotionDirection::Exit => self.exit.sample(elapsed_ms),
        }
    }

    /// The settled end state for reduced motion or a completed transition.
    #[must_use]
    pub const fn settled_pose(&self) -> Pose {
        Pose::SETTLED
    }

    /// Evidence row for stories and receipts.
    #[must_use]
    pub const fn evidence(&self) -> MotionEvidence {
        MotionEvidence {
            component: self.component,
            treatment: self.treatment,
            pose_clock_fps: POSE_CLOCK_FPS,
            enter_poses: self.budget.enter_poses,
            exit_poses: self.budget.exit_poses,
            item_poses: self.budget.item_poses,
            enter_duration_ms: self.budget.enter_duration_ms(),
            exit_duration_ms: self.budget.exit_duration_ms(),
            pointer_tracks_every_frame: self.component.tracks_pointer_every_frame(),
            opacity_fades_forbidden: self.component.forbids_opacity_fades(),
        }
    }
}

/// Deterministic evidence for one component's declared treatment.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MotionEvidence {
    /// Component this evidence belongs to.
    pub component: MotionComponent,
    /// Resolved treatment.
    pub treatment: MotionTreatment,
    /// Declared clock frequency.
    pub pose_clock_fps: u32,
    /// Entry drawings.
    pub enter_poses: u32,
    /// Exit drawings.
    pub exit_poses: u32,
    /// Per-item drawings.
    pub item_poses: u32,
    /// Entry duration.
    pub enter_duration_ms: u32,
    /// Exit duration.
    pub exit_duration_ms: u32,
    /// Whether pointer-driven positions stay smooth.
    pub pointer_tracks_every_frame: bool,
    /// Whether entry/exit must avoid opacity fades.
    pub opacity_fades_forbidden: bool,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn twelve_poses_take_exactly_one_second() {
        assert_eq!(pose_duration_ms(0), 0);
        assert_eq!(pose_duration_ms(1), 83);
        assert_eq!(pose_duration_ms(12), ONE_SECOND_MS);
        assert_eq!(pose_duration_ms(24), 2 * ONE_SECOND_MS);
    }

    #[test]
    fn the_default_resolution_is_not_on_twos() {
        assert_eq!(
            resolve_treatment(false, false),
            MotionTreatment::HostDefault
        );
        let plan = MotionPlan::resolve(MotionComponent::Dialog, false, false);
        assert_eq!(plan.treatment, MotionTreatment::HostDefault);
        assert!(plan.enter.is_empty());
        assert!(plan.exit.is_empty());
        assert!(!plan.treatment.runs_pose_clock());
    }

    #[test]
    fn reduced_motion_overrides_an_explicit_request() {
        assert_eq!(resolve_treatment(true, true), MotionTreatment::Instant);
        let plan = MotionPlan::resolve(MotionComponent::Dialog, true, true);
        assert_eq!(plan.treatment, MotionTreatment::Instant);
        assert_eq!(
            plan.enter.sample(0).map(|sample| sample.pose),
            Some(Pose::SETTLED)
        );
        assert_eq!(
            plan.exit.sample(0).map(|sample| sample.pose),
            Some(Pose::SETTLED)
        );
    }

    #[test]
    fn a_five_pose_entry_holds_drawings_at_twelve_per_second() {
        let plan = MotionPlan::resolve(MotionComponent::Dialog, true, false);
        let samples = (0_u32..plan.budget.enter_poses)
            .filter_map(|index| plan.sample(MotionDirection::Enter, pose_started_ms(index)))
            .collect::<Vec<_>>();

        assert_eq!(samples.len(), 5);
        assert_eq!(
            samples
                .iter()
                .map(|sample| sample.index)
                .collect::<Vec<_>>(),
            vec![0, 1, 2, 3, 4]
        );
        assert_eq!(
            samples.last().map(|sample| sample.pose),
            Some(Pose::SETTLED)
        );
        assert_eq!(plan.budget.enter_duration_ms(), 416);
        assert!(plan.sample(MotionDirection::Enter, 416).is_none());
    }

    #[test]
    fn exaggerated_poses_overshoot_before_settling() {
        let plan = MotionPlan::resolve(MotionComponent::Popover, true, false);
        let first = plan.sample(MotionDirection::Enter, 0).expect("first pose");
        let second = plan
            .sample(MotionDirection::Enter, 84)
            .expect("second pose");
        let last = plan
            .sample(MotionDirection::Enter, 332)
            .expect("last pose of a four-pose entry");

        assert!(first.pose.scale_permille < 1_000);
        assert!(second.pose.scale_permille > 1_000);
        assert_eq!(last.pose, Pose::SETTLED);
        assert_ne!(first.pose, second.pose);
    }

    #[test]
    fn menu_and_slider_keep_pointer_positions_smooth() {
        for component in [MotionComponent::Menu, MotionComponent::Slider] {
            let plan = MotionPlan::resolve(component, true, false);
            assert!(plan.pointer_tracks_every_frame(), "{component:?}");
        }
        let dialog = MotionPlan::resolve(MotionComponent::Dialog, true, false);
        assert!(!dialog.pointer_tracks_every_frame());
    }

    #[test]
    fn every_required_story_declares_its_budget() {
        let required = [
            MotionComponent::Dialog,
            MotionComponent::Popover,
            MotionComponent::Menu,
            MotionComponent::Tooltip,
            MotionComponent::Tabs,
            MotionComponent::Accordion,
            MotionComponent::Toast,
            MotionComponent::Slider,
        ];
        for component in required {
            let budget = component.budget();
            assert!(budget.enter_poses > 0, "{component:?}");
            assert!(budget.exit_poses > 0, "{component:?}");
            assert!(budget.total_duration_ms() > 0, "{component:?}");
            let evidence = MotionPlan::resolve(component, true, false).evidence();
            assert_eq!(evidence.pose_clock_fps, POSE_CLOCK_FPS);
            assert_eq!(evidence.enter_poses, budget.enter_poses);
            assert_eq!(evidence.exit_poses, budget.exit_poses);
            assert_eq!(evidence.enter_duration_ms, budget.enter_duration_ms());
        }
        assert_eq!(MotionComponent::Menu.budget().item_poses, 1);
    }

    #[test]
    fn overlay_evidence_forbids_opacity_fades() {
        for component in [
            MotionComponent::Dialog,
            MotionComponent::Popover,
            MotionComponent::Menu,
            MotionComponent::Tooltip,
            MotionComponent::Toast,
        ] {
            assert!(component.forbids_opacity_fades(), "{component:?}");
            assert!(component.budget().enter_poses >= 4, "{component:?}");
        }
        assert!(!MotionComponent::Slider.forbids_opacity_fades());
    }
}
