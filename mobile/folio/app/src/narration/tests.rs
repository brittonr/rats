use super::sim::{first_failing, fixed_harness, harness, lifecycle_harness};
use super::{
    Anchor, ArmedSleep, Bug, Command, Fact, FocusPauseOrigin, FocusState, IdleState, LoadingWork,
    Message, Narration, Outcome, Phase, PlayerFact, SeekPauseKind, SleepState, SleepTimer,
    SwitchDeferral, Transport, UnderlyingPause, UserPauseOrigin, VoiceSwitchState,
};
use ratcore::hash::blake3_hex;
use rats_sim::harness::{
    Choice, Fixture, RunReport, ShrinkBudget, StopReason, TransitionDisposition, shrink,
};

const SEEDS: std::ops::Range<u64> = 0..4096;
const BUGS: [Bug; 8] = [
    Bug::FocusResumesAfterUserPause,
    Bug::LoadingPlayStartsOnDelivery,
    Bug::PausedSeekPublishesLoading,
    Bug::SwitchClearsPendingSeek,
    Bug::ReselectKeepsPendingSwitch,
    Bug::ReadHereKeepsPendingSeek,
    Bug::RolloverDropsTimeline,
    Bug::LoadingSkipsUnavailable,
];

#[test]
fn fixed_model_holds_every_invariant_for_every_bug_scenario() {
    for bug in BUGS {
        let harness = fixed_harness(bug);
        for seed in 0..256 {
            let report = harness.run_seeded(seed);
            assert!(
                !report.failed(),
                "fixed model failed {} at seed {seed}: {:?}",
                bug.name(),
                report.violation
            );
        }
    }
}

#[test]
fn every_historical_bug_mutant_reaches_its_invariant() {
    for bug in BUGS {
        let harness = harness(bug);
        let failure = first_failing(&harness, SEEDS)
            .unwrap_or_else(|| panic!("mutant {} is unreachable", bug.name()));
        assert_eq!(
            failure
                .violation
                .as_ref()
                .map(|violation| violation.invariant_id.as_str()),
            Some(expected_invariant(bug)),
            "wrong invariant for {}",
            bug.name()
        );
        let first = harness.replay(&failure.choices);
        let second = harness.replay(&failure.choices);
        assert_eq!(first.trace, second.trace);
        assert_eq!(first.trace_hash, failure.trace_hash);
    }
}

fn load_completed_after_pause(report: &RunReport<Narration>) -> bool {
    let Some(pause) = report
        .steps
        .iter()
        .position(|step| step.choice == Choice::DeliverMessage { index: 1 })
    else {
        return false;
    };
    report.steps[pause + 1..].iter().any(|step| {
        step.effect_label.as_deref() == Some("load-1")
            && step.disposition == TransitionDisposition::Accepted
    })
}

#[test]
fn focus_regain_with_a_pending_buffer_completion_never_resumes_after_user_pause() {
    let harness = lifecycle_harness();
    let mut saw_late_completion = false;
    for seed in 0..2048 {
        let report = harness.run_seeded(seed);
        assert!(
            !report.failed(),
            "lifecycle scenario failed at seed {seed}: {:?}",
            report.violation
        );
        assert!(
            !(report.model.is_user_paused() && report.model.phase() == Phase::Playing),
            "seed {seed} resumed a user-paused session"
        );
        saw_late_completion |= load_completed_after_pause(&report);
    }
    assert!(
        saw_late_completion,
        "no explored run delivered the pending load after the user pause"
    );
}

#[test]
fn background_foreground_and_late_completion_keep_a_user_pause() {
    let mut model = Narration::new();
    model.update(&Message::Play {
        request: 1,
        target: Anchor::new(0, 0, 0),
        count: 3,
        duration_ms: 7000,
    });
    model.update(&Message::Pause);
    assert!(model.is_user_paused());
    model.apply_fact(&Fact::Background);
    assert!(model.backgrounded);
    assert_eq!(model.phase(), Phase::Paused);
    model.apply_fact(&Fact::FocusLost);
    model.apply_fact(&Fact::FocusGain);
    assert_eq!(model.phase(), Phase::Paused, "focus regain resumed a pause");
    model.apply_fact(&Fact::Foreground);
    assert!(!model.backgrounded);
    let transition = model.player_fact(&PlayerFact {
        command: Command::Load {
            request: 1,
            target: Anchor::new(0, 0, 0),
            count: 3,
            duration_ms: 7000,
        },
        outcome: Outcome::Completed,
    });
    assert!(transition.accepted);
    assert_eq!(model.phase(), Phase::Paused, "late completion resumed a pause");
    assert!(model.is_user_paused());
}

