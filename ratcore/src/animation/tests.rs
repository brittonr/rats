use super::*;

const ANIMATION_FADE_IN: &str = "animation.fade-in";
const ANIMATION_HIGHLIGHT: &str = "animation.highlight";
const ANIMATION_SLIDE: &str = "animation.slide";
const TARGET_COMMAND_ROW: &str = "command-row";
const TARGET_STATUS_BADGE: &str = "status-badge";
const DURATION_MS: u32 = 500;
const HALF_ELAPSED_MS: u32 = 250;
const PAST_END_ELAPSED_MS: u32 = 900;
const ZERO_DURATION_MS: u32 = 0;
const EXPECTED_HALF_PROGRESS: u32 = 5_000;
const EXPECTED_QUAD_IN_HALF_PROGRESS: u32 = 2_500;
const EXPECTED_SHORTENED_FULL_PROGRESS: u32 = 10_000;
const EMPTY_ANIMATION_ID: &str = "";
const EMPTY_TARGET: &str = "";
const UNKNOWN_EASING: &str = "spring";
const UNKNOWN_EFFECT: &str = "sparkle";
const UNSUPPORTED_PLAYBACK: &str = "infinite";
const FIXTURE_ANIMATION: &str = "animation.parity.fade";
const SUBWAYRAT_ARTIFACT: &str = "docs/generated/animation/fade.subwayrat.txt";
const METEORITE_ARTIFACT: &str = "docs/generated/animation/fade.meteorite.html";
const DIVERGENCE_REASON: &str =
    "terminal cells and CSS transitions differ visually but share logical state";
const HASH_HEX_LENGTH: usize = 64;

fn intent(id: &str, effect: &str, target: &str, duration_ms: u32) -> AnimationIntent {
    AnimationIntent::new(
        id,
        effect,
        target,
        Duration::from_millis(u64::from(duration_ms)),
    )
    .expect("test intent duration is positive")
}

fn advance(model: &AnimationIntent, elapsed_ms: u32, reduced: bool) -> AnimationProgress {
    advance_animation(model, Duration::from_millis(u64::from(elapsed_ms)), reduced)
}

#[test]
fn duration_and_progress_boundaries_are_typed() {
    let model = intent(
        ANIMATION_FADE_IN,
        EFFECT_FADE,
        TARGET_COMMAND_ROW,
        DURATION_MS,
    )
    .with_delay(Duration::from_millis(10));
    assert_eq!(model.duration(), Duration::from_millis(500));
    assert_eq!(model.delay(), Duration::from_millis(10));
    assert_eq!(
        NormalizedAnimationProgress::try_new(10_001),
        Err(AnimationProgressError { value: 10_001 })
    );
}

#[test]
fn reducer_advances_timeline_from_explicit_elapsed_input() {
    let model = intent(
        ANIMATION_FADE_IN,
        EFFECT_FADE,
        TARGET_COMMAND_ROW,
        DURATION_MS,
    );
    let progress = advance(&model, HALF_ELAPSED_MS, false);

    assert!(
        progress.is_valid(),
        "diagnostics: {:?}",
        progress.diagnostics
    );
    assert_eq!(progress.animation_id, ANIMATION_FADE_IN);
    assert_eq!(progress.progress.get(), EXPECTED_HALF_PROGRESS);
    assert!(!progress.completed);
    assert_eq!(progress.emitted_effects.len(), 1);
    assert_eq!(progress.emitted_effects[0].effect_family, EFFECT_FADE);
    assert_eq!(progress.emitted_effects[0].target_scope, TARGET_COMMAND_ROW);
}

#[test]
fn reducer_applies_named_easing_without_clocks() {
    let model = intent(
        ANIMATION_HIGHLIGHT,
        EFFECT_HIGHLIGHT,
        TARGET_STATUS_BADGE,
        DURATION_MS,
    )
    .with_easing(EASING_QUAD_IN);
    let progress = advance(&model, HALF_ELAPSED_MS, false);

    assert!(
        progress.is_valid(),
        "diagnostics: {:?}",
        progress.diagnostics
    );
    assert_eq!(progress.progress.get(), EXPECTED_QUAD_IN_HALF_PROGRESS);
}

