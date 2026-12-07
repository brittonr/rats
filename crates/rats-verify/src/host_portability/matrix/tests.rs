use std::collections::BTreeSet;

const SOURCE_REVISION: &str = "0123456789012345678901234567890123456789";
const SOURCE_HASH: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";

fn policy() -> (
    Vec<super::PortabilityPackageProfile>,
    Vec<super::PortabilityMatrixRequirement>,
    Vec<super::super::RustTargetDescriptor>,
) {
    (
        super::built_in_portability_profiles(),
        super::built_in_portability_matrix_requirements(),
        super::super::built_in_rust_targets(),
    )
}

fn receipt_for(
    requirement: &super::PortabilityMatrixRequirement,
    profile: &super::PortabilityPackageProfile,
    method: super::super::HostEvidenceMethod,
    state: super::super::HostEvidenceState,
) -> super::PortabilityReceipt {
    let runner = if requirement.target == super::super::TARGET_WASM_BROWSER {
        super::super::TARGET_X86_64_LINUX_GNU
    } else {
        requirement.target.as_str()
    };
    super::PortabilityReceipt::new(super::PortabilityReceiptParts {
        id: format!("receipt.{}", requirement.id),
        profile: requirement.profile.clone(),
        target: requirement.target.clone(),
        runner_host: super::RunnerHostScopeId::new(runner),
        grade: requirement.grade,
        method,
        state,
        source_revision: SOURCE_REVISION.to_string(),
        source_hash: SOURCE_HASH.to_string(),
        package_set_hash: profile.package_set_hash.clone(),
        command: requirement.command.clone(),
        command_hash: requirement.command_hash.clone(),
        toolchain: "rustc-1.89.0".to_string(),
        freshness: super::super::EvidenceFreshness::Fresh,
        diagnostic: "-".to_string(),
        non_claims: super::MATRIX_NON_CLAIMS.to_string(),
    })
}

fn context<'a>(
    profiles: &'a [super::PortabilityPackageProfile],
    requirements: &'a [super::PortabilityMatrixRequirement],
    targets: &'a [super::super::RustTargetDescriptor],
) -> super::PortabilityReceiptContext<'a> {
    super::PortabilityReceiptContext {
        source_revision: SOURCE_REVISION,
        source_hash: SOURCE_HASH,
        profiles,
        requirements,
        targets,
    }
}

#[test]
fn profiles_are_generated_from_inventory_without_workspace_expansion() {
    let (profiles, requirements, targets) = policy();
    assert!(super::validate_portability_profiles(&profiles, &requirements, &targets).is_empty());
    for profile in &profiles {
        assert_eq!(
            profile.id.as_str(),
            profile.role.as_str(),
            "each generated profile is named after its role"
        );
    }

    let pure = profiles
        .iter()
        .find(|profile| profile.id == "pure-core")
        .expect("pure profile");
    assert_eq!(
        pure.packages
            .iter()
            .map(|package| package.package.as_str())
            .collect::<Vec<_>>(),
        vec!["ratcore", "rats-workbench", "splat-core"]
    );
    let reusable = profiles
        .iter()
        .find(|profile| profile.id == "reusable-subwayrat")
        .expect("reusable profile");
    assert!(
        reusable
            .packages
            .iter()
            .any(|package| package.package == "rat-keymap")
    );
    assert!(
        reusable
            .packages
            .iter()
            .all(|package| package.package != "rat-showcase")
    );
    assert!(
        reusable
            .packages
            .iter()
            .all(|package| package.package != "iced-showcase")
    );
    let meteorite = profiles
        .iter()
        .find(|profile| profile.id == "meteorite-web")
        .expect("Meteorite web profile");
    assert_eq!(
        meteorite
            .packages
            .iter()
            .map(|package| package.package.as_str())
            .collect::<Vec<_>>(),
        vec!["met-core", "met-widgets"]
    );
    let meteorite_components = profiles
        .iter()
        .find(|profile| profile.id == "meteorite-components-wasm")
        .expect("Meteorite component profile");
    assert!(
        meteorite_components
            .packages
            .iter()
            .any(|package| package.package == "met-docking")
    );
    assert!(
        meteorite_components
            .packages
            .iter()
            .any(|package| package.package == "meteorite")
    );
    assert!(
        meteorite_components
            .packages
            .iter()
            .all(|package| package.package != "met-showcase")
    );
    assert!(requirements.iter().any(|requirement| {
        requirement.profile == "reusable-subwayrat"
            && requirement.target == super::super::TARGET_WASM_BROWSER
            && requirement.grade == super::super::HostEvidenceGrade::Compile
    }));
    assert!(requirements.iter().any(|requirement| {
        requirement.profile == "meteorite-components-wasm"
            && requirement.target == super::super::TARGET_WASM_BROWSER
            && requirement.grade == super::super::HostEvidenceGrade::Compile
    }));
    let showcase = profiles
        .iter()
        .find(|profile| profile.id == "meteorite-showcase-web")
        .expect("Meteorite showcase web profile");
    assert_eq!(
        showcase
            .packages
            .iter()
            .map(|package| package.package.as_str())
            .collect::<Vec<_>>(),
        vec!["met-showcase"]
    );
    assert!(profiles.iter().all(|profile| profile.id != "workspace"));
}

