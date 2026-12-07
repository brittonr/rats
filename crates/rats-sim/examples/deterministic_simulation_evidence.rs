use std::path::Path;
use std::process::ExitCode;

use rats_sim::deterministic_simulation::{
    HeadlessPilotControls, RecordingSimulationProbeObserver, SimulationEffectResult,
    run_headless_pilot,
};

const RECEIPT_PATH: &str = "../../docs/generated/simulation/headless-receipts.txt";
const PROBE_PATH: &str = "../../docs/generated/simulation/headless-probes.txt";

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("deterministic simulation evidence failed: {message}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<(), String> {
    let mode = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "--check".to_string());
    if !matches!(mode.as_str(), "--check" | "--write") {
        return Err(format!(
            "unsupported mode {mode}; expected --check or --write"
        ));
    }

    let (receipts, probes) = generate()?;
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let receipt_path = root.join(RECEIPT_PATH);
    let probe_path = root.join(PROBE_PATH);
    if mode == "--write" {
        write_artifact(&receipt_path, receipts.as_bytes())?;
        write_artifact(&probe_path, &probes)?;
    } else {
        check_artifact(&receipt_path, receipts.as_bytes())?;
        check_artifact(&probe_path, &probes)?;
    }
    println!("deterministic simulation evidence {mode} passed");
    Ok(())
}

fn generate() -> Result<(String, Vec<u8>), String> {
    let mut success_observer = RecordingSimulationProbeObserver::default();
    let success = run_headless_pilot(
        HeadlessPilotControls::default(),
        Some(&mut success_observer),
    )
    .map_err(|error| format!("success pilot: {error:?}"))?;
    let mut repeated_observer = RecordingSimulationProbeObserver::default();
    let repeated = run_headless_pilot(
        HeadlessPilotControls::default(),
        Some(&mut repeated_observer),
    )
    .map_err(|error| format!("repeated pilot: {error:?}"))?;
    if success != repeated
        || success_observer.normalized_bytes() != repeated_observer.normalized_bytes()
    {
        return Err("identical controlled histories produced drift".to_string());
    }

    let mut failure_observer = RecordingSimulationProbeObserver::default();
    let failure = run_headless_pilot(
        HeadlessPilotControls {
            effect_result: SimulationEffectResult::ExternallyControlledFailure,
            ..HeadlessPilotControls::default()
        },
        Some(&mut failure_observer),
    )
    .map_err(|error| format!("failure pilot: {error:?}"))?;
    if success.behavior_identity == failure.behavior_identity {
        return Err("effect-result perturbation did not change behavior identity".to_string());
    }

    let receipts = format!(
        "# success\n{}\n# controlled-failure\n{}\ndivergence.effect-result={}=>{}\n",
        success.render(),
        failure.render(),
        success.behavior_identity,
        failure.behavior_identity,
    );
    let mut probes = b"# success\n".to_vec();
    probes.extend_from_slice(&success_observer.normalized_bytes());
    probes.extend_from_slice(b"# controlled-failure\n");
    probes.extend_from_slice(&failure_observer.normalized_bytes());
    Ok((receipts, probes))
}

fn write_artifact(path: &Path, bytes: &[u8]) -> Result<(), String> {
    let Some(parent) = path.parent() else {
        return Err(format!("artifact has no parent: {}", path.display()));
    };
    std::fs::create_dir_all(parent)
        .map_err(|error| format!("create {}: {error}", parent.display()))?;
    std::fs::write(path, bytes).map_err(|error| format!("write {}: {error}", path.display()))
}

fn check_artifact(path: &Path, expected: &[u8]) -> Result<(), String> {
    let actual =
        std::fs::read(path).map_err(|error| format!("read {}: {error}", path.display()))?;
    if actual == expected {
        Ok(())
    } else {
        Err(format!("stale artifact: {}", path.display()))
    }
}
