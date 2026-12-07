//! Host-portability inventory and matrix view dumps.
//!
//! Policy and rendering live in `rats-verify`; this module parses arguments,
//! reads inputs, prints outputs, and reports process status. It is the seam the
//! retired `ratcore/examples/host_portability_*.rs` harnesses used.

use crate::output::EX_USAGE;
use rats_verify::host_portability::{
    EvidenceFreshness, HostEvidenceGrade, HostEvidenceMethod, HostEvidenceState, MATRIX_NON_CLAIMS,
    PortabilityMatrixRequirement, PortabilityPackageProfile, PortabilityProfileId,
    PortabilityReceipt, PortabilityReceiptContext, PortabilityReceiptParts, RunnerHostScopeId,
    RustTargetDescriptor, RustTargetId, build_portability_matrix, built_in_host_effects,
    built_in_package_surfaces, built_in_portability_matrix_requirements,
    built_in_portability_profiles, built_in_rust_targets, check_portability_matrix,
    parse_portability_receipts_tsv, render_effect_inventory_markdown, render_effect_inventory_tsv,
    render_package_inventory_markdown, render_package_inventory_tsv,
    render_portability_matrix_markdown, render_portability_matrix_tsv,
    render_portability_profiles_markdown, render_portability_profiles_tsv,
    render_portability_receipts_tsv, render_portability_requirements_tsv,
    validate_built_in_host_portability_policy, validate_portability_profiles,
};

/// Runs `cargo xtask matrix dump <mode> [args]`.
pub(super) fn run(args: &[String]) -> u8 {
    let Some(mode) = args.first().map(String::as_str) else {
        return usage();
    };
    let rest = &args[1..];
    match mode {
        "packages-tsv" => print!(
            "{}",
            render_package_inventory_tsv(&built_in_package_surfaces())
        ),
        "effects-tsv" => print!("{}", render_effect_inventory_tsv(&built_in_host_effects())),
        "packages-markdown" => print!(
            "{}",
            render_package_inventory_markdown(&built_in_package_surfaces())
        ),
        "effects-markdown" => print!(
            "{}",
            render_effect_inventory_markdown(&built_in_host_effects())
        ),
        _ => return run_matrix_policy(mode, rest),
    }
    0
}

fn run_matrix_policy(mode: &str, args: &[String]) -> u8 {
    let profiles = built_in_portability_profiles();
    let requirements = built_in_portability_matrix_requirements();
    let targets = built_in_rust_targets();
    let policy_issues = validate_portability_profiles(&profiles, &requirements, &targets);
    if !policy_issues.is_empty() {
        for issue in policy_issues {
            eprintln!(
                "portability matrix policy error: {:?}:{}",
                issue.code, issue.subject
            );
        }
        return 1;
    }
    match mode {
        "profiles-tsv" => print!("{}", render_portability_profiles_tsv(&profiles)),
        "profiles-markdown" => print!("{}", render_portability_profiles_markdown(&profiles)),
        "requirements-tsv" => print!("{}", render_portability_requirements_tsv(&requirements)),
        "policy" => {
            if !args.is_empty() {
                return usage();
            }
            let report = validate_built_in_host_portability_policy();
            if !report.is_valid() {
                for issue in report.issues {
                    eprintln!(
                        "host-portability policy error: {:?}:{}:{}",
                        issue.code, issue.domain, issue.subject
                    );
                }
                return 1;
            }
            println!("host portability policy is valid");
        }
        "receipt-row" => return receipt_row(args, &profiles, &requirements),
        "check" => return check(args, &profiles, &requirements, &targets),
        "matrix-tsv" | "matrix-markdown" | "validate" | "gate" => {
            return matrix_aggregate(mode, args, &profiles, &requirements, &targets);
        }
        _ => return usage(),
    }
    0
}

