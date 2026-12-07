use super::sim::{first_failing, fixed_harness, harness, lifecycle_harness};
use super::{
    Anchor, Bug, Command, Fact, Message, Narration, Outcome, Phase, PlayerFact,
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
            !(report.model.user_paused && report.model.phase == Phase::Playing),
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
    assert!(model.user_paused);
    model.apply_fact(&Fact::Background);
    assert!(model.backgrounded);
    assert_eq!(model.phase, Phase::Paused);
    model.apply_fact(&Fact::FocusLost);
    model.apply_fact(&Fact::FocusGain);
    assert_eq!(model.phase, Phase::Paused, "focus regain resumed a pause");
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
    assert_eq!(model.phase, Phase::Paused, "late completion resumed a pause");
    assert!(model.user_paused);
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
