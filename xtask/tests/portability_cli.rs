//! CLI contract tests for `cargo xtask matrix` and `cargo xtask bless`.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use rats_verify::host_portability::{
    EvidenceFreshness, HostEvidenceGrade, HostEvidenceMethod, HostEvidenceState, MATRIX_NON_CLAIMS,
    PortabilityReceipt, PortabilityReceiptParts, RunnerHostScopeId, RustTargetId,
    TARGET_WASM_BROWSER, built_in_matrix_policy_views, built_in_portability_matrix_requirements,
    built_in_portability_profiles, parse_portability_receipts_tsv, receipt_binding_hash,
    render_portability_receipts_tsv,
};

const REVISION: &str = "0123456789abcdef0123456789abcdef01234567";
const SOURCE_HASH: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const LINUX: &str = "x86_64-unknown-linux-gnu";
const WINDOWS: &str = "x86_64-pc-windows-msvc";

fn binary() -> &'static str {
    env!("CARGO_BIN_EXE_rats-xtask")
}

fn fixture(label: &str) -> PathBuf {
    let directory = std::env::temp_dir().join(format!(
        "rats-xtask-portability-{label}-{}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&directory);
    std::fs::create_dir_all(&directory).expect("fixture directory");
    write(
        &directory,
        "Cargo.toml",
        "[workspace]\nmembers = []\nresolver = \"3\"\n",
    );
    directory
}

fn write(root: &Path, relative: &str, contents: &str) {
    let path = root.join(relative);
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).expect("fixture parent");
    }
    std::fs::write(path, contents).expect("fixture writes");
}

fn run(root: &Path, args: &[&str], environment: &[(&str, &str)]) -> Output {
    let mut command = Command::new(binary());
    command
        .args(args)
        .env("RATS_ROOT", root)
        .env("RATS_SOURCE_REVISION", REVISION)
        .env("RATS_SOURCE_HASH", SOURCE_HASH)
        .env("RATS_HOST_TARGET", LINUX)
        .current_dir(root);
    for (name, value) in environment {
        command.env(name, value);
    }
    command.output().expect("xtask runs")
}

fn combined(output: &Output) -> String {
    format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    )
}

fn write_policy_views(root: &Path) {
    let profiles = built_in_portability_profiles();
    let requirements = built_in_portability_matrix_requirements();
    for view in built_in_matrix_policy_views(&profiles, &requirements) {
        write(root, &view.path, &view.contents);
    }
}

fn write_receipt_table(root: &Path, receipts: &[PortabilityReceipt]) {
    write(
        root,
        "docs/generated/host-portability-matrix/receipts.tsv",
        &render_portability_receipts_tsv(receipts),
    );
}

fn fresh_receipt(
    requirement: &rats_verify::host_portability::PortabilityMatrixRequirement,
) -> PortabilityReceipt {
    let profiles = built_in_portability_profiles();
    let profile = profiles
        .iter()
        .find(|profile| profile.id == requirement.profile)
        .expect("profile for requirement");
    let runner = if requirement.target.as_str() == TARGET_WASM_BROWSER {
        LINUX
    } else {
        requirement.target.as_str()
    };
    PortabilityReceipt::new(PortabilityReceiptParts {
        id: format!(
            "receipt.{}.{}.{}",
            requirement.profile,
            requirement.target,
            requirement.grade.as_str()
        ),
        profile: requirement.profile.clone(),
        target: requirement.target.clone(),
        runner_host: RunnerHostScopeId::new(runner),
        grade: requirement.grade,
        method: HostEvidenceMethod::Direct,
        state: HostEvidenceState::Passed,
        source_revision: REVISION.to_string(),
        source_hash: SOURCE_HASH.to_string(),
        package_set_hash: profile.package_set_hash.clone(),
        command: requirement.command.clone(),
        command_hash: requirement.command_hash.clone(),
        toolchain: "rustc-test".to_string(),
        freshness: EvidenceFreshness::Fresh,
        diagnostic: "-".to_string(),
        non_claims: MATRIX_NON_CLAIMS.to_string(),
    })
}

fn pure_core_receipts() -> Vec<PortabilityReceipt> {
    built_in_portability_matrix_requirements()
        .iter()
        .filter(|requirement| requirement.profile.as_str() == "pure-core")
        .map(fresh_receipt)
        .collect()
}

fn read_receipts(path: &Path) -> Vec<PortabilityReceipt> {
    let text = std::fs::read_to_string(path).expect("receipt table");
    parse_portability_receipts_tsv(&text).receipts
}

