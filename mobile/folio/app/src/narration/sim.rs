//! Deterministic-simulation adapter for the narration model.
//!
//! This module is test-only: `rats-sim` is a dev-dependency of the reader and
//! never enters the shipped decision model.

use rats_sim::harness::{
    EffectDelivery, EffectOutcome, Harness, Invariant, Observation, RunReport, Scenario,
    Scheduled, SimSubject, SubjectIdentity, Transition as SimTransition, TransitionDisposition,
};

use super::{
    Anchor, Bug, Command, Fact, Message, Narration, Outcome, Phase, PlayerFact, SleepTimer,
    invariant,
};

/// A named bug scenario supplied to the harness.
#[derive(Clone)]
pub struct Plan {
    /// Scenario value.
    pub scenario: Scenario<Message, Fact>,
}

fn play() -> Message {
    Message::Play {
        request: 1,
        target: Anchor::new(0, 0, 0),
        count: 3,
        duration_ms: 7000,
    }
}

fn seek(request: u64, spine: usize) -> Message {
    Message::Seek {
        request,
        target: Anchor::new(spine, 2, 3),
    }
}

fn at<T>(tick: u64, value: T) -> Scheduled<T> {
    Scheduled::new(tick, value)
}

/// Returns the scenario that exercises one historical bug.
#[must_use]
pub fn plan(bug: Bug) -> Plan {
    let (messages, facts) = match bug {
        Bug::FocusResumesAfterUserPause => (
            vec![at(0, play()), at(1, Message::Pause)],
            vec![at(0, Fact::FocusLost), at(2, Fact::FocusGain)],
        ),
        Bug::LoadingPlayStartsOnDelivery => (
            vec![at(0, play()), at(1, Message::MediaPlayPause)],
            Vec::new(),
        ),
        Bug::PausedSeekPublishesLoading => (
            vec![at(0, play()), at(1, Message::Pause), at(2, seek(2, 1))],
            Vec::new(),
        ),
        Bug::SwitchClearsPendingSeek => (
            vec![
                at(0, play()),
                at(1, Message::Pause),
                at(2, seek(2, 1)),
                at(
                    3,
                    Message::SwitchVoice {
                        voice: "harbor".to_string(),
                        speed: 150,
                    },
                ),
            ],
            Vec::new(),
        ),
        Bug::ReselectKeepsPendingSwitch => (
            vec![
                at(0, play()),
                at(
                    1,
                    Message::SwitchVoice {
                        voice: "harbor".to_string(),
                        speed: 150,
                    },
                ),
                at(
                    2,
                    Message::SwitchVoice {
                        voice: "lantern".to_string(),
                        speed: 100,
                    },
                ),
            ],
            Vec::new(),
        ),
        Bug::ReadHereKeepsPendingSeek => (
            vec![at(0, play()), at(1, seek(2, 1)), at(2, Message::ReadHere)],
            Vec::new(),
        ),
        Bug::RolloverDropsTimeline => (
            vec![at(0, play())],
            vec![at(1, Fact::ChapterEnded { duration_ms: 7000 })],
        ),
        Bug::LoadingSkipsUnavailable => (
            vec![at(0, play())],
            vec![at(1, Fact::ChapterEnded { duration_ms: 7000 })],
        ),
    };
    Plan {
        scenario: Scenario::new(messages, facts),
    }
}

fn disposition(accepted: bool) -> TransitionDisposition {
    if accepted {
        TransitionDisposition::Accepted
    } else {
        TransitionDisposition::Rejected
    }
}