#[test]
fn easing_cannot_complete_the_timeline_before_its_duration_has_elapsed() {
    // Quad-out reaches full progress while 0.9% of the timeline is still left.
    let model = intent(
        ANIMATION_HIGHLIGHT,
        EFFECT_HIGHLIGHT,
        TARGET_STATUS_BADGE,
        1_000,
    )
    .with_easing(EASING_QUAD_OUT);

    assert!(!advance(&model, 991, false).completed);
    assert!(advance(&model, 1_000, false).completed);
}

#[test]
fn validation_rejects_malformed_animation_inputs() {
    let duplicate = intent(
        ANIMATION_FADE_IN,
        EFFECT_FADE,
        TARGET_COMMAND_ROW,
        DURATION_MS,
    );
    assert_eq!(
        RawAnimationTiming {
            duration_ms: ZERO_DURATION_MS,
            delay_ms: 10,
        }
        .validate(),
        Err(AnimationTimingError::ZeroDuration)
    );
    let missing_target = intent(EMPTY_ANIMATION_ID, EFFECT_FADE, EMPTY_TARGET, DURATION_MS);
    let unknown_easing = intent(
        "animation.bad-easing",
        EFFECT_FADE,
        TARGET_COMMAND_ROW,
        DURATION_MS,
    )
    .with_easing(UNKNOWN_EASING);
    let unsupported_effect = intent(
        "animation.unsupported-effect",
        UNKNOWN_EFFECT,
        TARGET_COMMAND_ROW,
        DURATION_MS,
    );
    let unsupported_playback = intent(
        "animation.unsupported-playback",
        EFFECT_FADE,
        TARGET_COMMAND_ROW,
        DURATION_MS,
    )
    .with_playback_policy(UNSUPPORTED_PLAYBACK);

    let report = validate_animation_intents(&[
        duplicate.clone(),
        duplicate,
        missing_target,
        unknown_easing,
        unsupported_effect,
        unsupported_playback,
    ]);

    assert!(!report.is_valid());
    assert_diagnostic(
        &report.diagnostics,
        AnimationDiagnosticCode::DuplicateAnimationId,
    );
    assert_diagnostic(
        &report.diagnostics,
        AnimationDiagnosticCode::MissingRequiredField,
    );
    assert_diagnostic(&report.diagnostics, AnimationDiagnosticCode::UnknownEasing);
    assert_diagnostic(
        &report.diagnostics,
        AnimationDiagnosticCode::UnsupportedEffectFamily,
    );
    assert_diagnostic(
        &report.diagnostics,
        AnimationDiagnosticCode::UnsupportedPlaybackPolicy,
    );
}

#[test]
fn renderer_adapters_preserve_shared_animation_identity() {
    let model = intent(
        ANIMATION_FADE_IN,
        EFFECT_FADE,
        TARGET_COMMAND_ROW,
        DURATION_MS,
    );
    let progress = advance(&model, HALF_ELAPSED_MS, false);
    let subwayrat = project_animation(&progress, AnimationRendererAdapter::SubwayratTachyonFx);
    let meteorite = project_animation(&progress, AnimationRendererAdapter::MeteoriteCss);

    assert!(
        subwayrat.is_valid(),
        "diagnostics: {:?}",
        subwayrat.diagnostics
    );
    assert!(
        meteorite.is_valid(),
        "diagnostics: {:?}",
        meteorite.diagnostics
    );
    assert_eq!(subwayrat.requests[0].animation_id, ANIMATION_FADE_IN);
    assert_eq!(meteorite.requests[0].animation_id, ANIMATION_FADE_IN);
    assert_eq!(
        subwayrat.requests[0].progress,
        meteorite.requests[0].progress
    );
    assert!(subwayrat.requests[0].implementation.contains("tachyonfx"));
    assert!(meteorite.requests[0].implementation.contains("css"));
}