#[test]
#[ignore = "writes checked-in fixtures from the shrinker"]
fn generate_regression_fixtures() {
    let directory = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("src")
        .join("narration")
        .join("fixtures");
    std::fs::create_dir_all(&directory).unwrap();
    let mut receipts = String::from("commit\tinvariant\tfixture_blake3\ttrace\tchoices\n");
    for bug in BUGS {
        let harness = harness(bug);
        let failure = first_failing(&harness, SEEDS)
            .unwrap_or_else(|| panic!("mutant {} is unreachable", bug.name()));
        let outcome = shrink(&harness, &failure, ShrinkBudget { max_replays: 4096 })
            .unwrap_or_else(|_| panic!("mutant {} did not shrink", bug.name()));
        let rendered = outcome.fixture.render();
        std::fs::write(directory.join(format!("{}.txt", bug.name())), &rendered).unwrap();
        receipts.push_str(&format!(
            "{}\t{}\t{}\t{}\t{}\n",
            bug.name(),
            expected_invariant(bug),
            blake3_hex(rendered.as_bytes()),
            outcome.fixture.trace_hash,
            outcome.fixture.choices.len()
        ));
    }
    std::fs::write(directory.join("receipts.tsv"), receipts).unwrap();
}

#[test]
fn regression_fixtures_are_shrinker_output_and_pass_on_the_fixed_model() {
    let receipts = include_str!("fixtures/receipts.tsv");
    let mut lines = receipts.lines();
    assert_eq!(
        lines.next(),
        Some("commit\tinvariant\tfixture_blake3\ttrace\tchoices")
    );
    let rows = lines.collect::<Vec<_>>();
    assert_eq!(
        rows.len(),
        BUGS.len(),
        "receipts.tsv must have one row per historical bug"
    );
    for (bug, receipt) in BUGS.into_iter().zip(rows) {
        let text = fixture_text(bug);
        let fixture = Fixture::parse(text).unwrap();
        assert_eq!(fixture.subject.id(), super::SUBJECT_ID);
        assert_eq!(
            fixture.subject.version(),
            format!("{}-mutant-{}", super::SUBJECT_VERSION, bug.name())
        );
        assert_eq!(fixture.invariant.as_str(), expected_invariant(bug));
        assert_eq!(fixture.render(), text, "fixture is not canonical");

        let fields: Vec<_> = receipt.split('\t').collect();
        assert_eq!(
            fields,
            [
                bug.name(),
                expected_invariant(bug),
                blake3_hex(text.as_bytes()).as_str(),
                fixture.trace_hash.as_str(),
                fixture.choices.len().to_string().as_str(),
            ]
        );

        let mutant = harness(bug);
        let replay = fixture
            .replay(&mutant)
            .unwrap_or_else(|error| panic!("{} fixture replay: {error}", bug.name()));
        assert_eq!(
            replay
                .violation
                .as_ref()
                .map(|violation| violation.invariant_id.as_str()),
            Some(expected_invariant(bug))
        );

        let fixed = fixed_harness(bug);
        let fixed_report = fixed.replay(&fixture.choices);
        assert!(
            !fixed_report.failed(),
            "{} still fails on the fixed model: {:?}",
            bug.name(),
            fixed_report.violation
        );
        assert!(
            !matches!(fixed_report.stop, StopReason::ChoiceRejected { .. }),
            "{} fixture does not replay on the fixed model: {:?}",
            bug.name(),
            fixed_report.stop
        );

        let failure = first_failing(&mutant, SEEDS)
            .unwrap_or_else(|| panic!("mutant {} is unreachable", bug.name()));
        let shrunk = shrink(&mutant, &failure, ShrinkBudget { max_replays: 4096 }).unwrap();
        assert_eq!(
            shrunk.fixture.render(),
            text,
            "{} fixture is not the shrinker's current output",
            bug.name()
        );
    }
}