fn observation(model: &Narration) -> Observation {
    let anchor = |value: Option<Anchor>| {
        value.map_or_else(|| "-".to_string(), |anchor| {
            format!("{}:{}:{}", anchor.spine, anchor.block, anchor.offset)
        })
    };
    let seek = model
        .pending_seek()
        .map_or_else(|| "-".to_string(), |seek| {
            format!("{}:{}:{}", seek.request, seek.target.spine, seek.target.block)
        });
    let failed = model
        .failed_seek()
        .map_or_else(|| "-".to_string(), |failed| {
            format!("{}:{}", failed.token, failed.target.spine)
        });
    let timeline = model
        .timeline()
        .map_or_else(|| "-".to_string(), |timeline| {
            format!(
                "{}:{}:{}",
                timeline.token, timeline.spine, timeline.duration_ms
            )
        });
    let switch = model
        .pending_switch()
        .map_or_else(|| "-".to_string(), |switch| {
            format!("{}:{}", switch.voice, switch.speed)
        });
    let rollover = model
        .rollover()
        .map_or_else(|| "-".to_string(), |rollover| {
            format!("{}:{}", rollover.from, rollover.to)
        });
    let chapter = model
        .chapter()
        .map_or_else(|| "-".to_string(), |chapter| {
            format!("{}:{}:{}", chapter.spine, chapter.count, chapter.duration_ms)
        });
    Observation::new([
        ("phase".to_string(), model.phase().as_str().to_string()),
        ("active".to_string(), model.is_active().to_string()),
        ("user_paused".to_string(), model.is_user_paused().to_string()),
        (
            "focus".to_string(),
            match model.focus() {
                super::Focus::Held => "held".to_string(),
                super::Focus::Lost => "lost".to_string(),
            },
        ),
        (
            "paused_by_focus".to_string(),
            model.is_paused_by_focus().to_string(),
        ),
        (
            "resume_after_focus".to_string(),
            model.resume_after_focus().to_string(),
        ),
        ("paused_seek".to_string(), model.is_paused_seek().to_string()),
        (
            "resume_after_seek".to_string(),
            model.resume_after_seek().to_string(),
        ),
        ("pending_seek".to_string(), seek),
        ("failed_seek".to_string(), failed),
        ("confirmed".to_string(), anchor(model.confirmed)),
        ("visible".to_string(), anchor(model.visible)),
        (
            "confirmed_request".to_string(),
            model.confirmed_request.to_string(),
        ),
        ("chapter".to_string(), chapter),
        (
            "chapter_count".to_string(),
            model.chapter_count().to_string(),
        ),
        (
            "continuation".to_string(),
            model
                .continuation_spine()
                .map_or_else(|| "-".to_string(), |spine| spine.to_string()),
        ),
        ("timeline".to_string(), timeline),
        (
            "timeline_serial".to_string(),
            model.timeline_serial.to_string(),
        ),
        ("pending_load".to_string(), {
            model
                .pending_load()
                .map_or_else(|| "-".to_string(), |pending| {
                    format!(
                        "{}:{}:{}",
                        pending.load.request, pending.load.target.spine, pending.load.count
                    )
                })
        }),
        ("pending_switch".to_string(), switch),
        (
            "switch_deferred".to_string(),
            model.is_switch_deferred().to_string(),
        ),
        (
            "switch_requested_during_seek".to_string(),
            model.switch_requested_during_seek().to_string(),
        ),
        (
            "reselect_seen".to_string(),
            model.pulses.reselect_seen.to_string(),
        ),
        ("voice".to_string(), model.voice.clone()),
        ("speed".to_string(), model.speed.to_string()),
        ("sleep".to_string(), model.sleep_timer().as_str().to_string()),
        (
            "paused_during_loading".to_string(),
            model.paused_during_loading().to_string(),
        ),
        (
            "media_pause_during_loading".to_string(),
            model.media_pause_during_loading().to_string(),
        ),
        ("rollover".to_string(), rollover),
        ("read_here".to_string(), model.is_read_here().to_string()),
        (
            "focus_resume_seen".to_string(),
            model.pulses.focus_resume_seen.to_string(),
        ),
        (
            "sleep_expired_seen".to_string(),
            model.pulses.sleep_expired_seen.to_string(),
        ),
        (
            "navigation_base".to_string(),
            model
                .navigation_base()
                .map_or_else(|| "-".to_string(), |spine| spine.to_string()),
        ),
        (
            "can_skip_previous".to_string(),
            model.can_skip(false).to_string(),
        ),
        ("can_skip_next".to_string(), model.can_skip(true).to_string()),
    ])
}

fn invariants() -> Vec<Invariant<Narration>> {
    vec![
        Invariant::new(invariant::NO_UNREQUESTED_RESUME, |model: &Narration, _| {
            !(model.is_user_paused()
                && (model.phase() == Phase::Playing || model.pulses.focus_resume_seen))
        })
        .unwrap(),
        Invariant::new(
            invariant::PAUSED_SEEK_STAYS_PAUSED,
            |model: &Narration, _| !(model.is_paused_seek() && model.phase() != Phase::Paused),
        )
        .unwrap(),
        Invariant::new(invariant::READ_HERE_SETTLES, |model: &Narration, _| {
            !model.is_read_here()
                || (model.pending_seek().is_none()
                    && model.pending_switch().is_none()
                    && model.phase() != Phase::Playing)
        })
        .unwrap(),
        Invariant::new(
            invariant::SWITCH_DEFERS_TO_SEEK,
            |model: &Narration, _| {
                !(model.switch_requested_during_seek()
                    && (model.pending_seek().is_none() || !model.is_switch_deferred()))
            },
        )
        .unwrap(),
        Invariant::new(
            invariant::RESELECT_CANCELS_SWITCH,
            |model: &Narration, _| {
                !(model.pulses.reselect_seen && model.pending_switch().is_some())
            },
        )
        .unwrap(),
        Invariant::new(invariant::LOADING_PAUSE_HOLDS, |model: &Narration, _| {
            !(model.media_pause_during_loading() && model.phase() == Phase::Playing)
        })
        .unwrap(),
        Invariant::new(
            invariant::ROLLOVER_KEEPS_TIMELINE,
            |model: &Narration, _| {
                model.rollover().is_none()
                    || model.timeline().is_some_and(|timeline| {
                        model
                            .rollover()
                            .is_some_and(|rollover| timeline.spine == rollover.from)
                    })
            },
        )
        .unwrap(),
        Invariant::new(invariant::LOADING_KEEPS_SKIPS, |model: &Narration, _| {
            (!model.skip_expected(true) || model.can_skip(true))
                && (!model.skip_expected(false) || model.can_skip(false))
        })
        .unwrap(),
        Invariant::new(
            invariant::VISIBLE_MATCHES_CONFIRMED,
            |model: &Narration, _| model.visible == model.confirmed,
        )
        .unwrap(),
        Invariant::new(invariant::SLEEP_EXPIRY_PAUSES, |model: &Narration, _| {
            !model.pulses.sleep_expired_seen || model.sleep_timer() == SleepTimer::Off
        })
        .unwrap(),
        Invariant::new(invariant::LIFECYCLE_KEEPS_USER_PAUSE, |model: &Narration, _| {
            !(model.backgrounded && model.is_user_paused() && model.phase() == Phase::Playing)
        })
        .unwrap(),
    ]
}