fn check(
    args: &[String],
    profiles: &[PortabilityPackageProfile],
    requirements: &[PortabilityMatrixRequirement],
    targets: &[RustTargetDescriptor],
) -> u8 {
    if !(3..=4).contains(&args.len()) {
        return usage();
    }
    let input = match std::fs::read_to_string(&args[0]) {
        Ok(input) => input,
        Err(error) => {
            eprintln!("cannot read normalized receipts: {error}");
            return 1;
        }
    };
    let parsed = parse_portability_receipts_tsv(&input);
    if !parsed.issues.is_empty() {
        for issue in parsed.issues {
            eprintln!("receipt parse error: {:?}:{}", issue.code, issue.subject);
        }
        return 1;
    }
    let context = PortabilityReceiptContext {
        source_revision: &args[1],
        source_hash: &args[2],
        profiles,
        requirements,
        targets,
    };
    let require_fresh = args.get(3).map(String::as_str);
    let outcome = check_portability_matrix(&parsed.receipts, context, require_fresh);
    if !outcome.policy_valid() {
        for issue in outcome.build.validity_issues() {
            eprintln!("matrix policy error: {:?}:{}", issue.code, issue.subject);
        }
    }
    let counts = outcome.counts;
    println!(
        "policy={}",
        if outcome.policy_valid() {
            "valid"
        } else {
            "invalid"
        }
    );
    println!(
        "require_fresh={}",
        match require_fresh {
            None => "not-requested",
            Some(_) if outcome.require_fresh_passed => "pass",
            Some(_) => "fail",
        }
    );
    println!("supported={}", counts.supported);
    println!("stale={}", counts.stale);
    println!("missing={}", counts.missing);
    println!("failed={}", counts.failed);
    println!("blocked={}", counts.blocked);
    println!("unsupported={}", counts.unsupported);
    println!("cross_only={}", counts.cross_only);
    println!("partial={}", counts.partial);
    println!("maintained={}", counts.maintained());
    if !outcome.passed() {
        return 1;
    }
    0
}

fn matrix_aggregate(
    mode: &str,
    args: &[String],
    profiles: &[PortabilityPackageProfile],
    requirements: &[PortabilityMatrixRequirement],
    targets: &[RustTargetDescriptor],
) -> u8 {
    if args.len() != 3 {
        return usage();
    }
    let input = match std::fs::read_to_string(&args[0]) {
        Ok(input) => input,
        Err(error) => {
            eprintln!("cannot read normalized receipts: {error}");
            return 1;
        }
    };
    let parsed = parse_portability_receipts_tsv(&input);
    if !parsed.issues.is_empty() {
        for issue in parsed.issues {
            eprintln!("receipt parse error: {:?}:{}", issue.code, issue.subject);
        }
        return 1;
    }
    let context = PortabilityReceiptContext {
        source_revision: &args[1],
        source_hash: &args[2],
        profiles,
        requirements,
        targets,
    };
    let build = build_portability_matrix(&parsed.receipts, context);
    match mode {
        "matrix-tsv" => print!("{}", render_portability_matrix_tsv(&build)),
        "matrix-markdown" => print!("{}", render_portability_matrix_markdown(&build)),
        "validate" => {
            if !build.issues.is_empty() {
                for issue in build.issues {
                    eprintln!(
                        "receipt validation error: {:?}:{}",
                        issue.code, issue.subject
                    );
                }
                return 1;
            }
            println!("normalized portability receipts are structurally valid");
        }
        "gate" => {
            if !build.all_required_supported() {
                for cell in build
                    .cells
                    .iter()
                    .filter(|cell| !cell.required_grades.is_empty() && !cell.status.is_passing())
                {
                    eprintln!(
                        "required portability cell is non-passing: {}:{}:{}:{}",
                        cell.profile,
                        cell.target,
                        cell.status.as_str(),
                        cell.reason
                    );
                }
                return 1;
            }
            println!("all maintained exact portability cells passed");
        }
        _ => unreachable!("mode checked by caller"),
    }
    0
}

