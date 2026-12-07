//! Dependency-direction and ambient-effect boundary rules.
//!
//! The rules are pure: callers supply Cargo metadata facts, inventory roles,
//! and source text. Process execution and filesystem access stay in
//! `rats-xtask`.

use std::collections::BTreeMap;

/// Rule identifier for keeping Ratcore's dependency set pure.
pub const RULE_RATCORE_PURE_DEPENDENCIES: &str = "ratcore-pure-dependencies";
/// Rule identifier for preventing tools from entering public libraries.
pub const RULE_PUBLIC_LIBRARY_TOOL_DEPENDENCY: &str = "public-library-tool-dependency";
/// Rule identifier for keeping `rats-verify` free of renderer and runtime crates.
pub const RULE_VERIFY_RENDERER_DEPENDENCY: &str = "rats-verify-renderer-dependency";
/// Rule identifier for preventing build-tool dependencies from leaking.
pub const RULE_XTASK_LEAK: &str = "rats-xtask-leak";
/// Rule identifier for ambient effect use in the kernel.
pub const RULE_RATCORE_AMBIENT_EFFECT: &str = "ratcore-ambient-effect";

/// The exact normal dependencies Ratcore is allowed to declare.
pub const RATCORE_ALLOWED_DEPENDENCIES: &[&str] = &["blake3"];

/// The exact normal dependencies `rats-verify` is allowed to declare.
pub const RATS_VERIFY_ALLOWED_DEPENDENCIES: &[&str] = &["blake3", "ratcore"];

/// Packages that must never depend on repository tooling.
pub const TOOL_PACKAGES: &[&str] = &["rats-verify", "rats-xtask"];

/// Package facts extracted from Cargo metadata.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PackageFacts {
    /// Cargo package name.
    pub name: String,
    /// Normal, build, and development dependency names.
    pub dependencies: Vec<String>,
}

impl PackageFacts {
    /// Builds package facts from a name and its dependency names.
    #[must_use]
    pub fn new(name: &str, dependencies: &[&str]) -> Self {
        let mut dependencies = dependencies
            .iter()
            .map(|dependency| (*dependency).to_string())
            .collect::<Vec<_>>();
        dependencies.sort();
        dependencies.dedup();
        Self {
            name: name.to_string(),
            dependencies,
        }
    }
}

/// One dependency-direction or ambient-effect violation.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct RuleViolation {
    /// Package that owns the violating dependency or source.
    pub package: String,
    /// Dependency or source path that violates the rule.
    pub subject: String,
    /// Stable rule identifier.
    pub rule: &'static str,
    /// Human-readable diagnostic naming package, subject, and rule.
    pub message: String,
}

impl RuleViolation {
    fn dependency(package: &str, dependency: &str, rule: &'static str) -> Self {
        Self {
            package: package.to_string(),
            subject: dependency.to_string(),
            rule,
            message: format!(
                "package '{package}' depends on '{dependency}' but rule {rule} forbids it"
            ),
        }
    }

    fn ambient(package: &str, path: &str, line: usize, effect: &str) -> Self {
        Self {
            package: package.to_string(),
            subject: format!("{path}:{line}"),
            rule: RULE_RATCORE_AMBIENT_EFFECT,
            message: format!(
                "package '{package}' path {path}:{line} uses forbidden ambient effect '{effect}' (rule {RULE_RATCORE_AMBIENT_EFFECT})"
            ),
        }
    }
}