fn checked_receipts(root: &Path) -> Vec<PortabilityReceipt> {
    read_receipts(&root.join("docs/generated/host-portability-matrix/receipts.tsv"))
}

#[test]
fn matrix_check_accepts_matching_fixture_and_requires_every_profile_cell() {
    let root = fixture("check-fresh");
    write_policy_views(&root);
    let mut receipts = pure_core_receipts();
    write_receipt_table(&root, &receipts);

    let passing = run(&root, &["matrix", "check"], &[]);
    assert!(passing.status.success(), "{}", combined(&passing));
    assert!(
        combined(&passing).contains("matrix check: policy valid"),
        "{}",
        combined(&passing)
    );

    let fresh = run(
        &root,
        &["matrix", "check", "--require-fresh", "pure-core"],
        &[],
    );
    assert!(fresh.status.success(), "{}", combined(&fresh));
    assert!(
        combined(&fresh).contains("require-fresh pure-core passed"),
        "{}",
        combined(&fresh)
    );

    receipts.remove(0);
    write_receipt_table(&root, &receipts);
    let stale = run(
        &root,
        &["matrix", "check", "--require-fresh", "pure-core"],
        &[],
    );
    assert!(!stale.status.success(), "{}", combined(&stale));
    assert!(
        combined(&stale).contains("require-fresh pure-core failed"),
        "{}",
        combined(&stale)
    );

    let ordinary = run(&root, &["matrix", "check"], &[]);
    assert!(
        ordinary.status.success(),
        "freshness must not fail the ordinary policy check: {}",
        combined(&ordinary)
    );
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn matrix_check_refuses_policy_view_drift_and_malformed_receipts() {
    let root = fixture("check-drift");
    write_policy_views(&root);
    write_receipt_table(&root, &[]);
    write(
        &root,
        "docs/generated/host-portability-matrix/profiles.tsv",
        "stale\n",
    );
    let drift = run(&root, &["matrix", "check"], &[]);
    assert!(!drift.status.success(), "{}", combined(&drift));
    assert!(
        combined(&drift).contains("policy view drift"),
        "{}",
        combined(&drift)
    );

    write_policy_views(&root);
    write(
        &root,
        "docs/generated/host-portability-matrix/receipts.tsv",
        "not-a-receipt-table\n",
    );
    let malformed = run(&root, &["matrix", "check"], &[]);
    assert!(!malformed.status.success(), "{}", combined(&malformed));
    assert!(
        combined(&malformed).contains("receipt parse error"),
        "{}",
        combined(&malformed)
    );
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn matrix_run_admits_the_exact_runner_and_records_a_blocked_mismatch() {
    let root = fixture("run-admission");
    write_policy_views(&root);
    write_receipt_table(&root, &[]);

    let blocked = run(
        &root,
        &[
            "matrix",
            "run",
            "--profile",
            "pure-core",
            "--target",
            WINDOWS,
            "--grade",
            "compile",
            "--output",
            "target/portability-receipts/blocked.tsv",
        ],
        &[],
    );
    assert_eq!(blocked.status.code(), Some(65), "{}", combined(&blocked));
    assert!(
        combined(&blocked).contains("result=blocked"),
        "{}",
        combined(&blocked)
    );
    let parsed = read_receipts(&root.join("target/portability-receipts/blocked.tsv"));
    assert_eq!(parsed.len(), 1);
    assert_eq!(parsed[0].state, HostEvidenceState::Blocked);
    assert_eq!(parsed[0].target.as_str(), WINDOWS);
    assert_eq!(parsed[0].runner_host.as_str(), LINUX);

    write(
        &root,
        "tools/run-host-portability-profile.sh",
        "#!/usr/bin/env bash\nprintf '%s' \"$*\" > \"$RATS_ROOT/run-args.txt\"\n",
    );
    let admitted = run(
        &root,
        &[
            "matrix",
            "run",
            "--profile",
            "pure-core",
            "--target",
            LINUX,
            "--grade",
            "compile",
            "--output",
            "target/portability-receipts/linux.tsv",
        ],
        &[],
    );
    assert!(admitted.status.success(), "{}", combined(&admitted));
    let args = std::fs::read_to_string(root.join("run-args.txt")).expect("runner args");
    assert_eq!(
        args,
        "pure-core x86_64-unknown-linux-gnu compile target/portability-receipts/linux.tsv"
    );

    std::fs::remove_file(root.join("tools/run-host-portability-profile.sh")).expect("remove stub");
    let missing = run(
        &root,
        &[
            "matrix",
            "run",
            "--profile",
            "pure-core",
            "--target",
            LINUX,
            "--grade",
            "compile",
            "--output",
            "target/portability-receipts/missing.tsv",
        ],
        &[],
    );
    assert_eq!(missing.status.code(), Some(65), "{}", combined(&missing));
    let parsed = parse_portability_receipts_tsv(
        &std::fs::read_to_string(root.join("target/portability-receipts/missing.tsv"))
            .expect("blocked receipt file"),
    )
    .receipts;
    assert_eq!(parsed[0].diagnostic, "missing-profile-runner-script");
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn matrix_ingest_dry_run_validates_without_writing_and_rejects_a_relabel() {
    let root = fixture("ingest");
    write_policy_views(&root);
    write_receipt_table(&root, &[]);
    let requirement = built_in_portability_matrix_requirements()
        .into_iter()
        .find(|requirement| {
            requirement.profile.as_str() == "pure-core"
                && requirement.target.as_str() == LINUX
                && requirement.grade == HostEvidenceGrade::Compile
        })
        .expect("linux pure-core compile requirement");
    let receipt = fresh_receipt(&requirement);
    write(
        &root,
        "target/downloaded/portability-linux.tsv",
        &render_portability_receipts_tsv(std::slice::from_ref(&receipt)),
    );

    let dry_run = run(
        &root,
        &[
            "matrix",
            "ingest",
            "--input",
            "target/downloaded",
            "--dry-run",
        ],
        &[],
    );
    assert!(dry_run.status.success(), "{}", combined(&dry_run));
    assert!(
        combined(&dry_run).contains("dry-run"),
        "{}",
        combined(&dry_run)
    );
    assert!(
        checked_receipts(&root).is_empty(),
        "dry-run must not write checked receipts"
    );

    let accepted = run(
        &root,
        &["matrix", "ingest", "--input", "target/downloaded"],
        &[],
    );
    assert!(accepted.status.success(), "{}", combined(&accepted));
    let merged = checked_receipts(&root);
    assert_eq!(merged.len(), 1);
    assert_eq!(merged[0].id, receipt.id);

    let mut relabeled = receipt.clone();
    relabeled.target = RustTargetId::new(WINDOWS);
    relabeled.binding_hash = receipt_binding_hash(&relabeled);
    write(
        &root,
        "target/relabeled/portability-windows.tsv",
        &render_portability_receipts_tsv(std::slice::from_ref(&relabeled)),
    );
    let rejected = run(
        &root,
        &["matrix", "ingest", "--input", "target/relabeled"],
        &[],
    );
    assert_eq!(rejected.status.code(), Some(65), "{}", combined(&rejected));
    assert!(
        combined(&rejected).contains("dropped receipt"),
        "{}",
        combined(&rejected)
    );
    let unchanged = checked_receipts(&root);
    assert_eq!(unchanged.len(), 1);
    assert_eq!(unchanged[0].id, receipt.id);
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn matrix_ingest_commit_writes_only_the_matrix_views() {
    let root = fixture("ingest-commit");
    write_policy_views(&root);
    write_receipt_table(&root, &[]);
    let requirement = built_in_portability_matrix_requirements()
        .into_iter()
        .find(|requirement| {
            requirement.profile.as_str() == "pure-core"
                && requirement.target.as_str() == LINUX
                && requirement.grade == HostEvidenceGrade::NativeHostTest
        })
        .expect("linux pure-core native test requirement");
    write(
        &root,
        "target/downloaded/portability-linux.tsv",
        &render_portability_receipts_tsv(std::slice::from_ref(&fresh_receipt(&requirement))),
    );
    git(&root, &["init", "-q"]);
    git(&root, &["add", "-A"]);
    git(
        &root,
        &[
            "-c",
            "user.name=Fixture",
            "-c",
            "user.email=fixture@example.invalid",
            "commit",
            "-q",
            "-m",
            "fixture",
        ],
    );

    let committed = run(
        &root,
        &[
            "matrix",
            "ingest",
            "--input",
            "target/downloaded",
            "--commit",
            "--bot-name",
            "rats-receipt-bot",
            "--bot-email",
            "rats-receipt-bot@users.noreply.github.com",
        ],
        &[],
    );
    assert!(committed.status.success(), "{}", combined(&committed));
    let subject = git(&root, &["log", "-1", "--pretty=%s"]);
    assert!(subject.contains("ingest direct receipts"), "{subject}");
    let names = git(&root, &["show", "--name-only", "--pretty=format:", "HEAD"]);
    assert!(!names.trim().is_empty(), "commit has no files");
    for name in names.lines().filter(|line| !line.trim().is_empty()) {
        assert!(
            name.starts_with("docs/generated/host-portability-matrix/"),
            "receipt commit touched {name}"
        );
    }
    let _ = std::fs::remove_dir_all(&root);
}

fn git(root: &Path, args: &[&str]) -> String {
    let output = Command::new("git")
        .args(args)
        .current_dir(root)
        .output()
        .expect("git runs");
    assert!(
        output.status.success(),
        "git {:?} failed: {}",
        args,
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8_lossy(&output.stdout).to_string()
}

#[test]
fn bless_checks_and_restores_semantic_and_replay_views() {
    let root = fixture("bless");
    let semantic = rats_verify::generated_views::built_in_semantic_views();
    let replay = rats_verify::generated_views::built_in_replay_views();
    for view in &semantic {
        write(&root, &view.path, "placeholder\n");
    }
    for view in &replay {
        write(&root, &view.path, "placeholder\n");
    }
    let snapshot = run(&root, &["bless", "snapshot"], &[]);
    assert!(snapshot.status.success(), "{}", combined(&snapshot));
    let replay_written = run(&root, &["bless", "replay"], &[]);
    assert!(
        replay_written.status.success(),
        "{}",
        combined(&replay_written)
    );
    let passing = run(&root, &["bless", "--check", "snapshot"], &[]);
    assert!(passing.status.success(), "{}", combined(&passing));

    let first = &semantic[0].path;
    write(&root, first, "corrupt\n");
    let drift = run(&root, &["bless", "--check", "snapshot"], &[]);
    assert!(!drift.status.success(), "{}", combined(&drift));
    assert!(combined(&drift).contains(first), "{}", combined(&drift));

    let restored = run(&root, &["bless", "snapshot"], &[]);
    assert!(restored.status.success(), "{}", combined(&restored));
    assert_eq!(
        std::fs::read(root.join(first)).expect("restored view"),
        semantic[0].bytes
    );
    let replay_check = run(&root, &["bless", "--check", "replay"], &[]);
    assert!(replay_check.status.success(), "{}", combined(&replay_check));
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn bless_refuses_a_visual_capture_bound_to_another_exact_target() {
    let root = fixture("bless-visual");
    let path = "docs/generated/iced/visual/chrome-shell.iced-visual.png";
    let bytes = b"fixture-png-bytes";
    let hash = ratcore::hash::blake3_hex(bytes);
    write(
        &root,
        path,
        &String::from_utf8(bytes.to_vec()).expect("fixture is utf-8"),
    );
    write(
        &root,
        "docs/generated/iced/visual-manifest.json",
        &format!(
            r#"{{"schema":"iced.visual-manifest.v1","entries":[{{"fixture_id":"chrome.shell","adapter":"iced-visual","artifact_path":"{path}","blake3":"{hash}","width":1,"height":1,"binding":{{"target_triple":"{LINUX}"}}}}]}}"#
        ),
    );

    let refused = run(
        &root,
        &["bless", "visual"],
        &[("RATS_HOST_TARGET", "aarch64-apple-darwin")],
    );
    assert_eq!(refused.status.code(), Some(65), "{}", combined(&refused));
    let text = combined(&refused);
    assert!(text.contains("refusing visual golden"), "{text}");
    assert!(text.contains(LINUX), "{text}");
    assert!(text.contains("aarch64-apple-darwin"), "{text}");
    assert_eq!(
        std::fs::read(root.join(path)).expect("untouched capture"),
        bytes
    );

    let matching = run(&root, &["bless", "--check", "visual"], &[]);
    assert!(matching.status.success(), "{}", combined(&matching));

    write(&root, path, "different-bytes");
    let drift = run(&root, &["bless", "--check", "visual"], &[]);
    assert!(!drift.status.success(), "{}", combined(&drift));
    assert!(
        combined(&drift).contains("differ from manifest"),
        "{}",
        combined(&drift)
    );
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn matrix_usage_is_rejected_without_side_effects() {
    let root = fixture("usage");
    for args in [
        vec!["matrix"],
        vec!["matrix", "run"],
        vec!["matrix", "ingest"],
        vec!["matrix", "ingest", "--input", "x", "--dry-run", "--commit"],
        vec!["bless", "snapshot", "replay"],
        vec!["bless", "--unknown"],
    ] {
        let output = run(&root, &args, &[]);
        assert_eq!(
            output.status.code(),
            Some(64),
            "{args:?}: {}",
            combined(&output)
        );
    }
    let _ = std::fs::remove_dir_all(&root);
}
