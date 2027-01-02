//! Finite clockless animation composition plans.
//!
//! Plans are validated before use. Evaluation consumes only explicit logical
//! time and returns renderer-neutral samples, lifecycle events, diagnostics,
//! and scheduling intent.

use super::{
    AnimationClip, AnimationDelay, AnimationDirection, AnimationId, AnimationIdentityError,
    AnimationMotionPreference, AnimationPlayerInput, AnimationPlayerPhase,
    AnimationReducedMotionPolicy, AnimationSample, AnimationScheduleIntent, AnimationTime,
    FULL_PROGRESS, SIMPLIFIED_SUFFIX, SNAP_FAMILY, apply_direction, apply_typed_easing,
    normalize_progress_millis,
};
use std::collections::{BTreeMap, BTreeSet};

const HARD_MAX_PLAN_NODES: usize = 1_024;
const HARD_MAX_PLAN_DEPTH: usize = 64;
const HARD_MAX_PLAN_SAMPLES: usize = 1_024;
const HARD_MAX_PLAN_EVENTS: usize = 1_024;

/// Stable animation plan identity.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct AnimationPlanId(String);

impl AnimationPlanId {
    /// Builds a plan identity from non-whitespace text.
    ///
    /// # Errors
    ///
    /// Returns `AnimationIdentityError` when the text is empty or whitespace.
    pub fn try_new(value: impl Into<String>) -> Result<Self, AnimationIdentityError> {
        let value = value.into();
        if value.trim().is_empty() {
            Err(AnimationIdentityError { subject: "plan_id" })
        } else {
            Ok(Self(value))
        }
    }

    /// Returns the stable identity text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Stable animation plan-node identity.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct AnimationNodeId(String);

impl AnimationNodeId {
    /// Builds a node identity from non-whitespace text.
    ///
    /// # Errors
    ///
    /// Returns `AnimationIdentityError` when the text is empty or whitespace.
    pub fn try_new(value: impl Into<String>) -> Result<Self, AnimationIdentityError> {
        let value = value.into();
        if value.trim().is_empty() {
            Err(AnimationIdentityError { subject: "node_id" })
        } else {
            Ok(Self(value))
        }
    }

    /// Returns the stable identity text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// One immutable plan node.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AnimationPlanNode {
    /// A leaf that references one immutable clip.
    Clip {
        /// Stable node identity.
        id: AnimationNodeId,
        /// Immutable referenced clip.
        clip: AnimationClip,
    },
    /// Children run in declared order.
    Sequence {
        /// Stable node identity.
        id: AnimationNodeId,
        /// Referenced child nodes in declared order.
        children: Vec<AnimationNodeId>,
    },
    /// Children run concurrently.
    Parallel {
        /// Stable node identity.
        id: AnimationNodeId,
        /// Referenced child nodes in declared order.
        children: Vec<AnimationNodeId>,
    },
    /// Children start in declared order with one fixed offset.
    Stagger {
        /// Stable node identity.
        id: AnimationNodeId,
        /// Referenced child nodes in declared order.
        children: Vec<AnimationNodeId>,
        /// Fixed offset between child starts.
        offset: AnimationDelay,
    },
}

impl AnimationPlanNode {
    /// Returns the stable node identity.
    #[must_use]
    pub fn id(&self) -> &AnimationNodeId {
        match self {
            Self::Clip { id, .. }
            | Self::Sequence { id, .. }
            | Self::Parallel { id, .. }
            | Self::Stagger { id, .. } => id,
        }
    }

    fn children(&self) -> &[AnimationNodeId] {
        match self {
            Self::Clip { .. } => &[],
            Self::Sequence { children, .. }
            | Self::Parallel { children, .. }
            | Self::Stagger { children, .. } => children,
        }
    }
}

/// Explicit structural and output limits for one plan.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AnimationPlanLimits {
    /// Maximum number of nodes.
    pub nodes: usize,
    /// Maximum root-to-leaf depth.
    pub depth: usize,
    /// Maximum samples in one outcome.
    pub samples: usize,
    /// Maximum lifecycle events in one outcome.
    pub events: usize,
}

impl Default for AnimationPlanLimits {
    fn default() -> Self {
        Self {
            nodes: 128,
            depth: 16,
            samples: 64,
            events: 64,
        }
    }
}

/// Raw plan candidate that requires complete validation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RawAnimationPlan {
    /// Stable plan identity.
    pub plan_id: AnimationPlanId,
    /// Root node identity.
    pub root: AnimationNodeId,
    /// Nodes in deterministic declaration order.
    pub nodes: Vec<AnimationPlanNode>,
    /// Structural and output limits.
    pub limits: AnimationPlanLimits,
}

/// Accepted immutable animation plan.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AnimationPlan {
    plan_id: AnimationPlanId,
    root: AnimationNodeId,
    nodes: Vec<AnimationPlanNode>,
    limits: AnimationPlanLimits,
    full_motion_span: AnimationDelay,
}

impl AnimationPlan {
    /// Returns the stable plan identity.
    #[must_use]
    pub fn plan_id(&self) -> &AnimationPlanId {
        &self.plan_id
    }

    /// Returns the stable root node identity.
    #[must_use]
    pub fn root(&self) -> &AnimationNodeId {
        &self.root
    }

    /// Returns nodes in declaration order.
    #[must_use]
    pub fn nodes(&self) -> &[AnimationPlanNode] {
        &self.nodes
    }

    /// Returns the configured limits.
    #[must_use]
    pub const fn limits(&self) -> AnimationPlanLimits {
        self.limits
    }

    /// Returns the validated full-motion root span.
    #[must_use]
    pub const fn full_motion_span(&self) -> AnimationDelay {
        self.full_motion_span
    }
}

