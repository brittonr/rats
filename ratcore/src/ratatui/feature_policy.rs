//! `Ratatui` feature policy validation.
//!
//! The policy core is deterministic and renderer-neutral. It validates checked-in
//! policy rows and separately validates reported feature uses against those
//! rows, without reading manifests or invoking Cargo.

const POLICY_APPROVED: &str = "approved";
const POLICY_FORBIDDEN: &str = "forbidden";
const POLICY_REQUIRES_CHANGE: &str = "requires-change";
const APP_SHELL_FAMILY: &str = "app-shell";
const BACKEND_ADAPTER_FAMILY: &str = "backend-adapter";
const REUSABLE_WIDGET_FAMILY: &str = "reusable-widget";
const RATZILLA_WEB_FAMILY: &str = "ratzilla-web";
const OPTIONAL_DATA_FAMILY: &str = "optional-data";
const THEME_DOCS_FAMILY: &str = "theme-docs";
const CALENDAR_WIDGET_FAMILY: &str = "calendar-widget";
const LAYOUT_EXPERIMENT_FAMILY: &str = "layout-experiment";
const PRIVATE_EXPERIMENT_FAMILY: &str = "private-experiment";
const WORKSPACE_POLICY_FAMILY: &str = "workspace-policy";
const FEATURE_CROSSTERM: &str = "crossterm";
const FEATURE_SERDE: &str = "serde";
const FEATURE_PALETTE: &str = "palette";
const FEATURE_WIDGET_CALENDAR: &str = "widget-calendar";
const FEATURE_LAYOUT_CACHE: &str = "layout-cache";
const FEATURE_UNSTABLE: &str = "unstable";
const FEATURE_MACROS: &str = "macros";
const WEB_INCOMPATIBLE_FEATURES: &[&str] = &[FEATURE_CROSSTERM];
const KNOWN_POLICY_STATUSES: &[&str] = &[POLICY_APPROVED, POLICY_FORBIDDEN, POLICY_REQUIRES_CHANGE];
const BASELINE_POLICY_ROW_COUNT: usize = 10;

/// Whether a `Ratatui` feature use participates in web/Ratzilla builds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FeatureUseTarget {
    /// Native-only package or app-shell use.
    NativeOnly,
    /// Package participates in a web-consumed validation profile.
    WebConsumed,
}

/// One checked-in `Ratatui` feature policy row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FeaturePolicyRow {
    /// Crate family or policy family the row applies to.
    pub crate_family: String,
    /// Ratatui feature name.
    pub feature_name: String,
    /// Policy status: `approved`, `forbidden`, or `requires-change`.
    pub status: String,
    /// Human owner for the feature decision.
    pub owner: String,
    /// Compatibility scope, such as native-only, web-safe, or private experiment.
    pub compatibility_scope: String,
    /// Reason for approving, forbidding, or staging the feature.
    pub reason: String,
    /// Evidence paths or commands supporting approved use.
    pub evidence: Vec<String>,
    /// Fallback or fail-closed behavior when the feature is absent or forbidden.
    pub fallback: String,
    /// Required follow-up for rows that are not accepted implementation policy yet.
    pub next_action: String,
}

impl FeaturePolicyRow {
    /// Creates a feature policy row with required policy fields.
    #[must_use]
    pub fn new(
        crate_family: impl Into<String>,
        feature_name: impl Into<String>,
        status: impl Into<String>,
        owner: impl Into<String>,
        compatibility_scope: impl Into<String>,
        reason: impl Into<String>,
        fallback: impl Into<String>,
    ) -> Self {
        Self {
            crate_family: crate_family.into(),
            feature_name: feature_name.into(),
            status: status.into(),
            owner: owner.into(),
            compatibility_scope: compatibility_scope.into(),
            reason: reason.into(),
            evidence: Vec::new(),
            fallback: fallback.into(),
            next_action: String::new(),
        }
    }

    /// Adds evidence for an approved policy row.
    #[must_use]
    pub fn with_evidence(mut self, evidence: impl Into<String>) -> Self {
        self.evidence.push(evidence.into());
        self
    }

    /// Adds a next action for rows that require a future Cairn change.
    #[must_use]
    pub fn with_next_action(mut self, next_action: impl Into<String>) -> Self {
        self.next_action = next_action.into();
        self
    }
}

/// One observed `Ratatui` feature use reported by a manifest or metadata check.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FeatureUse {
    /// Crate name using the feature.
    pub crate_name: String,
    /// Crate family used to match policy rows.
    pub crate_family: String,
    /// Ratatui feature name.
    pub feature_name: String,
    /// Native-only or web-consumed target classification.
    pub target: FeatureUseTarget,
}