#[test]
fn renderer_adapters_fail_closed_for_missing_support() {
    let slide = intent(
        ANIMATION_SLIDE,
        EFFECT_SLIDE,
        TARGET_COMMAND_ROW,
        DURATION_MS,
    );
    let progress = advance(&slide, HALF_ELAPSED_MS, false);
    let subwayrat = project_animation(&progress, AnimationRendererAdapter::SubwayratTachyonFx);
    let missing = project_animation(&progress, AnimationRendererAdapter::Missing);

    assert!(!subwayrat.is_valid());
    assert!(subwayrat.requests.is_empty());
    assert_diagnostic(
        &subwayrat.diagnostics,
        AnimationDiagnosticCode::MissingAdapterSupport,
    );
    assert!(!missing.is_valid());
    assert_diagnostic(
        &missing.diagnostics,
        AnimationDiagnosticCode::MissingAdapterSupport,
    );
}

#[test]
fn reduced_motion_snap_and_noop_are_deterministic() {
    let snap = intent(
        ANIMATION_FADE_IN,
        EFFECT_FADE,
        TARGET_COMMAND_ROW,
        DURATION_MS,
    )
    .with_reduced_motion(REDUCED_SNAP);
    let noop = intent(
        ANIMATION_HIGHLIGHT,
        EFFECT_HIGHLIGHT,
        TARGET_STATUS_BADGE,
        DURATION_MS,
    )
    .with_reduced_motion(REDUCED_NOOP);

    let snapped = advance(&snap, HALF_ELAPSED_MS, true);
    let nooped = advance(&noop, HALF_ELAPSED_MS, true);

    assert_eq!(snapped.progress, FULL_PROGRESS);
    assert!(snapped.completed);
    assert_eq!(snapped.emitted_effects[0].effect_family, SNAP_FAMILY);
    assert_eq!(nooped.progress, FULL_PROGRESS);
    assert!(nooped.completed);
    assert!(nooped.emitted_effects.is_empty());
    assert_diagnostic(
        &nooped.diagnostics,
        AnimationDiagnosticCode::ReducedMotionNoop,
    );
}

#[test]
fn reduced_motion_shorten_completes_without_renderer_specific_state() {
    let model = intent(
        ANIMATION_FADE_IN,
        EFFECT_FADE,
        TARGET_COMMAND_ROW,
        DURATION_MS,
    )
    .with_reduced_motion(REDUCED_SHORTEN);
    let progress = advance(&model, HALF_ELAPSED_MS, true);

    assert_eq!(progress.progress.get(), EXPECTED_SHORTENED_FULL_PROGRESS);
    assert!(progress.completed);
}

#[test]
fn projection_evidence_hashes_shared_and_renderer_artifacts() {
    let model = intent(
        ANIMATION_FADE_IN,
        EFFECT_FADE,
        TARGET_COMMAND_ROW,
        DURATION_MS,
    );
    let progress = advance(&model, PAST_END_ELAPSED_MS, false);
    let subwayrat = project_animation(&progress, AnimationRendererAdapter::SubwayratTachyonFx);
    let meteorite = project_animation(&progress, AnimationRendererAdapter::MeteoriteCss);

    let terminal_evidence = animation_projection_evidence(
        FIXTURE_ANIMATION,
        &subwayrat,
        SUBWAYRAT_ARTIFACT,
        DIVERGENCE_REASON,
    );
    let dom_evidence = animation_projection_evidence(
        FIXTURE_ANIMATION,
        &meteorite,
        METEORITE_ARTIFACT,
        DIVERGENCE_REASON,
    );

    assert_eq!(terminal_evidence.shared_state_hash.len(), HASH_HEX_LENGTH);
    assert_eq!(dom_evidence.logical_snapshot_hash.len(), HASH_HEX_LENGTH);
    assert_eq!(terminal_evidence.fixture_id, FIXTURE_ANIMATION);
    assert_eq!(dom_evidence.fixture_id, FIXTURE_ANIMATION);
    assert_ne!(terminal_evidence.artifact_hash, dom_evidence.artifact_hash);
}

fn player_clip() -> AnimationClip {
    AnimationClip::new(
        AnimationId::try_new("animation.runtime").expect("animation ID is nonempty"),
        AnimationTargetId::try_new("runtime-target").expect("target ID is nonempty"),
        EFFECT_FADE,
        AnimationDuration::try_millis(100).expect("duration is positive"),
    )
    .expect("effect family is nonempty")
}