/// Stable animation composition diagnostic code.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum AnimationCompositionDiagnosticCode {
    /// A group has no children.
    EmptyGroup,
    /// A stable node or clip identity occurs more than once.
    DuplicateId,
    /// A child or root reference does not exist.
    MissingReference,
    /// The node graph contains a cycle.
    Cycle,
    /// Two concurrent clips target the same semantic channel.
    SampleConflict,
    /// Duration or schedule arithmetic overflowed.
    DurationOverflow,
    /// Plan structure exceeds an explicit limit.
    StructureLimit,
    /// One output would exceed its explicit capacity.
    OutputLimit,
    /// Accepted logical time regressed.
    TimeRegression,
    /// Input is invalid for the current group phase.
    InvalidTransition,
}

/// Deterministic animation composition diagnostic.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AnimationCompositionDiagnostic {
    /// Stable diagnostic code.
    pub code: AnimationCompositionDiagnosticCode,
    /// Plan or node identity associated with the failure.
    pub subject: String,
    /// Human-readable diagnostic text.
    pub message: String,
}

impl AnimationCompositionDiagnostic {
    fn new(
        code: AnimationCompositionDiagnosticCode,
        subject: impl Into<String>,
        message: impl Into<String>,
    ) -> Self {
        Self {
            code,
            subject: subject.into(),
            message: message.into(),
        }
    }
}

/// Plan-validation output.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AnimationPlanValidation {
    /// Accepted immutable plan when validation succeeds.
    pub plan: Option<AnimationPlan>,
    /// Deterministic diagnostics.
    pub diagnostics: Vec<AnimationCompositionDiagnostic>,
}

impl AnimationPlanValidation {
    /// Returns true when one plan was accepted without diagnostics.
    #[must_use]
    pub fn is_valid(&self) -> bool {
        self.plan.is_some() && self.diagnostics.is_empty()
    }
}

#[derive(Debug, Clone)]
struct ScheduledClip {
    node_id: AnimationNodeId,
    clip: AnimationClip,
    order: usize,
    start: u64,
    span: u64,
    preference: AnimationMotionPreference,
}

/// Validates a raw finite animation plan atomically.
#[must_use]
pub fn validate_animation_plan(raw: RawAnimationPlan) -> AnimationPlanValidation {
    let (node_indexes, mut diagnostics) = validate_plan_structure(&raw);
    if diagnostics.is_empty() {
        validate_depth_and_cycles(&raw, &node_indexes, &mut diagnostics);
    }
    let full_motion_span = if diagnostics.is_empty() {
        validate_full_motion_schedule(&raw, &node_indexes, &mut diagnostics)
    } else {
        None
    };
    if diagnostics.is_empty() {
        AnimationPlanValidation {
            plan: Some(AnimationPlan {
                plan_id: raw.plan_id,
                root: raw.root,
                nodes: raw.nodes,
                limits: raw.limits,
                full_motion_span: AnimationDelay::from_millis(full_motion_span.unwrap_or_default()),
            }),
            diagnostics,
        }
    } else {
        AnimationPlanValidation {
            plan: None,
            diagnostics,
        }
    }
}

fn validate_plan_structure(
    raw: &RawAnimationPlan,
) -> (
    BTreeMap<AnimationNodeId, usize>,
    Vec<AnimationCompositionDiagnostic>,
) {
    let mut diagnostics = Vec::new();
    if invalid_plan_limits(raw) {
        diagnostics.push(AnimationCompositionDiagnostic::new(
            AnimationCompositionDiagnosticCode::StructureLimit,
            raw.plan_id.as_str(),
            "animation plan limits are zero, exceed project bounds, or reject the node count",
        ));
    }
    let mut node_indexes = BTreeMap::new();
    let mut clip_ids = BTreeSet::new();
    for (index, node) in raw.nodes.iter().enumerate() {
        if node_indexes.insert(node.id().clone(), index).is_some() {
            diagnostics.push(AnimationCompositionDiagnostic::new(
                AnimationCompositionDiagnosticCode::DuplicateId,
                node.id().as_str(),
                "duplicate animation node identity",
            ));
        }
        validate_node_shape(node, &mut clip_ids, &mut diagnostics);
    }
    validate_references(raw, &node_indexes, &mut diagnostics);
    (node_indexes, diagnostics)
}

fn invalid_plan_limits(raw: &RawAnimationPlan) -> bool {
    raw.limits.nodes == 0
        || raw.limits.depth == 0
        || raw.limits.samples == 0
        || raw.limits.events == 0
        || raw.limits.nodes > HARD_MAX_PLAN_NODES
        || raw.limits.depth > HARD_MAX_PLAN_DEPTH
        || raw.limits.samples > HARD_MAX_PLAN_SAMPLES
        || raw.limits.events > HARD_MAX_PLAN_EVENTS
        || raw.nodes.len() > raw.limits.nodes
}

fn validate_node_shape(
    node: &AnimationPlanNode,
    clip_ids: &mut BTreeSet<AnimationId>,
    diagnostics: &mut Vec<AnimationCompositionDiagnostic>,
) {
    if let AnimationPlanNode::Clip { clip, .. } = node {
        if !clip_ids.insert(clip.animation_id.clone()) {
            diagnostics.push(AnimationCompositionDiagnostic::new(
                AnimationCompositionDiagnosticCode::DuplicateId,
                clip.animation_id.as_str(),
                "duplicate animation clip identity",
            ));
        }
    } else if node.children().is_empty() {
        diagnostics.push(AnimationCompositionDiagnostic::new(
            AnimationCompositionDiagnosticCode::EmptyGroup,
            node.id().as_str(),
            "animation composition group must have at least one child",
        ));
    }
}

