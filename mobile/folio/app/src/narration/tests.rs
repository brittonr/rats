use super::sim::{first_failing, fixed_harness, harness};
use super::Bug;

const SEEDS: std::ops::Range<u64> = 0..4096;

#[test]
fn fixed_model_holds_every_invariant_for_every_bug_scenario() {
    for bug in [
        Bug::FocusResumesAfterUserPause,
        Bug::LoadingPlayStartsOnDelivery,
        Bug::PausedSeekPublishesLoading,
        Bug::SwitchClearsPendingSeek,
        Bug::ReselectKeepsPendingSwitch,
        Bug::ReadHereKeepsPendingSeek,
        Bug::RolloverDropsTimeline,
        Bug::LoadingSkipsUnavailable,
    ] {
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
    for bug in [
        Bug::FocusResumesAfterUserPause,
        Bug::LoadingPlayStartsOnDelivery,
        Bug::PausedSeekPublishesLoading,
        Bug::SwitchClearsPendingSeek,
        Bug::ReselectKeepsPendingSwitch,
        Bug::ReadHereKeepsPendingSeek,
        Bug::RolloverDropsTimeline,
        Bug::LoadingSkipsUnavailable,
    ] {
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
