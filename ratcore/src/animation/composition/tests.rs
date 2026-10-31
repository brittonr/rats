use super::super::{AnimationDuration, AnimationPlayback, AnimationTargetId, EFFECT_FADE};
use super::*;

fn node_id(value: &str) -> AnimationNodeId {
    AnimationNodeId::try_new(value).expect("node ID is valid")
}

fn clip(id: &str, target: &str, duration: u64) -> AnimationClip {
    AnimationClip::new(
        AnimationId::try_new(id).expect("animation ID is valid"),
        AnimationTargetId::try_new(target).expect("target ID is valid"),
        EFFECT_FADE,
        AnimationDuration::try_millis(duration).expect("duration is positive"),
    )
    .expect("clip is valid")
}

fn raw_plan(
    root: &str,
    nodes: Vec<AnimationPlanNode>,
    limits: AnimationPlanLimits,
) -> RawAnimationPlan {
    RawAnimationPlan {
        plan_id: AnimationPlanId::try_new("plan.test").expect("plan ID is valid"),
        root: node_id(root),
        nodes,
        limits,
    }
}

fn accepted(raw: RawAnimationPlan) -> AnimationPlan {
    let validation = validate_animation_plan(raw);
    assert!(
        validation.is_valid(),
        "diagnostics: {:?}",
        validation.diagnostics
    );
    validation.plan.expect("plan is accepted")
}

fn sequence_plan() -> AnimationPlan {
    accepted(raw_plan(
        "root",
        vec![
            AnimationPlanNode::Sequence {
                id: node_id("root"),
                children: vec![node_id("first"), node_id("second")],
            },
            AnimationPlanNode::Clip {
                id: node_id("first"),
                clip: clip("clip.first", "target.first", 100),
            },
            AnimationPlanNode::Clip {
                id: node_id("second"),
                clip: clip("clip.second", "target.second", 100),
            },
        ],
        AnimationPlanLimits::default(),
    ))
}

fn start(player: &AnimationGroupPlayer, time: u64) -> AnimationGroupOutcome {
    reduce_animation_group(
        player,
        AnimationPlayerInput::Start {
            time: AnimationTime::from_millis(time),
            motion_preference: AnimationMotionPreference::FullMotion,
        },
    )
}

fn tick(player: &AnimationGroupPlayer, time: u64) -> AnimationGroupOutcome {
    reduce_animation_group(
        player,
        AnimationPlayerInput::Tick {
            time: AnimationTime::from_millis(time),
        },
    )
}

#[test]
fn plan_validation_derives_sequence_parallel_and_stagger_spans() {
    let plan = accepted(raw_plan(
        "root",
        vec![
            AnimationPlanNode::Sequence {
                id: node_id("root"),
                children: vec![node_id("parallel"), node_id("stagger")],
            },
            AnimationPlanNode::Parallel {
                id: node_id("parallel"),
                children: vec![node_id("a"), node_id("b")],
            },
            AnimationPlanNode::Stagger {
                id: node_id("stagger"),
                children: vec![node_id("c"), node_id("d")],
                offset: AnimationDelay::from_millis(20),
            },
            AnimationPlanNode::Clip {
                id: node_id("a"),
                clip: clip("clip.a", "target.a", 50),
            },
            AnimationPlanNode::Clip {
                id: node_id("b"),
                clip: clip("clip.b", "target.b", 80),
            },
            AnimationPlanNode::Clip {
                id: node_id("c"),
                clip: clip("clip.c", "target.c", 40),
            },
            AnimationPlanNode::Clip {
                id: node_id("d"),
                clip: clip("clip.d", "target.d", 60),
            },
        ],
        AnimationPlanLimits::default(),
    ));

    assert_eq!(plan.root().as_str(), "root");
    assert_eq!(plan.nodes().len(), 7);
    assert_eq!(plan.full_motion_span().as_millis(), 160);
}