fn fixture_text(bug: Bug) -> &'static str {
    match bug {
        Bug::FocusResumesAfterUserPause => include_str!("fixtures/af783d1.txt"),
        Bug::LoadingPlayStartsOnDelivery => include_str!("fixtures/7e04371.txt"),
        Bug::PausedSeekPublishesLoading => include_str!("fixtures/63607e1.txt"),
        Bug::SwitchClearsPendingSeek => include_str!("fixtures/f82f753.txt"),
        Bug::ReselectKeepsPendingSwitch => include_str!("fixtures/a1c295a.txt"),
        Bug::ReadHereKeepsPendingSeek => include_str!("fixtures/554cf20.txt"),
        Bug::RolloverDropsTimeline => include_str!("fixtures/fc4994d.txt"),
        Bug::LoadingSkipsUnavailable => include_str!("fixtures/3909763.txt"),
    }
}

fn expected_invariant(bug: Bug) -> &'static str {
    match bug {
        Bug::FocusResumesAfterUserPause => super::invariant::NO_UNREQUESTED_RESUME,
        Bug::LoadingPlayStartsOnDelivery => super::invariant::LOADING_PAUSE_HOLDS,
        Bug::PausedSeekPublishesLoading => super::invariant::PAUSED_SEEK_STAYS_PAUSED,
        Bug::SwitchClearsPendingSeek => super::invariant::SWITCH_DEFERS_TO_SEEK,
        Bug::ReselectKeepsPendingSwitch => super::invariant::RESELECT_CANCELS_SWITCH,
        Bug::ReadHereKeepsPendingSeek => super::invariant::READ_HERE_SETTLES,
        Bug::RolloverDropsTimeline => super::invariant::ROLLOVER_KEEPS_TIMELINE,
        Bug::LoadingSkipsUnavailable => super::invariant::LOADING_KEEPS_SKIPS,
    }
}

fn start_and_ready(model: &mut Narration) {
    let play = model.update(&Message::Play {
        request: 1,
        target: Anchor::new(0, 0, 0),
        count: 3,
        duration_ms: 7000,
    });
    assert!(play.accepted);
    assert!(matches!(
        model.transport,
        Transport::Loading(super::LoadingState {
            work: LoadingWork::Load(_),
            ..
        })
    ));
    let done = model.update(&Message::Player(PlayerFact {
        command: Command::Load {
            request: 1,
            target: Anchor::new(0, 0, 0),
            count: 3,
            duration_ms: 7000,
        },
        outcome: Outcome::Completed,
    }));
    assert!(done.accepted);
    assert!(matches!(model.transport, Transport::Playing(_)));
}

#[test]
fn adt_focus_pause_and_resume_lifecycle_distinguishes_playing_loading_and_user_pause() {
    let mut model = Narration::new();
    start_and_ready(&mut model);

    // Playing -> FocusLost -> FocusPaused(FromPlaying) -> FocusGain -> Playing.
    model.apply_fact(&Fact::FocusLost);
    assert!(matches!(
        model.transport,
        Transport::FocusPaused(super::FocusPausedState {
            origin: FocusPauseOrigin::FromPlaying,
            ..
        })
    ));
    assert_eq!(
        model.focus_state,
        FocusState::Lost {
            resume_on_gain: true
        }
    );
    assert!(model.is_paused_by_focus());
    assert!(!model.is_user_paused());

    model.apply_fact(&Fact::FocusGain);
    assert!(matches!(model.transport, Transport::Playing(_)));
    assert_eq!(model.focus_state, FocusState::Held);
    assert!(model.pulses.focus_resume_seen);
    assert!(!model.is_paused_by_focus());

    // Loading -> FocusLost -> FocusPaused(FromLoading) -> FocusGain -> Loading.
    let mut loading = Narration::new();
    loading.update(&Message::Play {
        request: 1,
        target: Anchor::new(0, 0, 0),
        count: 3,
        duration_ms: 7000,
    });
    loading.apply_fact(&Fact::FocusLost);
    assert!(matches!(
        loading.transport,
        Transport::FocusPaused(super::FocusPausedState {
            origin: FocusPauseOrigin::FromLoading,
            ..
        })
    ));
    assert!(!loading.is_paused_by_focus());
    assert!(loading.resume_after_focus());
    loading.apply_fact(&Fact::FocusGain);
    assert!(matches!(
        loading.transport,
        Transport::Loading(super::LoadingState {
            work: LoadingWork::Load(_),
            ..
        })
    ));

    // UserPause during FocusLost emits AbandonFocus and never resumes on FocusGain.
    model.apply_fact(&Fact::FocusLost);
    let pause = model.update(&Message::Pause);
    assert_eq!(pause.commands, vec![Command::AbandonFocus]);
    assert!(matches!(
        model.transport,
        Transport::UserPaused(super::UserPausedState {
            origin: UserPauseOrigin::Explicit,
            ..
        })
    ));
    assert_eq!(
        model.focus_state,
        FocusState::Lost {
            resume_on_gain: false
        }
    );
    model.apply_fact(&Fact::FocusGain);
    assert!(matches!(model.transport, Transport::UserPaused(_)));
    assert!(!model.pulses.focus_resume_seen);
}