#[test]
fn the_iced_packages_are_maintained_native_profiles_with_a_separate_wayland_cell() {
    let (profiles, requirements, targets) = policy();
    assert!(
        profiles.iter().all(|profile| profile.id != "experimental"),
        "promotion removed the experimental profile"
    );
    for id in ["native-iced", "native-iced-wayland"] {
        let profile = profiles
            .iter()
            .find(|profile| profile.id == id)
            .unwrap_or_else(|| panic!("{id} profile"));
        assert_eq!(
            profile
                .packages
                .iter()
                .map(|package| package.package.as_str())
                .collect::<Vec<_>>(),
            vec![
                "iced-showcase",
                "iced-splat",
                "iced-widgets",
                "iced-workbench",
                "rats-iced",
            ],
            "{id}"
        );
    }
    let grades = |profile: &str, target: &str| {
        requirements
            .iter()
            .filter(|requirement| requirement.profile == profile && requirement.target == target)
            .map(|requirement| requirement.grade)
            .collect::<Vec<_>>()
    };
    for target in [
        super::super::TARGET_X86_64_LINUX_GNU,
        super::super::TARGET_X86_64_WINDOWS_MSVC,
        super::super::TARGET_AARCH64_APPLE_DARWIN,
    ] {
        assert_eq!(
            grades("native-iced", target),
            vec![
                super::super::HostEvidenceGrade::Compile,
                super::super::HostEvidenceGrade::NativeHostTest,
                super::super::HostEvidenceGrade::NativeRuntimeSmoke,
            ],
            "native-iced requires compile, native tests, and a runtime smoke on {target}"
        );
    }
    assert_eq!(
        grades("native-iced", super::super::TARGET_WASM_BROWSER),
        vec![],
        "the native Iced windows are not a browser target"
    );
    assert_eq!(
        grades("native-iced-wayland", super::super::TARGET_X86_64_LINUX_GNU),
        vec![super::super::HostEvidenceGrade::NativeRuntimeSmoke],
        "the Wayland cell needs only its own runtime smoke; compile and tests are the same build"
    );
    for target in [
        super::super::TARGET_X86_64_WINDOWS_MSVC,
        super::super::TARGET_AARCH64_APPLE_DARWIN,
        super::super::TARGET_WASM_BROWSER,
    ] {
        assert_eq!(
            grades("native-iced-wayland", target),
            vec![],
            "Wayland exists only on Linux: {target}"
        );
    }
    let wayland = requirements
        .iter()
        .find(|requirement| requirement.profile == "native-iced-wayland")
        .expect("Wayland requirement");
    assert!(
        !wayland.allows_cross_compile,
        "a runtime smoke on a compositor cannot be cross-compiled evidence"
    );
    for requirement in requirements
        .iter()
        .filter(|requirement| requirement.profile == "native-iced")
    {
        assert_eq!(
            requirement.allows_cross_compile,
            requirement.grade == super::super::HostEvidenceGrade::Compile,
            "only the compile grade may fall back to cross-compiled evidence: {}",
            requirement.id
        );
    }
    let x11_runtime = requirements
        .iter()
        .find(|requirement| {
            requirement.profile == "native-iced"
                && requirement.target == super::super::TARGET_X86_64_LINUX_GNU
                && requirement.grade == super::super::HostEvidenceGrade::NativeRuntimeSmoke
        })
        .expect("X11 runtime requirement");
    assert_ne!(
        wayland.command, x11_runtime.command,
        "the two window paths run different commands"
    );
    assert_ne!(wayland.command_hash, x11_runtime.command_hash);
    assert!(super::validate_portability_profiles(&profiles, &requirements, &targets).is_empty());
}