#[test]
fn player_typed_contract_keeps_identity_and_time_roles_distinct() {
    let animation_id = AnimationId::try_new("animation.typed").expect("animation ID is valid");
    let target_id = AnimationTargetId::try_new("target.typed").expect("target ID is valid");
    let clip = AnimationClip::new(
        animation_id.clone(),
        target_id.clone(),
        EFFECT_HIGHLIGHT,
        AnimationDuration::try_millis(250).expect("duration is positive"),
    )
    .expect("clip is valid")
    .with_delay(AnimationDelay::from_millis(10))
    .with_easing(AnimationEasing::QuadOut);
    let player = AnimationPlayer::new(clip.clone());

    assert_eq!(clip.animation_id, animation_id);
    assert_eq!(clip.target_id, target_id);
    assert_eq!(clip.delay.as_millis(), 10);
    assert_eq!(player.phase, AnimationPlayerPhase::Idle);
    assert_eq!(player.accepted_time(), AnimationTime::from_millis(0));
    assert_eq!(
        AnimationId::try_new(""),
        Err(AnimationIdentityError {
            subject: "animation_id"
        })
    );
    assert_eq!(
        AnimationPlayback::repeat(0, AnimationDirection::Forward),
        Err(AnimationPlaybackError::ZeroIterations)
    );
}

#[test]
fn player_reducer_lifecycle_is_pure_and_schedules_work() {
    let clip = player_clip().with_delay(AnimationDelay::from_millis(20));
    let idle = AnimationPlayer::new(clip);
    let started = reduce_animation_player(
        &idle,
        AnimationPlayerInput::Start {
            time: AnimationTime::from_millis(5),
            motion_preference: AnimationMotionPreference::FullMotion,
        },
    );

    assert!(started.is_valid(), "diagnostics: {:?}", started.diagnostics);
    assert_eq!(started.player.phase, AnimationPlayerPhase::Delayed);
    assert_eq!(
        started.schedule_intent,
        AnimationScheduleIntent::WakeAt(AnimationTime::from_millis(25))
    );
    assert_eq!(started.samples[0].progress, ZERO_PROGRESS);

    let running = reduce_animation_player(
        &started.player,
        AnimationPlayerInput::Tick {
            time: AnimationTime::from_millis(75),
        },
    );
    assert_eq!(running.player.phase, AnimationPlayerPhase::Running);
    assert_eq!(running.samples[0].progress.get(), 5_000);
    assert_eq!(running.schedule_intent, AnimationScheduleIntent::Continue);

    let paused = reduce_animation_player(
        &running.player,
        AnimationPlayerInput::Pause {
            time: AnimationTime::from_millis(80),
        },
    );
    assert_eq!(paused.player.phase, AnimationPlayerPhase::Paused);
    assert_eq!(paused.schedule_intent, AnimationScheduleIntent::NoWork);

    let resumed = reduce_animation_player(
        &paused.player,
        AnimationPlayerInput::Resume {
            time: AnimationTime::from_millis(120),
        },
    );
    assert_eq!(resumed.player.phase, AnimationPlayerPhase::Running);
    assert!(resumed.events.contains(&AnimationLifecycleEvent::Resumed {
        time: AnimationTime::from_millis(120)
    }));

    let cancelled = reduce_animation_player(
        &resumed.player,
        AnimationPlayerInput::Cancel {
            time: AnimationTime::from_millis(130),
        },
    );
    assert_eq!(cancelled.player.phase, AnimationPlayerPhase::Cancelled);
    assert!(cancelled.samples.is_empty());
}