#[test]
fn adt_seek_pause_retry_and_resume_lifecycle() {
    let mut model = Narration::new();
    // Negative: Seek and RetrySeek are rejected while Idle.
    assert!(
        !model
            .update(&Message::Seek {
                request: 1,
                target: Anchor::new(0, 1, 0),
            })
            .accepted
    );
    assert!(!model.update(&Message::RetrySeek).accepted);

    start_and_ready(&mut model);
    model.update(&Message::Pause);
    assert!(matches!(model.transport, Transport::UserPaused(_)));

    // Paused seek enters SeekPaused(PausedSeek) and stays Paused.
    let seek = model.update(&Message::Seek {
        request: 2,
        target: Anchor::new(0, 4, 8),
    });
    assert!(seek.accepted);
    assert_eq!(model.phase(), Phase::Paused);
    assert!(matches!(
        model.transport,
        Transport::SeekPaused(super::SeekPausedState {
            kind: SeekPauseKind::PausedSeek {
                resume_on_complete: false,
                ..
            },
            underlying: UnderlyingPause::User(UserPauseOrigin::Explicit),
            ..
        })
    ));

    // Failed seek moves to SeekPaused(FailedSeek), then RetrySeek re-arms PausedSeek.
    let failed = model.update(&Message::Player(PlayerFact {
        command: Command::Seek {
            request: 2,
            target: Anchor::new(0, 4, 8),
            count: 3,
            duration_ms: 7000,
        },
        outcome: Outcome::Failed {
            code: "network".into(),
        },
    }));
    assert!(failed.accepted);
    assert!(matches!(
        model.transport,
        Transport::SeekPaused(super::SeekPausedState {
            kind: SeekPauseKind::FailedSeek(_),
            ..
        })
    ));

    let retry = model.update(&Message::RetrySeek);
    assert!(retry.accepted);
    assert_eq!(
        retry.commands,
        vec![Command::RetrySeek {
            token: 2,
            target: Anchor::new(0, 4, 8),
            count: 3,
            duration_ms: 7000,
        }]
    );

    // Tapping Resume while the retry is in flight marks resume_on_complete = true.
    model.update(&Message::Resume);
    assert!(matches!(
        model.transport,
        Transport::SeekPaused(super::SeekPausedState {
            kind: SeekPauseKind::PausedSeek {
                resume_on_complete: true,
                ..
            },
            underlying: UnderlyingPause::None,
            ..
        })
    ));
    assert_eq!(model.phase(), Phase::Paused);

    // Completing the retried seek transitions directly to Playing.
    let completed = model.update(&Message::Player(PlayerFact {
        command: Command::RetrySeek {
            token: 2,
            target: Anchor::new(0, 4, 8),
            count: 3,
            duration_ms: 7000,
        },
        outcome: Outcome::Completed,
    }));
    assert!(completed.accepted);
    assert!(matches!(model.transport, Transport::Playing(_)));
    assert_eq!(model.confirmed, Some(Anchor::new(0, 4, 8)));
    assert_eq!(model.visible, model.confirmed);
}