/// Focus loss, a user pause, focus regain, and foreground/background facts
/// while a buffer completion can still be pending.
#[must_use]
pub fn lifecycle_scenario() -> Scenario<Message, Fact> {
    Scenario::new(
        vec![at(0, play()), at(1, Message::Pause)],
        vec![
            at(0, Fact::Background),
            at(0, Fact::FocusLost),
            at(1, Fact::AudioBecomingNoisy),
            at(2, Fact::FocusGain),
            at(3, Fact::Foreground),
        ],
    )
}

/// Builds the fixed or mutant subject.
#[must_use]
pub fn subject(bug: Option<Bug>) -> SimSubject<Narration, Message, Command, Fact> {
    let identity = SubjectIdentity::new(
        super::SUBJECT_ID,
        bug.map_or_else(
            || super::SUBJECT_VERSION.to_string(),
            |bug| format!("{}-mutant-{}", super::SUBJECT_VERSION, bug.name()),
        ),
    )
    .unwrap();
    let initial = bug.map_or_else(Narration::new, Narration::mutant);
    let update = |model: &mut Narration, message: &Message| {
        let transition = model.update(message);
        SimTransition {
            disposition: disposition(transition.accepted),
            effects: transition.commands,
        }
    };
    let effect_message = |delivery: EffectDelivery<'_, Command>| {
        let outcome = match &delivery.outcome {
            EffectOutcome::Completed => Outcome::Completed,
            EffectOutcome::Failed { code } => Outcome::Failed { code: code.clone() },
            EffectOutcome::Cancelled => Outcome::Cancelled,
            EffectOutcome::Superseded { .. } => Outcome::Superseded,
        };
        Message::Player(PlayerFact {
            command: delivery.effect.clone(),
            outcome,
        })
    };
    let slot = |command: &Command| {
        Some(
            match command {
                Command::Load { .. } => "load",
                Command::Seek { .. } | Command::RetrySeek { .. } => "seek",
                Command::PrepareSwitch { .. } => "switch",
                Command::Sleep(_) | Command::CancelSleep => "sleep",
                Command::AbandonFocus => "focus",
            }
            .to_string(),
        )
    };
    let label = move |command: &Command| match command {
        Command::Load { request, .. } => format!("load-{request}"),
        Command::Seek { request, .. } => format!("seek-{request}"),
        Command::RetrySeek { token, .. } => format!("retry-{token}"),
        Command::PrepareSwitch { voice, .. } => format!("switch-{voice}"),
        Command::Sleep(timer) => format!("sleep-{}", timer.as_str()),
        Command::CancelSleep => "sleep-cancel".to_string(),
        Command::AbandonFocus => "abandon-focus".to_string(),
    };
    SimSubject::new(identity, initial, update, observation)
        .with_effects(effect_message, slot, label)
        .with_facts(|fact: &Fact| Message::Fact(fact.clone()))
        .with_invariants(invariants())
        .unwrap()
}

/// Builds the harness for one bug scenario.
#[must_use]
pub fn harness(bug: Bug) -> Harness<Narration, Message, Command, Fact> {
    Harness::new(subject(Some(bug)), plan(bug).scenario)
}

/// Builds the fixed-model harness for one bug scenario.
#[must_use]
pub fn fixed_harness(bug: Bug) -> Harness<Narration, Message, Command, Fact> {
    Harness::new(subject(None), plan(bug).scenario)
}

/// Builds the fixed-model lifecycle harness.
#[must_use]
pub fn lifecycle_harness() -> Harness<Narration, Message, Command, Fact> {
    Harness::new(subject(None), lifecycle_scenario())
}

/// Finds the first failing seed in a bounded range.
#[must_use]
pub fn first_failing(
    harness: &Harness<Narration, Message, Command, Fact>,
    seeds: std::ops::Range<u64>,
) -> Option<RunReport<Narration>> {
    seeds
        .map(|seed| harness.run_seeded(seed))
        .find(RunReport::failed)
}

/// Returns the first seed in the range whose trace hashes to `trace`.
#[must_use]
pub fn seed_for_trace(
    harness: &Harness<Narration, Message, Command, Fact>,
    seeds: std::ops::Range<u64>,
    trace: &str,
) -> Option<u64> {
    seeds.into_iter().find(|seed| {
        let report = harness.run_seeded(*seed);
        report.trace_hash == trace
    })
}
