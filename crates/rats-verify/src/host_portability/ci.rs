//! Command-ready portability CI policy for `cargo xtask matrix` and `cargo xtask bless`.
//!
//! This module stays pure: callers parse receipt tables, read and write files, spawn runners,
//! and commit results. Policy decisions, freshness counts, runner admission, and exact-target
//! golden guards live here so both the command and its tests use one implementation.

/// Result of one policy check, including freshness counts at the current source hash.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PortabilityCheckOutcome {
    /// Generated cells and every receipt/profile issue.
    pub build: super::PortabilityMatrixBuild,
    /// Counts derived from the generated cells.
    pub counts: super::PortabilityMatrixCounts,
    /// Profile passed to `--require-fresh`, when present.
    pub require_fresh: Option<String>,
    /// Whether the required profile passed or no profile was required.
    pub require_fresh_passed: bool,
}

impl PortabilityCheckOutcome {
    /// Whether policy, schema, binding, and relabel rules passed.
    ///
    /// Freshness issues do not affect this result.
    #[must_use]
    pub fn policy_valid(&self) -> bool {
        self.build.validity_issues().next().is_none()
    }

    /// Whether the whole check passes: valid policy and every required profile cell fresh.
    #[must_use]
    pub fn passed(&self) -> bool {
        self.policy_valid() && self.require_fresh_passed
    }
}

/// Builds a check outcome at one source hash and enforces `--require-fresh`.
#[must_use]
pub fn check_portability_matrix(
    receipts: &[super::PortabilityReceipt],
    context: super::PortabilityReceiptContext<'_>,
    require_fresh: Option<&str>,
) -> PortabilityCheckOutcome {
    let build = super::build_portability_matrix(receipts, context);
    let counts = build.freshness_counts();
    let require_fresh_passed = require_fresh.is_none_or(|profile| build.profile_is_fresh(profile));
    PortabilityCheckOutcome {
        build,
        counts,
        require_fresh: require_fresh.map(str::to_string),
        require_fresh_passed,
    }
}

/// Admission decision for one exact profile/target/grade runner invocation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PortabilityRunnerDecision {
    /// The runner's exact host target can execute this grade.
    Run,
    /// A native grade landed on a different exact host target.
    BlockedRunnerTargetMismatch,
    /// The runner host is not a declared exact target.
    BlockedUnknownRunnerHost,
}

impl PortabilityRunnerDecision {
    /// Stable blocked diagnostic code, or `None` when the grade may run.
    #[must_use]
    pub const fn blocked_diagnostic(self) -> Option<&'static str> {
        match self {
            Self::Run => None,
            Self::BlockedRunnerTargetMismatch => Some("runner-target-mismatch"),
            Self::BlockedUnknownRunnerHost => Some("unknown-runner-host"),
        }
    }
}

/// Classifies whether a runner may execute one exact target grade.
///
/// Browser WASM executes on any declared native host; native grades require the exact host.
#[must_use]
pub fn classify_portability_runner(
    target: &str,
    host_target: &str,
    targets: &[super::RustTargetDescriptor],
) -> PortabilityRunnerDecision {
    let host_is_declared_native = targets.iter().any(|descriptor| {
        descriptor.id.as_str() == host_target && descriptor.id.as_str() != target
    });
    if target == super::TARGET_WASM_BROWSER {
        return if host_is_declared_native {
            PortabilityRunnerDecision::Run
        } else {
            PortabilityRunnerDecision::BlockedUnknownRunnerHost
        };
    }
    if !targets
        .iter()
        .any(|descriptor| descriptor.id.as_str() == host_target)
    {
        return PortabilityRunnerDecision::BlockedUnknownRunnerHost;
    }
    if host_target == target {
        PortabilityRunnerDecision::Run
    } else {
        PortabilityRunnerDecision::BlockedRunnerTargetMismatch
    }
}

/// Inputs for the blocked receipt a denied runner publishes instead of skipping a grade.
pub struct BlockedRunnerReceiptParts<'a> {
    /// Generated profile that owns the exact cell.
    pub profile: &'a super::PortabilityPackageProfile,
    /// Exact requirement the runner could not execute.
    pub requirement: &'a super::PortabilityMatrixRequirement,
    /// Actual runner host that recorded the block.
    pub runner_host: &'a str,
    /// Current source revision.
    pub source_revision: &'a str,
    /// Current bounded source hash.
    pub source_hash: &'a str,
    /// Bounded toolchain token.
    pub toolchain: &'a str,
    /// Stable blocked diagnostic code from [`PortabilityRunnerDecision::blocked_diagnostic`].
    pub diagnostic: &'a str,
}

