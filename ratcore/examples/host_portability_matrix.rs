use ratcore::host_portability::{
    EvidenceFreshness, HostEvidenceGrade, HostEvidenceMethod, HostEvidenceState, MATRIX_NON_CLAIMS,
    PortabilityProfileId, PortabilityReceipt, PortabilityReceiptContext, PortabilityReceiptParts,
    RunnerHostScopeId, RustTargetId, build_portability_matrix,
    built_in_portability_matrix_requirements, built_in_portability_profiles, built_in_rust_targets,
    check_portability_matrix, parse_portability_receipts_tsv, render_portability_matrix_markdown,
    render_portability_matrix_tsv, render_portability_profiles_markdown,
    render_portability_profiles_tsv, render_portability_receipts_tsv,
    render_portability_requirements_tsv, validate_portability_profiles,
};

fn main() {
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    let Some(mode) = args.first().map(String::as_str) else {
        usage();
    };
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
        std::process::exit(1);
    }

    match mode {
        "profiles-tsv" => print!("{}", render_portability_profiles_tsv(&profiles)),
        "profiles-markdown" => print!("{}", render_portability_profiles_markdown(&profiles)),
        "requirements-tsv" => print!("{}", render_portability_requirements_tsv(&requirements)),
        "receipt-row" => receipt_row(&args[1..], &profiles, &requirements),
        "check" => check(&args[1..], &profiles, &requirements, &targets),
        "matrix-tsv" | "matrix-markdown" | "validate" | "gate" => {
            if args.len() != 4 {
                usage();
            }
            let input = std::fs::read_to_string(&args[1]).unwrap_or_else(|error| {
                eprintln!("cannot read normalized receipts: {error}");
                std::process::exit(1);
            });
            let parsed = parse_portability_receipts_tsv(&input);
            if !parsed.issues.is_empty() {
                for issue in parsed.issues {
                    eprintln!("receipt parse error: {:?}:{}", issue.code, issue.subject);
                }
                std::process::exit(1);
            }
            let context = PortabilityReceiptContext {
                source_revision: &args[2],
                source_hash: &args[3],
                profiles: &profiles,
                requirements: &requirements,
                targets: &targets,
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
                        std::process::exit(1);
                    }
                    println!("normalized portability receipts are structurally valid");
                }
                "gate" => {
                    if !build.all_required_supported() {
                        for cell in build.cells.iter().filter(|cell| {
                            !cell.required_grades.is_empty() && !cell.status.is_passing()
                        }) {
                            eprintln!(
                                "required portability cell is non-passing: {}:{}:{}:{}",
                                cell.profile,
                                cell.target,
                                cell.status.as_str(),
                                cell.reason
                            );
                        }
                        std::process::exit(1);
                    }
                    println!("all maintained exact portability cells passed");
                }
                _ => unreachable!(),
            }
        }
        _ => usage(),
    }
}

fn check(
    args: &[String],
    profiles: &[ratcore::host_portability::PortabilityPackageProfile],
    requirements: &[ratcore::host_portability::PortabilityMatrixRequirement],
    targets: &[ratcore::host_portability::RustTargetDescriptor],
) {
    if !(3..=4).contains(&args.len()) {
        usage();
    }
    let input = std::fs::read_to_string(&args[0]).unwrap_or_else(|error| {
        eprintln!("cannot read normalized receipts: {error}");
        std::process::exit(1);
    });
    let parsed = parse_portability_receipts_tsv(&input);
    if !parsed.issues.is_empty() {
        for issue in parsed.issues {
            eprintln!("receipt parse error: {:?}:{}", issue.code, issue.subject);
        }
        std::process::exit(1);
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
        std::process::exit(1);
    }
}

fn receipt_row(
    args: &[String],
    profiles: &[ratcore::host_portability::PortabilityPackageProfile],
    requirements: &[ratcore::host_portability::PortabilityMatrixRequirement],
) {
    if args.len() != 9 {
        usage();
    }
    let grade = parse_grade(&args[3]);
    let method = parse_method(&args[4]);
    let state = parse_state(&args[5]);
    let profile = profiles
        .iter()
        .find(|profile| profile.id == args[0])
        .unwrap_or_else(|| {
            eprintln!("unknown profile: {}", args[0]);
            std::process::exit(64);
        });
    let requirement = requirements
        .iter()
        .find(|requirement| {
            requirement.profile == args[0]
                && requirement.target == args[1]
                && requirement.grade == grade
        })
        .unwrap_or_else(|| {
            eprintln!("no exact requirement for receipt");
            std::process::exit(64);
        });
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
}

fn parse_grade(value: &str) -> HostEvidenceGrade {
    match value {
        "compile" => HostEvidenceGrade::Compile,
        "native-host-test" => HostEvidenceGrade::NativeHostTest,
        "native-runtime-smoke" => HostEvidenceGrade::NativeRuntimeSmoke,
        "browser-runtime" => HostEvidenceGrade::BrowserRuntime,
        _ => usage(),
    }
}

fn parse_method(value: &str) -> HostEvidenceMethod {
    match value {
        "direct" => HostEvidenceMethod::Direct,
        "cross-compile" => HostEvidenceMethod::CrossCompile,
        "simulated" => HostEvidenceMethod::Simulated,
        "test-backend" => HostEvidenceMethod::TestBackend,
        "semantic" => HostEvidenceMethod::SemanticProjection,
        "screenshot" => HostEvidenceMethod::Screenshot,
        "experimental" => HostEvidenceMethod::Experimental,
        _ => usage(),
    }
}

fn parse_state(value: &str) -> HostEvidenceState {
    match value {
        "passed" => HostEvidenceState::Passed,
        "failed" => HostEvidenceState::Failed,
        "blocked" => HostEvidenceState::Blocked,
        "skipped" => HostEvidenceState::Skipped,
        "unsupported" => HostEvidenceState::Unsupported,
        _ => usage(),
    }
}

fn usage() -> ! {
    eprintln!(
        "usage: host_portability_matrix <profiles-tsv|profiles-markdown|requirements-tsv|receipt-row|check|matrix-tsv|matrix-markdown|validate|gate> ..."
    );
    std::process::exit(64);
}