#[test]
fn the_iced_profiles_reject_packages_outside_the_library_and_shell_roles() {
    let (profiles, requirements, targets) = policy();
    for id in ["native-iced", "native-iced-wayland"] {
        let index = profiles
            .iter()
            .position(|profile| profile.id == id)
            .expect("Iced profile");
        for foreign in [
            super::super::PortabilityRole::PureCore,
            super::super::PortabilityRole::BackendAdapter,
            super::super::PortabilityRole::EvidenceHarness,
        ] {
            let mut drifted = profiles.clone();
            drifted[index].packages[0].role = foreign;
            drifted[index].package_set_hash = super::package_profile_hash(
                drifted[index].id.as_str(),
                drifted[index].role,
                &drifted[index].packages,
            );
            let issues = super::validate_portability_profiles(&drifted, &requirements, &targets);
            assert!(
                issues.iter().any(|issue| issue.code
                    == super::PortabilityMatrixIssueCode::PackageSetMismatch
                    && issue.message.contains("role or target scope")),
                "{id} accepted a {foreign:?} package: {issues:?}"
            );
        }
    }
}

#[test]
fn malformed_library_profile_drift_fails_closed() {
    let (profiles, requirements, targets) = policy();
    let reusable_index = profiles
        .iter()
        .position(|profile| profile.id == "reusable-subwayrat")
        .expect("reusable profile");

    let mut omitted = profiles.clone();
    omitted[reusable_index].packages.pop();
    let omitted_issues = super::validate_portability_profiles(&omitted, &requirements, &targets);
    assert!(
        omitted_issues
            .iter()
            .any(|issue| issue.code == super::PortabilityMatrixIssueCode::PackageSetMismatch)
    );

    let mut duplicated = profiles.clone();
    let duplicate = duplicated[reusable_index].packages[0].clone();
    duplicated[reusable_index].packages.insert(0, duplicate);
    let duplicate_issues =
        super::validate_portability_profiles(&duplicated, &requirements, &targets);
    assert!(
        duplicate_issues
            .iter()
            .any(|issue| issue.code == super::PortabilityMatrixIssueCode::PackageSetMismatch)
    );

    let mut reordered = profiles.clone();
    reordered[reusable_index].packages.swap(0, 1);
    let reordered_issues =
        super::validate_portability_profiles(&reordered, &requirements, &targets);
    assert!(
        reordered_issues
            .iter()
            .any(|issue| issue.code == super::PortabilityMatrixIssueCode::PackageSetMismatch)
    );

    let mut native_scoped = profiles.clone();
    native_scoped[reusable_index].packages[0].target_scope =
        super::super::HostTargetScopeId::new(super::super::SCOPE_NATIVE_UNCLAIMED);
    native_scoped[reusable_index].package_set_hash = super::package_profile_hash(
        native_scoped[reusable_index].id.as_str(),
        native_scoped[reusable_index].role,
        &native_scoped[reusable_index].packages,
    );
    let native_issues =
        super::validate_portability_profiles(&native_scoped, &requirements, &targets);
    assert!(
        native_issues
            .iter()
            .any(|issue| issue.code == super::PortabilityMatrixIssueCode::PackageSetMismatch)
    );
}

#[test]
fn empty_receipts_keep_required_cells_missing_and_other_cells_explicit() {
    let (profiles, requirements, targets) = policy();
    let build = super::build_portability_matrix(&[], context(&profiles, &requirements, &targets));
    assert!(build.issues.is_empty());
    assert!(!build.all_required_supported());
    assert!(build.cells.iter().any(|cell| {
        cell.profile == "pure-core"
            && cell.target == super::super::TARGET_AARCH64_APPLE_DARWIN
            && cell.status == super::PortabilityMatrixStatus::Missing
    }));
    for (profile, target, status) in [
        (
            "native-iced",
            super::super::TARGET_X86_64_LINUX_GNU,
            super::PortabilityMatrixStatus::Missing,
        ),
        (
            "native-iced",
            super::super::TARGET_X86_64_WINDOWS_MSVC,
            super::PortabilityMatrixStatus::Missing,
        ),
        (
            "native-iced",
            super::super::TARGET_AARCH64_APPLE_DARWIN,
            super::PortabilityMatrixStatus::Missing,
        ),
        (
            "native-iced-wayland",
            super::super::TARGET_X86_64_LINUX_GNU,
            super::PortabilityMatrixStatus::Missing,
        ),
        (
            "native-iced-wayland",
            super::super::TARGET_X86_64_WINDOWS_MSVC,
            super::PortabilityMatrixStatus::Irrelevant,
        ),
    ] {
        assert!(
            build.cells.iter().any(|cell| cell.profile == profile
                && cell.target == target
                && cell.status == status),
            "{profile} on {target} should be {status:?} without receipts"
        );
    }
    assert!(build.cells.iter().any(|cell| {
        cell.profile == "native-terminal"
            && cell.target == super::super::TARGET_WASM_BROWSER
            && cell.status == super::PortabilityMatrixStatus::Irrelevant
    }));
}