#[test]
fn adt_voice_switch_deferral_speed_edit_and_reselect_cancellation() {
    let mut model = Narration::new();
    start_and_ready(&mut model);

    // Start an active seek, then request a voice switch -> Deferred(WaitingForSeek).
    model.update(&Message::Seek {
        request: 2,
        target: Anchor::new(1, 0, 0),
    });
    let deferred = model.update(&Message::SwitchVoice {
        voice: "harbor".into(),
        speed: 125,
    });
    assert!(deferred.accepted);
    assert!(deferred.commands.is_empty());
    assert!(matches!(
        model.voice_switch,
        VoiceSwitchState::Deferred {
            reason: SwitchDeferral::WaitingForSeek,
            ..
        }
    ));

    // SetSpeed updates the pending switch speed while still deferred.
    model.update(&Message::SetSpeed {
        voice: "harbor".into(),
        speed: 150,
    });
    assert_eq!(model.pending_switch().map(|s| s.speed), Some(150));

    // Reselecting the current voice cancels the deferred switch cleanly.
    let cancel = model.update(&Message::SwitchVoice {
        voice: "lantern".into(),
        speed: 110,
    });
    assert!(cancel.accepted);
    assert_eq!(model.voice_switch, VoiceSwitchState::None);
    assert_eq!(model.speed, 110);
    assert!(model.pulses.reselect_seen);

    // Request a new deferred switch and complete the seek -> emits PrepareSwitch.
    model.update(&Message::SwitchVoice {
        voice: "harbor".into(),
        speed: 140,
    });
    let settled = model.update(&Message::Player(PlayerFact {
        command: Command::Seek {
            request: 2,
            target: Anchor::new(1, 0, 0),
            count: 3,
            duration_ms: 7000,
        },
        outcome: Outcome::Completed,
    }));
    assert!(settled.accepted);
    assert!(matches!(model.voice_switch, VoiceSwitchState::Preparing(_)));
    assert_eq!(settled.commands.len(), 1);
    let Command::PrepareSwitch {
        voice,
        speed,
        target,
        ..
    } = &settled.commands[0]
    else {
        panic!("expected PrepareSwitch");
    };
    assert_eq!(voice, "harbor");
    assert_eq!(*speed, 140);
    assert_eq!(*target, Anchor::new(1, 0, 0));

    // Completing PrepareSwitch commits the new voice and clears VoiceSwitchState.
    let done = model.update(&Message::Player(PlayerFact {
        command: settled.commands[0].clone(),
        outcome: Outcome::Completed,
    }));
    assert!(done.accepted);
    assert_eq!(model.voice, "harbor");
    assert_eq!(model.speed, 140);
    assert_eq!(model.voice_switch, VoiceSwitchState::None);
}

#[test]
fn adt_sleep_timer_arming_expiry_and_idle_rejection() {
    let mut model = Narration::new();
    // Negative: arming a sleep timer while Idle is rejected.
    assert!(
        !model
            .update(&Message::Sleep {
                timer: SleepTimer::Min15,
            })
            .accepted
    );
    assert_eq!(model.sleep_timer(), SleepTimer::Off);

    start_and_ready(&mut model);
    let armed = model.update(&Message::Sleep {
        timer: SleepTimer::Min30,
    });
    assert!(armed.accepted);
    assert_eq!(armed.commands, vec![Command::Sleep(SleepTimer::Min30)]);
    assert_eq!(model.sleep_timer(), SleepTimer::Min30);
    assert!(matches!(
        model.transport,
        Transport::Playing(super::Session {
            sleep: SleepState::Armed(ArmedSleep::Min30),
            ..
        })
    ));

    // Sleep expiry transitions Playing -> UserPaused and disarms sleep timer.
    let expired = model.update(&Message::Player(PlayerFact {
        command: Command::Sleep(SleepTimer::Min30),
        outcome: Outcome::Completed,
    }));
    assert!(expired.accepted);
    assert!(matches!(model.transport, Transport::UserPaused(_)));
    assert_eq!(model.sleep_timer(), SleepTimer::Off);
    assert!(model.pulses.sleep_expired_seen);
}

#[test]
fn adt_stop_and_skip_enforce_idle_reset_invariants() {
    let mut model = Narration::new();
    start_and_ready(&mut model);

    // Chapter skip while playing keeps timeline and enters Loading.
    let skip = model.update(&Message::SkipChapter { forward: true });
    assert!(skip.accepted);
    assert!(matches!(model.transport, Transport::Loading(_)));
    assert!(model.rollover().is_some());
    assert!(model.timeline().is_some());

    // Arm sleep + deferred switch, then Stop -> everything resets to clean Idle.
    model.update(&Message::Sleep {
        timer: SleepTimer::ChapterEnd,
    });
    model.update(&Message::SwitchVoice {
        voice: "harbor".into(),
        speed: 120,
    });
    let stop = model.update(&Message::Stop);
    assert!(stop.accepted);
    assert_eq!(
        model.transport,
        Transport::Idle(IdleState::Stopped { user_paused: false })
    );
    assert!(!model.is_active());
    assert_eq!(model.phase(), Phase::Stopped);
    assert_eq!(model.voice_switch, VoiceSwitchState::None);
    assert_eq!(model.sleep_timer(), SleepTimer::Off);
    assert!(model.pending_load().is_none());
    assert!(model.pending_seek().is_none());
    assert!(model.failed_seek().is_none());
    assert!(model.rollover().is_none());
    assert!(model.timeline().is_none());
    assert!(!model.is_paused_by_focus());
    assert!(!model.is_user_paused());
}