impl FeatureUse {
    /// Creates a feature-use report row.
    #[must_use]
    pub fn new(
        crate_name: impl Into<String>,
        crate_family: impl Into<String>,
        feature_name: impl Into<String>,
        target: FeatureUseTarget,
    ) -> Self {
        Self {
            crate_name: crate_name.into(),
            crate_family: crate_family.into(),
            feature_name: feature_name.into(),
            target,
        }
    }
}

/// Stable feature-policy diagnostic code.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum FeaturePolicyIssueCode {
    /// Policy row key is duplicated.
    DuplicatePolicyKey,
    /// Required policy or feature-use field is empty.
    MissingRequiredField,
    /// Policy status is unknown.
    UnknownStatus,
    /// Approved policy row lacks supporting evidence.
    MissingEvidence,
    /// Policy row lacks a reason.
    MissingReason,
    /// Policy row lacks fallback behavior.
    MissingFallback,
    /// Staged policy row lacks a next action.
    MissingNextAction,
    /// Feature use has no accepted policy row.
    UnapprovedFeatureUse,
    /// Feature use matches an explicit forbidden policy row.
    ForbiddenFeatureUse,
    /// Web-consumed crate uses a feature classified as web-incompatible.
    WebIncompatibleFeatureUse,
}

/// Deterministic feature-policy validation issue.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FeaturePolicyIssue {
    /// Stable diagnostic code.
    pub code: FeaturePolicyIssueCode,
    /// Affected policy or crate key.
    pub key: String,
    /// Affected field or crate name.
    pub subject: String,
    /// Human-readable diagnostic.
    pub message: String,
}

impl FeaturePolicyIssue {
    fn new(
        code: FeaturePolicyIssueCode,
        key: impl Into<String>,
        subject: impl Into<String>,
        message: impl Into<String>,
    ) -> Self {
        Self {
            code,
            key: key.into(),
            subject: subject.into(),
            message: message.into(),
        }
    }
}

/// Validation report for policy rows or feature uses.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FeaturePolicyReport {
    /// Deterministic validation issues.
    pub issues: Vec<FeaturePolicyIssue>,
    /// Policy rows sorted by stable key.
    pub rows: Vec<FeaturePolicyRow>,
}

impl FeaturePolicyReport {
    /// Returns true when no feature-policy issues were found.
    #[must_use]
    pub fn is_valid(&self) -> bool {
        self.issues.is_empty()
    }
}

