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
/// Rule identifier for behavior defined inside a facade package.
pub const RULE_FACADE_CONTENT: &str = "facade-content";
/// Rule identifier for facade inventory rows and member selection.
pub const RULE_FACADE_MEMBERSHIP: &str = "facade-membership";
/// Rule identifier for facade re-export and dependency agreement.
pub const RULE_FACADE_SURFACE: &str = "facade-surface";

/// The exact normal dependencies Ratcore is allowed to declare.
pub const RATCORE_ALLOWED_DEPENDENCIES: &[&str] = &["blake3"];

/// The exact normal dependencies `rats-verify` is allowed to declare.
pub const RATS_VERIFY_ALLOWED_DEPENDENCIES: &[&str] = &["blake3", "ratcore"];

/// Packages that must never depend on repository tooling.
pub const TOOL_PACKAGES: &[&str] = &["rats-verify", "rats-xtask"];

/// The exact facade packages required by the workspace.
pub const FACADE_PACKAGES: &[&str] = &["meteorite", "rats-iced", "subwayrat"];

/// Curated entry packages that must be listed even when they are not facades.
pub const CURATED_ENTRY_PACKAGES: &[&str] = &["ratcore", "rats-sim", "subwayrat"];

/// Inventory role carried by re-export-only facade packages.
pub const FACADE_ROLE: &str = "facade";

/// Inventory role required of facade members.
pub const FACADE_MEMBER_ROLE: &str = "public-library";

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

    fn facade_content(package: &str, path: &str, line: usize, item: &str) -> Self {
        Self {
            package: package.to_string(),
            subject: format!("{path}:{line}"),
            rule: RULE_FACADE_CONTENT,
            message: format!(
                "facade '{package}' defines item '{item}' at {path}:{line}; facades may only re-export public-library crates (rule {RULE_FACADE_CONTENT})"
            ),
        }
    }

    fn facade_inventory(package: &str, path: &str, role: Option<&str>) -> Self {
        let detail = role.map_or_else(
            || "is missing from docs/package-inventory.tsv".to_string(),
            |role| format!("has inventory role '{role}'"),
        );
        Self {
            package: package.to_string(),
            subject: path.to_string(),
            rule: RULE_FACADE_MEMBERSHIP,
            message: format!(
                "package '{package}' is re-export only but {detail}; re-export-only packages must be listed with role '{FACADE_ROLE}' (rule {RULE_FACADE_MEMBERSHIP})"
            ),
        }
    }

    fn facade_membership(package: &str, subject: &str, detail: &str) -> Self {
        Self {
            package: package.to_string(),
            subject: subject.to_string(),
            rule: RULE_FACADE_MEMBERSHIP,
            message: format!("facade '{package}' {detail} (rule {RULE_FACADE_MEMBERSHIP})"),
        }
    }

    fn facade_surface(package: &str, subject: &str, detail: &str) -> Self {
        Self {
            package: package.to_string(),
            subject: subject.to_string(),
            rule: RULE_FACADE_SURFACE,
            message: format!("facade '{package}' {detail} (rule {RULE_FACADE_SURFACE})"),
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

/// One forbidden item found in a facade source file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FacadeItem {
    /// One-based line number.
    pub line: usize,
    /// Item label used in the diagnostic.
    pub text: String,
}

/// Parsed facade source: forbidden items and bare-crate re-exports.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FacadeScan {
    /// Items that are not `pub use` statements.
    pub items: Vec<FacadeItem>,
    /// Root crate identifiers named by `pub use` statements.
    pub reexports: Vec<String>,
    /// Number of `pub use` statements observed.
    pub uses: usize,
}

impl FacadeScan {
    /// Returns true when the source only re-exports crates.
    #[must_use]
    pub fn is_reexport_only(&self) -> bool {
        self.items.is_empty() && self.uses > 0
    }
}

/// Source text for one package's library root.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PackageSource {
    /// Repository-relative source path.
    pub path: String,
    /// Full source text.
    pub contents: String,
}