fn validate_references(
    raw: &RawAnimationPlan,
    node_indexes: &BTreeMap<AnimationNodeId, usize>,
    diagnostics: &mut Vec<AnimationCompositionDiagnostic>,
) {
    if !node_indexes.contains_key(&raw.root) {
        diagnostics.push(AnimationCompositionDiagnostic::new(
            AnimationCompositionDiagnosticCode::MissingReference,
            raw.root.as_str(),
            "animation plan root does not exist",
        ));
    }
    for node in &raw.nodes {
        for child in node.children() {
            if !node_indexes.contains_key(child) {
                diagnostics.push(AnimationCompositionDiagnostic::new(
                    AnimationCompositionDiagnosticCode::MissingReference,
                    child.as_str(),
                    format!("node `{}` references a missing child", node.id().as_str()),
                ));
            }
        }
    }
}

fn validate_full_motion_schedule(
    raw: &RawAnimationPlan,
    node_indexes: &BTreeMap<AnimationNodeId, usize>,
    diagnostics: &mut Vec<AnimationCompositionDiagnostic>,
) -> Option<u64> {
    let mut schedule = Vec::new();
    let mut order = 0;
    let span = derive_schedule(
        &raw.root,
        0,
        ScheduleInputs {
            preference: AnimationMotionPreference::FullMotion,
            nodes: &raw.nodes,
            indexes: node_indexes,
            leaf_limit: raw.limits.samples,
        },
        &mut schedule,
        &mut order,
    );
    // Check the bound first: shared subtrees (a node referenced by several parents) can
    // expand to far more leaves than the plan has nodes, so derivation stops once the
    // sample limit is passed and the conflict scan, which is quadratic, never runs.
    if schedule.len() > raw.limits.samples {
        diagnostics.push(AnimationCompositionDiagnostic::new(
            AnimationCompositionDiagnosticCode::StructureLimit,
            raw.plan_id.as_str(),
            "animation plan leaf count exceeds the sample limit",
        ));
        return None;
    }
    let Some(span) = span else {
        diagnostics.push(AnimationCompositionDiagnostic::new(
            AnimationCompositionDiagnosticCode::DurationOverflow,
            raw.plan_id.as_str(),
            "animation plan duration overflowed",
        ));
        return None;
    };
    validate_schedule_conflicts(&schedule, diagnostics);
    // Reduced motion can shorten, snap or drop clips and so move leaves into each other:
    // a plan must be conflict-free under the schedule it will actually run.
    let mut reduced_schedule = Vec::new();
    let mut reduced_order = 0;
    let reduced_span = derive_schedule(
        &raw.root,
        0,
        ScheduleInputs {
            preference: AnimationMotionPreference::ReducedMotion,
            nodes: &raw.nodes,
            indexes: node_indexes,
            leaf_limit: raw.limits.samples,
        },
        &mut reduced_schedule,
        &mut reduced_order,
    );
    if reduced_span.is_some() {
        let mut reduced_conflicts = Vec::new();
        validate_schedule_conflicts(&reduced_schedule, &mut reduced_conflicts);
        for conflict in reduced_conflicts {
            if !diagnostics.contains(&conflict) {
                diagnostics.push(conflict);
            }
        }
    }
    Some(span)
}

enum DepthTraversalStep<'a> {
    Enter {
        node_id: &'a AnimationNodeId,
        depth: usize,
    },
    Exit(&'a AnimationNodeId),
}

fn validate_depth_and_cycles(
    raw: &RawAnimationPlan,
    indexes: &BTreeMap<AnimationNodeId, usize>,
    diagnostics: &mut Vec<AnimationCompositionDiagnostic>,
) {
    let mut visiting = BTreeSet::new();
    let mut visited = BTreeSet::new();
    let mut stack = vec![DepthTraversalStep::Enter {
        node_id: &raw.root,
        depth: 1,
    }];
    while let Some(step) = stack.pop() {
        match step {
            DepthTraversalStep::Enter { node_id, depth } => {
                if depth > raw.limits.depth {
                    diagnostics.push(AnimationCompositionDiagnostic::new(
                        AnimationCompositionDiagnosticCode::StructureLimit,
                        node_id.as_str(),
                        "animation plan depth exceeds the limit",
                    ));
                    continue;
                }
                if visited.contains(node_id) {
                    continue;
                }
                if !visiting.insert(node_id.clone()) {
                    diagnostics.push(AnimationCompositionDiagnostic::new(
                        AnimationCompositionDiagnosticCode::Cycle,
                        node_id.as_str(),
                        "animation plan contains a cycle",
                    ));
                    continue;
                }
                stack.push(DepthTraversalStep::Exit(node_id));
                let next_depth = depth.saturating_add(1);
                let node = &raw.nodes[indexes[node_id]];
                for child in node.children().iter().rev() {
                    stack.push(DepthTraversalStep::Enter {
                        node_id: child,
                        depth: next_depth,
                    });
                }
            }
            DepthTraversalStep::Exit(node_id) => {
                visiting.remove(node_id);
                visited.insert(node_id.clone());
            }
        }
    }
}

#[derive(Clone, Copy)]
struct ScheduleInputs<'a> {
    preference: AnimationMotionPreference,
    nodes: &'a [AnimationPlanNode],
    indexes: &'a BTreeMap<AnimationNodeId, usize>,
    leaf_limit: usize,
}

enum ScheduleFrame<'a> {
    Sequence {
        children: &'a [AnimationNodeId],
        next_index: usize,
        cursor: u64,
        total: u64,
    },
    Parallel {
        children: &'a [AnimationNodeId],
        next_index: usize,
        start: u64,
        longest: u64,
    },
    Stagger {
        children: &'a [AnimationNodeId],
        next_index: usize,
        start: u64,
        offset_ms: u64,
        pending_offset: u64,
        longest: u64,
    },
}

