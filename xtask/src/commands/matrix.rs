//! `cargo xtask matrix`.
//!
//! Registration seam for host-portability view generation. Policy and render
//! logic live in `rats-verify`; this command only parses
//! arguments, reads and writes files, spawns the matching direct-host runner,
//! and emits receipts.

use std::fs;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::Command;

use rats_verify::host_portability::{
    BlockedRunnerReceiptParts, HostEvidenceGrade, PortabilityCheckOutcome, PortabilityMatrixCounts,
    PortabilityMatrixIssue, PortabilityPackageProfile, PortabilityReceipt,
    PortabilityReceiptContext, PortabilityRunnerDecision, blocked_runner_receipt,
    build_portability_matrix, built_in_matrix_policy_views, built_in_matrix_receipt_views,
    built_in_portability_matrix_requirements, built_in_portability_profiles, built_in_rust_targets,
    check_portability_matrix, classify_portability_runner, ingest_portability_receipts,
    parse_portability_receipts_tsv, render_portability_receipts_tsv,
};

use super::CommandSpec as RegisteredCommand;
use crate::context::Context;
use crate::output::{EX_DATAERR, EX_USAGE, emit_receipt};
use crate::portability;

mod dump;

/// Command registration.
pub const SPEC: RegisteredCommand = RegisteredCommand {
    name: "matrix",
    description: "check, run, or ingest exact host-portability evidence",
    run,
};

fn run(context: &Context, args: &[String]) -> u8 {
    match args.first().map(String::as_str) {
        Some("dump") => dump::run(&args[1..]),
        Some("check") => check(context, &args[1..]),
        Some("run") => run_profile(context, &args[1..]),
        Some("ingest") => ingest(context, &args[1..]),
        Some(flag) => {
            eprintln!("matrix: unknown subcommand: {flag}");
            usage();
            EX_USAGE
        }
        None => {
            usage();
            EX_USAGE
        }
    }
}