/// Returns the checked-in baseline `Ratatui` feature policy rows.
#[must_use]
pub fn baseline_ratatui_feature_policy_rows() -> Vec<FeaturePolicyRow> {
    let mut rows = Vec::with_capacity(BASELINE_POLICY_ROW_COUNT);
    rows.push(
        FeaturePolicyRow::new(
            APP_SHELL_FAMILY,
            FEATURE_CROSSTERM,
            POLICY_APPROVED,
            "rat-showcase owners",
            "native terminal app shell only",
            "terminal lifecycle, raw mode, and event dispatch are app-shell side effects",
            "reusable crates stay backend-free and delegate events through pure models",
        )
        .with_evidence("subwayrat/crates/rat-showcase/Cargo.toml")
        .with_evidence("docs/rat-showcase-shell.md"),
    );
    rows.push(
        FeaturePolicyRow::new(
            BACKEND_ADAPTER_FAMILY,
            FEATURE_CROSSTERM,
            POLICY_APPROVED,
            "rat-keymap owners",
            "native input adapter compatibility",
            "key event type compatibility currently requires Ratatui's crossterm feature",
            "keep key parsing and formatting pure outside adapter-owned event types",
        )
        .with_evidence("subwayrat/crates/rat-keymap/Cargo.toml")
        .with_evidence("docs/workspace-validation.md"),
    );
    rows.push(
        FeaturePolicyRow::new(
            REUSABLE_WIDGET_FAMILY,
            FEATURE_CROSSTERM,
            POLICY_FORBIDDEN,
            "workspace policy",
            "backend-free native and web-consumed widget crates",
            "terminal backend features leak side effects into reusable widgets",
            "move backend access to app shells or backend adapters",
        )
        .with_next_action("Open a focused Cairn if a reusable crate needs backend ownership."),
    );
    rows.push(
        FeaturePolicyRow::new(
            RATZILLA_WEB_FAMILY,
            FEATURE_CROSSTERM,
            POLICY_FORBIDDEN,
            "rat-ratzilla owners",
            "web-consumed wasm profile",
            "crossterm is a native terminal backend and is incompatible with the browser boundary",
            "use Ratzilla/browser input adapters and Ratcore route normalization",
        )
        .with_next_action("Keep `subwayrat-web` profile reporting browser-boundary diagnostics."),
    );
    rows.push(
        FeaturePolicyRow::new(
            OPTIONAL_DATA_FAMILY,
            FEATURE_SERDE,
            POLICY_APPROVED,
            "crate-specific owners",
            "optional serialization feature only",
            "serialization support is acceptable when a crate owns data exchange or fixtures",
            "keep serde optional and disabled from the root Ratatui default feature set",
        )
        .with_evidence("subwayrat/crates/rat-nodegraph/Cargo.toml")
        .with_evidence("subwayrat/crates/rat-widgets/Cargo.toml"),
    );
    rows.push(
        FeaturePolicyRow::new(
            THEME_DOCS_FAMILY,
            FEATURE_PALETTE,
            POLICY_APPROVED,
            "theme-token owners",
            "documented palette conversion only",
            "palette conversion may support theme previews when evidence names the consumer",
            "fall back to checked-in theme tokens when palette conversion is absent",
        )
        .with_evidence("docs/theme-token-previews.md")
        .with_evidence("ratcore::theme_tokens"),
    );
    rows.push(
        FeaturePolicyRow::new(
            CALENDAR_WIDGET_FAMILY,
            FEATURE_WIDGET_CALENDAR,
            POLICY_APPROVED,
            "rat-datepicker owners",
            "calendar widget family only",
            "calendar-specific feature use belongs with date picker and agenda surfaces",
            "keep date math in Ratcore calendar helpers when renderer-neutral",
        )
        .with_evidence("subwayrat/crates/rat-datepicker")
        .with_evidence("subwayrat/crates/rat-agenda"),
    );
    rows.push(
        FeaturePolicyRow::new(
            LAYOUT_EXPERIMENT_FAMILY,
            FEATURE_LAYOUT_CACHE,
            POLICY_APPROVED,
            "layout owners",
            "measured layout-performance experiments",
            "layout caching is allowed only with a documented measurement or compatibility reason",
            "fall back to deterministic uncached layout computation",
        )
        .with_evidence("docs/renderer-parity-matrix.md")
        .with_evidence("docs/workspace-validation.md"),
    );
    rows.push(
        FeaturePolicyRow::new(
            PRIVATE_EXPERIMENT_FAMILY,
            FEATURE_UNSTABLE,
            POLICY_APPROVED,
            "experiment owner named by future Cairn",
            "private experiments only; not public reusable crates",
            "unstable APIs may be explored privately when callers do not depend on them",
            "public crates require a follow-up Cairn before exposing unstable behavior",
        )
        .with_evidence("docs/ratatui-coverage.md")
        .with_evidence("cairn/changes/define-ratatui-feature-policy"),
    );
    rows.push(
        FeaturePolicyRow::new(
            WORKSPACE_POLICY_FAMILY,
            FEATURE_MACROS,
            POLICY_REQUIRES_CHANGE,
            "workspace policy",
            "unapproved public API surface",
            "macros add implicit API surface and need an owner decision before adoption",
            "write explicit builders or local helper functions until a Cairn approves macros",
        )
        .with_next_action("Approve macro use through a focused Cairn with owner and tests."),
    );
    rows
}

/// Validates checked-in `Ratatui` feature policy rows.
#[must_use]
pub fn validate_ratatui_feature_policy(rows: &[FeaturePolicyRow]) -> FeaturePolicyReport {
    let mut issues = Vec::with_capacity(rows.len());
    let mut seen_keys = std::collections::BTreeSet::new();
    debug_assert!(issues.capacity() >= rows.len());
    debug_assert!(seen_keys.len() <= rows.len());
    for row in rows {
        let key = policy_key(&row.crate_family, &row.feature_name);
        if !seen_keys.insert(key.clone()) {
            issues.push(FeaturePolicyIssue::new(
                FeaturePolicyIssueCode::DuplicatePolicyKey,
                key.clone(),
                "policy_key",
                "duplicate Ratatui feature policy key",
            ));
        }
        issues.extend(policy_row_issues(row, &key));
    }
    let mut sorted_rows = rows.to_vec();
    sorted_rows.sort_by(|left, right| {
        policy_key(&left.crate_family, &left.feature_name)
            .cmp(&policy_key(&right.crate_family, &right.feature_name))
    });
    FeaturePolicyReport {
        issues,
        rows: sorted_rows,
    }
}

/// Validates observed feature uses against accepted feature policy rows.
#[must_use]
pub fn validate_ratatui_feature_uses(
    policy_rows: &[FeaturePolicyRow],
    uses: &[FeatureUse],
) -> FeaturePolicyReport {
    let policy_report = validate_ratatui_feature_policy(policy_rows);
    let approved_policy = accepted_policy_map(&policy_report.rows);
    let issue_bound = policy_report.issues.len().saturating_add(uses.len());
    let mut issues = Vec::with_capacity(issue_bound);
    issues.extend(policy_report.issues);
    debug_assert!(issues.capacity() >= uses.len());
    for feature_use in uses {
        issues.extend(feature_use_issues(feature_use, &approved_policy));
    }
    FeaturePolicyReport {
        issues,
        rows: policy_report.rows,
    }
}

