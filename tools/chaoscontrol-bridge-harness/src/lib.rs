#![deny(missing_docs)]
#![deny(clippy::all)]
#![deny(clippy::pedantic)]

//! Private compatibility bridge from Rats provider-neutral facts to the reviewed SDK.

use rats_sim::deterministic_simulation::{
    project_simulation_id, SimulationOracleCategory, SimulationOracleStatus,
    SimulationOracleSummary, SimulationStateProjection,
};

/// Immutable SDK revision used by this compatibility harness.
pub const REVIEWED_SDK_REVISION: &str = "c6d8ec98c222f1a60b86a94f3a734e0d78676ff1";
/// Provider-neutral adapter identity used by the bounded pilot.
pub const BRIDGE_ADAPTER_ID: &str = "simulation.adapter.chaoscontrol-sdk-v1";
/// Local-output evidence classification.
pub const LOCAL_EVIDENCE_CLASS: &str = "instrumentation-dry-run";

/// Named public-SDK compatibility blocker.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BridgeBlocker {
    /// Local SDK choices use host entropy and cannot satisfy controlled replay.
    LocalChoiceUsesHostEntropy,
    /// Public SDK has no dynamic catalog registration for provider-neutral IDs.
    DynamicCatalogRegistrationUnavailable,
    /// Bridge cannot select a finite choice from an empty set.
    EmptyChoiceSet,
}

/// Returns public-SDK gaps that remain blockers for VM campaign promotion.
#[must_use]
pub const fn compatibility_blockers() -> [BridgeBlocker; 2] {
    [
        BridgeBlocker::LocalChoiceUsesHostEntropy,
        BridgeBlocker::DynamicCatalogRegistrationUnavailable,
    ]
}

/// Selects one finite choice only inside a `ChaosControl` VM.
///
/// # Errors
///
/// Rejects empty choices and local/no-op execution instead of using the SDK's
/// documented host-random fallback.
pub fn vm_choice(bound: usize) -> Result<usize, BridgeBlocker> {
    if bound == 0 {
        return Err(BridgeBlocker::EmptyChoiceSet);
    }
    if !chaoscontrol_sdk::is_in_vm() {
        return Err(BridgeBlocker::LocalChoiceUsesHostEntropy);
    }
    Ok(chaoscontrol_sdk::random::random_choice(bound))
}

/// Emits allowlisted canonical state through the public SDK coverage API.
pub fn record_state(projection: &SimulationStateProjection) {
    let pairs = projection.coverage_pairs();
    chaoscontrol_sdk::coverage::record_state(&pairs);
}

/// Emits one summarized provider-neutral oracle through explicit stable SDK IDs.
pub fn record_oracle(summary: &SimulationOracleSummary) {
    let id = project_simulation_id(summary.invariant_id.as_str());
    let (kind, condition) = oracle_mapping(summary);
    record_oracle_sdk(kind, condition, id, summary);
}

fn oracle_mapping(
    summary: &SimulationOracleSummary,
) -> (chaoscontrol_sdk::assert::AssertionKind, bool) {
    let kind = match summary.category {
        SimulationOracleCategory::Always => chaoscontrol_sdk::assert::AssertionKind::Always,
        SimulationOracleCategory::Sometimes => chaoscontrol_sdk::assert::AssertionKind::Sometimes,
        SimulationOracleCategory::Reachable => chaoscontrol_sdk::assert::AssertionKind::Reachable,
        SimulationOracleCategory::Unreachable => chaoscontrol_sdk::assert::AssertionKind::Unreachable,
    };
    let condition = matches!(
        summary.status,
        SimulationOracleStatus::AlwaysPassed
            | SimulationOracleStatus::SometimesObserved
            | SimulationOracleStatus::Reached
            | SimulationOracleStatus::UnreachablePreserved
    );
    (kind, condition)
}

#[cfg(feature = "sdk-full")]
fn record_oracle_sdk(
    kind: chaoscontrol_sdk::assert::AssertionKind,
    condition: bool,
    id: u32,
    summary: &SimulationOracleSummary,
) {
    let details = chaoscontrol_sdk::serde_json::json!({
        "adapter_version": BRIDGE_ADAPTER_ID,
        "adoption_track": "rats-provider-neutral-hooks",
        "category": summary.category.as_str(),
        "evidence_class": LOCAL_EVIDENCE_CLASS,
        "invariant_id": summary.invariant_id.as_str(),
    });
    chaoscontrol_sdk::assert::assert_raw_with_id(
        kind,
        condition,
        id,
        summary.invariant_id.as_str(),
        &details,
    );
}

#[cfg(not(feature = "sdk-full"))]
fn record_oracle_sdk(
    kind: chaoscontrol_sdk::assert::AssertionKind,
    condition: bool,
    id: u32,
    summary: &SimulationOracleSummary,
) {
    chaoscontrol_sdk::assert::assert_raw_with_id(
        kind,
        condition,
        id,
        summary.invariant_id.as_str(),
        &(),
    );
}

/// Emits reviewed workload setup lifecycle metadata.
pub fn setup_complete() {
    chaoscontrol_sdk::chaoscontrol_init();
    setup_complete_sdk();
}

#[cfg(feature = "sdk-full")]
fn setup_complete_sdk() {
    let details = chaoscontrol_sdk::serde_json::json!({
        "adapter_version": BRIDGE_ADAPTER_ID,
        "adoption_track": "rats-provider-neutral-hooks",
        "evidence_class": LOCAL_EVIDENCE_CLASS,
        "scenario": "simulation.scenario.workspace-effect-v1",
    });
    chaoscontrol_sdk::lifecycle::setup_complete(&details);
}

#[cfg(not(feature = "sdk-full"))]
fn setup_complete_sdk() {
    chaoscontrol_sdk::lifecycle::setup_complete(&());
}

#[cfg(test)]
mod tests {
    use super::*;
    use rats_sim::deterministic_simulation::{
        run_headless_pilot, HeadlessPilotControls, NoopSimulationProbeObserver,
    };

    #[test]
    fn local_choice_refuses_documented_host_entropy_fallback() {
        assert_eq!(
            vm_choice(2),
            Err(BridgeBlocker::LocalChoiceUsesHostEntropy)
        );
        assert_eq!(vm_choice(0), Err(BridgeBlocker::EmptyChoiceSet));
    }

    #[test]
    fn provider_neutral_receipt_maps_through_public_sdk_surface() {
        let mut observer = NoopSimulationProbeObserver;
        let receipt = run_headless_pilot(
            HeadlessPilotControls::default(),
            Some(&mut observer),
        )
        .expect("headless provider-neutral pilot");
        setup_complete();
        record_state(&receipt.final_projection);
        for oracle in &receipt.oracle_summary {
            record_oracle(oracle);
        }
        assert_eq!(compatibility_blockers().len(), 2);
    }
}