fn usage() {
    eprintln!("usage: cargo xtask matrix check [--require-fresh <profile>]");
    eprintln!(
        "       cargo xtask matrix run --profile <p> --target <t> --grade <g> --output <tsv>"
    );
    eprintln!(
        "       cargo xtask matrix ingest --input <dir> [--dry-run | --commit --bot-name <n> --bot-email <e>]"
    );
    eprintln!(
        "       cargo xtask matrix dump <packages-tsv|effects-tsv|packages-markdown|effects-markdown|profiles-tsv|profiles-markdown|requirements-tsv|policy|receipt-row|check|matrix-tsv|matrix-markdown|validate|gate> [args]"
    );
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

fn print_issue(prefix: &str, issue: &PortabilityMatrixIssue) {
    eprintln!(
        "{prefix}: {:?}:{}: {}",
        issue.code, issue.subject, issue.message
    );
}

fn print_counts(counts: PortabilityMatrixCounts) {
    println!(
        "matrix check: freshness supported={} stale={} missing={} failed={} blocked={} unsupported={} cross_only={} partial={} irrelevant={}",
        counts.supported,
        counts.stale,
        counts.missing,
        counts.failed,
        counts.blocked,
        counts.unsupported,
        counts.cross_only,
        counts.partial,
        counts.irrelevant,
    );
}

fn check(context: &Context, args: &[String]) -> u8 {
    let mut require_fresh: Option<String> = None;
    let mut index = 0;
    while index < args.len() {
        match args[index].as_str() {
            "--require-fresh" => {
                let Some(value) = args.get(index + 1) else {
                    eprintln!("matrix check: --require-fresh requires a profile");
                    return EX_USAGE;
                };
                if require_fresh.is_some() {
                    eprintln!("matrix check: --require-fresh may be passed once");
                    return EX_USAGE;
                }
                require_fresh = Some(value.clone());
                index += 2;
            }
            flag => {
                eprintln!("matrix check: unknown argument: {flag}");
                usage();
                return EX_USAGE;
            }
        }
    }

    let root = context.root();
    let profiles = built_in_portability_profiles();
    let requirements = built_in_portability_matrix_requirements();
    if let Some(profile) = &require_fresh
        && !profiles
            .iter()
            .any(|candidate| candidate.id.as_str() == profile)
    {
        eprintln!("matrix check: unknown profile for --require-fresh: {profile}");
        return EX_USAGE;
    }

    let (outcome, receipt_issues) = match current_matrix(root, require_fresh.as_deref()) {
        Ok(result) => result,
        Err(error) => {
            eprintln!("matrix check: {error}");
            return EX_DATAERR;
        }
    };
    for issue in &receipt_issues {
        print_issue("matrix check: receipt parse error", issue);
    }

    for issue in outcome.build.validity_issues() {
        print_issue("matrix check: policy error", issue);
    }

    let mut view_drift = false;
    for view in built_in_matrix_policy_views(&profiles, &requirements) {
        match fs::read(root.join(&view.path)) {
            Ok(bytes) if bytes == view.contents.as_bytes() => {}
            Ok(_) => {
                eprintln!(
                    "matrix check: policy view drift: {} does not match generated policy",
                    view.path
                );
                view_drift = true;
            }
            Err(error) => {
                eprintln!(
                    "matrix check: policy view unreadable: {}: {error}",
                    view.path
                );
                view_drift = true;
            }
        }
    }

    print_counts(outcome.counts);
    if let Some(profile) = &outcome.require_fresh {
        if outcome.require_fresh_passed {
            println!("matrix check: require-fresh {profile} passed");
        } else {
            eprintln!("matrix check: require-fresh {profile} failed");
        }
    }
    let past = receipt_issues.is_empty()
        && outcome.policy_valid()
        && outcome.require_fresh_passed
        && !view_drift;
    if past {
        println!("matrix check: policy valid");
        0
    } else {
        EX_DATAERR
    }
}

/// Builds the checked matrix at the current source and receipt table.
pub(crate) fn current_matrix(
    root: &Path,
    require_fresh: Option<&str>,
) -> Result<(PortabilityCheckOutcome, Vec<PortabilityMatrixIssue>), String> {
    let receipts_path = root.join(portability::RECEIPT_TABLE_PATH);
    let text = fs::read_to_string(&receipts_path)
        .map_err(|error| format!("cannot read {}: {error}", portability::RECEIPT_TABLE_PATH))?;
    let parsed = parse_portability_receipts_tsv(&text);
    let source = portability::source_identity(root)?;
    let profiles = built_in_portability_profiles();
    let requirements = built_in_portability_matrix_requirements();
    let targets = built_in_rust_targets();
    let receipt_context = PortabilityReceiptContext {
        source_revision: &source.revision,
        source_hash: &source.hash,
        profiles: &profiles,
        requirements: &requirements,
        targets: &targets,
    };
    let outcome = check_portability_matrix(&parsed.receipts, receipt_context, require_fresh);
    Ok((outcome, parsed.issues))
}

fn run_profile(context: &Context, args: &[String]) -> u8 {
    let mut profile_arg: Option<String> = None;
    let mut target_arg: Option<String> = None;
    let mut grade_arg: Option<String> = None;
    let mut output_arg: Option<String> = None;
    let mut index = 0;
    while index < args.len() {
        let slot = match args[index].as_str() {
            "--profile" => &mut profile_arg,
            "--target" => &mut target_arg,
            "--grade" => &mut grade_arg,
            "--output" => &mut output_arg,
            flag => {
                eprintln!("matrix run: unknown argument: {flag}");
                usage();
                return EX_USAGE;
            }
        };
        let Some(value) = args.get(index + 1) else {
            eprintln!("matrix run: {} requires a value", args[index]);
            return EX_USAGE;
        };
        if slot.is_some() {
            eprintln!("matrix run: {} may be passed once", args[index]);
            return EX_USAGE;
        }
        *slot = Some(value.clone());
        index += 2;
    }
    let (Some(profile_arg), Some(target_arg), Some(grade_arg), Some(output_arg)) =
        (profile_arg, target_arg, grade_arg, output_arg)
    else {
        eprintln!("matrix run: --profile, --target, --grade, and --output are all required");
        usage();
        return EX_USAGE;
    };
    let Some(grade) = parse_grade(&grade_arg) else {
        eprintln!("matrix run: unknown grade: {grade_arg}");
        return EX_USAGE;
    };

    let root = context.root();
    let profiles = built_in_portability_profiles();
    let requirements = built_in_portability_matrix_requirements();
    let targets = built_in_rust_targets();
    let Some(profile) = profiles
        .iter()
        .find(|candidate| candidate.id.as_str() == profile_arg)
    else {
        eprintln!("matrix run: unknown profile: {profile_arg}");
        return EX_USAGE;
    };
    let Some(requirement) = requirements.iter().find(|requirement| {
        requirement.profile == profile.id
            && requirement.target.as_str() == target_arg
            && requirement.grade == grade
    }) else {
        eprintln!(
            "matrix run: no maintained exact requirement for profile={profile_arg} target={target_arg} grade={grade_arg}"
        );
        return EX_USAGE;
    };

    let host = match portability::host_target(root) {
        Ok(host) => host,
        Err(error) => {
            eprintln!("matrix run: blocked: {error}");
            return EX_DATAERR;
        }
    };
    match classify_portability_runner(&target_arg, &host, &targets) {
        PortabilityRunnerDecision::Run => {
            run_external(root, profile, requirement, &host, &output_arg, &grade_arg)
        }
        decision => {
            let diagnostic = decision.blocked_diagnostic().unwrap_or("runner-blocked");
            publish_blocked(
                root,
                profile,
                requirement,
                &host,
                diagnostic,
                &output_arg,
                &grade_arg,
            )
        }
    }
}

fn run_external(
    root: &Path,
    profile: &PortabilityPackageProfile,
    requirement: &rats_verify::host_portability::PortabilityMatrixRequirement,
    host: &str,
    output_arg: &str,
    grade_arg: &str,
) -> u8 {
    let script = root.join("tools/run-host-portability-profile.sh");
    if !script.is_file() {
        return publish_blocked(
            root,
            profile,
            requirement,
            host,
            "missing-profile-runner-script",
            output_arg,
            grade_arg,
        );
    }
    println!(
        "matrix run: profile={} target={} grade={} runner={host}",
        profile.id, requirement.target, grade_arg
    );
    let status = Command::new(bash_executable())
        .arg(&script)
        .args([
            profile.id.as_str(),
            requirement.target.as_str(),
            grade_arg,
            output_arg,
        ])
        .current_dir(root)
        .status();
    match status {
        Ok(status) => status.code().unwrap_or(1).clamp(0, 255) as u8,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => publish_blocked(
            root,
            profile,
            requirement,
            host,
            "missing-prerequisite-bash",
            output_arg,
            grade_arg,
        ),
        Err(error) => {
            eprintln!("matrix run: cannot launch the profile runner: {error}");
            EX_DATAERR
        }
    }
}

fn bash_executable() -> &'static str {
    if cfg!(windows) {
        for candidate in [
            r"C:\Program Files\Git\bin\bash.exe",
            r"C:\Program Files\Git\usr\bin\bash.exe",
        ] {
            if Path::new(candidate).is_file() {
                return candidate;
            }
        }
    }
    "bash"
}