fn receipt_row(
    args: &[String],
    profiles: &[PortabilityPackageProfile],
    requirements: &[PortabilityMatrixRequirement],
) -> u8 {
    if args.len() != 9 {
        return usage();
    }
    let Some(grade) = parse_grade(&args[3]) else {
        return usage();
    };
    let Some(method) = parse_method(&args[4]) else {
        return usage();
    };
    let Some(state) = parse_state(&args[5]) else {
        return usage();
    };
    let Some(profile) = profiles.iter().find(|profile| profile.id == args[0]) else {
        eprintln!("unknown profile: {}", args[0]);
        return EX_USAGE;
    };
    let Some(requirement) = requirements.iter().find(|requirement| {
        requirement.profile == args[0]
            && requirement.target == args[1]
            && requirement.grade == grade
    }) else {
        eprintln!("no exact requirement for receipt");
        return EX_USAGE;
    };
    let receipt = PortabilityReceipt::new(PortabilityReceiptParts {
        id: format!("receipt.{}.{}.{}", args[0], args[1], grade.as_str()),
        profile: PortabilityProfileId::new(&args[0]),
        target: RustTargetId::new(&args[1]),
        runner_host: RunnerHostScopeId::new(&args[2]),
        grade,
        method,
        state,
        source_revision: args[6].clone(),
        source_hash: args[7].clone(),
        package_set_hash: profile.package_set_hash.clone(),
        command: requirement.command.clone(),
        command_hash: requirement.command_hash.clone(),
        toolchain: args[8].clone(),
        freshness: EvidenceFreshness::Fresh,
        diagnostic: if state == HostEvidenceState::Passed {
            "-".to_string()
        } else {
            "command-non-passing".to_string()
        },
        non_claims: MATRIX_NON_CLAIMS.to_string(),
    });
    let rendered = render_portability_receipts_tsv(&[receipt]);
    println!("{}", rendered.lines().nth(1).expect("one receipt row"));
    0
}

fn parse_grade(value: &str) -> Option<HostEvidenceGrade> {
    match value {
        "compile" => Some(HostEvidenceGrade::Compile),
        "native-host-test" => Some(HostEvidenceGrade::NativeHostTest),
        "native-runtime-smoke" => Some(HostEvidenceGrade::NativeRuntimeSmoke),
        "browser-runtime" => Some(HostEvidenceGrade::BrowserRuntime),
        _ => None,
    }
}

fn parse_method(value: &str) -> Option<HostEvidenceMethod> {
    match value {
        "direct" => Some(HostEvidenceMethod::Direct),
        "cross-compile" => Some(HostEvidenceMethod::CrossCompile),
        "simulated" => Some(HostEvidenceMethod::Simulated),
        "test-backend" => Some(HostEvidenceMethod::TestBackend),
        "semantic" => Some(HostEvidenceMethod::SemanticProjection),
        "screenshot" => Some(HostEvidenceMethod::Screenshot),
        "experimental" => Some(HostEvidenceMethod::Experimental),
        _ => None,
    }
}

fn parse_state(value: &str) -> Option<HostEvidenceState> {
    match value {
        "passed" => Some(HostEvidenceState::Passed),
        "failed" => Some(HostEvidenceState::Failed),
        "blocked" => Some(HostEvidenceState::Blocked),
        "skipped" => Some(HostEvidenceState::Skipped),
        "unsupported" => Some(HostEvidenceState::Unsupported),
        _ => None,
    }
}

fn usage() -> u8 {
    eprintln!(
        "usage: cargo xtask matrix dump <packages-tsv|effects-tsv|packages-markdown|effects-markdown|profiles-tsv|profiles-markdown|requirements-tsv|policy|receipt-row|check|matrix-tsv|matrix-markdown|validate|gate> [args]"
    );
    EX_USAGE
}