/// Fresh direct passing receipts for every required grade of one profile on one target.
fn passing_receipts(
    profiles: &[super::PortabilityPackageProfile],
    requirements: &[super::PortabilityMatrixRequirement],
    profile_id: &str,
    target: &str,
) -> Vec<super::PortabilityReceipt> {
    let profile = profiles
        .iter()
        .find(|profile| profile.id == profile_id)
        .expect("profile");
    requirements
        .iter()
        .filter(|requirement| requirement.profile == profile_id && requirement.target == target)
        .map(|requirement| {
            receipt_for(
                requirement,
                profile,
                super::super::HostEvidenceMethod::Direct,
                super::super::HostEvidenceState::Passed,
            )
        })
        .collect()
}

fn cell_status(
    build: &super::PortabilityMatrixBuild,
    profile: &str,
    target: &str,
) -> super::PortabilityMatrixStatus {
    build
        .cells
        .iter()
        .find(|cell| cell.profile == profile && cell.target == target)
        .unwrap_or_else(|| panic!("{profile} on {target} cell"))
        .status
}

#[test]
fn linux_iced_receipts_support_only_the_linux_cell_and_leave_the_rest_missing() {
    let (profiles, requirements, targets) = policy();
    let receipts = passing_receipts(
        &profiles,
        &requirements,
        "native-iced",
        super::super::TARGET_X86_64_LINUX_GNU,
    );
    assert_eq!(
        receipts.len(),
        3,
        "compile, native tests, and runtime smoke"
    );
    let build =
        super::build_portability_matrix(&receipts, context(&profiles, &requirements, &targets));
    assert!(build.issues.is_empty(), "{:?}", build.issues);

    let linux = super::super::TARGET_X86_64_LINUX_GNU;
    assert_eq!(
        cell_status(&build, "native-iced", linux),
        super::PortabilityMatrixStatus::Supported
    );
    assert_eq!(
        cell_status(
            &build,
            "native-iced",
            super::super::TARGET_X86_64_WINDOWS_MSVC
        ),
        super::PortabilityMatrixStatus::Missing
    );
    assert_eq!(
        cell_status(
            &build,
            "native-iced",
            super::super::TARGET_AARCH64_APPLE_DARWIN
        ),
        super::PortabilityMatrixStatus::Missing
    );
    assert_eq!(
        cell_status(&build, "native-iced-wayland", linux),
        super::PortabilityMatrixStatus::Missing,
        "the receipts of the X11-path profile never satisfy the Wayland cell"
    );
    assert_eq!(
        cell_status(&build, "native-terminal", linux),
        super::PortabilityMatrixStatus::Missing,
        "Iced receipts never satisfy another renderer's cell"
    );
}

#[test]
fn a_wayland_receipt_supports_only_the_wayland_cell() {
    let (profiles, requirements, targets) = policy();
    let linux = super::super::TARGET_X86_64_LINUX_GNU;
    let receipts = passing_receipts(&profiles, &requirements, "native-iced-wayland", linux);
    assert_eq!(
        receipts.len(),
        1,
        "the Wayland cell requires one runtime smoke"
    );
    let build =
        super::build_portability_matrix(&receipts, context(&profiles, &requirements, &targets));
    assert!(build.issues.is_empty(), "{:?}", build.issues);
    assert_eq!(
        cell_status(&build, "native-iced-wayland", linux),
        super::PortabilityMatrixStatus::Supported
    );
    assert_eq!(
        cell_status(&build, "native-iced", linux),
        super::PortabilityMatrixStatus::Missing,
        "a Wayland runtime smoke never satisfies the X11-path cell"
    );
}