enum FrameStep<'a> {
    Enter(&'a AnimationNodeId, u64),
    Completed(u64),
}

impl<'a> ScheduleFrame<'a> {
    fn record_child_span(&mut self, child_span: u64) -> Option<()> {
        match self {
            Self::Sequence { cursor, total, .. } => {
                *cursor = cursor.checked_add(child_span)?;
                *total = total.checked_add(child_span)?;
            }
            Self::Parallel { longest, .. } => {
                *longest = (*longest).max(child_span);
            }
            Self::Stagger {
                pending_offset,
                longest,
                ..
            } => {
                *longest = (*longest).max(pending_offset.checked_add(child_span)?);
            }
        }
        Some(())
    }

    fn next_step(&mut self) -> Option<FrameStep<'a>> {
        match self {
            Self::Sequence {
                children,
                next_index,
                cursor,
                total,
            } => match children.get(*next_index) {
                Some(child) => {
                    *next_index = next_index.checked_add(1)?;
                    Some(FrameStep::Enter(child, *cursor))
                }
                None => Some(FrameStep::Completed(*total)),
            },
            Self::Parallel {
                children,
                next_index,
                start,
                longest,
            } => match children.get(*next_index) {
                Some(child) => {
                    *next_index = next_index.checked_add(1)?;
                    Some(FrameStep::Enter(child, *start))
                }
                None => Some(FrameStep::Completed(*longest)),
            },
            Self::Stagger {
                children,
                next_index,
                start,
                offset_ms,
                pending_offset,
                longest,
            } => {
                let index = *next_index;
                match children.get(index) {
                    Some(child) => {
                        let child_offset = offset_ms.checked_mul(u64::try_from(index).ok()?)?;
                        let child_start = start.checked_add(child_offset)?;
                        *pending_offset = child_offset;
                        *next_index = index.checked_add(1)?;
                        Some(FrameStep::Enter(child, child_start))
                    }
                    None => Some(FrameStep::Completed(*longest)),
                }
            }
        }
    }
}

fn enter_schedule_node<'a>(
    node: &'a AnimationPlanNode,
    current_start: u64,
    inputs: ScheduleInputs<'a>,
    schedule: &mut Vec<ScheduledClip>,
    order: &mut usize,
) -> Option<Result<ScheduleFrame<'a>, u64>> {
    match node {
        AnimationPlanNode::Clip { id, clip } => {
            let span = effective_clip_span(clip, inputs.preference)?;
            schedule.push(ScheduledClip {
                node_id: id.clone(),
                clip: clip.clone(),
                order: *order,
                start: current_start,
                span,
                preference: inputs.preference,
            });
            *order = order.checked_add(1)?;
            if schedule.len() > inputs.leaf_limit {
                return None;
            }
            Some(Err(span))
        }
        AnimationPlanNode::Sequence { children, .. } => Some(Ok(ScheduleFrame::Sequence {
            children,
            next_index: 0,
            cursor: current_start,
            total: 0,
        })),
        AnimationPlanNode::Parallel { children, .. } => Some(Ok(ScheduleFrame::Parallel {
            children,
            next_index: 0,
            start: current_start,
            longest: 0,
        })),
        AnimationPlanNode::Stagger {
            children, offset, ..
        } => Some(Ok(ScheduleFrame::Stagger {
            children,
            next_index: 0,
            start: current_start,
            offset_ms: offset.as_millis(),
            pending_offset: 0,
            longest: 0,
        })),
    }
}

fn derive_schedule(
    node_id: &AnimationNodeId,
    start: u64,
    inputs: ScheduleInputs<'_>,
    schedule: &mut Vec<ScheduledClip>,
    order: &mut usize,
) -> Option<u64> {
    let mut stack: Vec<ScheduleFrame<'_>> = Vec::new();
    let mut pending_enter = Some((node_id, start));
    let mut last_span: Option<u64> = None;

    while pending_enter.is_some() || !stack.is_empty() {
        if let Some((current_id, current_start)) = pending_enter.take() {
            let node = &inputs.nodes[inputs.indexes[current_id]];
            match enter_schedule_node(node, current_start, inputs, schedule, order)? {
                Ok(frame) => stack.push(frame),
                Err(span) => last_span = Some(span),
            }
            continue;
        }
        let Some(frame) = stack.last_mut() else {
            break;
        };
        if let Some(child_span) = last_span.take() {
            frame.record_child_span(child_span)?;
        }
        match frame.next_step()? {
            FrameStep::Enter(child, child_start) => pending_enter = Some((child, child_start)),
            FrameStep::Completed(completed) => {
                stack.pop();
                last_span = Some(completed);
            }
        }
    }

    last_span
}

fn effective_clip_span(clip: &AnimationClip, preference: AnimationMotionPreference) -> Option<u64> {
    if preference == AnimationMotionPreference::ReducedMotion {
        match clip.reduced_motion {
            AnimationReducedMotionPolicy::Snap | AnimationReducedMotionPolicy::Noop => {
                return Some(0);
            }
            AnimationReducedMotionPolicy::Shorten => {
                let duration = (clip.duration.as_millis() / 2).max(1);
                return clip
                    .delay
                    .as_millis()
                    .checked_add(duration.checked_mul(u64::from(clip.playback.iterations()))?);
            }
            AnimationReducedMotionPolicy::FullMotion | AnimationReducedMotionPolicy::Simplify => {}
        }
    }
    clip.delay
        .as_millis()
        .checked_add(clip.total_active_millis()?)
}

