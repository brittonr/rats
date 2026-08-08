use super::*;

#[derive(Clone, Debug, Eq, PartialEq)]
enum AppMessage {
    Set(u64),
    Reject,
    StaleGeneration(u64),
}

#[derive(Default)]
struct Adapter {
    count: u64,
    delivered: Vec<&'static str>,
}

impl ApplicationAdapter for Adapter {
    type Message = AppMessage;

    fn deliver(&mut self, input: DriverInput<Self::Message>) -> Result<StepObservation, FactId> {
        let mut facts = Vec::new();
        match input {
            DriverInput::Message(AppMessage::Set(value)) => {
                self.delivered.push("message");
                self.count = value;
                facts.push(fact(FactClass::State, "counter", &value.to_string()));
                facts.push(fact(FactClass::Invalidation, "redraw", "true"));
            }
            DriverInput::Message(AppMessage::Reject) => {
                self.delivered.push("rejected");
                facts.push(fact(FactClass::Diagnostic, "input.rejected", "present"));
            }
            DriverInput::Message(AppMessage::StaleGeneration(generation)) => {
                self.delivered.push("stale");
                facts.push(fact(
                    FactClass::Diagnostic,
                    "generation.stale",
                    &generation.to_string(),
                ));
            }
            DriverInput::LogicalInput(input) => {
                self.delivered.push("logical-input");
                facts.push(fact(
                    FactClass::AcceptedAction,
                    input.action.as_str(),
                    "accepted",
                ));
            }
            DriverInput::Resize { columns, rows } if columns > 0 && rows > 0 => {
                self.delivered.push("resize");
                facts.push(fact(
                    FactClass::State,
                    "geometry",
                    &format!("{columns}x{rows}"),
                ));
            }
            DriverInput::Resize { .. } => {
                self.delivered.push("resize-rejected");
                facts.push(fact(FactClass::Diagnostic, "resize.invalid", "present"));
            }
            DriverInput::Tick { sequence } => {
                self.delivered.push("tick");
                facts.push(fact(FactClass::State, "tick", &sequence.to_string()));
            }
            DriverInput::EffectOutcome { effect, accepted } => {
                self.delivered.push("effect-outcome");
                facts.push(fact(
                    FactClass::Effect,
                    effect.as_str(),
                    if accepted { "accepted" } else { "rejected" },
                ));
            }
            DriverInput::SourceClosed { source } => {
                self.delivered.push("source-closed");
                facts.push(fact(FactClass::Diagnostic, source.as_str(), "closed"));
            }
            DriverInput::Quit => {
                self.delivered.push("quit");
                facts.push(fact(FactClass::State, "running", "false"));
            }
        }
        StepObservation::try_new(facts).map_err(|code| FactId::try_new(code).expect("test code"))
    }
}

fn fact(class: FactClass, id: &str, value: &str) -> Fact {
    Fact::try_new(class, id, value).expect("valid test fact")
}

fn driver(limit: usize) -> Driver<Adapter> {
    Driver::try_new("script.basic", Adapter::default(), limit).expect("valid driver")
}

#[test]
fn controlled_sources_are_delivered_in_order() {
    let mut driver = driver(8);
    driver
        .step(DriverInput::Message(AppMessage::Set(2)))
        .expect("message");
    driver
        .step(DriverInput::LogicalInput(
            LogicalInput::try_new("counter.increment").expect("logical input"),
        ))
        .expect("logical input");
    driver
        .step(DriverInput::Resize {
            columns: 100,
            rows: 30,
        })
        .expect("resize");
    driver
        .step(DriverInput::Tick { sequence: 1 })
        .expect("tick");
    driver
        .step(DriverInput::EffectOutcome {
            effect: FactId::try_new("save.counter").expect("effect"),
            accepted: true,
        })
        .expect("effect");
    driver
        .step(DriverInput::SourceClosed {
            source: FactId::try_new("subscription.items").expect("source"),
        })
        .expect("closed");
    driver.step(DriverInput::Quit).expect("quit");
    assert_eq!(driver.history_len(), 7);
    assert_eq!(
        driver.adapter().delivered,
        vec![
            "message",
            "logical-input",
            "resize",
            "tick",
            "effect-outcome",
            "source-closed",
            "quit"
        ]
    );
}

#[test]
fn rejected_input_preserves_application_state() {
    let mut driver = driver(3);
    driver
        .step(DriverInput::Message(AppMessage::Set(4)))
        .expect("set");
    driver
        .step(DriverInput::Message(AppMessage::Reject))
        .expect("typed rejection");
    assert_eq!(driver.adapter().count, 4);
    driver
        .assert_fact(1, &fact(FactClass::Diagnostic, "input.rejected", "present"))
        .expect("rejection fact");
}

#[test]
fn capacity_fails_before_adapter_delivery() {
    let mut driver = driver(1);
    driver.step(DriverInput::Quit).expect("first step");
    assert_eq!(
        driver.step(DriverInput::Quit),
        Err(DriverError::StepLimitExceeded)
    );
    assert_eq!(driver.adapter().delivered, vec!["quit"]);
}

#[test]
fn driver_limits_are_finite() {
    assert!(matches!(
        Driver::try_new("script", Adapter::default(), 0),
        Err(DriverError::InvalidStepLimit)
    ));
    assert!(matches!(
        Driver::try_new("script", Adapter::default(), 257),
        Err(DriverError::InvalidStepLimit)
    ));
}