#[test]
fn malformed_plans_fail_before_group_player_creation() {
    let empty = validate_animation_plan(raw_plan(
        "root",
        vec![AnimationPlanNode::Sequence {
            id: node_id("root"),
            children: Vec::new(),
        }],
        AnimationPlanLimits::default(),
    ));
    assert_code(&empty, AnimationCompositionDiagnosticCode::EmptyGroup);

    let duplicate = validate_animation_plan(raw_plan(
        "root",
        vec![
            AnimationPlanNode::Clip {
                id: node_id("root"),
                clip: clip("clip.duplicate", "target.a", 10),
            },
            AnimationPlanNode::Clip {
                id: node_id("root"),
                clip: clip("clip.other", "target.b", 10),
            },
        ],
        AnimationPlanLimits::default(),
    ));
    assert_code(&duplicate, AnimationCompositionDiagnosticCode::DuplicateId);

    let missing = validate_animation_plan(raw_plan(
        "root",
        vec![AnimationPlanNode::Sequence {
            id: node_id("root"),
            children: vec![node_id("missing")],
        }],
        AnimationPlanLimits::default(),
    ));
    assert_code(
        &missing,
        AnimationCompositionDiagnosticCode::MissingReference,
    );

    let cycle = validate_animation_plan(raw_plan(
        "a",
        vec![
            AnimationPlanNode::Sequence {
                id: node_id("a"),
                children: vec![node_id("b")],
            },
            AnimationPlanNode::Parallel {
                id: node_id("b"),
                children: vec![node_id("a")],
            },
        ],
        AnimationPlanLimits::default(),
    ));
    assert_code(&cycle, AnimationCompositionDiagnosticCode::Cycle);
}

#[test]
fn conflicts_overflow_and_capacity_fail_closed() {
    let conflict = validate_animation_plan(raw_plan(
        "root",
        vec![
            AnimationPlanNode::Parallel {
                id: node_id("root"),
                children: vec![node_id("a"), node_id("b")],
            },
            AnimationPlanNode::Clip {
                id: node_id("a"),
                clip: clip("clip.a", "same-target", 50),
            },
            AnimationPlanNode::Clip {
                id: node_id("b"),
                clip: clip("clip.b", "same-target", 50),
            },
        ],
        AnimationPlanLimits::default(),
    ));
    assert_code(
        &conflict,
        AnimationCompositionDiagnosticCode::SampleConflict,
    );

    let overflowing_clip = clip("clip.overflow", "target", u64::MAX).with_playback(
        AnimationPlayback::repeat(2, AnimationDirection::Forward)
            .expect("repeat count is positive"),
    );
    let overflow = validate_animation_plan(raw_plan(
        "root",
        vec![AnimationPlanNode::Clip {
            id: node_id("root"),
            clip: overflowing_clip,
        }],
        AnimationPlanLimits::default(),
    ));
    assert_code(
        &overflow,
        AnimationCompositionDiagnosticCode::DurationOverflow,
    );

    let limited = validate_animation_plan(raw_plan(
        "root",
        vec![AnimationPlanNode::Clip {
            id: node_id("root"),
            clip: clip("clip.limit", "target", 10),
        }],
        AnimationPlanLimits {
            nodes: 0,
            ..AnimationPlanLimits::default()
        },
    ));
    assert_code(&limited, AnimationCompositionDiagnosticCode::StructureLimit);
}

#[test]
fn a_zero_length_child_reports_started_before_completed() {
    let plan = accepted(raw_plan(
        "root",
        vec![
            AnimationPlanNode::Sequence {
                id: node_id("root"),
                children: vec![node_id("snap"), node_id("after")],
            },
            AnimationPlanNode::Clip {
                id: node_id("snap"),
                clip: clip("clip.snap", "target.snap", 100)
                    .with_reduced_motion(AnimationReducedMotionPolicy::Snap),
            },
            AnimationPlanNode::Clip {
                id: node_id("after"),
                clip: clip("clip.after", "target.after", 100),
            },
        ],
        AnimationPlanLimits::default(),
    ));

    let started = reduce_animation_group(
        &AnimationGroupPlayer::new(plan),
        AnimationPlayerInput::Start {
            time: AnimationTime::from_millis(0),
            motion_preference: AnimationMotionPreference::ReducedMotion,
        },
    );

    let snap_events: Vec<_> = started
        .events
        .iter()
        .filter(|event| {
            event
                .node_id
                .as_ref()
                .is_some_and(|id| id.as_str() == "snap")
        })
        .map(|event| event.kind)
        .collect();
    assert_eq!(
        snap_events,
        vec![
            AnimationCompositionEventKind::ChildStarted,
            AnimationCompositionEventKind::ChildCompleted
        ]
    );
}

