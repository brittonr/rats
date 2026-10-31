const HASH_SECTION_CHECKS: &str = "checks";
const HASH_SECTION_WIDGETS: &str = "widgets";
const HASH_SECTION_UNSUPPORTED: &str = "unsupported";

/// Web-renderer check kind.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum WebRendererCheckKind {
    /// Pure/shared wasm support.
    CoreWasm,
    /// Reusable Subwayrat widget wasm support.
    WidgetWasm,
    /// Native crossterm shell support.
    NativeShowcase,
    /// Ratzilla web showcase typecheck support.
    WebShowcase,
    /// Linked Ratzilla wasm artifact support.
    WebShowcaseLink,
    /// Browser bundle asset support.
    BrowserBundle,
}

/// Check status for web-renderer evidence.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum WebRendererCheckStatus {
    /// Check passed.
    Passed,
    /// Check failed.
    Failed,
    /// Path is intentionally unsupported.
    Unsupported,
}

/// Focused validation evidence row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WebRendererCheck {
    /// Check kind.
    pub kind: WebRendererCheckKind,
    /// Package or fixture identifier.
    pub package: String,
    /// Exact command or smoke label.
    pub command: String,
    /// Check status.
    pub status: WebRendererCheckStatus,
    /// Blocker or unsupported reason.
    pub blocker: Option<String>,
}

impl WebRendererCheck {
    /// Creates a validation evidence row.
    #[must_use]
    pub fn new(
        kind: WebRendererCheckKind,
        package: impl Into<String>,
        command: impl Into<String>,
        status: WebRendererCheckStatus,
    ) -> Self {
        Self {
            kind,
            package: package.into(),
            command: command.into(),
            status,
            blocker: None,
        }
    }

    /// Adds blocker or unsupported reason text.
    #[must_use]
    pub fn with_blocker(mut self, blocker: impl Into<String>) -> Self {
        self.blocker = Some(blocker.into());
        self
    }
}

/// Subwayrat web renderer evidence bundle.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SubwayratWebRendererEvidence {
    /// Focused checks.
    pub checks: Vec<WebRendererCheck>,
    /// Rendered widget or fixture identifiers.
    pub rendered_widget_ids: Vec<String>,
    /// Native-only examples or paths that remain unsupported in the browser.
    pub unsupported_native_paths: Vec<String>,
    /// Deterministic BLAKE3 evidence hash.
    pub evidence_hash: String,
}

/// Builds deterministic web-renderer evidence and hashes it with BLAKE3.
#[must_use]
pub fn build_subwayrat_web_renderer_evidence(
    mut checks: Vec<WebRendererCheck>,
    mut rendered_widget_ids: Vec<String>,
    mut unsupported_native_paths: Vec<String>,
) -> SubwayratWebRendererEvidence {
    checks.sort_by(|left, right| {
        left.package
            .cmp(&right.package)
            .then(left.command.cmp(&right.command))
            .then(left.kind.cmp(&right.kind))
            .then(left.status.cmp(&right.status))
            .then(left.blocker.cmp(&right.blocker))
    });
    rendered_widget_ids.sort();
    unsupported_native_paths.sort();
    let evidence_hash = hash_evidence(&checks, &rendered_widget_ids, &unsupported_native_paths);
    SubwayratWebRendererEvidence {
        checks,
        rendered_widget_ids,
        unsupported_native_paths,
        evidence_hash,
    }
}