/// Package facts required by the facade rules.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FacadePackageFacts {
    /// Cargo package name.
    pub name: String,
    /// Normal dependency names.
    pub dependencies: Vec<String>,
    /// Library root source, when the package has one.
    pub source: Option<PackageSource>,
}

impl FacadePackageFacts {
    /// Builds facade package facts.
    #[must_use]
    pub fn new(name: &str, dependencies: &[&str], source: Option<PackageSource>) -> Self {
        let mut dependencies = dependencies
            .iter()
            .map(|dependency| (*dependency).to_string())
            .collect::<Vec<_>>();
        dependencies.sort();
        dependencies.dedup();
        Self {
            name: name.to_string(),
            dependencies,
            source,
        }
    }
}

/// Scans one facade source file for forbidden items and re-export roots.
#[must_use]
pub fn scan_facade_source(contents: &str) -> FacadeScan {
    let mut scan = FacadeScan::default();
    let mut block_comment = false;
    let mut statement: Option<(usize, String)> = None;
    let mut attribute: Option<String> = None;

    for (index, raw) in contents.lines().enumerate() {
        let line_number = index + 1;
        let mut remainder = raw;
        if block_comment {
            match remainder.find("*/") {
                Some(end) => {
                    block_comment = false;
                    remainder = &remainder[end + 2..];
                }
                None => continue,
            }
        }
        loop {
            let trimmed = remainder.trim_start();
            if trimmed.is_empty() || trimmed.starts_with("//") {
                break;
            }
            if trimmed.starts_with("/*") {
                match trimmed[2..].find("*/") {
                    Some(end) => {
                        remainder = &trimmed[end + 4..];
                        continue;
                    }
                    None => {
                        block_comment = true;
                        break;
                    }
                }
            }
            if let Some((start_line, text)) = statement.as_mut() {
                text.push(' ');
                text.push_str(trimmed);
                if trimmed.contains(';') {
                    record_facade_use(&mut scan, *start_line, text);
                    statement = None;
                }
                break;
            }
            if trimmed.starts_with("#![") || trimmed.starts_with("#[") {
                if let Some(text) = attribute.as_mut() {
                    text.push(' ');
                    text.push_str(trimmed);
                    if trimmed.contains(']') {
                        attribute = None;
                    }
                } else if let Some(end) = trimmed.find(']') {
                    let after = trimmed[end + 1..].trim_start();
                    if !after.is_empty() {
                        remainder = after;
                        continue;
                    }
                } else {
                    attribute = Some(trimmed.to_string());
                }
                break;
            }
            if trimmed == "pub use" || trimmed.starts_with("pub use ") {
                if trimmed.contains(';') {
                    record_facade_use(&mut scan, line_number, trimmed);
                } else {
                    statement = Some((line_number, trimmed.to_string()));
                }
                break;
            }
            scan.items.push(FacadeItem {
                line: line_number,
                text: facade_item_label(trimmed),
            });
            break;
        }
    }
    if let Some((line, text)) = statement {
        scan.items.push(FacadeItem {
            line,
            text: facade_item_label(&text),
        });
    }
    scan
}

fn record_facade_use(scan: &mut FacadeScan, line: usize, text: &str) {
    scan.uses += 1;
    let body = text
        .trim_start_matches("pub use")
        .trim()
        .trim_end_matches(';')
        .trim();
    let body = body.trim_start_matches("::");
    if let Some(inner) = body
        .strip_prefix('{')
        .and_then(|rest| rest.rsplit_once('}').map(|(inner, _)| inner))
    {
        for part in inner.split(',') {
            record_facade_root(scan, line, part.trim());
        }
    } else {
        record_facade_root(scan, line, body);
    }
}

fn record_facade_root(scan: &mut FacadeScan, line: usize, body: &str) {
    let is_relative = matches!(body, "crate" | "self" | "super")
        || body.starts_with("crate::")
        || body.starts_with("self::")
        || body.starts_with("super::");
    if body.is_empty() || is_relative {
        scan.items.push(FacadeItem {
            line,
            text: format!("pub use {body}"),
        });
        return;
    }
    let root = body
        .chars()
        .take_while(|character| character.is_ascii_alphanumeric() || *character == '_')
        .collect::<String>();
    if root.is_empty() {
        scan.items.push(FacadeItem {
            line,
            text: format!("pub use {body}"),
        });
    } else {
        scan.reexports.push(root);
    }
}