#[test]
fn player_rejects_time_regression_and_invalid_transitions_without_state_loss() {
    let idle = AnimationPlayer::new(player_clip());
    let started = reduce_animation_player(
        &idle,
        AnimationPlayerInput::Start {
            time: AnimationTime::from_millis(10),
            motion_preference: AnimationMotionPreference::FullMotion,
        },
    );
    let regressed = reduce_animation_player(
        &started.player,
        AnimationPlayerInput::Tick {
            time: AnimationTime::from_millis(9),
        },
    );
    assert_eq!(regressed.player, started.player);
    assert!(regressed.samples.is_empty());
    assert_diagnostic(
        &regressed.diagnostics,
        AnimationDiagnosticCode::TimeRegression,
    );

    let invalid = reduce_animation_player(
        &started.player,
        AnimationPlayerInput::Start {
            time: AnimationTime::from_millis(11),
            motion_preference: AnimationMotionPreference::FullMotion,
        },
    );
    assert_eq!(invalid.player, started.player);
    assert_diagnostic(
        &invalid.diagnostics,
        AnimationDiagnosticCode::InvalidTransition,
    );
}

#[test]
fn player_sampling_completes_from_timeline_before_easing() {
    let clip = player_clip().with_easing(AnimationEasing::QuadIn);
    let idle = AnimationPlayer::new(clip);
    let started = reduce_animation_player(
        &idle,
        AnimationPlayerInput::Start {
            time: AnimationTime::from_millis(0),
            motion_preference: AnimationMotionPreference::FullMotion,
        },
    );
    let midpoint = reduce_animation_player(
        &started.player,
        AnimationPlayerInput::Tick {
            time: AnimationTime::from_millis(50),
        },
    );
    assert_eq!(midpoint.samples[0].progress.get(), 2_500);

    let completed = reduce_animation_player(
        &midpoint.player,
        AnimationPlayerInput::Tick {
            time: AnimationTime::from_millis(100),
        },
    );
    assert_eq!(completed.player.phase, AnimationPlayerPhase::Completed);
    assert_eq!(completed.samples[0].progress, FULL_PROGRESS);
    assert!(
        completed
            .events
            .contains(&AnimationLifecycleEvent::Completed {
                time: AnimationTime::from_millis(100)
            })
    );
}

#[test]
fn finite_playback_emits_bounded_iteration_events_in_stable_order() {
    let playback = AnimationPlayback::repeat(10, AnimationDirection::PingPong)
        .expect("repeat count is positive");
    let clip = player_clip().with_playback(playback);
    let idle = AnimationPlayer::new(clip);
    let started = reduce_animation_player(
        &idle,
        AnimationPlayerInput::Start {
            time: AnimationTime::from_millis(0),
            motion_preference: AnimationMotionPreference::FullMotion,
        },
    );
    let crossed = reduce_animation_player(
        &started.player,
        AnimationPlayerInput::Tick {
            time: AnimationTime::from_millis(950),
        },
    );

    assert_eq!(crossed.player.completed_iterations(), 9);
    assert_eq!(crossed.samples[0].iteration, 9);
    assert_eq!(crossed.samples[0].direction, AnimationDirection::Reverse);
    assert_eq!(crossed.samples[0].progress.get(), 5_000);
    assert_eq!(
        crossed.events[0],
        AnimationLifecycleEvent::IterationCompleted { iteration: 1 }
    );
    assert!(
        crossed
            .events
            .contains(&AnimationLifecycleEvent::IterationsSkipped { count: 2 })
    );
    assert!(crossed.events.len() <= PLAYER_EVENT_LIMIT);
}