fn validate_schedule_conflicts(
    schedule: &[ScheduledClip],
    diagnostics: &mut Vec<AnimationCompositionDiagnostic>,
) {
    for (index, left) in schedule.iter().enumerate() {
        for right in &schedule[index.saturating_add(1)..] {
            let same_channel = left.clip.target_id == right.clip.target_id
                && left.clip.effect_family == right.clip.effect_family;
            let left_end = left.start.saturating_add(left.span);
            let right_end = right.start.saturating_add(right.span);
            let overlaps = left.start < right_end && right.start < left_end;
            if same_channel && overlaps {
                diagnostics.push(AnimationCompositionDiagnostic::new(
                    AnimationCompositionDiagnosticCode::SampleConflict,
                    right.node_id.as_str(),
                    format!(
                        "nodes `{}` and `{}` overlap on one target and effect family",
                        left.node_id.as_str(),
                        right.node_id.as_str()
                    ),
                ));
            }
        }
    }
}

/// One leaf phase in accepted composition state.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AnimationDescendantState {
    /// Stable clip-node identity.
    pub node_id: AnimationNodeId,
    /// Derived lifecycle phase.
    pub phase: AnimationPlayerPhase,
}

/// Clockless group-player state.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AnimationGroupPlayer {
    /// Immutable accepted plan.
    pub plan: AnimationPlan,
    /// Current group phase.
    pub phase: AnimationPlayerPhase,
    accepted_time: AnimationTime,
    started_at: Option<AnimationTime>,
    paused_at: Option<AnimationTime>,
    total_paused: AnimationDelay,
    elapsed: AnimationDelay,
    motion_preference: AnimationMotionPreference,
    descendants: Vec<AnimationDescendantState>,
}

impl AnimationGroupPlayer {
    /// Creates an idle group player from one accepted plan.
    #[must_use]
    pub fn new(plan: AnimationPlan) -> Self {
        Self {
            plan,
            phase: AnimationPlayerPhase::Idle,
            accepted_time: AnimationTime::from_millis(0),
            started_at: None,
            paused_at: None,
            total_paused: AnimationDelay::from_millis(0),
            elapsed: AnimationDelay::from_millis(0),
            motion_preference: AnimationMotionPreference::FullMotion,
            descendants: Vec::new(),
        }
    }

    /// Returns the last accepted logical time.
    #[must_use]
    pub const fn accepted_time(&self) -> AnimationTime {
        self.accepted_time
    }

    /// Returns effective group elapsed time.
    #[must_use]
    pub const fn elapsed(&self) -> AnimationDelay {
        self.elapsed
    }

    /// Returns leaf phases in declared depth-first order.
    #[must_use]
    pub fn descendants(&self) -> &[AnimationDescendantState] {
        &self.descendants
    }
}

/// Composition lifecycle event class.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum AnimationCompositionEventKind {
    /// Group started.
    GroupStarted,
    /// One child started.
    ChildStarted,
    /// One child completed.
    ChildCompleted,
    /// Group paused.
    GroupPaused,
    /// Group resumed.
    GroupResumed,
    /// One active child was cancelled.
    ChildCancelled,
    /// Group was cancelled.
    GroupCancelled,
    /// Group completed.
    GroupCompleted,
    /// Additional boundary crossings were summarized.
    CrossingsSummarized,
}

/// Deterministic composition lifecycle event.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AnimationCompositionEvent {
    /// Effective logical offset from group start.
    pub logical_offset: AnimationDelay,
    /// Associated leaf node when applicable.
    pub node_id: Option<AnimationNodeId>,
    /// Stable lifecycle event class.
    pub kind: AnimationCompositionEventKind,
    /// Number of represented events. Normal events use one.
    pub count: u32,
}

/// One composition sample with stable node provenance.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AnimationCompositionSample {
    /// Stable clip-node identity.
    pub node_id: AnimationNodeId,
    /// Renderer-neutral child sample.
    pub sample: AnimationSample,
}

/// Output from one group-player input.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AnimationGroupOutcome {
    /// Accepted or preserved group state.
    pub player: AnimationGroupPlayer,
    /// Samples in declared depth-first order.
    pub samples: Vec<AnimationCompositionSample>,
    /// Lifecycle events in logical-time and declared-node order.
    pub events: Vec<AnimationCompositionEvent>,
    /// Deterministic diagnostics.
    pub diagnostics: Vec<AnimationCompositionDiagnostic>,
    /// Caller-owned scheduling request.
    pub schedule_intent: AnimationScheduleIntent,
}

impl AnimationGroupOutcome {
    /// Returns true when no diagnostics were emitted.
    #[must_use]
    pub fn is_valid(&self) -> bool {
        self.diagnostics.is_empty()
    }
}

/// Reduces one group input without acquiring time or executing host effects.
#[must_use]
pub fn reduce_animation_group(
    player: &AnimationGroupPlayer,
    input: AnimationPlayerInput,
) -> AnimationGroupOutcome {
    if player.started_at.is_some() && input.time() < player.accepted_time {
        return invalid_group_outcome(
            player,
            AnimationCompositionDiagnosticCode::TimeRegression,
            "animation composition logical time cannot regress",
        );
    }
    match input {
        AnimationPlayerInput::Start {
            time,
            motion_preference,
        } => start_group(player, time, motion_preference),
        AnimationPlayerInput::Tick { time } => tick_group(player, time),
        AnimationPlayerInput::Pause { time } => pause_group(player, time),
        AnimationPlayerInput::Resume { time } => resume_group(player, time),
        AnimationPlayerInput::Cancel { time } => cancel_group(player, time),
        AnimationPlayerInput::MotionPreferenceChanged {
            time,
            motion_preference,
        } => change_group_motion(player, time, motion_preference),
    }
}

