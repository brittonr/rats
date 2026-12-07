use super::*;

const NARRATION_INVARIANT: &str = "narration.no-unrequested-playback";
const COUNTER_INVARIANT: &str = "counter.max-six";

#[derive(Debug, Clone, Default, PartialEq, Eq)]
struct Narration {
    playing: bool,
    user_paused: bool,
    focus_lost: bool,
    buffer_pending: bool,
    stale_rejections: u32,
    accepted_generation: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum NarrationMessage {
    Play,
    FocusLost,
    FocusGain,
    UserPause,
    UserResume,
    BufferDone,
    Effect {
        generation: u64,
        stale: bool,
        outcome: String,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum NarrationEffect {
    Seek { slot: &'static str },
}

fn narration_messages() -> Vec<NarrationMessage> {
    vec![
        NarrationMessage::Play,
        NarrationMessage::FocusLost,
        NarrationMessage::UserPause,
        NarrationMessage::FocusGain,
        NarrationMessage::BufferDone,
        NarrationMessage::UserResume,
    ]
}

fn narration_update(
    model: &mut Narration,
    message: &NarrationMessage,
    buggy: bool,
) -> Transition<NarrationEffect> {
    match message {
        NarrationMessage::Play => {
            model.user_paused = false;
            model.playing = true;
            Transition::accepted(Vec::new())
        }
        NarrationMessage::FocusLost => {
            model.focus_lost = true;
            model.playing = false;
            Transition::accepted(Vec::new())
        }
        NarrationMessage::FocusGain => {
            model.focus_lost = false;
            if buggy || !model.user_paused {
                model.playing = true;
            }
            Transition::accepted(Vec::new())
        }
        NarrationMessage::UserPause => {
            model.user_paused = true;
            model.playing = false;
            model.buffer_pending = true;
            Transition::accepted(vec![NarrationEffect::Seek { slot: "buffer" }])
        }
        NarrationMessage::UserResume => {
            model.user_paused = false;
            model.playing = true;
            Transition::accepted(Vec::new())
        }
        NarrationMessage::BufferDone => {
            model.buffer_pending = false;
            if buggy || !model.user_paused {
                model.playing = true;
            }
            Transition::accepted(Vec::new())
        }
        NarrationMessage::Effect {
            generation, stale, ..
        } => {
            if *stale {
                model.stale_rejections = model.stale_rejections.saturating_add(1);
                Transition::rejected()
            } else {
                model.accepted_generation = *generation;
                Transition::accepted(Vec::new())
            }
        }
    }
}

fn narration_observation(model: &Narration) -> Observation {
    Observation::new([
        ("playing".to_string(), model.playing.to_string()),
        ("user_paused".to_string(), model.user_paused.to_string()),
        ("focus_lost".to_string(), model.focus_lost.to_string()),
        (
            "buffer_pending".to_string(),
            model.buffer_pending.to_string(),
        ),
        (
            "stale_rejections".to_string(),
            model.stale_rejections.to_string(),
        ),
        (
            "accepted_generation".to_string(),
            model.accepted_generation.to_string(),
        ),
    ])
}

fn narration_harness(buggy: bool) -> Harness<Narration, NarrationMessage, NarrationEffect, ()> {
    let identity = SubjectIdentity::new("narration", "v1").unwrap();
    let update = move |model: &mut Narration, message: &NarrationMessage| {
        narration_update(model, message, buggy)
    };
    let effect_message = |delivery: EffectDelivery<'_, NarrationEffect>| NarrationMessage::Effect {
        generation: delivery.generation,
        stale: delivery.stale(),
        outcome: delivery.outcome.as_str().to_string(),
    };
    let invariant = Invariant::new(NARRATION_INVARIANT, |model: &Narration, _| {
        !(model.user_paused && model.playing)
    })
    .unwrap();
    let subject = SimSubject::new(
        identity,
        Narration::default(),
        update,
        narration_observation,
    )
    .with_effects(
        effect_message,
        |effect| match effect {
            NarrationEffect::Seek { slot } => Some((*slot).to_string()),
        },
        |_| "buffer".to_string(),
    )
    .with_invariants(vec![invariant])
    .unwrap();
    let scenario = Scenario::new(
        narration_messages()
            .into_iter()
            .map(|message| Scheduled::new(0, message))
            .collect(),
        Vec::new(),
    );
    Harness::new(subject, scenario)
}

fn first_failing<Model, Message, Effect, Fact>(
    harness: &Harness<Model, Message, Effect, Fact>,
    seeds: std::ops::Range<u64>,
) -> Option<RunReport<Model>>
where
    Model: Clone,
    Message: Clone,
{
    seeds
        .map(|seed| harness.run_seeded(seed))
        .find(RunReport::failed)
}

#[test]
fn seeded_run_replays_without_a_seed_and_reports_perturbations() {
    let harness = narration_harness(true);
    let failure = first_failing(&harness, 0..512).expect("planted bug is reachable");
    let first = harness.replay(&failure.choices);
    let second = harness.replay(&failure.choices);

    assert_eq!(first.trace, second.trace);
    assert_eq!(first.trace_hash, second.trace_hash);
    assert_eq!(first.trace_hash, failure.trace_hash);
    assert_eq!(first.choices, failure.choices);

    let last = u32::try_from(failure.choices.len().saturating_sub(1)).unwrap();
    let perturbation = harness.perturb(&failure.choices, last);
    assert!(
        matches!(
            perturbation.outcome,
            PerturbationOutcome::TraceChanged { .. } | PerturbationOutcome::Equivalent
        ),
        "unexpected perturbation outcome: {:?}",
        perturbation.outcome
    );
}

#[test]
fn superseded_generation_is_recorded_and_late_delivery_is_rejected() {
    #[derive(Debug, Clone, Default, PartialEq, Eq)]
    struct State {
        accepted_generation: u64,
        stale_rejections: u32,
        completions: u32,
    }
    #[derive(Debug, Clone, PartialEq, Eq)]
    enum Message {
        Start,
        Result { generation: u64, stale: bool },
    }
    #[derive(Debug, Clone, PartialEq, Eq)]
    enum Effect {
        Load,
    }
    let identity = SubjectIdentity::new("effects", "v1").unwrap();
    let subject = SimSubject::new(
        identity,
        State::default(),
        |state: &mut State, message: &Message| match message {
            Message::Start => Transition::accepted(vec![Effect::Load]),
            Message::Result { generation, stale } => {
                if *stale {
                    state.stale_rejections = state.stale_rejections.saturating_add(1);
                    Transition::rejected()
                } else {
                    state.accepted_generation = *generation;
                    state.completions = state.completions.saturating_add(1);
                    Transition::accepted(Vec::new())
                }
            }
        },
        |state: &State| {
            Observation::new([
                (
                    "accepted_generation".to_string(),
                    state.accepted_generation.to_string(),
                ),
                (
                    "stale_rejections".to_string(),
                    state.stale_rejections.to_string(),
                ),
            ])
        },
    )
    .with_effects(
        |delivery: EffectDelivery<'_, Effect>| Message::Result {
            generation: delivery.generation,
            stale: delivery.stale(),
        },
        |_| Some("load".to_string()),
        |_| "load".to_string(),
    );
    let scenario: Scenario<Message, ()> = Scenario::new(
        vec![
            Scheduled::new(0, Message::Start),
            Scheduled::new(0, Message::Start),
        ],
        Vec::new(),
    );
    let harness = Harness::new(subject, scenario);
    let choices = vec![
        Choice::DeliverMessage { index: 0 },
        Choice::DeliverMessage { index: 1 },
        Choice::ResolveEffect {
            effect_id: 2,
            generation: 2,
            resolution: Resolution::Complete,
        },
        Choice::ResolveEffect {
            effect_id: 1,
            generation: 1,
            resolution: Resolution::Complete,
        },
    ];
    let report = harness.replay(&choices);
    assert!(!report.failed());
    assert_eq!(
        report.supersessions,
        vec![Supersession {
            superseded_id: 1,
            superseded_generation: 1,
            by_id: 2,
            by_generation: 2,
        }]
    );
    assert_eq!(report.model.accepted_generation, 2);
    assert_eq!(report.model.completions, 1);
    assert_eq!(report.model.stale_rejections, 1);
    assert_eq!(report.steps[2].disposition, TransitionDisposition::Accepted);
    assert!(!report.steps[2].stale_effect);
    assert_eq!(report.steps[3].disposition, TransitionDisposition::Rejected);
    assert!(report.steps[3].stale_effect);
    assert!(report.trace_text().contains("supersession 1@1->2@2"));
}

#[test]
fn step_seven_invariant_stops_at_step_seven() {
    #[derive(Debug, Clone, Default, PartialEq, Eq)]
    struct Counter {
        count: u64,
    }
    #[derive(Debug, Clone, PartialEq, Eq)]
    enum Message {
        Tick,
    }
    let identity = SubjectIdentity::new("counter", "v1").unwrap();
    let invariant =
        Invariant::new(COUNTER_INVARIANT, |model: &Counter, _| model.count <= 6).unwrap();
    let subject: SimSubject<Counter, Message, (), ()> = SimSubject::new(
        identity,
        Counter::default(),
        |model: &mut Counter, _message: &Message| {
            model.count = model.count.saturating_add(1);
            Transition::accepted(Vec::new())
        },
        |model: &Counter| Observation::new([("count".to_string(), model.count.to_string())]),
    )
    .with_invariants(vec![invariant])
    .unwrap();
    let scenario = Scenario::new(
        (0..20).map(|_| Scheduled::new(0, Message::Tick)).collect(),
        Vec::new(),
    );
    let harness = Harness::new(subject, scenario);
    let report = harness.run_seeded(0);
    let violation = report.violation.as_ref().expect("invariant must fail");
    assert_eq!(violation.step, 7);
    assert_eq!(violation.invariant_id.as_str(), COUNTER_INVARIANT);
    assert_eq!(violation.choices.len(), 7);
    assert_eq!(report.steps.len(), 7);
    assert_eq!(report.choices.len(), 7);
    assert_eq!(report.model.count, 7);
    assert_eq!(
        report.stop,
        StopReason::InvariantViolation {
            invariant_id: violation.invariant_id.clone(),
            step: 7,
        }
    );
    let replay = harness.replay(&report.choices);
    assert_eq!(replay.trace, report.trace);
}

#[test]
fn virtual_clock_and_lifecycle_facts_are_explicit_choices() {
    #[derive(Debug, Clone, Default, PartialEq, Eq)]
    struct State {
        messages: u32,
        facts: u32,
    }
    #[derive(Debug, Clone, PartialEq, Eq)]
    enum Message {
        Ping,
        FocusLost,
    }
    let identity = SubjectIdentity::new("clock", "v1").unwrap();
    let subject: SimSubject<State, Message, (), u32> = SimSubject::new(
        identity,
        State::default(),
        |state: &mut State, message: &Message| {
            match message {
                Message::Ping => state.messages = state.messages.saturating_add(1),
                Message::FocusLost => state.facts = state.facts.saturating_add(1),
            }
            Transition::accepted(Vec::new())
        },
        |state: &State| {
            Observation::new([
                ("messages".to_string(), state.messages.to_string()),
                ("facts".to_string(), state.facts.to_string()),
            ])
        },
    )
    .with_facts(|_fact: &u32| Message::FocusLost);
    let scenario = Scenario::new(
        vec![Scheduled::new(0, Message::Ping)],
        vec![Scheduled::new(3, 1_u32)],
    );
    let harness = Harness::new(subject, scenario);
    let report = harness.run_seeded(0);
    assert!(!report.failed());
    assert_eq!(report.model.messages, 1);
    assert_eq!(report.model.facts, 1);
    assert!(
        report
            .choices
            .iter()
            .any(|choice| matches!(choice, Choice::AdvanceClock { to_tick: 3 }))
    );
    assert!(
        report
            .steps
            .iter()
            .any(|step| matches!(step.choice, Choice::DeliverFact { index: 0 }))
    );
    assert_eq!(harness.replay(&report.choices).trace, report.trace);
}

#[test]
fn shrinker_emits_a_minimal_reproducing_fixture_and_reports_budget_exhaustion() {
    let harness = narration_harness(true);
    let failure = first_failing(&harness, 0..512).expect("planted bug is reachable");
    let outcome = shrink(&harness, &failure, ShrinkBudget::default()).expect("failure shrinks");
    assert!(!outcome.budget_exhausted);
    assert!(outcome.replays <= ShrinkBudget::default().max_replays);
    assert_eq!(
        outcome.report.violation.as_ref().unwrap().invariant_id,
        outcome.fixture.invariant
    );
    let replayed = outcome
        .fixture
        .replay(&harness)
        .expect("shrunk fixture reproduces");
    assert_eq!(replayed.trace_hash, outcome.fixture.trace_hash);

    let expected = outcome.fixture.invariant.clone();
    for index in 0..outcome.fixture.choices.len() {
        let mut candidate = outcome.fixture.choices.clone();
        candidate.remove(index);
        let report = harness.replay(&candidate);
        let same_invariant = report
            .violation
            .as_ref()
            .is_some_and(|violation| violation.invariant_id == expected);
        assert!(
            !same_invariant,
            "fixture is not 1-minimal: removing choice {index} still fails {expected}"
        );
    }

    let exhausted = shrink(&harness, &failure, ShrinkBudget { max_replays: 1 })
        .expect("budget exhaustion still emits a fixture");
    assert!(exhausted.budget_exhausted);
    assert!(exhausted.fixture.replay(&harness).is_ok());
    assert_eq!(
        Fixture::parse(&outcome.fixture.render()).unwrap(),
        outcome.fixture
    );
}

#[test]
fn fixture_drift_fails_closed_without_rewriting_the_file() {
    let harness = narration_harness(true);
    let failure = first_failing(&harness, 0..512).expect("planted bug is reachable");
    let outcome = shrink(&harness, &failure, ShrinkBudget::default()).expect("failure shrinks");
    let rendered = outcome.fixture.render();
    let path = std::env::temp_dir().join(format!(
        "rats-sim-fixture-{}-{}.txt",
        std::process::id(),
        outcome.fixture.trace_hash
    ));
    std::fs::write(&path, &rendered).unwrap();

    let fixed = narration_harness(false);
    assert!(
        first_failing(&fixed, 0..512).is_none(),
        "fixed model must pass the invariant for every explored seed"
    );
    let error = outcome
        .fixture
        .replay(&fixed)
        .expect_err("changed subject must fail the fixture");
    assert!(matches!(
        error,
        FixtureError::InvariantMismatch { .. } | FixtureError::TraceHashMismatch { .. }
    ));
    assert_eq!(std::fs::read_to_string(&path).unwrap(), rendered);

    let drifted = rendered.replacen("rats-sim-fixture 1", "rats-sim-fixture 2", 1);
    assert!(matches!(
        Fixture::parse(&drifted),
        Err(FixtureError::Schema { .. })
    ));
    std::fs::remove_file(path).unwrap();
}

#[test]
fn malformed_fixture_choices_fail_closed() {
    let mut fixture = Fixture {
        schema: FIXTURE_SCHEMA_VERSION,
        subject: SubjectIdentity::new("subject", "v1").unwrap(),
        invariant: InvariantId::new("invariant").unwrap(),
        trace_hash: "0".repeat(64),
        choices: vec![Choice::DeliverMessage { index: 0 }],
    };
    assert_eq!(Fixture::parse(&fixture.render()).unwrap(), fixture);
    fixture.choices = vec![Choice::ResolveEffect {
        effect_id: 3,
        generation: 2,
        resolution: Resolution::Fail {
            code: "decoder-error".to_string(),
        },
    }];
    let parsed = Fixture::parse(&fixture.render()).unwrap();
    assert_eq!(parsed.choices, fixture.choices);
    let mut malformed = fixture.render();
    malformed = malformed.replace("resolve 3 2 fail decoder-error", "resolve 3 2 fail");
    assert!(matches!(
        Fixture::parse(&malformed),
        Err(FixtureError::Malformed { .. })
    ));
}

#[test]
fn a_late_task_slot_completion_is_stale_and_leaves_generation_two_on_the_shelf() {
    #[derive(Debug, Clone, Default)]
    struct Shelf {
        registry: ratcore::task_slots::WorkRegistry,
        tickets: Vec<ratcore::task_slots::WorkTicket>,
        stale: u32,
        shelf: String,
    }
    #[derive(Debug, Clone, PartialEq, Eq)]
    enum Message {
        Request,
        Complete(usize),
    }
    let identity = SubjectIdentity::new("task-slots", "v1").unwrap();
    let subject = SimSubject::<Shelf, Message, (), ()>::new(
        identity,
        Shelf::default(),
        |state, message| match message {
            Message::Request => {
                let request = ratcore::task_slots::WorkRequest {
                    id: ratcore::task_slots::WorkId::try_new("catalog.fetch")
                        .expect("valid work id"),
                    class: ratcore::task_slots::WorkClass::Effect,
                };
                let start = state.registry.start(request).expect("bounded work");
                state.shelf = format!("generation {}", start.ticket.generation.get());
                state.tickets.push(start.ticket);
                Transition::accepted(Vec::new())
            }
            Message::Complete(index) => {
                let ticket = state.tickets[*index].clone();
                match state.registry.complete(&ticket) {
                    Ok(ratcore::task_slots::Completion::Stale { .. }) => {
                        state.stale = state.stale.saturating_add(1);
                        Transition::rejected()
                    }
                    Ok(ratcore::task_slots::Completion::Accepted(_)) => {
                        state.shelf = format!("completed generation {}", ticket.generation.get());
                        Transition::accepted(Vec::new())
                    }
                    Err(_) => Transition::rejected(),
                }
            }
        },
        |state: &Shelf| {
            Observation::new([
                ("shelf".to_string(), state.shelf.clone()),
                ("stale".to_string(), state.stale.to_string()),
            ])
        },
    );
    let scenario = Scenario::new(
        vec![
            Scheduled::new(0, Message::Request),
            Scheduled::new(0, Message::Request),
            Scheduled::new(0, Message::Complete(0)),
            Scheduled::new(0, Message::Complete(1)),
        ],
        Vec::new(),
    );
    let harness = Harness::new(subject, scenario);
    let report = harness.replay(&[
        Choice::DeliverMessage { index: 0 },
        Choice::DeliverMessage { index: 1 },
        Choice::DeliverMessage { index: 2 },
        Choice::DeliverMessage { index: 3 },
    ]);

    assert!(!report.failed());
    assert_eq!(report.model.tickets[1].generation.get(), 2);
    assert_eq!(report.model.stale, 1);
    assert_eq!(report.model.shelf, "completed generation 2");
    assert_eq!(report.steps[2].disposition, TransitionDisposition::Rejected);
    assert!(!report.steps[2].stale_effect);
    assert_eq!(report.steps[3].disposition, TransitionDisposition::Accepted);
}