/// Validates dependency direction against inventory roles.
///
/// `roles` maps package names to their `docs/package-inventory.tsv` role.
/// Packages without a role are treated as internal tooling.
#[must_use]
pub fn validate_dependency_direction(
    packages: &[PackageFacts],
    roles: &BTreeMap<String, String>,
) -> Vec<RuleViolation> {
    let mut violations = Vec::new();

    for package in packages {
        let role = roles.get(&package.name).map(String::as_str);
        for dependency in &package.dependencies {
            if package.name == "ratcore"
                && !RATCORE_ALLOWED_DEPENDENCIES.contains(&dependency.as_str())
            {
                violations.push(RuleViolation::dependency(
                    &package.name,
                    dependency,
                    RULE_RATCORE_PURE_DEPENDENCIES,
                ));
            }
            if package.name == "rats-verify"
                && !RATS_VERIFY_ALLOWED_DEPENDENCIES.contains(&dependency.as_str())
            {
                violations.push(RuleViolation::dependency(
                    &package.name,
                    dependency,
                    RULE_VERIFY_RENDERER_DEPENDENCY,
                ));
            }
            if role == Some("public-library") && TOOL_PACKAGES.contains(&dependency.as_str()) {
                violations.push(RuleViolation::dependency(
                    &package.name,
                    dependency,
                    RULE_PUBLIC_LIBRARY_TOOL_DEPENDENCY,
                ));
            }
            if dependency == "rats-xtask" && package.name != "rats-xtask" {
                violations.push(RuleViolation::dependency(
                    &package.name,
                    dependency,
                    RULE_XTASK_LEAK,
                ));
            }
        }
    }

    violations.sort();
    violations.dedup();
    violations
}

/// Validates that public-library dependency trees exclude repository tooling.
///
/// `closures` maps each package name to its transitive dependency names.
#[must_use]
pub fn validate_transitive_tool_exclusion(
    closures: &BTreeMap<String, Vec<String>>,
    roles: &BTreeMap<String, String>,
) -> Vec<RuleViolation> {
    let mut violations = Vec::new();
    for (package, dependencies) in closures {
        if roles.get(package).map(String::as_str) != Some("public-library") {
            continue;
        }
        for dependency in dependencies {
            if TOOL_PACKAGES.contains(&dependency.as_str()) {
                let mut violation = RuleViolation::dependency(
                    package,
                    dependency,
                    RULE_PUBLIC_LIBRARY_TOOL_DEPENDENCY,
                );
                violation.message = format!(
                    "package '{package}' transitively depends on '{dependency}' but rule {RULE_PUBLIC_LIBRARY_TOOL_DEPENDENCY} forbids it"
                );
                violations.push(violation);
            }
        }
    }
    violations.sort();
    violations.dedup();
    violations
}

/// One source file used for ambient-effect scanning.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SourceFile<'a> {
    /// Repository-relative source path.
    pub path: &'a str,
    /// Full source text.
    pub contents: &'a str,
}

/// One forbidden ambient effect occurrence.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct AmbientFinding {
    /// Repository-relative source path.
    pub path: String,
    /// One-based line number.
    pub line: usize,
    /// Forbidden API name.
    pub effect: &'static str,
}

const AMBIENT_PATTERNS: &[(&str, &str)] = &[
    ("std::fs::", "std::fs"),
    ("std::env::", "std::env"),
    ("std::process::", "std::process"),
    ("std::net::", "std::net"),
    ("std::time::Instant::now", "std::time::Instant::now"),
    ("std::time::SystemTime::now", "std::time::SystemTime::now"),
    ("Command::new(", "Command::new"),
];

/// Scans source text for forbidden ambient effects.
#[must_use]
pub fn scan_ambient_sources(sources: &[SourceFile<'_>]) -> Vec<AmbientFinding> {
    let mut findings = Vec::new();
    for source in sources {
        for (index, line) in source.contents.lines().enumerate() {
            let trimmed = line.trim_start();
            if trimmed.starts_with("//") || trimmed.starts_with('*') {
                continue;
            }
            for (pattern, effect) in AMBIENT_PATTERNS {
                if line.contains(pattern) {
                    findings.push(AmbientFinding {
                        path: source.path.to_string(),
                        line: index + 1,
                        effect,
                    });
                }
            }
        }
    }
    findings.sort();
    findings.dedup();
    findings
}

/// Converts ambient findings into rule violations owned by `ratcore`.
#[must_use]
pub fn ambient_violations(findings: &[AmbientFinding]) -> Vec<RuleViolation> {
    findings
        .iter()
        .map(|finding| {
            RuleViolation::ambient("ratcore", &finding.path, finding.line, finding.effect)
        })
        .collect()
}

/// Categories of remaining standard-library use that block `no_std` readiness.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum NoStdBlocker {
    /// `std::collections` use.
    Collections,
    /// `std::fmt` or formatting machinery.
    Formatting,
    /// `std::io` use.
    Io,
    /// `std::error` use.
    Error,
    /// `std::time` use.
    Time,
    /// Other `std::` path use.
    OtherStandard,
}