#[test]
fn an_iced_receipt_cannot_be_relabeled_for_the_other_iced_profile() {
    let (profiles, requirements, targets) = policy();
    let linux = super::super::TARGET_X86_64_LINUX_GNU;
    let mut relabeled = passing_receipts(&profiles, &requirements, "native-iced", linux)
        .into_iter()
        .find(|receipt| receipt.grade == super::super::HostEvidenceGrade::NativeRuntimeSmoke)
        .expect("the X11-path runtime smoke receipt");
    relabeled.id = "receipt.relabeled".to_string();
    relabeled.profile = super::PortabilityProfileId::new("native-iced-wayland");
    relabeled.binding_hash = super::receipt_binding_hash(&relabeled);

    let issues = super::validate_portability_receipts(
        std::slice::from_ref(&relabeled),
        context(&profiles, &requirements, &targets),
    );
    let codes = issues
        .iter()
        .map(|issue| issue.code)
        .collect::<BTreeSet<_>>();
    assert!(
        codes.contains(&super::PortabilityMatrixIssueCode::PackageSetMismatch),
        "{issues:?}"
    );
    assert!(
        codes.contains(&super::PortabilityMatrixIssueCode::CommandMismatch),
        "{issues:?}"
    );
    let build = super::build_portability_matrix(
        std::slice::from_ref(&relabeled),
        context(&profiles, &requirements, &targets),
    );
    assert_ne!(
        cell_status(&build, "native-iced-wayland", linux),
        super::PortabilityMatrixStatus::Supported
    );
}

#[test]
fn direct_exact_receipts_support_only_their_profile_target_and_required_grades() {
    let (profiles, requirements, targets) = policy();
    let profile = profiles
        .iter()
        .find(|profile| profile.id == "pure-core")
        .expect("pure profile");
    let selected = requirements
        .iter()
        .filter(|requirement| {
            requirement.profile == "pure-core"
                && requirement.target == super::super::TARGET_X86_64_LINUX_GNU
        })
        .map(|requirement| {
            let mut receipt = receipt_for(
                requirement,
                profile,
                super::super::HostEvidenceMethod::Direct,
                super::super::HostEvidenceState::Passed,
            );
            receipt.source_revision = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb".to_string();
            receipt.binding_hash = super::receipt_binding_hash(&receipt);
            receipt
        })
        .collect::<Vec<_>>();
    let build =
        super::build_portability_matrix(&selected, context(&profiles, &requirements, &targets));

    assert!(build.cells.iter().any(|cell| {
        cell.profile == "pure-core"
            && cell.target == super::super::TARGET_X86_64_LINUX_GNU
            && cell.status == super::PortabilityMatrixStatus::Supported
    }));
    assert!(build.cells.iter().any(|cell| {
        cell.profile == "pure-core"
            && cell.target == super::super::TARGET_X86_64_WINDOWS_MSVC
            && cell.status == super::PortabilityMatrixStatus::Missing
    }));
}

#[test]
fn cross_compile_simulation_and_experimental_evidence_never_promote_native_support() {
    let (profiles, requirements, targets) = policy();
    let profile = profiles
        .iter()
        .find(|profile| profile.id == "pure-core")
        .expect("pure profile");
    let selected = requirements
        .iter()
        .filter(|requirement| {
            requirement.profile == "pure-core"
                && requirement.target == super::super::TARGET_X86_64_WINDOWS_MSVC
        })
        .map(|requirement| {
            let method = if requirement.grade == super::super::HostEvidenceGrade::Compile {
                super::super::HostEvidenceMethod::CrossCompile
            } else {
                super::super::HostEvidenceMethod::Direct
            };
            receipt_for(
                requirement,
                profile,
                method,
                super::super::HostEvidenceState::Passed,
            )
        })
        .collect::<Vec<_>>();
    let build =
        super::build_portability_matrix(&selected, context(&profiles, &requirements, &targets));
    let windows = build
        .cells
        .iter()
        .find(|cell| {
            cell.profile == "pure-core" && cell.target == super::super::TARGET_X86_64_WINDOWS_MSVC
        })
        .expect("Windows cell");
    assert_eq!(windows.status, super::PortabilityMatrixStatus::CrossOnly);
    assert!(!build.all_required_supported());

    let methods = [
        super::super::HostEvidenceMethod::Simulated,
        super::super::HostEvidenceMethod::TestBackend,
        super::super::HostEvidenceMethod::SemanticProjection,
        super::super::HostEvidenceMethod::Screenshot,
        super::super::HostEvidenceMethod::Experimental,
    ];
    for method in methods {
        let compile = requirements
            .iter()
            .find(|requirement| {
                requirement.profile == "pure-core"
                    && requirement.target == super::super::TARGET_X86_64_LINUX_GNU
                    && requirement.grade == super::super::HostEvidenceGrade::Compile
            })
            .expect("compile requirement");
        let receipt = receipt_for(
            compile,
            profile,
            method,
            super::super::HostEvidenceState::Passed,
        );
        let build = super::build_portability_matrix(
            &[receipt],
            context(&profiles, &requirements, &targets),
        );
        assert!(build.cells.iter().any(|cell| {
            cell.profile == "pure-core"
                && cell.target == super::super::TARGET_X86_64_LINUX_GNU
                && cell.status != super::PortabilityMatrixStatus::Supported
        }));
    }
}