#[test]
fn large_and_small_ticks_converge_on_state_and_samples() {
    let plan = sequence_plan();
    let large_start = start(&AnimationGroupPlayer::new(plan.clone()), 0);
    let large = tick(&large_start.player, 150);

    let small_start = start(&AnimationGroupPlayer::new(plan), 0);
    let first = tick(&small_start.player, 50);
    let second = tick(&first.player, 100);
    let small = tick(&second.player, 150);

    assert_eq!(large.player, small.player);
    assert_eq!(large.samples, small.samples);
    assert_eq!(large.player.phase, AnimationPlayerPhase::Running);
    assert_eq!(large.samples[0].node_id.as_str(), "second");
    assert_eq!(large.samples[0].sample.progress.get(), 5_000);
}

#[test]
fn declared_order_controls_equal_time_samples_and_events() {
    let plan = accepted(raw_plan(
        "root",
        vec![
            AnimationPlanNode::Parallel {
                id: node_id("root"),
                children: vec![node_id("z-first"), node_id("a-second")],
            },
            AnimationPlanNode::Clip {
                id: node_id("z-first"),
                clip: clip("clip.z", "target.z", 100),
            },
            AnimationPlanNode::Clip {
                id: node_id("a-second"),
                clip: clip("clip.a", "target.a", 100),
            },
        ],
        AnimationPlanLimits::default(),
    ));
    let started = start(&AnimationGroupPlayer::new(plan), 0);

    assert_eq!(started.samples[0].node_id.as_str(), "z-first");
    assert_eq!(started.samples[1].node_id.as_str(), "a-second");
    let child_starts: Vec<_> = started
        .events
        .iter()
        .filter(|event| event.kind == AnimationCompositionEventKind::ChildStarted)
        .collect();
    assert_eq!(
        child_starts[0].node_id.as_ref().unwrap().as_str(),
        "z-first"
    );
    assert_eq!(
        child_starts[1].node_id.as_ref().unwrap().as_str(),
        "a-second"
    );
}

#[test]
fn group_pause_resume_cancel_and_invalid_ticks_preserve_authority() {
    let started = start(&AnimationGroupPlayer::new(sequence_plan()), 10);
    let running = tick(&started.player, 60);
    let paused = reduce_animation_group(
        &running.player,
        AnimationPlayerInput::Pause {
            time: AnimationTime::from_millis(70),
        },
    );
    assert_eq!(paused.player.phase, AnimationPlayerPhase::Paused);

    let resumed = reduce_animation_group(
        &paused.player,
        AnimationPlayerInput::Resume {
            time: AnimationTime::from_millis(120),
        },
    );
    assert_eq!(resumed.player.elapsed().as_millis(), 60);
    assert_eq!(resumed.player.phase, AnimationPlayerPhase::Running);

    let cancelled = reduce_animation_group(
        &resumed.player,
        AnimationPlayerInput::Cancel {
            time: AnimationTime::from_millis(130),
        },
    );
    assert_eq!(cancelled.player.phase, AnimationPlayerPhase::Cancelled);
    assert!(cancelled.samples.is_empty());
    assert!(
        cancelled
            .events
            .iter()
            .any(|event| event.kind == AnimationCompositionEventKind::ChildCancelled)
    );

    let late_tick = tick(&cancelled.player, 140);
    assert_eq!(late_tick.player, cancelled.player);
    assert_eq!(
        late_tick.diagnostics[0].code,
        AnimationCompositionDiagnosticCode::InvalidTransition
    );
}