impl NoStdBlocker {
    /// Stable category name.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Collections => "std-collections",
            Self::Formatting => "std-formatting",
            Self::Io => "std-io",
            Self::Error => "std-error",
            Self::Time => "std-time",
            Self::OtherStandard => "std-other",
        }
    }
}

/// Readiness report for a future `no_std` + `alloc` Ratcore.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NoStdReadiness {
    /// Count of files scanned.
    pub files: usize,
    /// Remaining blocker categories with occurrence counts.
    pub blockers: Vec<(NoStdBlocker, usize)>,
    /// Explicit non-claim: this report never promotes `no_std` support.
    pub claim: &'static str,
}

impl NoStdReadiness {
    /// Returns true when no standard-library blockers remain.
    #[must_use]
    pub fn is_ready(&self) -> bool {
        self.blockers.is_empty()
    }

    /// Renders the bounded report.
    #[must_use]
    pub fn render(&self) -> String {
        let mut out = String::new();
        out.push_str("no_std readiness report: status=not-claimed\n");
        out.push_str(&format!("files_scanned={}\n", self.files));
        if self.blockers.is_empty() {
            out.push_str("blockers=none\n");
        } else {
            out.push_str("blockers:\n");
            for (blocker, count) in &self.blockers {
                out.push_str(&format!("  {}={}\n", blocker.as_str(), count));
            }
        }
        out.push_str(self.claim);
        out.push('\n');
        out
    }
}