fn facade_item_label(line: &str) -> String {
    let mut parts = line.split_whitespace();
    let Some(first) = parts.next() else {
        return String::new();
    };
    let mut label = first.to_string();
    if first == "pub" || first.starts_with("pub(") {
        if let Some(second) = parts.next() {
            label.push(' ');
            label.push_str(second);
            if matches!(
                second,
                "struct"
                    | "enum"
                    | "fn"
                    | "trait"
                    | "type"
                    | "const"
                    | "static"
                    | "mod"
                    | "union"
                    | "use"
            ) {
                if let Some(third) = parts.next() {
                    label.push(' ');
                    label.push_str(third.trim_end_matches([';', '{', '(', '<']));
                }
            }
        }
    } else if matches!(
        first,
        "struct"
            | "enum"
            | "fn"
            | "trait"
            | "type"
            | "const"
            | "static"
            | "mod"
            | "union"
            | "impl"
            | "macro_rules!"
            | "macro"
    ) {
        if let Some(second) = parts.next() {
            label.push(' ');
            label.push_str(second.trim_end_matches([';', '{', '(', '<']));
        }
    }
    label
}

fn crate_ident(package: &str) -> String {
    package.replace('-', "_")
}

fn facade_stack_prefix(package: &str) -> Option<&'static str> {
    match package {
        "subwayrat" => Some("rat-"),
        "meteorite" => Some("met-"),
        "rats-iced" => Some("iced-"),
        _ => None,
    }
}