#[test]
fn reduced_motion_changes_schedule_before_evaluation() {
    let plan = accepted(raw_plan(
        "root",
        vec![
            AnimationPlanNode::Sequence {
                id: node_id("root"),
                children: vec![
                    node_id("snap"),
                    node_id("short"),
                    node_id("simple"),
                    node_id("noop"),
                ],
            },
            AnimationPlanNode::Clip {
                id: node_id("snap"),
                clip: clip("clip.snap", "target.snap", 100)
                    .with_reduced_motion(AnimationReducedMotionPolicy::Snap),
            },
            AnimationPlanNode::Clip {
                id: node_id("short"),
                clip: clip("clip.short", "target.short", 100)
                    .with_reduced_motion(AnimationReducedMotionPolicy::Shorten),
            },
            AnimationPlanNode::Clip {
                id: node_id("simple"),
                clip: clip("clip.simple", "target.simple", 100)
                    .with_reduced_motion(AnimationReducedMotionPolicy::Simplify),
            },
            AnimationPlanNode::Clip {
                id: node_id("noop"),
                clip: clip("clip.noop", "target.noop", 100)
                    .with_reduced_motion(AnimationReducedMotionPolicy::Noop),
            },
        ],
        AnimationPlanLimits::default(),
    ));
    let started = reduce_animation_group(
        &AnimationGroupPlayer::new(plan),
        AnimationPlayerInput::Start {
            time: AnimationTime::from_millis(0),
            motion_preference: AnimationMotionPreference::ReducedMotion,
        },
    );
    assert!(
        started
            .samples
            .iter()
            .any(|sample| sample.sample.effect_family == SNAP_FAMILY)
    );

    let at_short_end = tick(&started.player, 50);
    assert_eq!(at_short_end.samples[0].node_id.as_str(), "simple");
    assert_eq!(
        at_short_end.samples[0].sample.effect_family,
        "fade:simplified"
    );

    let completed = tick(&at_short_end.player, 150);
    assert_eq!(completed.player.phase, AnimationPlayerPhase::Completed);
    assert_eq!(completed.player.descendants().len(), 4);
}

#[test]
fn excessive_boundary_events_use_one_bounded_summary() {
    let limits = AnimationPlanLimits {
        events: 3,
        ..AnimationPlanLimits::default()
    };
    let plan = accepted(raw_plan(
        "root",
        vec![
            AnimationPlanNode::Parallel {
                id: node_id("root"),
                children: vec![node_id("a"), node_id("b"), node_id("c"), node_id("d")],
            },
            AnimationPlanNode::Clip {
                id: node_id("a"),
                clip: clip("clip.a", "target.a", 10),
            },
            AnimationPlanNode::Clip {
                id: node_id("b"),
                clip: clip("clip.b", "target.b", 10),
            },
            AnimationPlanNode::Clip {
                id: node_id("c"),
                clip: clip("clip.c", "target.c", 10),
            },
            AnimationPlanNode::Clip {
                id: node_id("d"),
                clip: clip("clip.d", "target.d", 10),
            },
        ],
        limits,
    ));
    let started = start(&AnimationGroupPlayer::new(plan), 0);

    assert_eq!(started.events.len(), 3);
    assert_eq!(
        started.events.last().unwrap().kind,
        AnimationCompositionEventKind::CrossingsSummarized
    );
    assert!(started.events.last().unwrap().count >= 1);
}

fn assert_code(validation: &AnimationPlanValidation, code: AnimationCompositionDiagnosticCode) {
    assert!(validation.plan.is_none());
    assert!(
        validation
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == code)
    );
}

#[test]
fn a_node_referenced_many_times_is_one_structure_limit_not_thousands_of_conflicts() {
    let validation = validate_animation_plan(raw_plan(
        "root",
        vec![
            AnimationPlanNode::Parallel {
                id: node_id("root"),
                children: vec![node_id("leaf"); 100],
            },
            AnimationPlanNode::Clip {
                id: node_id("leaf"),
                clip: clip("clip.leaf", "target.leaf", 50),
            },
        ],
        AnimationPlanLimits::default(),
    ));

    assert_code(
        &validation,
        AnimationCompositionDiagnosticCode::StructureLimit,
    );
    assert!(
        validation.diagnostics.len() <= 2,
        "{} diagnostics for a two-node plan",
        validation.diagnostics.len()
    );
}