#[test]
fn runtime_motion_preference_policies_are_deterministic() {
    let simplify = player_clip().with_reduced_motion(AnimationReducedMotionPolicy::Simplify);
    let shortened = player_clip().with_reduced_motion(AnimationReducedMotionPolicy::Shorten);
    let snap = player_clip().with_reduced_motion(AnimationReducedMotionPolicy::Snap);
    let noop = player_clip().with_reduced_motion(AnimationReducedMotionPolicy::Noop);

    let simplify_started = reduce_animation_player(
        &AnimationPlayer::new(simplify),
        AnimationPlayerInput::Start {
            time: AnimationTime::from_millis(0),
            motion_preference: AnimationMotionPreference::ReducedMotion,
        },
    );
    assert_eq!(simplify_started.samples[0].effect_family, "fade:simplified");

    let shortened_started = reduce_animation_player(
        &AnimationPlayer::new(shortened),
        AnimationPlayerInput::Start {
            time: AnimationTime::from_millis(0),
            motion_preference: AnimationMotionPreference::ReducedMotion,
        },
    );
    let shortened_midpoint = reduce_animation_player(
        &shortened_started.player,
        AnimationPlayerInput::Tick {
            time: AnimationTime::from_millis(50),
        },
    );
    assert_eq!(
        shortened_midpoint.player.phase,
        AnimationPlayerPhase::Completed
    );
    assert_eq!(shortened_midpoint.samples[0].progress, FULL_PROGRESS);

    let snapped = reduce_animation_player(
        &AnimationPlayer::new(snap),
        AnimationPlayerInput::Start {
            time: AnimationTime::from_millis(0),
            motion_preference: AnimationMotionPreference::ReducedMotion,
        },
    );
    assert_eq!(snapped.player.phase, AnimationPlayerPhase::Completed);
    assert_eq!(snapped.samples[0].effect_family, SNAP_FAMILY);

    let nooped = reduce_animation_player(
        &AnimationPlayer::new(noop),
        AnimationPlayerInput::Start {
            time: AnimationTime::from_millis(0),
            motion_preference: AnimationMotionPreference::ReducedMotion,
        },
    );
    assert_eq!(nooped.player.phase, AnimationPlayerPhase::Completed);
    assert!(nooped.samples.is_empty());
    assert_diagnostic(
        &nooped.diagnostics,
        AnimationDiagnosticCode::ReducedMotionNoop,
    );
}

fn assert_diagnostic(diagnostics: &[AnimationDiagnostic], code: AnimationDiagnosticCode) {
    assert!(diagnostics.iter().any(|diagnostic| diagnostic.code == code));
}

#[test]
fn pause_reports_the_iterations_it_crossed() {
    let playback = AnimationPlayback::repeat(3, AnimationDirection::Forward)
        .expect("repeat count is positive");
    let started = reduce_animation_player(
        &AnimationPlayer::new(player_clip().with_playback(playback)),
        AnimationPlayerInput::Start {
            time: AnimationTime::from_millis(0),
            motion_preference: AnimationMotionPreference::FullMotion,
        },
    );

    let paused = reduce_animation_player(
        &started.player,
        AnimationPlayerInput::Pause {
            time: AnimationTime::from_millis(150),
        },
    );

    assert_eq!(paused.player.completed_iterations(), 1);
    assert_eq!(
        paused.events,
        vec![
            AnimationLifecycleEvent::IterationCompleted { iteration: 1 },
            AnimationLifecycleEvent::Paused {
                time: AnimationTime::from_millis(150)
            },
        ]
    );
}

#[test]
fn a_reduced_motion_change_made_while_paused_applies_when_the_player_resumes() {
    for (policy, expected_family) in [
        (AnimationReducedMotionPolicy::Snap, Some(SNAP_FAMILY)),
        (AnimationReducedMotionPolicy::Noop, None),
    ] {
        let clip = player_clip().with_reduced_motion(policy);
        let started = reduce_animation_player(
            &AnimationPlayer::new(clip),
            AnimationPlayerInput::Start {
                time: AnimationTime::from_millis(0),
                motion_preference: AnimationMotionPreference::FullMotion,
            },
        );
        let paused = reduce_animation_player(
            &started.player,
            AnimationPlayerInput::Pause {
                time: AnimationTime::from_millis(10),
            },
        );
        let preferred = reduce_animation_player(
            &paused.player,
            AnimationPlayerInput::MotionPreferenceChanged {
                time: AnimationTime::from_millis(20),
                motion_preference: AnimationMotionPreference::ReducedMotion,
            },
        );

        let resumed = reduce_animation_player(
            &preferred.player,
            AnimationPlayerInput::Resume {
                time: AnimationTime::from_millis(30),
            },
        );

        assert_eq!(
            resumed.player.phase,
            AnimationPlayerPhase::Completed,
            "{policy:?}"
        );
        assert_eq!(
            resumed
                .samples
                .first()
                .map(|sample| sample.effect_family.as_str()),
            expected_family,
            "{policy:?}"
        );
    }
}