/// Builds the blocked receipt a denied runner must publish instead of skipping the grade.
#[must_use]
pub fn blocked_runner_receipt(parts: BlockedRunnerReceiptParts<'_>) -> super::PortabilityReceipt {
    let requirement = parts.requirement;
    super::PortabilityReceipt::new(super::PortabilityReceiptParts {
        id: format!("receipt.{}", requirement.id),
        profile: requirement.profile.clone(),
        target: requirement.target.clone(),
        runner_host: super::RunnerHostScopeId::new(parts.runner_host),
        grade: requirement.grade,
        method: super::HostEvidenceMethod::Direct,
        state: super::HostEvidenceState::Blocked,
        source_revision: parts.source_revision.to_string(),
        source_hash: parts.source_hash.to_string(),
        package_set_hash: parts.profile.package_set_hash.clone(),
        command: requirement.command.clone(),
        command_hash: requirement.command_hash.clone(),
        toolchain: parts.toolchain.to_string(),
        freshness: super::EvidenceFreshness::Fresh,
        diagnostic: parts.diagnostic.to_string(),
        non_claims: super::MATRIX_NON_CLAIMS.to_string(),
    })
}

/// Golden plan shared by `bless` and `bless --check`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GoldenBlessPlan {
    /// Target-independent semantic and replay views with expected bytes.
    pub views: Vec<ratcore::generated_views::GeneratedView>,
    /// Visual artifacts whose exact-target binding matches this runner.
    pub visual_allowed: Vec<ratcore::generated_views::VisualGoldenBinding>,
    /// Visual artifacts this runner must not overwrite.
    pub visual_refusals: Vec<ratcore::generated_views::VisualGoldenRefusal>,
}

impl GoldenBlessPlan {
    /// Whether every visual artifact is bound to this runner's exact target.
    #[must_use]
    pub fn visual_target_matches(&self) -> bool {
        self.visual_refusals.is_empty()
    }
}

/// Plans the target-independent writes and the exact-target visual guard for one runner.
#[must_use]
pub fn plan_golden_bless(
    host_target: &str,
    mut views: Vec<ratcore::generated_views::GeneratedView>,
    visual_bindings: &[ratcore::generated_views::VisualGoldenBinding],
) -> GoldenBlessPlan {
    views.sort_by(|left, right| left.path.cmp(&right.path));
    let visual_refusals =
        ratcore::generated_views::visual_bless_refusals(host_target, visual_bindings);
    let visual_allowed = visual_bindings
        .iter()
        .filter(|binding| {
            ratcore::generated_views::visual_golden_overwrite_allowed(
                host_target,
                &binding.target_triple,
            )
        })
        .cloned()
        .collect();
    GoldenBlessPlan {
        views,
        visual_allowed,
        visual_refusals,
    }
}

/// Checked matrix view directory, relative to the repository root.
pub const MATRIX_VIEW_DIR: &str = "docs/generated/host-portability-matrix";

/// One checked host-portability matrix view and its exact contents.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MatrixView {
    /// Repository-relative path.
    pub path: String,
    /// Exact file contents.
    pub contents: String,
}

/// Policy-owned views regenerated by `matrix check`/`matrix bless-policy`.
#[must_use]
pub fn built_in_matrix_policy_views(
    profiles: &[super::PortabilityPackageProfile],
    requirements: &[super::PortabilityMatrixRequirement],
) -> Vec<MatrixView> {
    vec![
        MatrixView {
            path: format!("{MATRIX_VIEW_DIR}/profiles.tsv"),
            contents: super::render_portability_profiles_tsv(profiles),
        },
        MatrixView {
            path: format!("{MATRIX_VIEW_DIR}/profiles.md"),
            contents: super::render_portability_profiles_markdown(profiles),
        },
        MatrixView {
            path: format!("{MATRIX_VIEW_DIR}/requirements.tsv"),
            contents: super::render_portability_requirements_tsv(requirements),
        },
    ]
}