fn start_group(
    player: &AnimationGroupPlayer,
    time: AnimationTime,
    motion_preference: AnimationMotionPreference,
) -> AnimationGroupOutcome {
    if player.phase != AnimationPlayerPhase::Idle {
        return invalid_group_transition(player, "start input requires an idle group");
    }
    let mut next = player.clone();
    next.phase = AnimationPlayerPhase::Running;
    next.accepted_time = time;
    next.started_at = Some(time);
    next.motion_preference = motion_preference;
    evaluate_group(
        next,
        0,
        true,
        vec![group_event(AnimationCompositionEventKind::GroupStarted, 0)],
    )
}

fn tick_group(player: &AnimationGroupPlayer, time: AnimationTime) -> AnimationGroupOutcome {
    if !matches!(
        player.phase,
        AnimationPlayerPhase::Delayed | AnimationPlayerPhase::Running
    ) {
        return invalid_group_transition(player, "tick input requires an active group");
    }
    let mut next = player.clone();
    next.accepted_time = time;
    let previous = next.elapsed.as_millis();
    let Some(elapsed) = group_elapsed_at(&next, time) else {
        return invalid_group_transition(player, "active group is missing start time");
    };
    next.elapsed = AnimationDelay::from_millis(elapsed);
    evaluate_group(next, previous, false, Vec::new())
}

fn pause_group(player: &AnimationGroupPlayer, time: AnimationTime) -> AnimationGroupOutcome {
    if !matches!(
        player.phase,
        AnimationPlayerPhase::Delayed | AnimationPlayerPhase::Running
    ) {
        return invalid_group_transition(player, "pause input requires an active group");
    }
    let mut next = player.clone();
    next.accepted_time = time;
    let previous = next.elapsed.as_millis();
    let Some(elapsed) = group_elapsed_at(&next, time) else {
        return invalid_group_transition(player, "active group is missing start time");
    };
    next.elapsed = AnimationDelay::from_millis(elapsed);
    let outcome = evaluate_group(next, previous, false, Vec::new());
    if outcome.player.phase == AnimationPlayerPhase::Completed {
        return outcome;
    }
    let mut paused = outcome.player;
    paused.phase = AnimationPlayerPhase::Paused;
    paused.paused_at = Some(time);
    let mut events = outcome.events;
    events.push(group_event(
        AnimationCompositionEventKind::GroupPaused,
        elapsed,
    ));
    bound_events(&mut events, paused.plan.limits.events);
    AnimationGroupOutcome {
        player: paused,
        samples: outcome.samples,
        events,
        diagnostics: outcome.diagnostics,
        schedule_intent: AnimationScheduleIntent::NoWork,
    }
}

fn resume_group(player: &AnimationGroupPlayer, time: AnimationTime) -> AnimationGroupOutcome {
    if player.phase != AnimationPlayerPhase::Paused {
        return invalid_group_transition(player, "resume input requires a paused group");
    }
    let Some(paused_at) = player.paused_at else {
        return invalid_group_transition(player, "paused group is missing pause time");
    };
    let pause_delta = time.as_millis().saturating_sub(paused_at.as_millis());
    let Some(total_paused) = player.total_paused.as_millis().checked_add(pause_delta) else {
        return invalid_group_outcome(
            player,
            AnimationCompositionDiagnosticCode::DurationOverflow,
            "animation composition pause accounting overflowed",
        );
    };
    let mut next = player.clone();
    next.phase = AnimationPlayerPhase::Running;
    next.accepted_time = time;
    next.paused_at = None;
    next.total_paused = AnimationDelay::from_millis(total_paused);
    evaluate_group(
        next,
        player.elapsed.as_millis(),
        false,
        vec![group_event(
            AnimationCompositionEventKind::GroupResumed,
            player.elapsed.as_millis(),
        )],
    )
}

fn cancel_group(player: &AnimationGroupPlayer, time: AnimationTime) -> AnimationGroupOutcome {
    if !matches!(
        player.phase,
        AnimationPlayerPhase::Delayed
            | AnimationPlayerPhase::Running
            | AnimationPlayerPhase::Paused
    ) {
        return invalid_group_transition(player, "cancel input requires an active group");
    }
    let mut next = player.clone();
    next.accepted_time = time;
    let mut events = Vec::new();
    if player.phase != AnimationPlayerPhase::Paused
        && let Some(elapsed) = group_elapsed_at(&next, time)
    {
        // Bring the children up to the cancel time first (as `pause_group` does), so the
        // ones that finished or started since the last tick report it and only those still
        // running are cancelled; a cancel past the end of the plan is a completion.
        let previous = next.elapsed.as_millis();
        next.elapsed = AnimationDelay::from_millis(elapsed);
        let evaluated = evaluate_group(next, previous, false, Vec::new());
        if evaluated.player.phase == AnimationPlayerPhase::Completed
            || !evaluated.diagnostics.is_empty()
        {
            return evaluated;
        }
        next = evaluated.player;
        events = evaluated.events;
    }
    for descendant in &mut next.descendants {
        if matches!(
            descendant.phase,
            AnimationPlayerPhase::Delayed | AnimationPlayerPhase::Running
        ) {
            descendant.phase = AnimationPlayerPhase::Cancelled;
            events.push(AnimationCompositionEvent {
                logical_offset: next.elapsed,
                node_id: Some(descendant.node_id.clone()),
                kind: AnimationCompositionEventKind::ChildCancelled,
                count: 1,
            });
        }
    }
    events.push(group_event(
        AnimationCompositionEventKind::GroupCancelled,
        next.elapsed.as_millis(),
    ));
    next.phase = AnimationPlayerPhase::Cancelled;
    next.paused_at = None;
    bound_events(&mut events, next.plan.limits.events);
    AnimationGroupOutcome {
        player: next,
        samples: Vec::new(),
        events,
        diagnostics: Vec::new(),
        schedule_intent: AnimationScheduleIntent::NoWork,
    }
}

