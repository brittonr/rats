use super::*;

fn id(value: &str) -> WorkId {
    WorkId::try_new(value).expect("valid work id")
}

fn request(value: &str, class: WorkClass) -> WorkRequest {
    WorkRequest {
        id: id(value),
        class,
    }
}

#[test]
fn identifiers_reject_empty_whitespace_and_excessive_values() {
    assert_eq!(WorkId::try_new(""), Err(WorkIdError::Empty));
    assert_eq!(WorkId::try_new("effect bad"), Err(WorkIdError::Whitespace));
    assert_eq!(WorkId::try_new(" effect.bad"), Err(WorkIdError::Whitespace));
    assert_eq!(
        WorkId::try_new("x".repeat(MAX_WORK_ID_BYTES.saturating_add(1))),
        Err(WorkIdError::TooLong)
    );
    assert_eq!(id("effect.export").as_str(), "effect.export");
}

#[test]
fn keyed_replacement_and_completion_are_typed() {
    let mut registry = WorkRegistry::default();
    let effect = request("effect.export", WorkClass::Effect);

    let first = registry.start(effect.clone()).expect("first generation");
    assert!(first.replaced.is_none());
    assert_eq!(registry.active_count(), 1);
    let second = registry.start(effect.clone()).expect("second generation");
    assert_eq!(
        second.replaced,
        Some(WorkOutcome::Replaced {
            id: effect.id.clone(),
            previous_class: WorkClass::Effect,
        })
    );
    assert!(second.ticket.generation > first.ticket.generation);
    assert_eq!(registry.active_count(), 1);
    assert_eq!(
        registry.complete(&first.ticket),
        Ok(Completion::Stale {
            id: effect.id.clone(),
            generation: first.ticket.generation,
            current: second.ticket.generation,
        })
    );
    assert_eq!(
        registry.complete(&second.ticket),
        Ok(Completion::Accepted(WorkOutcome::Completed {
            id: effect.id.clone(),
        }))
    );
    assert_eq!(
        registry.complete(&second.ticket),
        Err(RegistryError::UnknownWork)
    );
    assert_eq!(registry.active_count(), 0);
}

#[test]
fn failure_cancellation_and_source_closure_preserve_unrelated_work() {
    let mut registry = WorkRegistry::default();
    let failed = request("effect.failed", WorkClass::Effect);
    let cancelled = request("effect.cancelled", WorkClass::Effect);
    let closed = request("subscription.closed", WorkClass::Subscription);
    let failed = registry.start(failed).expect("start failed work");
    let cancelled = registry
        .start(cancelled.clone())
        .expect("start cancelled work");
    let closed = registry.start(closed).expect("start subscription");

    assert_eq!(
        registry.fail(&failed.ticket, FailureCode::Execution),
        Ok(Completion::Accepted(WorkOutcome::Failed {
            id: failed.ticket.id,
            code: FailureCode::Execution,
        }))
    );
    assert_eq!(
        registry.cancel(&cancelled.ticket),
        Ok(Completion::Accepted(WorkOutcome::Cancelled {
            id: cancelled.ticket.id,
        }))
    );
    assert_eq!(
        registry.source_closed(&closed.ticket),
        Ok(Completion::Accepted(WorkOutcome::SourceClosed {
            id: closed.ticket.id,
        }))
    );
    assert_eq!(registry.active_count(), 0);
}

#[test]
fn source_closure_rejects_effect_without_losing_ownership() {
    let mut registry = WorkRegistry::default();
    let effect = request("effect.not-source", WorkClass::Effect);
    let effect = registry.start(effect).expect("start effect");

    assert_eq!(
        registry.source_closed(&effect.ticket),
        Err(RegistryError::WrongClass)
    );
    assert_eq!(registry.active_count(), 1);
    assert_eq!(
        registry.cancel(&effect.ticket),
        Ok(Completion::Accepted(WorkOutcome::Cancelled {
            id: effect.ticket.id,
        }))
    );
}

#[test]
fn bounded_delivery_keeps_order_and_reports_pressure() {
    let mut queue = DeliveryQueue::new(std::num::NonZeroUsize::new(2).expect("non-zero"));
    let first = WorkOutcome::Completed {
        id: id("effect.first"),
    };
    let second = WorkOutcome::Failed {
        id: id("effect.second"),
        code: FailureCode::Execution,
    };
    let overflow = WorkOutcome::Cancelled {
        id: id("effect.overflow"),
    };

    assert_eq!(queue.push(first.clone()), Ok(()));
    assert_eq!(queue.push(second.clone()), Ok(()));
    assert_eq!(queue.len(), 2);
    assert_eq!(queue.push(overflow), Err(QueuePressure { capacity: 2 }));
    assert_eq!(queue.pop(), Some(first));
    assert_eq!(queue.pop(), Some(second));
    assert_eq!(queue.pop(), None);
}

#[test]
fn registry_rejects_growth_past_the_explicit_bound() {
    let mut registry = WorkRegistry::default();
    for index in 0..MAX_ACTIVE_WORK {
        registry
            .start(request(&format!("effect.{index}"), WorkClass::Effect))
            .expect("bounded work starts");
    }

    assert_eq!(registry.active_count(), MAX_ACTIVE_WORK);
    assert_eq!(
        registry.start(request("effect.overflow", WorkClass::Effect)),
        Err(RegistryError::Capacity)
    );
    assert!(
        registry
            .start(request("effect.0", WorkClass::Subscription))
            .expect("replacement remains available")
            .replaced
            .is_some()
    );
}

#[test]
fn quit_cancels_active_work_in_stable_identity_order() {
    let mut registry = WorkRegistry::default();
    registry
        .start(request("subscription.zeta", WorkClass::Subscription))
        .expect("start subscription");
    registry
        .start(request("effect.alpha", WorkClass::Effect))
        .expect("start effect");

    let outcomes = registry.cancel_for_quit();
    let ids: Vec<_> = outcomes
        .iter()
        .map(|outcome| outcome.id().as_str())
        .collect();

    assert_eq!(ids, vec!["effect.alpha", "subscription.zeta"]);
    assert_eq!(registry.active_count(), 0);
    assert!(registry.cancel_for_quit().is_empty());
}