fn publish_blocked(
    root: &Path,
    profile: &PortabilityPackageProfile,
    requirement: &rats_verify::host_portability::PortabilityMatrixRequirement,
    host: &str,
    diagnostic: &str,
    output_arg: &str,
    grade_arg: &str,
) -> u8 {
    let source = match portability::source_identity(root) {
        Ok(source) => source,
        Err(error) => {
            eprintln!("matrix run: blocked receipt not written: {error}");
            return EX_DATAERR;
        }
    };
    let toolchain = match portability::toolchain(root) {
        Ok(toolchain) => toolchain,
        Err(error) => {
            eprintln!("matrix run: blocked receipt not written: {error}");
            return EX_DATAERR;
        }
    };
    let receipt = blocked_runner_receipt(BlockedRunnerReceiptParts {
        profile,
        requirement,
        runner_host: host,
        source_revision: &source.revision,
        source_hash: &source.hash,
        toolchain: &toolchain,
        diagnostic,
    });
    let output = portability::resolve(root, output_arg);
    if let Err(error) = append_receipt(&output, receipt) {
        eprintln!("matrix run: cannot write blocked receipt: {error}");
        return EX_DATAERR;
    }
    emit_receipt(
        profile.id.as_str(),
        grade_arg,
        &format!(
            "cargo xtask matrix run --profile {} --target {} --grade {}",
            profile.id, requirement.target, grade_arg
        ),
        "blocked",
        diagnostic,
        portability::DOCS_PATH,
    );
    eprintln!(
        "matrix run: blocked: profile={} target={} runner={host} diagnostic={diagnostic}",
        profile.id, requirement.target
    );
    EX_DATAERR
}