#[test]
fn stale_copied_changed_unsafe_and_duplicate_receipts_are_rejected() {
    let (profiles, requirements, targets) = policy();
    let profile = profiles
        .iter()
        .find(|profile| profile.id == "pure-core")
        .expect("pure profile");
    let requirement = requirements
        .iter()
        .find(|requirement| {
            requirement.profile == "pure-core"
                && requirement.target == super::super::TARGET_X86_64_LINUX_GNU
                && requirement.grade == super::super::HostEvidenceGrade::Compile
        })
        .expect("compile requirement");
    let valid = receipt_for(
        requirement,
        profile,
        super::super::HostEvidenceMethod::Direct,
        super::super::HostEvidenceState::Passed,
    );
    let mut stale = valid.clone();
    stale.id = "receipt.stale".to_string();
    stale.source_hash = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb".into();
    stale.binding_hash = super::receipt_binding_hash(&stale);
    let mut copied = valid.clone();
    copied.id = "receipt.copied".to_string();
    copied.target = super::super::RustTargetId::new(super::super::TARGET_X86_64_WINDOWS_MSVC);
    let mut changed = valid.clone();
    changed.id = "receipt.changed".to_string();
    changed.package_set_hash =
        "cccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc".into();
    changed.binding_hash = super::receipt_binding_hash(&changed);
    let mut wrong_command = valid.clone();
    wrong_command.id = "receipt.wrong-command".to_string();
    wrong_command.command = super::PortabilityCommandId::new("portability.other.compile.v1");
    wrong_command.command_hash = super::portability_command_hash(wrong_command.command.as_str());
    wrong_command.binding_hash = super::receipt_binding_hash(&wrong_command);
    let mut unsafe_receipt = valid.clone();
    unsafe_receipt.id = "receipt.unsafe".to_string();
    unsafe_receipt.diagnostic = "/home/runner/raw\nlog".to_string();
    unsafe_receipt.binding_hash = super::receipt_binding_hash(&unsafe_receipt);
    let mut duplicate = valid.clone();
    duplicate.id = "receipt.duplicate".to_string();
    duplicate.binding_hash = super::receipt_binding_hash(&duplicate);
    let mut malformed_revision = valid.clone();
    malformed_revision.id = "receipt.malformed-revision".to_string();
    malformed_revision.source_revision = "main".to_string();
    malformed_revision.binding_hash = super::receipt_binding_hash(&malformed_revision);

    let issues = super::validate_portability_receipts(
        &[
            valid,
            stale,
            copied,
            changed,
            wrong_command,
            unsafe_receipt,
            duplicate,
            malformed_revision,
        ],
        context(&profiles, &requirements, &targets),
    );
    let codes = issues
        .iter()
        .map(|issue| issue.code)
        .collect::<BTreeSet<_>>();
    assert!(codes.contains(&super::PortabilityMatrixIssueCode::StaleSource));
    assert!(codes.contains(&super::PortabilityMatrixIssueCode::BindingHashMismatch));
    assert!(codes.contains(&super::PortabilityMatrixIssueCode::CommandMismatch));
    assert!(codes.contains(&super::PortabilityMatrixIssueCode::PackageSetMismatch));
    assert!(codes.contains(&super::PortabilityMatrixIssueCode::UnsafeDiagnostic));
    assert!(codes.contains(&super::PortabilityMatrixIssueCode::DuplicateReceipt));
    assert!(codes.contains(&super::PortabilityMatrixIssueCode::MalformedReceipt));
}

#[test]
fn only_sha1_and_sha256_lengths_are_full_git_object_identities() {
    let (profiles, requirements, targets) = policy();
    let accepted = |revision: &str| {
        let mut context = context(&profiles, &requirements, &targets);
        context.source_revision = revision;
        super::validate_portability_receipts(&[], context)
            .iter()
            .all(|issue| issue.code != super::PortabilityMatrixIssueCode::MalformedReceipt)
    };

    assert!(accepted(&"a".repeat(40)));
    assert!(accepted(&"a".repeat(64)));
    for length in [0, 39, 41, 63, 65] {
        assert!(!accepted(&"a".repeat(length)), "{length} digits");
    }
}