/// Reports remaining standard-library use in source text.
#[must_use]
pub fn no_std_readiness(sources: &[SourceFile<'_>]) -> NoStdReadiness {
    let mut blockers = BTreeMap::<NoStdBlocker, usize>::new();
    for source in sources {
        for line in source.contents.lines() {
            let trimmed = line.trim_start();
            if trimmed.starts_with("//") || trimmed.starts_with('*') {
                continue;
            }
            let blocker = if line.contains("std::collections") {
                Some(NoStdBlocker::Collections)
            } else if line.contains("std::fmt") || line.contains("format!(") {
                Some(NoStdBlocker::Formatting)
            } else if line.contains("std::io") {
                Some(NoStdBlocker::Io)
            } else if line.contains("std::error") {
                Some(NoStdBlocker::Error)
            } else if line.contains("std::time") {
                Some(NoStdBlocker::Time)
            } else if line.contains("std::") {
                Some(NoStdBlocker::OtherStandard)
            } else {
                None
            };
            if let Some(blocker) = blocker {
                *blockers.entry(blocker).or_default() += 1;
            }
        }
    }
    NoStdReadiness {
        files: sources.len(),
        blockers: blockers.into_iter().collect(),
        claim: "claim: report-only; Ratcore remains a std crate and no_std support is not asserted",
    }
}

#[cfg(test)]
mod tests {
    use super::{
        NoStdBlocker, PackageFacts, RULE_PUBLIC_LIBRARY_TOOL_DEPENDENCY,
        RULE_RATCORE_AMBIENT_EFFECT, RULE_RATCORE_PURE_DEPENDENCIES,
        RULE_VERIFY_RENDERER_DEPENDENCY, SourceFile, no_std_readiness, scan_ambient_sources,
        validate_dependency_direction,
    };
    use std::collections::BTreeMap;

    fn roles(rows: &[(&str, &str)]) -> BTreeMap<String, String> {
        rows.iter()
            .map(|(name, role)| ((*name).to_string(), (*role).to_string()))
            .collect()
    }

    fn assert_names_package_dependency_and_rule(
        violations: &[super::RuleViolation],
        package: &str,
        dependency: &str,
        rule: &str,
    ) {
        assert!(
            violations.iter().any(|violation| {
                violation.package == package
                    && violation.subject == dependency
                    && violation.rule == rule
                    && violation.message.contains(package)
                    && violation.message.contains(dependency)
                    && violation.message.contains(rule)
            }),
            "missing violation package={package} dependency={dependency} rule={rule}: {violations:#?}"
        );
    }

    #[test]
    fn rats_verify_in_a_public_library_fails_the_tool_dependency_rule() {
        let packages = vec![
            PackageFacts::new("rat-widgets", &["ratcore", "rats-verify"]),
            PackageFacts::new("rats-verify", &["ratcore", "blake3"]),
            PackageFacts::new("ratcore", &["blake3"]),
        ];
        let violations = validate_dependency_direction(
            &packages,
            &roles(&[
                ("rat-widgets", "public-library"),
                ("ratcore", "public-library"),
            ]),
        );
        assert_names_package_dependency_and_rule(
            &violations,
            "rat-widgets",
            "rats-verify",
            RULE_PUBLIC_LIBRARY_TOOL_DEPENDENCY,
        );
    }

    #[test]
    fn ratatui_in_ratcore_fails_the_pure_dependency_rule() {
        let packages = vec![PackageFacts::new("ratcore", &["blake3", "ratatui"])];
        let violations =
            validate_dependency_direction(&packages, &roles(&[("ratcore", "public-library")]));
        assert_names_package_dependency_and_rule(
            &violations,
            "ratcore",
            "ratatui",
            RULE_RATCORE_PURE_DEPENDENCIES,
        );
    }

    #[test]
    fn iced_in_rats_verify_fails_the_renderer_dependency_rule() {
        let packages = vec![PackageFacts::new("rats-verify", &["ratcore", "iced"])];
        let violations = validate_dependency_direction(&packages, &BTreeMap::new());
        assert_names_package_dependency_and_rule(
            &violations,
            "rats-verify",
            "iced",
            RULE_VERIFY_RENDERER_DEPENDENCY,
        );
    }

    #[test]
    fn clean_graph_has_no_violations() {
        let packages = vec![
            PackageFacts::new("ratcore", &["blake3"]),
            PackageFacts::new("rats-verify", &["ratcore", "blake3"]),
            PackageFacts::new("rat-widgets", &["ratcore"]),
        ];
        let violations = validate_dependency_direction(
            &packages,
            &roles(&[
                ("ratcore", "public-library"),
                ("rat-widgets", "public-library"),
            ]),
        );
        assert!(violations.is_empty(), "{violations:#?}");
    }

    #[test]
    fn ambient_scan_names_file_and_path() {
        let source = SourceFile {
            path: "ratcore/src/action/registry.rs",
            contents: "fn now() {\n    let _ = std::time::Instant::now();\n}\n",
        };
        let findings = scan_ambient_sources(&[source]);
        let violations = super::ambient_violations(&findings);
        assert_eq!(violations.len(), 1);
        assert_eq!(violations[0].package, "ratcore");
        assert_eq!(violations[0].subject, "ratcore/src/action/registry.rs:2");
        assert_eq!(violations[0].rule, RULE_RATCORE_AMBIENT_EFFECT);
        assert!(
            violations[0]
                .message
                .contains("ratcore/src/action/registry.rs:2")
        );
        assert!(violations[0].message.contains("std::time::Instant::now"));
    }

    #[test]
    fn readiness_report_never_claims_no_std_support() {
        let source = SourceFile {
            path: "ratcore/src/lib.rs",
            contents: "use std::collections::HashMap;\nlet name = format!(\"{}\", 1);\n",
        };
        let readiness = no_std_readiness(&[source]);
        assert!(!readiness.is_ready());
        assert!(readiness.blockers.iter().any(|(blocker, _)| {
            matches!(
                blocker,
                NoStdBlocker::Collections | NoStdBlocker::Formatting
            )
        }));
        let rendered = readiness.render();
        assert!(rendered.contains("status=not-claimed"));
        assert!(rendered.contains("no_std support is not asserted"));
        assert!(!rendered.contains("supported"));
    }
}