fn append_receipt(path: &Path, receipt: PortabilityReceipt) -> Result<(), String> {
    let existing = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => String::new(),
        Err(error) => return Err(format!("cannot read {}: {error}", path.display())),
    };
    if !existing.trim().is_empty() {
        let parsed = parse_portability_receipts_tsv(&existing);
        if !parsed.issues.is_empty() {
            return Err(format!("receipt table {} is malformed", path.display()));
        }
        if parsed.receipts.iter().any(|row| row.id == receipt.id) {
            return Err(format!("receipt identity already exists: {}", receipt.id));
        }
    }
    let rendered = render_portability_receipts_tsv(std::slice::from_ref(&receipt));
    let mut lines = rendered.lines();
    let header = lines.next().unwrap_or_default();
    let row = lines
        .next()
        .ok_or_else(|| "receipt renderer produced no row".to_string())?;
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .map_err(|error| format!("cannot create {}: {error}", parent.display()))?;
    }
    if existing.trim().is_empty() {
        fs::write(path, format!("{header}\n{row}\n"))
            .map_err(|error| format!("cannot write {}: {error}", path.display()))
    } else {
        let mut file = fs::OpenOptions::new()
            .append(true)
            .open(path)
            .map_err(|error| format!("cannot append {}: {error}", path.display()))?;
        if !existing.ends_with('\n') {
            writeln!(file).map_err(|error| format!("cannot append {}: {error}", path.display()))?;
        }
        writeln!(file, "{row}")
            .map_err(|error| format!("cannot append {}: {error}", path.display()))
    }
}

fn ingest(context: &Context, args: &[String]) -> u8 {
    let mut input_arg: Option<String> = None;
    let mut dry_run = false;
    let mut commit = false;
    let mut bot_name: Option<String> = None;
    let mut bot_email: Option<String> = None;
    let mut index = 0;
    while index < args.len() {
        match args[index].as_str() {
            "--input" => {
                let Some(value) = args.get(index + 1) else {
                    eprintln!("matrix ingest: --input requires a directory");
                    return EX_USAGE;
                };
                if input_arg.is_some() {
                    eprintln!("matrix ingest: --input may be passed once");
                    return EX_USAGE;
                }
                input_arg = Some(value.clone());
                index += 2;
            }
            "--dry-run" => {
                dry_run = true;
                index += 1;
            }
            "--commit" => {
                commit = true;
                index += 1;
            }
            "--bot-name" => {
                let Some(value) = args.get(index + 1) else {
                    eprintln!("matrix ingest: --bot-name requires a value");
                    return EX_USAGE;
                };
                bot_name = Some(value.clone());
                index += 2;
            }
            "--bot-email" => {
                let Some(value) = args.get(index + 1) else {
                    eprintln!("matrix ingest: --bot-email requires a value");
                    return EX_USAGE;
                };
                bot_email = Some(value.clone());
                index += 2;
            }
            flag => {
                eprintln!("matrix ingest: unknown argument: {flag}");
                usage();
                return EX_USAGE;
            }
        }
    }
    let Some(input_arg) = input_arg else {
        eprintln!("matrix ingest: --input is required");
        usage();
        return EX_USAGE;
    };
    if dry_run && commit {
        eprintln!("matrix ingest: --dry-run and --commit are mutually exclusive");
        return EX_USAGE;
    }
    if commit && (bot_name.is_none() || bot_email.is_none()) {
        eprintln!("matrix ingest: --commit requires --bot-name and --bot-email");
        return EX_USAGE;
    }

    let root = context.root();
    let input = portability::resolve(root, &input_arg);
    if !input.is_dir() {
        eprintln!("matrix ingest: input is not a directory: {input_arg}");
        return EX_DATAERR;
    }
    let mut files = Vec::new();
    collect_tsv_files(&input, &mut files);
    files.sort();

    let profiles = built_in_portability_profiles();
    let requirements = built_in_portability_matrix_requirements();
    let targets = built_in_rust_targets();
    let source = match portability::source_identity(root) {
        Ok(source) => source,
        Err(error) => {
            eprintln!("matrix ingest: {error}");
            return EX_DATAERR;
        }
    };

    let mut candidates = Vec::new();
    let mut file_failures = Vec::new();
    let mut parse_issues = Vec::new();
    for file in &files {
        let text = match fs::read_to_string(file) {
            Ok(text) => text,
            Err(error) => {
                file_failures.push(format!("cannot read {}: {error}", file.display()));
                continue;
            }
        };
        let parsed = parse_portability_receipts_tsv(&text);
        if parsed.issues.is_empty() {
            candidates.extend(parsed.receipts);
        } else {
            parse_issues.extend(parsed.issues);
            file_failures.push(format!(
                "dropped {}: malformed receipt table",
                file.display()
            ));
        }
    }
    for issue in &parse_issues {
        print_issue("matrix ingest: dropped receipt", issue);
    }
    for failure in &file_failures {
        eprintln!("matrix ingest: {failure}");
    }

    let checked_path = root.join(portability::RECEIPT_TABLE_PATH);
    let checked_text = match fs::read_to_string(&checked_path) {
        Ok(text) => text,
        Err(error) => {
            eprintln!(
                "matrix ingest: cannot read {}: {error}",
                portability::RECEIPT_TABLE_PATH
            );
            return EX_DATAERR;
        }
    };
    let checked = parse_portability_receipts_tsv(&checked_text);
    if !checked.issues.is_empty() {
        for issue in &checked.issues {
            print_issue("matrix ingest: checked receipt error", issue);
        }
        return EX_DATAERR;
    }

    let receipt_context = PortabilityReceiptContext {
        source_revision: &source.revision,
        source_hash: &source.hash,
        profiles: &profiles,
        requirements: &requirements,
        targets: &targets,
    };
    let result = ingest_portability_receipts(&checked.receipts, &candidates, receipt_context);
    for accepted in &result.accepted {
        println!("matrix ingest: accepted {accepted}");
    }
    for issue in &result.dropped {
        print_issue("matrix ingest: dropped receipt", issue);
    }

    let build = build_portability_matrix(&result.receipts, receipt_context);
    let views =
        built_in_matrix_receipt_views(&result.receipts, &build, &source.hash, requirements.len());

    if dry_run {
        for view in &views {
            let changed = fs::read(root.join(&view.path))
                .map_or(true, |bytes| bytes != view.contents.as_bytes());
            println!(
                "matrix ingest: dry-run {} {}",
                if changed { "would-write" } else { "unchanged" },
                view.path
            );
        }
        let failed = !result.dropped.is_empty() || !parse_issues.is_empty();
        println!(
            "matrix ingest: dry-run accepted={} dropped={} files={}",
            result.accepted.len(),
            result.dropped.len() + parse_issues.len(),
            files.len()
        );
        return if failed { EX_DATAERR } else { 0 };
    }

    for view in &views {
        if let Err(error) = portability::write_view(root, &view.path, view.contents.as_bytes()) {
            eprintln!("matrix ingest: {error}");
            return EX_DATAERR;
        }
    }
    if commit {
        if let Err(error) = commit_views(root, bot_name.as_deref(), bot_email.as_deref()) {
            eprintln!("matrix ingest: {error}");
            return EX_DATAERR;
        }
    }
    println!(
        "matrix ingest: accepted={} dropped={} views={}",
        result.accepted.len(),
        result.dropped.len() + parse_issues.len(),
        views.len()
    );
    if result.dropped.is_empty() && parse_issues.is_empty() {
        0
    } else {
        EX_DATAERR
    }
}