#[test]
fn receipt_parser_round_trips_and_rejects_raw_or_oversized_shapes() {
    let (profiles, requirements, _) = policy();
    let requirement = &requirements[0];
    let profile = profiles
        .iter()
        .find(|profile| profile.id == requirement.profile)
        .expect("profile");
    let receipt = receipt_for(
        requirement,
        profile,
        super::super::HostEvidenceMethod::Direct,
        super::super::HostEvidenceState::Blocked,
    );
    let encoded = super::render_portability_receipts_tsv(&[receipt.clone()]);
    let parsed = super::parse_portability_receipts_tsv(&encoded);
    assert!(parsed.issues.is_empty());
    assert_eq!(parsed.receipts, vec![receipt]);

    let malformed = format!("{}\nraw\tlog\n", encoded.lines().next().expect("header"));
    let parsed = super::parse_portability_receipts_tsv(&malformed);
    assert!(parsed.receipts.is_empty());
    assert_eq!(
        parsed.issues[0].code,
        super::PortabilityMatrixIssueCode::MalformedReceipt
    );
}

#[test]
fn a_receipt_table_without_its_header_is_rejected_instead_of_losing_its_first_row() {
    let (profiles, requirements, _) = policy();
    let requirement = &requirements[0];
    let profile = profiles
        .iter()
        .find(|profile| profile.id == requirement.profile)
        .expect("profile");
    let receipt = receipt_for(
        requirement,
        profile,
        super::super::HostEvidenceMethod::Direct,
        super::super::HostEvidenceState::Blocked,
    );
    let encoded = super::render_portability_receipts_tsv(&[receipt]);
    let headerless = encoded.split_once('\n').expect("header line").1;

    let parsed = super::parse_portability_receipts_tsv(headerless);

    assert_eq!(parsed.issues.len(), 1, "{:?}", parsed.issues);
    assert_eq!(
        parsed.issues[0].code,
        super::PortabilityMatrixIssueCode::MalformedReceipt
    );
    assert_eq!(parsed.issues[0].subject, "receipt-line-1");
}

#[test]
fn generated_profiles_requirements_and_empty_matrix_are_deterministic() {
    let (profiles, requirements, targets) = policy();
    let build = super::build_portability_matrix(&[], context(&profiles, &requirements, &targets));
    assert_eq!(
        super::render_portability_profiles_tsv(&profiles),
        super::render_portability_profiles_tsv(&profiles)
    );
    assert_eq!(
        super::render_portability_requirements_tsv(&requirements),
        super::render_portability_requirements_tsv(&requirements)
    );
    assert_eq!(
        super::render_portability_matrix_tsv(&build),
        super::render_portability_matrix_tsv(&build)
    );
}

fn stale_copy(receipt: &super::PortabilityReceipt) -> super::PortabilityReceipt {
    let mut stale = receipt.clone();
    stale.source_hash =
        "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb".to_string();
    stale.binding_hash = super::receipt_binding_hash(&stale);
    stale
}

#[test]
fn policy_validity_ignores_freshness_and_require_fresh_sees_stale_cells() {
    let (profiles, requirements, targets) = policy();
    let receipt_context = context(&profiles, &requirements, &targets);
    let fresh = passing_receipts(
        &profiles,
        &requirements,
        "native-iced-wayland",
        super::super::TARGET_X86_64_LINUX_GNU,
    );
    let fresh_build = super::build_portability_matrix(&fresh, receipt_context);
    assert_eq!(fresh_build.validity_issues().count(), 0);
    assert!(fresh_build.profile_is_fresh("native-iced-wayland"));

    let stale = fresh.iter().map(stale_copy).collect::<Vec<_>>();
    let stale_build = super::build_portability_matrix(&stale, receipt_context);
    assert_eq!(
        stale_build.validity_issues().count(),
        0,
        "stale source hashes are freshness, not policy failure"
    );
    assert!(!stale_build.profile_is_fresh("native-iced-wayland"));
    assert_eq!(stale_build.freshness_counts().stale, 1);
    assert!(stale_build.freshness_counts().maintained() > 1);
}

#[test]
fn a_relabelled_runner_is_a_policy_failure_not_freshness() {
    let (profiles, requirements, targets) = policy();
    let mut receipts = passing_receipts(
        &profiles,
        &requirements,
        "pure-core",
        super::super::TARGET_X86_64_LINUX_GNU,
    );
    let mut relabelled = receipts.remove(0);
    relabelled.runner_host =
        super::RunnerHostScopeId::new(super::super::TARGET_X86_64_WINDOWS_MSVC);
    relabelled.binding_hash = super::receipt_binding_hash(&relabelled);
    let build =
        super::build_portability_matrix(&[relabelled], context(&profiles, &requirements, &targets));
    assert!(
        build
            .validity_issues()
            .any(|issue| issue.code == super::PortabilityMatrixIssueCode::WrongRunnerHost)
    );
}