/// Validates that facade packages are listed, re-export only public-library
/// members of their own stack, and contain no behavior.
///
/// `roles` maps package names to their `docs/package-inventory.tsv` role.
#[must_use]
pub fn validate_facade_crates(
    packages: &[FacadePackageFacts],
    roles: &BTreeMap<String, String>,
) -> Vec<RuleViolation> {
    let mut violations = Vec::new();
    let package_names = packages
        .iter()
        .map(|package| package.name.as_str())
        .collect::<std::collections::BTreeSet<_>>();

    for package in packages {
        let role = roles.get(&package.name).map(String::as_str);
        let Some(source) = package.source.as_ref() else {
            if role == Some(FACADE_ROLE) {
                violations.push(RuleViolation::facade_membership(
                    &package.name,
                    "src/lib.rs",
                    "has role 'facade' but no library source",
                ));
            }
            continue;
        };
        let scan = scan_facade_source(&source.contents);
        if role != Some(FACADE_ROLE) {
            if scan.is_reexport_only() {
                violations.push(RuleViolation::facade_inventory(
                    &package.name,
                    &source.path,
                    role,
                ));
            }
            continue;
        }
        for item in &scan.items {
            violations.push(RuleViolation::facade_content(
                &package.name,
                &source.path,
                item.line,
                &item.text,
            ));
        }
        if !scan.is_reexport_only() && scan.items.is_empty() {
            violations.push(RuleViolation::facade_membership(
                &package.name,
                &source.path,
                "has role 'facade' but contains no 'pub use' re-exports",
            ));
        }
        let prefix = facade_stack_prefix(&package.name);
        for dependency in &package.dependencies {
            let dependency_role = roles.get(dependency).map(String::as_str);
            if dependency_role != Some(FACADE_MEMBER_ROLE) {
                violations.push(RuleViolation::facade_membership(
                    &package.name,
                    dependency,
                    &format!(
                        "member '{dependency}' has role '{}'; facade members must be '{FACADE_MEMBER_ROLE}'",
                        dependency_role.unwrap_or("<unlisted>")
                    ),
                ));
            }
            if let Some(prefix) = prefix {
                if !dependency.starts_with(prefix) {
                    violations.push(RuleViolation::facade_membership(
                        &package.name,
                        dependency,
                        &format!("member '{dependency}' is outside the '{prefix}' stack"),
                    ));
                }
            }
            let ident = crate_ident(dependency);
            if !scan.reexports.contains(&ident) {
                violations.push(RuleViolation::facade_surface(
                    &package.name,
                    dependency,
                    &format!("declares dependency '{dependency}' but does not re-export '{ident}'"),
                ));
            }
        }
        for reexport in &scan.reexports {
            if !package
                .dependencies
                .iter()
                .any(|dependency| crate_ident(dependency) == *reexport)
            {
                violations.push(RuleViolation::facade_surface(
                    &package.name,
                    reexport,
                    &format!("re-exports '{reexport}' without a matching dependency"),
                ));
            }
        }
    }

    for required in FACADE_PACKAGES {
        match roles.get(*required).map(String::as_str) {
            Some(FACADE_ROLE) => {}
            Some(role) => violations.push(RuleViolation::facade_membership(
                required,
                "docs/package-inventory.tsv",
                &format!("is a required facade but has inventory role '{role}'"),
            )),
            None => violations.push(RuleViolation::facade_membership(
                required,
                "docs/package-inventory.tsv",
                "is a required facade but is missing from the inventory",
            )),
        }
        if !package_names.contains(required) {
            violations.push(RuleViolation::facade_membership(
                required,
                "workspace",
                "is a required facade but is not a workspace package",
            ));
        }
    }
    for required in CURATED_ENTRY_PACKAGES {
        if !roles.contains_key(*required) {
            violations.push(RuleViolation::facade_membership(
                required,
                "docs/package-inventory.tsv",
                "is a curated entry package but is missing from the inventory",
            ));
        }
        if !package_names.contains(required) {
            violations.push(RuleViolation::facade_membership(
                required,
                "workspace",
                "is a curated entry package but is not a workspace package",
            ));
        }
    }
    for (package, role) in roles {
        if role == FACADE_ROLE && !FACADE_PACKAGES.contains(&package.as_str()) {
            violations.push(RuleViolation::facade_membership(
                package,
                "docs/package-inventory.tsv",
                "carries role 'facade' but is not one of the required facades",
            ));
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
        FacadePackageFacts, NoStdBlocker, PackageFacts, PackageSource, RULE_FACADE_CONTENT,
        RULE_FACADE_MEMBERSHIP, RULE_FACADE_SURFACE, RULE_PUBLIC_LIBRARY_TOOL_DEPENDENCY,
        RULE_RATCORE_AMBIENT_EFFECT, RULE_RATCORE_PURE_DEPENDENCIES,
        RULE_VERIFY_RENDERER_DEPENDENCY, SourceFile, no_std_readiness, scan_ambient_sources,
        scan_facade_source, validate_dependency_direction, validate_facade_crates,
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

    fn facade_roles(rows: &[(&str, &str)]) -> BTreeMap<String, String> {
        roles(
            &[
                ("subwayrat", "facade"),
                ("meteorite", "facade"),
                ("rats-iced", "facade"),
            ]
            .into_iter()
            .chain(rows.iter().copied())
            .collect::<Vec<_>>(),
        )
    }

    #[test]
    fn facade_defined_type_fails_naming_package_item_and_rule() {
        let source = PackageSource {
            path: "subwayrat/crates/subwayrat/src/lib.rs".to_string(),
            contents: "//! facade\n\npub use rat_widgets;\npub struct App;\n".to_string(),
        };
        let packages = vec![
            FacadePackageFacts::new("subwayrat", &["rat-widgets"], Some(source)),
            FacadePackageFacts::new("rat-widgets", &[], None),
        ];
        let violations = validate_facade_crates(
            &packages,
            &facade_roles(&[("rat-widgets", "public-library")]),
        );
        let violation = violations
            .iter()
            .find(|violation| {
                violation.package == "subwayrat" && violation.rule == RULE_FACADE_CONTENT
            })
            .unwrap_or_else(|| panic!("missing facade content violation: {violations:#?}"));
        assert!(violation.message.contains("subwayrat"));
        assert!(violation.message.contains("pub struct App"));
        assert!(violation.subject.contains("lib.rs:4"));
    }

    #[test]
    fn unlisted_reexport_only_package_fails_the_inventory_rule() {
        let source = PackageSource {
            path: "crates/new-facade/src/lib.rs".to_string(),
            contents: "pub use rat_widgets;\n".to_string(),
        };
        let packages = vec![FacadePackageFacts::new(
            "new-facade",
            &["rat-widgets"],
            Some(source),
        )];
        let violations = validate_facade_crates(
            &packages,
            &facade_roles(&[("rat-widgets", "public-library")]),
        );
        assert!(
            violations.iter().any(|violation| {
                violation.package == "new-facade"
                    && violation.rule == RULE_FACADE_MEMBERSHIP
                    && violation
                        .message
                        .contains("missing from docs/package-inventory.tsv")
            }),
            "{violations:#?}"
        );
    }

    #[test]
    fn facade_member_must_be_a_public_library_of_its_stack() {
        let source = PackageSource {
            path: "subwayrat/crates/subwayrat/src/lib.rs".to_string(),
            contents: "pub use rat_showcase;\npub use rat_widgets;\n".to_string(),
        };
        let packages = vec![
            FacadePackageFacts::new("subwayrat", &["rat-showcase", "rat-widgets"], Some(source)),
            FacadePackageFacts::new("rat-showcase", &[], None),
            FacadePackageFacts::new("rat-widgets", &[], None),
        ];
        let violations = validate_facade_crates(
            &packages,
            &facade_roles(&[
                ("rat-showcase", "application"),
                ("rat-widgets", "public-library"),
            ]),
        );
        assert!(
            violations.iter().any(|violation| {
                violation.package == "subwayrat"
                    && violation.subject == "rat-showcase"
                    && violation.message.contains("role 'application'")
            }),
            "{violations:#?}"
        );
    }

    #[test]
    fn facade_dependencies_and_reexports_must_agree() {
        let source = PackageSource {
            path: "subwayrat/crates/subwayrat/src/lib.rs".to_string(),
            contents: "pub use rat_extra;\npub use rat_widgets;\n".to_string(),
        };
        let packages = vec![
            FacadePackageFacts::new("subwayrat", &["rat-table", "rat-widgets"], Some(source)),
            FacadePackageFacts::new("rat-table", &[], None),
            FacadePackageFacts::new("rat-widgets", &[], None),
        ];
        let violations = validate_facade_crates(
            &packages,
            &facade_roles(&[
                ("rat-extra", "public-library"),
                ("rat-table", "public-library"),
                ("rat-widgets", "public-library"),
            ]),
        );
        assert!(
            violations.iter().any(|violation| {
                violation.package == "subwayrat"
                    && violation.subject == "rat-table"
                    && violation.rule == RULE_FACADE_SURFACE
            }),
            "{violations:#?}"
        );
        assert!(
            violations.iter().any(|violation| {
                violation.package == "subwayrat"
                    && violation.subject == "rat_extra"
                    && violation.rule == RULE_FACADE_SURFACE
            }),
            "{violations:#?}"
        );
    }

    #[test]
    fn facade_scan_allows_docs_attributes_comments_and_multiline_uses() {
        let scan = scan_facade_source(
            "//! facade\n#![doc = \"facade\"]\n/* block */\n#[cfg(feature = \"x\")]\npub use rat_a::{one, two};\n#[cfg(feature = \"y\")] pub use rat_b;\n// comment\n",
        );
        assert!(scan.items.is_empty(), "{scan:#?}");
        assert!(scan.is_reexport_only());
        assert_eq!(
            scan.reexports,
            vec!["rat_a".to_string(), "rat_b".to_string()]
        );
    }

    #[test]
    fn facade_role_must_match_the_required_facade_set() {
        let packages = vec![FacadePackageFacts::new("subwayrat", &[], None)];
        let violations = validate_facade_crates(&packages, &facade_roles(&[]));
        assert!(
            violations.iter().any(|violation| {
                violation.subject == "workspace"
                    && violation
                        .message
                        .contains("required facade but is not a workspace package")
            }),
            "{violations:#?}"
        );
    }
}
