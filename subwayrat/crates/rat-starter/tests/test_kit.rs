use rat_starter::{Action, Diagnostic, Effect, EffectOutcome, Message, Model, update};
use rat_test_kit::{
    ApplicationAdapter, Driver, DriverInput, Fact, FactClass, FactId, LogicalInput, Snapshot,
    SnapshotRole, StepObservation,
};

struct StarterAdapter {
    model: Model,
}

impl ApplicationAdapter for StarterAdapter {
    type Message = Message;

    fn deliver(&mut self, input: DriverInput<Self::Message>) -> Result<StepObservation, FactId> {
        let message = match input {
            DriverInput::Message(message) => message,
            DriverInput::LogicalInput(input) => Message::Action(match input.action.as_str() {
                "counter.increment" => Action::Increment,
                "counter.reset" => Action::Reset,
                "counter.acknowledge" => Action::Acknowledge,
                _ => Action::Unsupported,
            }),
            DriverInput::Resize { columns, rows } => Message::Resize { columns, rows },
            DriverInput::EffectOutcome { accepted, .. } => Message::EffectResult {
                requested_count: self.model.count,
                outcome: if accepted {
                    EffectOutcome::Acknowledged
                } else {
                    EffectOutcome::Rejected
                },
            },
            DriverInput::Quit => Message::Action(Action::Quit),
            DriverInput::Tick { .. } | DriverInput::SourceClosed { .. } => {
                return observation(vec![fact(
                    FactClass::Diagnostic,
                    "source.unsupported",
                    "present",
                )]);
            }
        };
        let transition = update(&self.model, message);
        self.model = transition.model;
        let mut facts = vec![
            fact(FactClass::State, "counter", &self.model.count.to_string()),
            fact(
                FactClass::State,
                "running",
                if self.model.running { "true" } else { "false" },
            ),
            fact(
                FactClass::Invalidation,
                "redraw",
                if transition.should_redraw {
                    "true"
                } else {
                    "false"
                },
            ),
        ];
        facts.extend(transition.effects.into_iter().map(effect_fact));
        facts.extend(transition.diagnostics.into_iter().map(diagnostic_fact));
        observation(facts)
    }
}

fn fact(class: FactClass, id: &str, value: &str) -> Fact {
    Fact::try_new(class, id, value).expect("starter fact")
}

fn observation(facts: Vec<Fact>) -> Result<StepObservation, FactId> {
    StepObservation::try_new(facts)
        .map_err(|code| FactId::try_new(code).expect("stable observation code"))
}

fn effect_fact(effect: Effect) -> Fact {
    match effect {
        Effect::AcknowledgeCount(value) => {
            fact(FactClass::Effect, "counter.acknowledge", &value.to_string())
        }
    }
}

fn diagnostic_fact(diagnostic: Diagnostic) -> Fact {
    let id = match diagnostic {
        Diagnostic::UnsupportedAction => "action.unsupported",
        Diagnostic::CountLimitReached => "counter.limit",
        Diagnostic::AlreadyReset => "counter.already-reset",
        Diagnostic::InvalidSize => "resize.invalid",
        Diagnostic::StaleEffectResult => "effect.stale",
        Diagnostic::EffectRejected => "effect.rejected",
    };
    fact(FactClass::Diagnostic, id, "present")
}

fn logical(action: &str) -> DriverInput<Message> {
    DriverInput::LogicalInput(LogicalInput::try_new(action).expect("logical action"))
}

#[test]
fn starter_accepted_script_uses_public_test_api() {
    let adapter = StarterAdapter {
        model: Model::default(),
    };
    let mut driver = Driver::try_new("starter.accepted", adapter, 8).expect("driver");
    driver
        .step(logical("counter.increment"))
        .expect("increment");
    driver
        .step(logical("counter.acknowledge"))
        .expect("effect request");
    driver
        .step(DriverInput::EffectOutcome {
            effect: FactId::try_new("counter.acknowledge").expect("effect"),
            accepted: true,
        })
        .expect("effect outcome");
    driver
        .step(DriverInput::Resize {
            columns: 100,
            rows: 30,
        })
        .expect("resize");
    driver.step(DriverInput::Quit).expect("quit");

    driver
        .assert_fact(0, &fact(FactClass::State, "counter", "1"))
        .expect("counter accepted");
    driver
        .assert_fact(1, &fact(FactClass::Effect, "counter.acknowledge", "1"))
        .expect("effect projected");
    driver
        .assert_fact(4, &fact(FactClass::State, "running", "false"))
        .expect("quit accepted");

    let state = Snapshot::try_new(
        "starter.state",
        SnapshotRole::State,
        vec![format!("count={}", driver.adapter().model.count)],
    )
    .expect("state snapshot");
    let cells = Snapshot::try_new(
        "starter.cells",
        SnapshotRole::RatatuiCells,
        vec![format!("Count: {}", driver.adapter().model.count)],
    )
    .expect("cell snapshot");
    assert_ne!(state.role, cells.role);
}

#[test]
fn starter_rejected_script_preserves_state() {
    let adapter = StarterAdapter {
        model: Model::default(),
    };
    let mut driver = Driver::try_new("starter.rejected", adapter, 4).expect("driver");
    driver
        .step(logical("unsupported.action"))
        .expect("rejected action");
    driver
        .step(DriverInput::Resize {
            columns: 0,
            rows: 20,
        })
        .expect("rejected resize");
    assert_eq!(driver.adapter().model, Model::default());
    driver
        .assert_fact(
            0,
            &fact(FactClass::Diagnostic, "action.unsupported", "present"),
        )
        .expect("typed action rejection");
    driver
        .assert_fact(1, &fact(FactClass::Diagnostic, "resize.invalid", "present"))
        .expect("typed resize rejection");
}