fn collect_tsv_files(directory: &Path, files: &mut Vec<PathBuf>) {
    let mut stack = vec![directory.to_path_buf()];
    while let Some(current) = stack.pop() {
        let Ok(entries) = fs::read_dir(&current) else {
            continue;
        };
        let mut paths = entries
            .filter_map(Result::ok)
            .map(|entry| entry.path())
            .collect::<Vec<_>>();
        paths.sort();
        for path in paths {
            if path.is_dir() {
                stack.push(path);
            } else if path.extension().is_some_and(|extension| extension == "tsv") {
                files.push(path);
            }
        }
    }
}

fn commit_views(
    root: &Path,
    bot_name: Option<&str>,
    bot_email: Option<&str>,
) -> Result<(), String> {
    let relative = rats_verify::host_portability::MATRIX_VIEW_DIR;
    let changed = Command::new("git")
        .args(["diff", "--quiet", "HEAD", "--", relative])
        .current_dir(root)
        .status()
        .map_err(|error| format!("cannot run git diff: {error}"))?;
    if changed.success() {
        println!("matrix ingest: no receipt view changes to commit");
        return Ok(());
    }
    let (name, email) = match (bot_name, bot_email) {
        (Some(name), Some(email)) => (name, email),
        _ => return Err("--commit requires --bot-name and --bot-email".to_string()),
    };
    let status = Command::new("git")
        .args([
            "-c",
            &format!("user.name={name}"),
            "-c",
            &format!("user.email={email}"),
            "commit",
            "--only",
            "-m",
            "chore(host-portability): ingest direct receipts",
            "--",
            relative,
        ])
        .current_dir(root)
        .status()
        .map_err(|error| format!("cannot run git commit: {error}"))?;
    if !status.success() {
        return Err("receipt-only git commit failed".to_string());
    }
    let head = Command::new("git")
        .args(["rev-parse", "--short", "HEAD"])
        .current_dir(root)
        .output()
        .map_err(|error| format!("cannot read the commit identity: {error}"))?;
    if head.status.success() {
        println!(
            "matrix ingest: committed {} at {}",
            relative,
            String::from_utf8_lossy(&head.stdout).trim()
        );
    }
    Ok(())
}