#[test]
fn shared_subtrees_cannot_expand_exponentially_during_validation() {
    // n0 -> [n1, n1], n1 -> [n2, n2], ... a chain of 24 doublings is 2^24 leaves.
    let mut nodes = (0..24)
        .map(|index| AnimationPlanNode::Sequence {
            id: node_id(&format!("n{index}")),
            children: vec![node_id(&format!("n{}", index + 1)); 2],
        })
        .collect::<Vec<_>>();
    nodes.push(AnimationPlanNode::Clip {
        id: node_id("n24"),
        clip: clip("clip.leaf", "target.leaf", 10),
    });
    let plan = raw_plan(
        "n0",
        nodes,
        AnimationPlanLimits {
            depth: 32,
            ..AnimationPlanLimits::default()
        },
    );

    // Validation must stay proportional to the node count: expanding the shared
    // subtrees would materialise 2^24 leaves and never return.
    let validation = validate_animation_plan(plan);

    assert_code(
        &validation,
        AnimationCompositionDiagnosticCode::StructureLimit,
    );
}

#[test]
fn a_conflict_that_only_exists_under_reduced_motion_is_rejected() {
    // Full motion: x runs [1000, 1100) and y runs [500, 600), so no overlap. Under
    // reduced motion `a` shrinks to 500 ms and both start at 500.
    let validation = validate_animation_plan(raw_plan(
        "root",
        vec![
            AnimationPlanNode::Parallel {
                id: node_id("root"),
                children: vec![node_id("s1"), node_id("s2")],
            },
            AnimationPlanNode::Sequence {
                id: node_id("s1"),
                children: vec![node_id("a"), node_id("x")],
            },
            AnimationPlanNode::Sequence {
                id: node_id("s2"),
                children: vec![node_id("b"), node_id("y")],
            },
            AnimationPlanNode::Clip {
                id: node_id("a"),
                clip: clip("clip.a", "target.a", 1000)
                    .with_reduced_motion(AnimationReducedMotionPolicy::Shorten),
            },
            AnimationPlanNode::Clip {
                id: node_id("x"),
                clip: clip("clip.x", "target.shared", 100),
            },
            AnimationPlanNode::Clip {
                id: node_id("b"),
                clip: clip("clip.b", "target.b", 500),
            },
            AnimationPlanNode::Clip {
                id: node_id("y"),
                clip: clip("clip.y", "target.shared", 100),
            },
        ],
        AnimationPlanLimits::default(),
    ));

    assert_code(
        &validation,
        AnimationCompositionDiagnosticCode::SampleConflict,
    );
}

#[test]
fn cancelling_a_group_first_brings_its_children_up_to_the_cancel_time() {
    let started = start(&AnimationGroupPlayer::new(sequence_plan()), 0);
    let ticked = tick(&started.player, 50);

    let cancelled = reduce_animation_group(
        &ticked.player,
        AnimationPlayerInput::Cancel {
            time: AnimationTime::from_millis(150),
        },
    );

    let events: Vec<_> = cancelled
        .events
        .iter()
        .map(|event| {
            (
                event.node_id.as_ref().map(AnimationNodeId::as_str),
                event.kind,
            )
        })
        .collect();
    assert_eq!(
        events,
        vec![
            (Some("first"), AnimationCompositionEventKind::ChildCompleted),
            (Some("second"), AnimationCompositionEventKind::ChildStarted),
            (
                Some("second"),
                AnimationCompositionEventKind::ChildCancelled
            ),
            (None, AnimationCompositionEventKind::GroupCancelled),
        ]
    );
    let phases: Vec<_> = cancelled
        .player
        .descendants
        .iter()
        .map(|descendant| descendant.phase)
        .collect();
    assert_eq!(
        phases,
        vec![
            AnimationPlayerPhase::Completed,
            AnimationPlayerPhase::Cancelled
        ]
    );
}

#[test]
fn cancelling_after_the_end_of_the_plan_reports_completion() {
    let started = start(&AnimationGroupPlayer::new(sequence_plan()), 0);

    let cancelled = reduce_animation_group(
        &started.player,
        AnimationPlayerInput::Cancel {
            time: AnimationTime::from_millis(250),
        },
    );

    assert_eq!(cancelled.player.phase, AnimationPlayerPhase::Completed);
}