fn change_group_motion(
    player: &AnimationGroupPlayer,
    time: AnimationTime,
    motion_preference: AnimationMotionPreference,
) -> AnimationGroupOutcome {
    if !matches!(
        player.phase,
        AnimationPlayerPhase::Delayed
            | AnimationPlayerPhase::Running
            | AnimationPlayerPhase::Paused
    ) {
        return invalid_group_transition(
            player,
            "motion preference input requires an active group",
        );
    }
    let mut next = player.clone();
    next.accepted_time = time;
    next.motion_preference = motion_preference;
    if player.phase == AnimationPlayerPhase::Paused {
        return AnimationGroupOutcome {
            player: next,
            samples: Vec::new(),
            events: Vec::new(),
            diagnostics: Vec::new(),
            schedule_intent: AnimationScheduleIntent::NoWork,
        };
    }
    let previous = next.elapsed.as_millis();
    let Some(elapsed) = group_elapsed_at(&next, time) else {
        return invalid_group_transition(player, "active group is missing start time");
    };
    next.elapsed = AnimationDelay::from_millis(elapsed);
    evaluate_group(next, previous, false, Vec::new())
}

fn evaluate_group(
    mut player: AnimationGroupPlayer,
    previous_elapsed: u64,
    starting: bool,
    mut events: Vec<AnimationCompositionEvent>,
) -> AnimationGroupOutcome {
    let indexes = node_indexes(&player.plan.nodes);
    let mut schedule = Vec::new();
    let mut order = 0;
    let Some(root_span) = derive_schedule(
        &player.plan.root,
        0,
        ScheduleInputs {
            preference: player.motion_preference,
            nodes: &player.plan.nodes,
            indexes: &indexes,
            leaf_limit: player.plan.limits.samples,
        },
        &mut schedule,
        &mut order,
    ) else {
        return invalid_group_outcome(
            &player,
            AnimationCompositionDiagnosticCode::DurationOverflow,
            "effective animation composition duration overflowed",
        );
    };
    let current = player.elapsed.as_millis();
    let mut boundary_events =
        composition_boundary_events(&schedule, previous_elapsed, current, starting);
    events.append(&mut boundary_events);
    if current >= root_span {
        events.push(group_event(
            AnimationCompositionEventKind::GroupCompleted,
            root_span,
        ));
    }
    events.sort_by_key(|event| {
        let order = event
            .node_id
            .as_ref()
            .and_then(|id| schedule.iter().find(|clip| &clip.node_id == id))
            .map_or(usize::MAX, |clip| clip.order);
        (
            event.logical_offset.as_millis(),
            order,
            event_class_order(event.kind),
        )
    });
    bound_events(&mut events, player.plan.limits.events);

    player.descendants = descendant_states(&schedule, current);
    let mut samples = composition_samples(&schedule, current, root_span);
    if samples.len() > player.plan.limits.samples {
        return invalid_group_outcome(
            &player,
            AnimationCompositionDiagnosticCode::OutputLimit,
            "animation composition sample output exceeds the limit",
        );
    }
    samples.sort_by_key(|sample| {
        schedule
            .iter()
            .find(|clip| clip.node_id == sample.node_id)
            .map_or(usize::MAX, |clip| clip.order)
    });

    if current >= root_span {
        player.phase = AnimationPlayerPhase::Completed;
    } else if schedule.iter().all(|clip| {
        current < clip.start || current < clip.start.saturating_add(clip.clip.delay.as_millis())
    }) {
        player.phase = AnimationPlayerPhase::Delayed;
    } else {
        player.phase = AnimationPlayerPhase::Running;
    }

    let schedule_intent = if player.phase == AnimationPlayerPhase::Completed {
        AnimationScheduleIntent::NoWork
    } else {
        AnimationScheduleIntent::Continue
    };
    AnimationGroupOutcome {
        player,
        samples,
        events,
        diagnostics: Vec::new(),
        schedule_intent,
    }
}

fn node_indexes(nodes: &[AnimationPlanNode]) -> BTreeMap<AnimationNodeId, usize> {
    nodes
        .iter()
        .enumerate()
        .map(|(index, node)| (node.id().clone(), index))
        .collect()
}

fn group_elapsed_at(player: &AnimationGroupPlayer, time: AnimationTime) -> Option<u64> {
    let start = player.started_at?;
    time.as_millis()
        .checked_sub(start.as_millis())
        .map(|elapsed| elapsed.saturating_sub(player.total_paused.as_millis()))
}

fn composition_boundary_events(
    schedule: &[ScheduledClip],
    previous: u64,
    current: u64,
    starting: bool,
) -> Vec<AnimationCompositionEvent> {
    let mut events = Vec::new();
    for clip in schedule {
        if (starting && clip.start == 0) || (previous < clip.start && clip.start <= current) {
            events.push(AnimationCompositionEvent {
                logical_offset: AnimationDelay::from_millis(clip.start),
                node_id: Some(clip.node_id.clone()),
                kind: AnimationCompositionEventKind::ChildStarted,
                count: 1,
            });
        }
        let end = clip.start.saturating_add(clip.span);
        if (starting && end == 0) || (previous < end && end <= current) {
            events.push(AnimationCompositionEvent {
                logical_offset: AnimationDelay::from_millis(end),
                node_id: Some(clip.node_id.clone()),
                kind: AnimationCompositionEventKind::ChildCompleted,
                count: 1,
            });
        }
    }
    events
}

fn event_class_order(kind: AnimationCompositionEventKind) -> u8 {
    match kind {
        // Events are ordered by offset, then node; for one node a child starts before it
        // completes (a zero-length child does both at the same offset).
        AnimationCompositionEventKind::ChildStarted => 0,
        AnimationCompositionEventKind::ChildCompleted => 1,
        AnimationCompositionEventKind::GroupStarted => 2,
        AnimationCompositionEventKind::GroupPaused => 3,
        AnimationCompositionEventKind::GroupResumed => 4,
        AnimationCompositionEventKind::ChildCancelled => 5,
        AnimationCompositionEventKind::GroupCancelled => 6,
        AnimationCompositionEventKind::GroupCompleted => 7,
        AnimationCompositionEventKind::CrossingsSummarized => 8,
    }
}