fn hash_evidence(
    checks: &[WebRendererCheck],
    widget_ids: &[String],
    unsupported_paths: &[String],
) -> String {
    // Every field is length-prefixed and every list is tagged with its name and
    // count, so no choice of field text (a `|` or newline in a command, an ID
    // that equals another list's entry) can shift a boundary between fields,
    // rows or lists and produce another input's byte stream.
    let mut hasher = blake3::Hasher::new();
    hash_field(&mut hasher, HASH_SECTION_CHECKS);
    hash_count(&mut hasher, checks.len());
    for check in checks {
        hash_field(&mut hasher, &format!("{:?}", check.kind));
        hash_field(&mut hasher, &check.package);
        hash_field(&mut hasher, &check.command);
        hash_field(&mut hasher, &format!("{:?}", check.status));
        hash_field(&mut hasher, &format!("{:?}", check.blocker));
    }
    hash_field(&mut hasher, HASH_SECTION_WIDGETS);
    hash_count(&mut hasher, widget_ids.len());
    for widget_id in widget_ids {
        hash_field(&mut hasher, widget_id);
    }
    hash_field(&mut hasher, HASH_SECTION_UNSUPPORTED);
    hash_count(&mut hasher, unsupported_paths.len());
    for unsupported_path in unsupported_paths {
        hash_field(&mut hasher, unsupported_path);
    }
    hasher.finalize().to_hex().to_string()
}

fn hash_count(hasher: &mut blake3::Hasher, count: usize) {
    hasher.update(&(count as u64).to_le_bytes());
}

fn hash_field(hasher: &mut blake3::Hasher, field: &str) {
    hash_count(hasher, field.len());
    hasher.update(field.as_bytes());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn evidence_distinguishes_baseline_web_and_unsupported_paths() {
        let evidence = build_subwayrat_web_renderer_evidence(
            vec![
                WebRendererCheck::new(
                    WebRendererCheckKind::CoreWasm,
                    "ratcore",
                    "cargo check --target wasm32-unknown-unknown -p ratcore",
                    WebRendererCheckStatus::Passed,
                ),
                WebRendererCheck::new(
                    WebRendererCheckKind::WidgetWasm,
                    "rat-widgets",
                    "cargo check --target wasm32-unknown-unknown -p rat-widgets",
                    WebRendererCheckStatus::Failed,
                )
                .with_blocker("crossterm backend selected by default features"),
            ],
            vec!["spinner.basic".to_string(), "tree.basic".to_string()],
            vec!["native.raw-mode".to_string()],
        );

        assert!(
            evidence
                .checks
                .iter()
                .any(|check| check.status == WebRendererCheckStatus::Failed)
        );
        assert_eq!(evidence.rendered_widget_ids[0], "spinner.basic");
        assert!(!evidence.evidence_hash.is_empty());
    }

    fn hash_of(checks: Vec<WebRendererCheck>, widgets: &[&str], unsupported: &[&str]) -> String {
        build_subwayrat_web_renderer_evidence(
            checks,
            widgets.iter().map(ToString::to_string).collect(),
            unsupported.iter().map(ToString::to_string).collect(),
        )
        .evidence_hash
    }

    fn check(package: &str, command: &str, status: WebRendererCheckStatus) -> WebRendererCheck {
        WebRendererCheck::new(WebRendererCheckKind::CoreWasm, package, command, status)
    }

    #[test]
    fn rendered_and_unsupported_entries_hash_differently() {
        let rendered = hash_of(vec![], &["native.raw-mode"], &[]);
        let unsupported = hash_of(vec![], &[], &["native.raw-mode"]);

        assert_ne!(rendered, unsupported);
    }

    #[test]
    fn field_boundaries_cannot_be_forged_through_separator_characters() {
        let passed = WebRendererCheckStatus::Passed;
        let split_in_package = hash_of(vec![check("x|y", "z", passed)], &[], &[]);
        let split_in_command = hash_of(vec![check("x", "y|z", passed)], &[], &[]);

        assert_ne!(split_in_package, split_in_command);
    }

    #[test]
    fn check_order_does_not_change_the_hash() {
        let passed = check("ratcore", "cargo check", WebRendererCheckStatus::Passed);
        let failed = check("ratcore", "cargo check", WebRendererCheckStatus::Failed);

        let one = hash_of(vec![passed.clone(), failed.clone()], &[], &[]);
        let other = hash_of(vec![failed, passed], &[], &[]);

        assert_eq!(one, other);
    }
}