#[test]
fn a_changed_command_hash_stales_without_failing_policy_validity() {
    let (profiles, requirements, targets) = policy();
    let mut receipts = passing_receipts(
        &profiles,
        &requirements,
        "pure-core",
        super::super::TARGET_X86_64_LINUX_GNU,
    );
    let mut changed = receipts.remove(0);
    changed.command_hash =
        "dddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddd".to_string();
    changed.binding_hash = super::receipt_binding_hash(&changed);
    let build =
        super::build_portability_matrix(&[changed], context(&profiles, &requirements, &targets));
    assert!(
        build
            .issues
            .iter()
            .any(|issue| issue.code == super::PortabilityMatrixIssueCode::CommandHashMismatch)
    );
    assert_eq!(
        build.validity_issues().count(),
        0,
        "a changed command implementation is freshness, not a relabel"
    );
}

#[test]
fn ingest_drops_a_relabelled_wasm_receipt_and_keeps_the_linux_cell() {
    let (profiles, requirements, targets) = policy();
    let receipt_context = context(&profiles, &requirements, &targets);
    let existing = passing_receipts(
        &profiles,
        &requirements,
        "pure-core",
        super::super::TARGET_X86_64_LINUX_GNU,
    );
    let mut relabelled = existing[0].clone();
    relabelled.id = "receipt.pure-core.wasm32-unknown-unknown.compile".to_string();
    relabelled.target = super::super::RustTargetId::new(super::super::TARGET_WASM_BROWSER);
    relabelled.runner_host = super::RunnerHostScopeId::new(super::super::TARGET_X86_64_LINUX_GNU);
    let ingest = super::ingest_portability_receipts(&existing, &[relabelled], receipt_context);
    assert!(ingest.accepted.is_empty());
    assert!(
        ingest
            .dropped
            .iter()
            .any(|issue| issue.code == super::PortabilityMatrixIssueCode::BindingHashMismatch),
        "{:?}",
        ingest.dropped
    );
    assert_eq!(ingest.receipts, {
        let mut sorted = existing.clone();
        sorted.sort_by(|left, right| left.id.cmp(&right.id));
        sorted
    });
    let build = super::build_portability_matrix(&ingest.receipts, receipt_context);
    assert_eq!(
        cell_status(&build, "pure-core", super::super::TARGET_X86_64_LINUX_GNU),
        super::PortabilityMatrixStatus::Supported
    );
    assert_eq!(
        cell_status(&build, "pure-core", super::super::TARGET_WASM_BROWSER),
        super::PortabilityMatrixStatus::Missing
    );
}

#[test]
fn ingest_rejects_a_wasm_receipt_that_claims_a_wasm_runner() {
    let (profiles, requirements, targets) = policy();
    let receipt_context = context(&profiles, &requirements, &targets);
    let mut wasm = passing_receipts(
        &profiles,
        &requirements,
        "pure-core",
        super::super::TARGET_WASM_BROWSER,
    )
    .remove(0);
    wasm.runner_host = super::RunnerHostScopeId::new(super::super::TARGET_WASM_BROWSER);
    wasm.binding_hash = super::receipt_binding_hash(&wasm);
    let ingest = super::ingest_portability_receipts(&[], &[wasm], receipt_context);
    assert!(ingest.accepted.is_empty());
    assert!(
        ingest
            .dropped
            .iter()
            .any(|issue| issue.code == super::PortabilityMatrixIssueCode::WrongRunnerHost)
    );
}

#[test]
fn ingest_replaces_a_stale_cell_and_rejects_a_competing_identity() {
    let (profiles, requirements, targets) = policy();
    let receipt_context = context(&profiles, &requirements, &targets);
    let fresh = passing_receipts(
        &profiles,
        &requirements,
        "native-iced-wayland",
        super::super::TARGET_X86_64_LINUX_GNU,
    );
    let existing = fresh.iter().map(stale_copy).collect::<Vec<_>>();
    let mut competitor = fresh[0].clone();
    competitor.id = "receipt.competing-wayland".to_string();
    competitor.binding_hash = super::receipt_binding_hash(&competitor);

    let ingest = super::ingest_portability_receipts(
        &existing,
        &[fresh[0].clone(), competitor],
        receipt_context,
    );
    assert_eq!(ingest.accepted, vec![fresh[0].id.clone()]);
    assert_eq!(
        ingest
            .dropped
            .iter()
            .filter(|issue| issue.code == super::PortabilityMatrixIssueCode::DuplicateReceipt)
            .count(),
        1
    );
    let build = super::build_portability_matrix(&ingest.receipts, receipt_context);
    assert!(build.profile_is_fresh("native-iced-wayland"));
}
