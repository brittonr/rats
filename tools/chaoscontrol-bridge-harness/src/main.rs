use std::process::ExitCode;

use rats_sim::deterministic_simulation::{
    run_headless_pilot, HeadlessPilotControls, SimulationEffectResult,
};
use rats_chaoscontrol_bridge_harness::{
    compatibility_blockers, record_oracle, record_state, setup_complete, BRIDGE_ADAPTER_ID,
    LOCAL_EVIDENCE_CLASS, REVIEWED_SDK_REVISION,
};

fn main() -> ExitCode {
    match run() {
        Ok(receipt) => {
            print!("{receipt}");
            ExitCode::SUCCESS
        }
        Err(message) => {
            eprintln!("ChaosControl compatibility dry-run failed: {message}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<String, String> {
    let output_path = std::env::var("CHAOSCONTROL_SDK_LOCAL_OUTPUT")
        .map_err(|_| "CHAOSCONTROL_SDK_LOCAL_OUTPUT is required".to_string())?;
    let receipt = run_headless_pilot(
        HeadlessPilotControls {
            effect_result: SimulationEffectResult::ExternallyControlledFailure,
            ..HeadlessPilotControls::default()
        },
        None,
    )
    .map_err(|error| format!("headless pilot: {error:?}"))?;

    setup_complete();
    record_state(&receipt.final_projection);
    for oracle in &receipt.oracle_summary {
        record_oracle(oracle);
    }

    let report = chaoscontrol_sdk::workload::LocalDryRunReport::from_path(&output_path)
        .map_err(|error| format!("parse local SDK output: {error}"))?;
    if !report.setup_complete || report.exercised_assertions != receipt.oracle_summary.len() {
        return Err(format!(
            "unexpected local report: setup={} exercised={} expected={}",
            report.setup_complete,
            report.exercised_assertions,
            receipt.oracle_summary.len()
        ));
    }
    if report.failed_assertions != 0 {
        return Err(format!(
            "local report contains {} failed assertion(s)",
            report.failed_assertions
        ));
    }

    Ok(format!(
        "schema=rats.chaoscontrol-local-instrumentation.v1\nevidence_class={}\nsdk_revision={}\nadapter={}\nsetup_complete={}\ncataloged_assertions={}\nexercised_assertions={}\nfailed_assertions={}\nrandom_choice_calls={}\ncompatibility_blockers={}\nambient_fields_excluded=elapsed_ms,local-random\nclaims=public-sdk-local-instrumentation-only\nnot_claimed=deterministic-replay,vm-execution,snapshot-reproduction,fault-application\n",
        LOCAL_EVIDENCE_CLASS,
        REVIEWED_SDK_REVISION,
        BRIDGE_ADAPTER_ID,
        report.setup_complete,
        report.cataloged_assertions,
        report.exercised_assertions,
        report.failed_assertions,
        report.random_choice_calls,
        compatibility_blockers().len(),
    ))
}