#[test]
fn wait_searches_only_supplied_bounded_history() {
    let mut driver = driver(4);
    driver
        .step(DriverInput::Message(AppMessage::Set(1)))
        .expect("one");
    driver
        .step(DriverInput::Message(AppMessage::Set(2)))
        .expect("two");
    let expected = fact(FactClass::State, "counter", "2");
    assert_eq!(driver.wait_for(0, 2, &expected), Ok(1));
    assert_eq!(
        driver.wait_for(0, 1, &expected),
        Err(WaitError::Unmet { checked_steps: 1 })
    );
    assert_eq!(
        driver.wait_for(0, 0, &expected),
        Err(WaitError::InvalidBudget)
    );
}

#[test]
fn unmet_wait_does_not_change_adapter_state() {
    let mut driver = driver(2);
    driver
        .step(DriverInput::Message(AppMessage::Set(7)))
        .expect("set");
    let before = driver.adapter().count;
    let result = driver.wait_for(0, 1, &fact(FactClass::Focus, "field.name", "focused"));
    assert!(result.is_err());
    assert_eq!(driver.adapter().count, before);
}

#[test]
fn assertion_report_identifies_script_step_class_and_bounded_facts() {
    let mut driver = driver(2);
    driver
        .step(DriverInput::Message(AppMessage::Set(1)))
        .expect("set");
    let report = driver
        .assert_fact(0, &fact(FactClass::State, "counter", "2"))
        .expect_err("mismatch");
    assert_eq!(report.script.as_str(), "script.basic");
    assert_eq!(report.step, 0);
    assert_eq!(report.input_class, "message");
    assert!(report.expected.contains("counter=2"));
    assert!(report.observed.contains("counter=1"));
}

#[test]
fn fact_values_reject_private_or_unbounded_content() {
    assert!(FactValue::try_new("raw-prompt: secret").is_err());
    assert!(FactValue::try_new("x".repeat(161)).is_err());
    assert!(FactValue::try_new("safe summary").is_ok());
}

#[test]
fn observations_are_bounded() {
    let facts = (0..33)
        .map(|index| fact(FactClass::State, &format!("state.{index}"), "ok"))
        .collect();
    assert!(StepObservation::try_new(facts).is_err());
}

#[test]
fn snapshot_roles_hash_and_diff_deterministically() {
    let expected = Snapshot::try_new(
        "state.counter",
        SnapshotRole::State,
        vec!["count=1".to_string()],
    )
    .expect("snapshot");
    let repeated = Snapshot::try_new(
        "state.counter",
        SnapshotRole::State,
        vec!["count=1".to_string()],
    )
    .expect("snapshot");
    let observed = Snapshot::try_new(
        "state.counter",
        SnapshotRole::State,
        vec!["count=2".to_string()],
    )
    .expect("snapshot");
    assert_eq!(expected.hash, repeated.hash);
    assert_ne!(expected.hash, observed.hash);
    assert_eq!(diff_snapshot_lines(&expected, &observed).len(), 1);
}

#[test]
fn renderer_projection_roles_remain_distinct() {
    let ratatui = Snapshot::try_new(
        "cells.counter",
        SnapshotRole::RatatuiCells,
        vec!["Count: 1".to_string()],
    )
    .expect("ratatui snapshot");
    let meteorite = Snapshot::try_new(
        "projection.counter",
        SnapshotRole::MeteoriteProjection,
        vec!["counter:1".to_string()],
    )
    .expect("meteorite snapshot");
    assert_eq!(diff_snapshot_lines(&ratatui, &meteorite).len(), 1);
}

#[test]
fn pure_snapshot_cannot_claim_mounted_runtime() {
    assert_eq!(
        Snapshot::try_new(
            "runtime.counter",
            SnapshotRole::MountedRuntime,
            vec!["mounted".to_string()]
        ),
        Err(SnapshotError::MountedRuntimeRequiresExternalReceipt)
    );
}

#[test]
fn snapshot_construction_never_rewrites_input() {
    let lines = vec!["accepted".to_string()];
    let original = lines.clone();
    let _snapshot = Snapshot::try_new("state.accepted", SnapshotRole::Semantic, lines.clone())
        .expect("snapshot");
    assert_eq!(lines, original);
}

#[test]
fn stale_generation_is_reported_without_state_mutation() {
    let mut driver = Driver::try_new("stale", Adapter::default(), 2).expect("driver");
    driver
        .step(DriverInput::Message(AppMessage::Set(7)))
        .expect("accepted state");
    driver
        .step(DriverInput::Message(AppMessage::StaleGeneration(6)))
        .expect("typed stale result");
    assert_eq!(driver.adapter().count, 7);
    driver
        .assert_fact(1, &fact(FactClass::Diagnostic, "generation.stale", "6"))
        .expect("stable stale diagnostic");
}

#[test]
fn snapshot_set_rejects_duplicate_and_missing_adapters() {
    let first = Snapshot::try_new("projection", SnapshotRole::Semantic, vec!["one".into()])
        .expect("snapshot");
    assert_eq!(
        SnapshotSet::try_new(vec![first.clone(), first.clone()]),
        Err(SnapshotError::DuplicateOrExcessiveAdapter)
    );
    let set = SnapshotSet::try_new(vec![first]).expect("set");
    let missing = FactId::try_new("missing").expect("id");
    assert_eq!(
        set.require(SnapshotRole::RatatuiCells, &missing),
        Err(SnapshotError::MissingAdapter)
    );
}