fn policy_row_issues(row: &FeaturePolicyRow, key: &str) -> Vec<FeaturePolicyIssue> {
    let mut issues = Vec::with_capacity(KNOWN_POLICY_STATUSES.len());
    debug_assert!(issues.capacity() == KNOWN_POLICY_STATUSES.len());
    if row.crate_family.trim().is_empty()
        || row.feature_name.trim().is_empty()
        || row.status.trim().is_empty()
        || row.owner.trim().is_empty()
    {
        issues.push(FeaturePolicyIssue::new(
            FeaturePolicyIssueCode::MissingRequiredField,
            key,
            "row",
            "crate family, feature name, status, and owner are required",
        ));
    }
    if row.reason.trim().is_empty() {
        issues.push(FeaturePolicyIssue::new(
            FeaturePolicyIssueCode::MissingReason,
            key,
            "reason",
            "Ratatui feature policy rows require a reason",
        ));
    }
    if row.fallback.trim().is_empty() {
        issues.push(FeaturePolicyIssue::new(
            FeaturePolicyIssueCode::MissingFallback,
            key,
            "fallback",
            "Ratatui feature policy rows require fallback behavior",
        ));
    }
    let status = row.status.as_str();
    if !KNOWN_POLICY_STATUSES.contains(&status) {
        issues.push(FeaturePolicyIssue::new(
            FeaturePolicyIssueCode::UnknownStatus,
            key,
            "status",
            format!("unknown Ratatui feature policy status `{status}`"),
        ));
        return issues;
    }
    if status == POLICY_APPROVED && row.evidence.iter().all(|entry| entry.trim().is_empty()) {
        issues.push(FeaturePolicyIssue::new(
            FeaturePolicyIssueCode::MissingEvidence,
            key,
            "evidence",
            "approved Ratatui feature policy rows require evidence",
        ));
    }
    if status == POLICY_REQUIRES_CHANGE && row.next_action.trim().is_empty() {
        issues.push(FeaturePolicyIssue::new(
            FeaturePolicyIssueCode::MissingNextAction,
            key,
            "next_action",
            "staged Ratatui feature policy rows require a next action",
        ));
    }
    issues
}

fn feature_use_issues(
    feature_use: &FeatureUse,
    policy: &std::collections::BTreeMap<(String, String), String>,
) -> Vec<FeaturePolicyIssue> {
    let mut issues = Vec::with_capacity(KNOWN_POLICY_STATUSES.len());
    debug_assert!(issues.capacity() == KNOWN_POLICY_STATUSES.len());
    let key = policy_key(&feature_use.crate_family, &feature_use.feature_name);
    if feature_use.crate_name.trim().is_empty()
        || feature_use.crate_family.trim().is_empty()
        || feature_use.feature_name.trim().is_empty()
    {
        issues.push(FeaturePolicyIssue::new(
            FeaturePolicyIssueCode::MissingRequiredField,
            key.clone(),
            feature_use.crate_name.clone(),
            "crate name, crate family, and feature name are required",
        ));
    }
    if feature_use.target == FeatureUseTarget::WebConsumed
        && WEB_INCOMPATIBLE_FEATURES.contains(&feature_use.feature_name.as_str())
    {
        issues.push(FeaturePolicyIssue::new(
            FeaturePolicyIssueCode::WebIncompatibleFeatureUse,
            key.clone(),
            feature_use.crate_name.clone(),
            "web-consumed crate uses a web-incompatible Ratatui feature",
        ));
    }
    let Some(status) = policy.get(&(
        feature_use.crate_family.clone(),
        feature_use.feature_name.clone(),
    )) else {
        issues.push(FeaturePolicyIssue::new(
            FeaturePolicyIssueCode::UnapprovedFeatureUse,
            key,
            feature_use.crate_name.clone(),
            "Ratatui feature use has no accepted policy row",
        ));
        return issues;
    };
    if status == POLICY_FORBIDDEN {
        issues.push(FeaturePolicyIssue::new(
            FeaturePolicyIssueCode::ForbiddenFeatureUse,
            key,
            feature_use.crate_name.clone(),
            "Ratatui feature use is explicitly forbidden by policy",
        ));
    }
    issues
}

fn accepted_policy_map(
    rows: &[FeaturePolicyRow],
) -> std::collections::BTreeMap<(String, String), String> {
    rows.iter()
        .filter(|row| KNOWN_POLICY_STATUSES.contains(&row.status.as_str()))
        .map(|row| {
            (
                (row.crate_family.clone(), row.feature_name.clone()),
                row.status.clone(),
            )
        })
        .collect()
}

fn policy_key(crate_family: &str, feature_name: &str) -> String {
    format!("{crate_family}:{feature_name}")
}

#[cfg(test)]
#[path = "feature_policy_tests.rs"]
mod tests;