/// Receipt-owned views written by ingest and by `matrix bless-policy`.
#[must_use]
pub fn built_in_matrix_receipt_views(
    receipts: &[super::PortabilityReceipt],
    build: &super::PortabilityMatrixBuild,
    source_hash: &str,
    required_grades: usize,
) -> Vec<MatrixView> {
    let required_cells = build
        .cells
        .iter()
        .filter(|cell| !cell.required_grades.is_empty())
        .count();
    let supported_cells = build
        .cells
        .iter()
        .filter(|cell| {
            !cell.required_grades.is_empty()
                && cell.status == super::PortabilityMatrixStatus::Supported
        })
        .count();
    let verdict = if required_cells == supported_cells {
        "PASS"
    } else {
        "BLOCKED"
    };
    vec![
        MatrixView {
            path: format!("{MATRIX_VIEW_DIR}/receipts.tsv"),
            contents: super::render_portability_receipts_tsv(receipts),
        },
        MatrixView {
            path: format!("{MATRIX_VIEW_DIR}/matrix.tsv"),
            contents: super::render_portability_matrix_tsv(build),
        },
        MatrixView {
            path: format!("{MATRIX_VIEW_DIR}/matrix.md"),
            contents: super::render_portability_matrix_markdown(build),
        },
        MatrixView {
            path: format!("{MATRIX_VIEW_DIR}/receipt.txt"),
            contents: format!(
                "source_hash={source_hash}\nrequired_grades={required_grades}\nrequired_cells={required_cells}\nsupported_cells={supported_cells}\nverdict={verdict}\n"
            ),
        },
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn policy() -> (
        Vec<super::super::PortabilityPackageProfile>,
        Vec<super::super::PortabilityMatrixRequirement>,
        Vec<super::super::RustTargetDescriptor>,
    ) {
        (
            super::super::built_in_portability_profiles(),
            super::super::built_in_portability_matrix_requirements(),
            super::super::built_in_rust_targets(),
        )
    }

    fn requirement(
        requirements: &[super::super::PortabilityMatrixRequirement],
        profile: &str,
        target: &str,
        grade: super::super::HostEvidenceGrade,
    ) -> super::super::PortabilityMatrixRequirement {
        requirements
            .iter()
            .find(|requirement| {
                requirement.profile == profile
                    && requirement.target == target
                    && requirement.grade == grade
            })
            .expect("requirement")
            .clone()
    }

    #[test]
    fn a_windows_grade_on_a_linux_runner_is_blocked_and_never_supported() {
        let (profiles, requirements, targets) = policy();
        let decision = classify_portability_runner(
            super::super::TARGET_X86_64_WINDOWS_MSVC,
            super::super::TARGET_X86_64_LINUX_GNU,
            &targets,
        );
        assert_eq!(
            decision,
            PortabilityRunnerDecision::BlockedRunnerTargetMismatch
        );
        let diagnostic = decision.blocked_diagnostic().expect("blocked diagnostic");
        let profile = profiles
            .iter()
            .find(|profile| profile.id == "pure-core")
            .expect("pure profile");
        let requirement = requirement(
            &requirements,
            "pure-core",
            super::super::TARGET_X86_64_WINDOWS_MSVC,
            super::super::HostEvidenceGrade::Compile,
        );
        let receipt = blocked_runner_receipt(BlockedRunnerReceiptParts {
            profile,
            requirement: &requirement,
            runner_host: super::super::TARGET_X86_64_LINUX_GNU,
            source_revision: "0123456789012345678901234567890123456789",
            source_hash: "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
            toolchain: "rustc-1.96.1",
            diagnostic,
        });
        assert_eq!(receipt.state, super::super::HostEvidenceState::Blocked);
        let build = super::super::build_portability_matrix(
            &[receipt],
            super::super::PortabilityReceiptContext {
                source_revision: "0123456789012345678901234567890123456789",
                source_hash: "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
                profiles: &profiles,
                requirements: &requirements,
                targets: &targets,
            },
        );
        assert_eq!(build.validity_issues().count(), 0, "{:?}", build.issues);
        let cell = build
            .cells
            .iter()
            .find(|cell| {
                cell.profile == "pure-core"
                    && cell.target == super::super::TARGET_X86_64_WINDOWS_MSVC
            })
            .expect("windows cell");
        assert_eq!(cell.status, super::super::PortabilityMatrixStatus::Blocked);
    }

    #[test]
    fn check_requires_a_whole_profile_to_be_fresh() {
        let (profiles, requirements, targets) = policy();
        let profile = profiles
            .iter()
            .find(|profile| profile.id == "native-iced-wayland")
            .expect("wayland profile");
        let requirement = requirement(
            &requirements,
            "native-iced-wayland",
            super::super::TARGET_X86_64_LINUX_GNU,
            super::super::HostEvidenceGrade::NativeRuntimeSmoke,
        );
        let fresh = super::super::PortabilityReceipt::new(super::super::PortabilityReceiptParts {
            id: format!("receipt.{}", requirement.id),
            profile: requirement.profile.clone(),
            target: requirement.target.clone(),
            runner_host: super::super::RunnerHostScopeId::new(
                super::super::TARGET_X86_64_LINUX_GNU,
            ),
            grade: requirement.grade,
            method: super::super::HostEvidenceMethod::Direct,
            state: super::super::HostEvidenceState::Passed,
            source_revision: "0123456789012345678901234567890123456789".to_string(),
            source_hash: "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"
                .to_string(),
            package_set_hash: profile.package_set_hash.clone(),
            command: requirement.command.clone(),
            command_hash: requirement.command_hash.clone(),
            toolchain: "rustc-1.96.1".to_string(),
            freshness: super::super::EvidenceFreshness::Fresh,
            diagnostic: "-".to_string(),
            non_claims: super::super::MATRIX_NON_CLAIMS.to_string(),
        });
        let context = super::super::PortabilityReceiptContext {
            source_revision: "0123456789012345678901234567890123456789",
            source_hash: "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
            profiles: &profiles,
            requirements: &requirements,
            targets: &targets,
        };
        let passing = check_portability_matrix(
            std::slice::from_ref(&fresh),
            context,
            Some("native-iced-wayland"),
        );
        assert!(passing.passed(), "{:?}", passing.build.issues);

        let mut stale = fresh;
        stale.source_hash =
            "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb".to_string();
        stale.binding_hash = super::super::receipt_binding_hash(&stale);
        let failing = check_portability_matrix(
            std::slice::from_ref(&stale),
            context,
            Some("native-iced-wayland"),
        );
        assert!(failing.policy_valid());
        assert!(!failing.require_fresh_passed);
        assert!(!failing.passed());
        assert_eq!(failing.counts.stale, 1);
    }

    #[test]
    fn golden_plan_refuses_a_linux_capture_on_apple_silicon() {
        let bindings = vec![ratcore::generated_views::VisualGoldenBinding {
            path: "docs/generated/iced/visual/chrome-shell.iced-visual.png".to_string(),
            target_triple: "x86_64-unknown-linux-gnu".to_string(),
        }];
        let views = vec![ratcore::generated_views::GeneratedView::new(
            "docs/generated/example.md",
            b"example".to_vec(),
        )];
        let plan = plan_golden_bless("aarch64-apple-darwin", views.clone(), &bindings);
        assert!(!plan.visual_target_matches());
        assert_eq!(plan.visual_refusals.len(), 1);
        assert!(plan.visual_allowed.is_empty());
        assert!(!plan.views.is_empty());

        let linux = plan_golden_bless("x86_64-unknown-linux-gnu", views, &bindings);
        assert!(linux.visual_target_matches());
        assert_eq!(linux.visual_allowed, bindings);
    }

    #[test]
    fn receipt_views_record_current_freshness_counts() {
        let (profiles, requirements, targets) = policy();
        let context = super::super::PortabilityReceiptContext {
            source_revision: "0123456789012345678901234567890123456789",
            source_hash: "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
            profiles: &profiles,
            requirements: &requirements,
            targets: &targets,
        };
        let build = super::super::build_portability_matrix(&[], context);
        let views =
            built_in_matrix_receipt_views(&[], &build, context.source_hash, requirements.len());
        let receipt = views
            .iter()
            .find(|view| view.path.ends_with("receipt.txt"))
            .expect("receipt view");
        assert!(receipt.contents.contains("required_grades=40"));
        assert!(receipt.contents.contains("required_cells=19"));
        assert!(receipt.contents.contains("supported_cells=0"));
        assert!(receipt.contents.contains("verdict=BLOCKED"));
        assert!(
            views
                .iter()
                .all(|view| view.path.starts_with(MATRIX_VIEW_DIR))
        );
    }
}