fn descendant_states(schedule: &[ScheduledClip], current: u64) -> Vec<AnimationDescendantState> {
    schedule
        .iter()
        .map(|clip| {
            let end = clip.start.saturating_add(clip.span);
            let phase = if current < clip.start {
                AnimationPlayerPhase::Idle
            } else if current >= end {
                AnimationPlayerPhase::Completed
            } else if current < clip.start.saturating_add(clip.clip.delay.as_millis()) {
                AnimationPlayerPhase::Delayed
            } else {
                AnimationPlayerPhase::Running
            };
            AnimationDescendantState {
                node_id: clip.node_id.clone(),
                phase,
            }
        })
        .collect()
}

fn composition_samples(
    schedule: &[ScheduledClip],
    current: u64,
    root_span: u64,
) -> Vec<AnimationCompositionSample> {
    let mut samples = Vec::new();
    for clip in schedule {
        let end = clip.start.saturating_add(clip.span);
        let active = current >= clip.start
            && (current < end
                || current == clip.start
                || (current >= root_span && end == root_span));
        if !active {
            continue;
        }
        if clip.span == 0 && clip.clip.reduced_motion == AnimationReducedMotionPolicy::Noop {
            continue;
        }
        let local = current.saturating_sub(clip.start).min(clip.span);
        samples.push(AnimationCompositionSample {
            node_id: clip.node_id.clone(),
            sample: composition_clip_sample(clip, local),
        });
    }
    samples
}

fn composition_clip_sample(clip: &ScheduledClip, local: u64) -> AnimationSample {
    if clip.span == 0 {
        return AnimationSample {
            animation_id: clip.clip.animation_id.clone(),
            target_id: clip.clip.target_id.clone(),
            effect_family: SNAP_FAMILY.to_string(),
            progress: FULL_PROGRESS,
            iteration: clip.clip.playback.iterations().saturating_sub(1),
            direction: AnimationDirection::Forward,
        };
    }
    let active = local.saturating_sub(clip.clip.delay.as_millis());
    let duration = if clip.span
        < clip
            .clip
            .delay
            .as_millis()
            .saturating_add(clip.clip.total_active_millis().unwrap_or(u64::MAX))
    {
        (clip.clip.duration.as_millis() / 2).max(1)
    } else {
        clip.clip.duration.as_millis()
    };
    let iterations = clip.clip.playback.iterations();
    let total = duration.saturating_mul(u64::from(iterations));
    let completed = active >= total;
    let iteration = if completed {
        iterations.saturating_sub(1)
    } else {
        active
            .checked_div(duration)
            .and_then(|value| u32::try_from(value).ok())
            .unwrap_or_else(|| iterations.saturating_sub(1))
    };
    let iteration_elapsed = if completed {
        duration
    } else {
        active.checked_rem(duration).unwrap_or(0)
    };
    let direction = clip.clip.playback.direction_for(iteration);
    let linear = normalize_progress_millis(iteration_elapsed, duration);
    let directed = apply_direction(linear, direction);
    let progress = apply_typed_easing(directed, clip.clip.easing);
    let effect_family = if clip.preference == AnimationMotionPreference::ReducedMotion
        && clip.clip.reduced_motion == AnimationReducedMotionPolicy::Simplify
    {
        format!("{}{}", clip.clip.effect_family, SIMPLIFIED_SUFFIX)
    } else {
        clip.clip.effect_family.clone()
    };
    AnimationSample {
        animation_id: clip.clip.animation_id.clone(),
        target_id: clip.clip.target_id.clone(),
        effect_family,
        progress,
        iteration,
        direction,
    }
}

fn group_event(kind: AnimationCompositionEventKind, offset: u64) -> AnimationCompositionEvent {
    AnimationCompositionEvent {
        logical_offset: AnimationDelay::from_millis(offset),
        node_id: None,
        kind,
        count: 1,
    }
}

fn bound_events(events: &mut Vec<AnimationCompositionEvent>, limit: usize) {
    if events.len() <= limit {
        return;
    }
    let omitted = events.len().saturating_sub(limit.saturating_sub(1));
    let summary_offset = events
        .last()
        .map_or(AnimationDelay::from_millis(0), |event| event.logical_offset);
    events.truncate(limit.saturating_sub(1));
    events.push(AnimationCompositionEvent {
        logical_offset: summary_offset,
        node_id: None,
        kind: AnimationCompositionEventKind::CrossingsSummarized,
        count: u32::try_from(omitted).unwrap_or(u32::MAX),
    });
}

fn invalid_group_transition(
    player: &AnimationGroupPlayer,
    message: impl Into<String>,
) -> AnimationGroupOutcome {
    invalid_group_outcome(
        player,
        AnimationCompositionDiagnosticCode::InvalidTransition,
        message,
    )
}

fn invalid_group_outcome(
    player: &AnimationGroupPlayer,
    code: AnimationCompositionDiagnosticCode,
    message: impl Into<String>,
) -> AnimationGroupOutcome {
    AnimationGroupOutcome {
        player: player.clone(),
        samples: Vec::new(),
        events: Vec::new(),
        diagnostics: vec![AnimationCompositionDiagnostic::new(
            code,
            player.plan.plan_id.as_str(),
            message,
        )],
        schedule_intent: AnimationScheduleIntent::NoWork,
    }
}

#[cfg(test)]
#[path = "composition/tests.rs"]
mod tests;
