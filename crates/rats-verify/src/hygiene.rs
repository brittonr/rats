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
/// Rule identifier for keeping `rats-sim` on its pure simulation boundary.
pub const RULE_RATS_SIM_BOUNDARY: &str = "rats-sim-boundary";
/// Rule identifier for keeping the Workbench model renderer-free.
pub const RULE_WORKBENCH_MODEL_DEPENDENCY: &str = "workbench-model-dependency";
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
/// Rule identifier for references to retired shell rails.
pub const RULE_RETIRED_SCRIPT_REFERENCE: &str = "retired-script-reference";
/// Rule identifier for governance modules that must stay out of Ratcore.
pub const RULE_RATCORE_GOVERNANCE_EVICTION: &str = "ratcore-governance-eviction";

/// Governance module names that must never re-enter Ratcore.
///
/// `showcase_fixtures` (fixture schema and built-in catalog),
/// `showcase_renderers` (renderer identity and scope vocabulary), and
/// `arlan_vault` (port catalog) are deliberately absent: Ratcore exposes them
/// as public fixture-schema and runtime contracts consumed by `public-library`
/// packages, so moving them would force the forbidden
/// `ratcore -> rats-verify` edge while `rats-verify` owns their validation and
/// parity policy.
///
/// `renderer_target_policy` is listed because the old governance-facing name
/// must not be introduced beside the retained `showcase_renderers` vocabulary.
pub const FORBIDDEN_RATCORE_GOVERNANCE_MODULES: &[&str] = &[
    "host_portability",
    "renderer_parity",
    "renderer_target_policy",
    "ratatui_integration",
    "snapshot_docs",
];

/// Shell rails retired in favour of `cargo xtask` checks.
pub const RETIRED_SCRIPT_PATHS: &[&str] = &[
    "tools/check-component-inspection-evaluation.sh",
    "tools/check-consumer-test-kit.sh",
    "tools/check-docking-identities.sh",
    "tools/check-downstream-authority.sh",
    "tools/check-editor-document-view-evaluation.sh",
    "tools/check-host-portability.sh",
    "tools/check-prompt-completion.sh",
    "tools/check-showcase-components.sh",
    "tools/check-spreadsheet-addresses.sh",
    "tools/check-terminal-image-boundary.sh",
    "tools/check-terminal-glyph-boundary.sh",
    "tools/check-text-selection.sh",
    "subwayrat/check-application-runtime-boundaries.sh",
    "meteorite/check-command-model-boundaries.sh",
];

/// Files allowed to name retired paths: the registry itself and the recorded
/// parity evidence proving the retirement.
pub const RETIRED_SCRIPT_REFERENCE_EXEMPTIONS: &[&str] = &[
    "crates/rats-verify/src/hygiene.rs",
    "docs/cairn-closeout.md",
    "docs/generated/downstream-authority/script-parity.txt",
    "docs/generated/check-parity/closeout.txt",
    "docs/generated/check-parity/receipts.tsv",
    "xtask/tests/cli.rs",
];

/// The exact normal dependencies Ratcore is allowed to declare.
pub const RATCORE_ALLOWED_DEPENDENCIES: &[&str] = &["blake3"];

/// The exact normal dependencies `rats-verify` is allowed to declare.
///
/// `syn` parses crate sources for the checked public-API baseline. It is a
/// pure syntax library, not a renderer, runtime, or host-effect crate.
pub const RATS_VERIFY_ALLOWED_DEPENDENCIES: &[&str] = &["blake3", "ratcore", "syn"];

/// The exact normal dependencies `rats-sim` is allowed to declare.
pub const RATS_SIM_ALLOWED_DEPENDENCIES: &[&str] = &["blake3", "ratcore"];
/// The exact normal dependencies the Workbench model is allowed to declare.
pub const WORKBENCH_ALLOWED_DEPENDENCIES: &[&str] = &["ratcore"];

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

    fn simulation(package: &str, path: &str, line: usize, effect: &str) -> Self {
        Self {
            package: package.to_string(),
            subject: format!("{path}:{line}"),
            rule: RULE_RATS_SIM_BOUNDARY,
            message: format!(
                "package '{package}' path {path}:{line} uses forbidden simulation dependency '{effect}' (rule {RULE_RATS_SIM_BOUNDARY})"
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

    fn migration(package: &str, subject: &str, message: &str) -> Self {
        Self {
            package: package.to_string(),
            subject: subject.to_string(),
            rule: RULE_RATS_SIM_BOUNDARY,
            message: format!("package '{package}' {message} (rule {RULE_RATS_SIM_BOUNDARY})"),
        }
    }

    fn governance(package: &str, subject: &str, line: Option<usize>, detail: &str) -> Self {
        let subject = line.map_or_else(|| subject.to_string(), |line| format!("{subject}:{line}"));
        Self {
            package: package.to_string(),
            subject: subject.clone(),
            rule: RULE_RATCORE_GOVERNANCE_EVICTION,
            message: format!(
                "package '{package}' {detail} at {subject} (rule {RULE_RATCORE_GOVERNANCE_EVICTION})"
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
            if package.name == "rats-sim"
                && !RATS_SIM_ALLOWED_DEPENDENCIES.contains(&dependency.as_str())
            {
                violations.push(RuleViolation::dependency(
                    &package.name,
                    dependency,
                    RULE_RATS_SIM_BOUNDARY,
                ));
            }
            if package.name == "rats-workbench"
                && !WORKBENCH_ALLOWED_DEPENDENCIES.contains(&dependency.as_str())
            {
                violations.push(RuleViolation::dependency(
                    &package.name,
                    dependency,
                    RULE_WORKBENCH_MODEL_DEPENDENCY,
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

/// Finds repository files that still name a retired shell rail.
///
/// Cairn history and the active change package are excluded by the caller;
/// they intentionally retain retired paths.
#[must_use]
pub fn retired_script_violations(sources: &[SourceFile<'_>]) -> Vec<RuleViolation> {
    let mut violations = Vec::new();
    for source in sources {
        if RETIRED_SCRIPT_REFERENCE_EXEMPTIONS.contains(&source.path) {
            continue;
        }
        for (index, line) in source.contents.lines().enumerate() {
            if let Some(retired) = RETIRED_SCRIPT_PATHS
                .iter()
                .find(|path| line.contains(**path))
            {
                violations.push(RuleViolation {
                    package: "repository".to_string(),
                    subject: format!("{}:{}", source.path, index + 1),
                    rule: RULE_RETIRED_SCRIPT_REFERENCE,
                    message: format!(
                        "path {}:{} references retired script '{retired}' (rule {RULE_RETIRED_SCRIPT_REFERENCE})",
                        source.path,
                        index + 1
                    ),
                });
            }
        }
    }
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

const SIMULATION_FORBIDDEN_PATTERNS: &[(&str, &str)] = &[
    ("ratatui::", "ratatui"),
    ("iced::", "iced"),
    ("dioxus::", "dioxus"),
    ("crossterm::", "crossterm"),
    ("web_sys::", "web_sys"),
    ("wasm_bindgen::", "wasm_bindgen"),
    ("std::fs::", "std::fs"),
    ("std::env::", "std::env"),
    ("std::process::", "std::process"),
    ("std::net::", "std::net"),
    ("std::thread", "std::thread"),
    ("Instant::now", "std::time::Instant::now"),
    ("SystemTime::now", "std::time::SystemTime::now"),
    ("rand::", "rand"),
    ("getrandom", "getrandom"),
    ("thread_rng", "thread_rng"),
    ("sleep(", "sleep"),
    ("spawn(", "spawn"),
    ("Command::new(", "Command::new"),
];

/// Scans `rats-sim` source text for renderer, runtime, and ambient dependencies.
///
/// Callers exclude test-only files; the pure simulation contract has no
/// renderer, filesystem, process, thread, or ambient clock access.
#[must_use]
pub fn scan_simulation_sources(sources: &[SourceFile<'_>]) -> Vec<AmbientFinding> {
    let mut findings = Vec::new();
    for source in sources {
        for (index, line) in source.contents.lines().enumerate() {
            let trimmed = line.trim_start();
            if trimmed.starts_with("//") || trimmed.starts_with('*') {
                continue;
            }
            for (pattern, effect) in SIMULATION_FORBIDDEN_PATTERNS {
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

/// Converts simulation source findings into `rats-sim` rule violations.
#[must_use]
pub fn simulation_violations(findings: &[AmbientFinding]) -> Vec<RuleViolation> {
    findings
        .iter()
        .map(|finding| {
            RuleViolation::simulation("rats-sim", &finding.path, finding.line, finding.effect)
        })
        .collect()
}

/// Validates that simulation and replay sources live only in `rats-sim`.
///
/// `sources` are repository-relative Rust sources from `ratcore/src` and
/// `crates/rats-sim/src`.
#[must_use]
pub fn validate_rats_sim_migration(sources: &[SourceFile<'_>]) -> Vec<RuleViolation> {
    let mut violations = Vec::new();
    for source in sources {
        if source.path.starts_with("ratcore/src/simulation/")
            || source.path.starts_with("ratcore/src/evidence/")
        {
            violations.push(RuleViolation::migration(
                "ratcore",
                source.path,
                "still owns moved simulation or replay source",
            ));
        }
        if source.path.starts_with("crates/rats-sim/src/evidence/") {
            violations.push(RuleViolation::migration(
                "rats-sim",
                source.path,
                "keeps replay source outside the checked replay module",
            ));
        }
        if source.path == "ratcore/src/lib.rs" {
            for line in source.contents.lines() {
                let trimmed = line.trim_start();
                if trimmed.starts_with("pub mod deterministic_simulation")
                    || trimmed.starts_with("pub mod interaction_replay")
                {
                    violations.push(RuleViolation::migration(
                        "ratcore",
                        "ratcore/src/lib.rs",
                        "still re-exports a moved simulation or replay module",
                    ));
                }
            }
        }
    }
    violations.sort();
    violations.dedup();
    violations
}

/// Validates that moved governance modules have not returned to Ratcore.
///
/// Ratcore must not export the moved modules, own their sources, or name the
/// governance crates. The retained fixture schema under `showcase_fixtures`
/// and its `showcase_renderers` vocabulary are not governance modules and
/// stay in Ratcore for `public-library` consumers.
#[must_use]
pub fn governance_violations(sources: &[SourceFile<'_>]) -> Vec<RuleViolation> {
    let mut violations = Vec::new();
    for source in sources {
        for module in FORBIDDEN_RATCORE_GOVERNANCE_MODULES {
            let file = format!("ratcore/src/{module}.rs");
            let directory = format!("ratcore/src/{module}/");
            if source.path == file || source.path.starts_with(&directory) {
                violations.push(RuleViolation::governance(
                    "ratcore",
                    source.path,
                    None,
                    &format!("still owns moved governance module '{module}'"),
                ));
            }
        }
        if source.path.starts_with("ratcore/src/") && source.contents.contains("rats_verify") {
            for (index, line) in source.contents.lines().enumerate() {
                if line.contains("rats_verify") {
                    violations.push(RuleViolation::governance(
                        "ratcore",
                        source.path,
                        Some(index + 1),
                        "names the governance crate and would reverse the dependency direction",
                    ));
                }
            }
        }
        if source.path != "ratcore/src/lib.rs" {
            continue;
        }
        for (index, line) in source.contents.lines().enumerate() {
            let trimmed = line.trim_start();
            if trimmed.starts_with("//") {
                continue;
            }
            for module in FORBIDDEN_RATCORE_GOVERNANCE_MODULES {
                if declares_module(trimmed, module) {
                    violations.push(RuleViolation::governance(
                        "ratcore",
                        "ratcore/src/lib.rs",
                        Some(index + 1),
                        &format!("re-adds moved governance module '{module}'"),
                    ));
                }
            }
        }
    }
    violations.sort();
    violations.dedup();
    violations
}

fn declares_module(line: &str, module: &str) -> bool {
    let mut rest = line;
    while let Some(index) = rest.find("mod ") {
        rest = &rest[index + 4..];
        let name = rest
            .trim_start()
            .trim_start_matches("r#")
            .chars()
            .take_while(|character| character.is_alphanumeric() || *character == '_')
            .collect::<String>();
        if name == module {
            return true;
        }
    }
    false
}

/// One parsed `docs/package-inventory.tsv` row needed by the boundary rule.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InventoryRow {
    /// Package name.
    pub package: String,
    /// Inventory role.
    pub role: String,
    /// Inventory maturity.
    pub maturity: String,
    /// Publication approval.
    pub publication: String,
}

impl InventoryRow {
    /// Creates one inventory row.
    #[must_use]
    pub fn new(
        package: impl Into<String>,
        role: impl Into<String>,
        maturity: impl Into<String>,
        publication: impl Into<String>,
    ) -> Self {
        Self {
            package: package.into(),
            role: role.into(),
            maturity: maturity.into(),
            publication: publication.into(),
        }
    }
}

/// Requires exactly one `rats-sim` inventory row with its checked classification.
#[must_use]
pub fn validate_rats_sim_inventory(rows: &[InventoryRow]) -> Vec<RuleViolation> {
    let matching = rows
        .iter()
        .filter(|row| row.package == "rats-sim")
        .collect::<Vec<_>>();
    if matching.len() != 1 {
        return vec![RuleViolation::migration(
            "rats-sim",
            "docs/package-inventory.tsv",
            "must have exactly one inventory row",
        )];
    }
    let row = matching[0];
    let mut violations = Vec::new();
    if row.role != "public-library" {
        violations.push(RuleViolation::migration(
            "rats-sim",
            "docs/package-inventory.tsv",
            "inventory role must be public-library",
        ));
    }
    if row.maturity != "preview" {
        violations.push(RuleViolation::migration(
            "rats-sim",
            "docs/package-inventory.tsv",
            "inventory maturity must be preview",
        ));
    }
    if row.publication != "not-approved" {
        violations.push(RuleViolation::migration(
            "rats-sim",
            "docs/package-inventory.tsv",
            "inventory publication must be not-approved",
        ));
    }
    violations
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
        FORBIDDEN_RATCORE_GOVERNANCE_MODULES, FacadePackageFacts, InventoryRow, NoStdBlocker,
        PackageFacts, PackageSource, RULE_FACADE_CONTENT, RULE_FACADE_MEMBERSHIP,
        RULE_FACADE_SURFACE, RULE_PUBLIC_LIBRARY_TOOL_DEPENDENCY, RULE_RATCORE_AMBIENT_EFFECT,
        RULE_RATCORE_GOVERNANCE_EVICTION, RULE_RATCORE_PURE_DEPENDENCIES, RULE_RATS_SIM_BOUNDARY,
        RULE_RETIRED_SCRIPT_REFERENCE, RULE_VERIFY_RENDERER_DEPENDENCY,
        RULE_WORKBENCH_MODEL_DEPENDENCY, SourceFile, no_std_readiness, retired_script_violations,
        scan_ambient_sources, scan_facade_source, scan_simulation_sources, simulation_violations,
        validate_dependency_direction, validate_facade_crates, validate_rats_sim_inventory,
        validate_rats_sim_migration,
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
    fn ratatui_in_rats_sim_fails_the_boundary_rule() {
        let packages = vec![PackageFacts::new(
            "rats-sim",
            &["blake3", "ratcore", "ratatui"],
        )];
        let violations =
            validate_dependency_direction(&packages, &roles(&[("rats-sim", "public-library")]));
        assert_names_package_dependency_and_rule(
            &violations,
            "rats-sim",
            "ratatui",
            RULE_RATS_SIM_BOUNDARY,
        );
    }

    #[test]
    fn iced_in_rats_sim_fails_the_boundary_rule() {
        let packages = vec![PackageFacts::new(
            "rats-sim",
            &["blake3", "ratcore", "iced"],
        )];
        let violations = validate_dependency_direction(&packages, &BTreeMap::new());
        assert_names_package_dependency_and_rule(
            &violations,
            "rats-sim",
            "iced",
            RULE_RATS_SIM_BOUNDARY,
        );
    }

    #[test]
    fn rats_sim_allowed_dependencies_are_clean() {
        let packages = vec![PackageFacts::new("rats-sim", &["blake3", "ratcore"])];
        let violations =
            validate_dependency_direction(&packages, &roles(&[("rats-sim", "public-library")]));
        assert!(violations.is_empty(), "{violations:#?}");
    }

    #[test]
    fn renderer_dependencies_in_the_workbench_model_fail_hygiene() {
        for renderer in ["ratatui", "dioxus"] {
            let packages = vec![PackageFacts::new("rats-workbench", &["ratcore", renderer])];
            let violations = validate_dependency_direction(
                &packages,
                &roles(&[("rats-workbench", "application")]),
            );
            assert_names_package_dependency_and_rule(
                &violations,
                "rats-workbench",
                renderer,
                RULE_WORKBENCH_MODEL_DEPENDENCY,
            );
        }
    }

    #[test]
    fn workbench_model_with_only_ratcore_passes_hygiene() {
        let packages = vec![PackageFacts::new("rats-workbench", &["ratcore"])];
        let violations =
            validate_dependency_direction(&packages, &roles(&[("rats-workbench", "application")]));
        assert!(violations.is_empty(), "{violations:#?}");
    }

    #[test]
    fn simulation_source_scan_names_renderer_path_and_line() {
        let source = SourceFile {
            path: "crates/rats-sim/src/harness/mod.rs",
            contents: "fn draw() {\n    let _ = ratatui::Frame::new();\n}\n",
        };
        let findings = scan_simulation_sources(&[source]);
        let violations = simulation_violations(&findings);
        assert_eq!(violations.len(), 1);
        assert_eq!(violations[0].package, "rats-sim");
        assert_eq!(
            violations[0].subject,
            "crates/rats-sim/src/harness/mod.rs:2"
        );
        assert_eq!(violations[0].rule, RULE_RATS_SIM_BOUNDARY);
        assert!(violations[0].message.contains("ratatui"));
        assert!(violations[0].message.contains(RULE_RATS_SIM_BOUNDARY));
    }

    #[test]
    fn clean_simulation_sources_have_no_findings() {
        let source = SourceFile {
            path: "crates/rats-sim/src/harness/mod.rs",
            contents: "fn schedule(seed: u64) -> u64 {\n    seed.wrapping_add(1)\n}\n",
        };
        assert!(scan_simulation_sources(&[source]).is_empty());
    }

    #[test]
    fn moved_simulation_source_under_ratcore_is_rejected() {
        let source = SourceFile {
            path: "ratcore/src/simulation/core.rs",
            contents: "pub fn run() {}\n",
        };
        let violations = validate_rats_sim_migration(&[source]);
        assert!(violations.iter().any(|violation| {
            violation.package == "ratcore"
                && violation.subject == "ratcore/src/simulation/core.rs"
                && violation.rule == RULE_RATS_SIM_BOUNDARY
        }));
    }

    #[test]
    fn ratcore_reexporting_a_moved_module_is_rejected() {
        let source = SourceFile {
            path: "ratcore/src/lib.rs",
            contents: "pub mod deterministic_simulation {\n}\npub mod interaction_replay;\n",
        };
        let violations = validate_rats_sim_migration(&[source]);
        assert!(violations.iter().any(|violation| {
            violation.package == "ratcore"
                && violation.subject == "ratcore/src/lib.rs"
                && violation.message.contains("re-exports")
        }));
    }

    #[test]
    fn readded_host_portability_module_is_rejected() {
        let source = SourceFile {
            path: "ratcore/src/lib.rs",
            contents: "//! kernel\npub mod host_portability;\n",
        };
        let violations = super::governance_violations(&[source]);
        let violation = violations
            .iter()
            .find(|violation| violation.subject == "ratcore/src/lib.rs:2")
            .unwrap_or_else(|| panic!("missing governance violation: {violations:#?}"));
        assert_eq!(violation.package, "ratcore");
        assert_eq!(violation.rule, RULE_RATCORE_GOVERNANCE_EVICTION);
        assert!(violation.message.contains("host_portability"));
        assert!(violation.message.contains(RULE_RATCORE_GOVERNANCE_EVICTION));
    }

    #[test]
    fn every_forbidden_governance_module_is_rejected_when_readded() {
        for module in FORBIDDEN_RATCORE_GOVERNANCE_MODULES {
            let contents = format!("//! kernel\npub mod {module};\n");
            let source = SourceFile {
                path: "ratcore/src/lib.rs",
                contents: &contents,
            };
            let violations = super::governance_violations(&[source]);
            let violation = violations
                .iter()
                .find(|violation| violation.subject == "ratcore/src/lib.rs:2")
                .unwrap_or_else(|| {
                    panic!("missing governance violation for {module}: {violations:#?}")
                });
            assert_eq!(violation.package, "ratcore");
            assert_eq!(violation.rule, RULE_RATCORE_GOVERNANCE_EVICTION);
            assert!(violation.message.contains(module));
            assert!(violation.message.contains(RULE_RATCORE_GOVERNANCE_EVICTION));
        }
    }

    #[test]
    fn checked_in_ratcore_lib_declares_no_forbidden_governance_module() {
        let source = SourceFile {
            path: "ratcore/src/lib.rs",
            contents: include_str!("../../../ratcore/src/lib.rs"),
        };
        let violations = super::governance_violations(&[source]);
        assert!(
            violations.is_empty(),
            "the checked-in kernel must pass the governance rail: {violations:#?}"
        );
    }

    #[test]
    fn ratcore_public_api_baseline_names_no_evicted_governance_module() {
        let path =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../ratcore/public-api.tsv");
        let baseline =
            std::fs::read_to_string(&path).expect("ratcore public API baseline is readable");
        for module in FORBIDDEN_RATCORE_GOVERNANCE_MODULES {
            let prefix = format!("{module}\t");
            assert!(
                !baseline.lines().any(|line| line.starts_with(&prefix)),
                "public API baseline still names evicted module {module}"
            );
        }
        for module in ["showcase_fixtures", "showcase_renderers", "arlan_vault"] {
            let prefix = format!("{module}\t");
            assert!(
                baseline.lines().any(|line| line.starts_with(&prefix)),
                "public API baseline lost retained runtime contract {module}"
            );
        }
    }

    #[test]
    fn moved_governance_tests_keep_their_pre_move_names() {
        let moved_sources = [
            include_str!("host_portability/tests.rs"),
            include_str!("renderer/cap/tests.rs"),
            include_str!("renderer/tests.rs"),
            include_str!("manual/tests.rs"),
            include_str!("showcase_fixtures/tests.rs"),
            include_str!("showcase_fixtures/cases/tests.rs"),
        ];
        let moved_names = [
            "built_in_taxonomy_inventory_roles_and_capabilities_are_valid",
            "full_mouse_matrix_accepts_complete_and_partial_rows_with_evidence",
            "malformed_rows_fail_with_deterministic_diagnostics",
            "manifest_validates_with_matching_artifact_hash",
            "valid_shared_fixture_reports_shared_coverage",
            "valid_rows_name_visible_states",
        ];
        for name in moved_names {
            assert!(
                moved_sources
                    .iter()
                    .any(|source| source.contains(&format!("fn {name}("))),
                "moved governance test lost its name: {name}"
            );
        }
    }

    #[test]
    fn moved_governance_source_under_ratcore_is_rejected() {
        let sources = [
            SourceFile {
                path: "ratcore/src/renderer_parity.rs",
                contents: "pub fn validate() {}\n",
            },
            SourceFile {
                path: "ratcore/src/snapshot_docs/manifest.rs",
                contents: "pub struct Manifest;\n",
            },
        ];
        let violations = super::governance_violations(&sources);
        assert_eq!(violations.len(), 2, "{violations:#?}");
        for violation in &violations {
            assert_eq!(violation.rule, RULE_RATCORE_GOVERNANCE_EVICTION);
            assert!(
                violation
                    .message
                    .contains("still owns moved governance module")
            );
        }
    }

    #[test]
    fn ratcore_naming_the_governance_crate_is_rejected() {
        let source = SourceFile {
            path: "ratcore/src/catalog/core.rs",
            contents: "use rats_verify::host_portability;\n",
        };
        let violations = super::governance_violations(&[source]);
        assert_eq!(violations.len(), 1, "{violations:#?}");
        assert_eq!(violations[0].subject, "ratcore/src/catalog/core.rs:1");
        assert!(
            violations[0]
                .message
                .contains("reverse the dependency direction")
        );
    }

    #[test]
    fn retained_fixture_schema_and_vocabulary_pass_the_governance_scan() {
        let source = SourceFile {
            path: "ratcore/src/lib.rs",
            contents: "pub mod showcase_renderers;\npub mod showcase_fixtures {\n    pub use crate::catalog_core::*;\n}\npub mod arlan_vault {\n    pub use crate::vault_core::*;\n}\n",
        };
        assert!(super::governance_violations(&[source]).is_empty());
    }

    #[test]
    fn rats_sim_inventory_requires_preview_not_approved() {
        let rows = vec![
            InventoryRow::new("ratcore", "public-library", "preview", "approved"),
            InventoryRow::new("rats-sim", "public-library", "preview", "approved"),
        ];
        let violations = validate_rats_sim_inventory(&rows);
        assert_eq!(violations.len(), 1);
        assert!(violations[0].message.contains("not-approved"));
        let checked = [
            InventoryRow::new("ratcore", "public-library", "preview", "approved"),
            InventoryRow::new("rats-sim", "public-library", "preview", "not-approved"),
        ];
        assert!(validate_rats_sim_inventory(&checked).is_empty());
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

    #[test]
    fn retired_script_reference_is_reported_except_for_registry_and_parity_record() {
        let findings = retired_script_violations(&[SourceFile {
            path: "docs/application-runtime.md",
            contents: "run tools/check-downstream-authority.sh\n",
        }]);
        assert_eq!(findings.len(), 1, "{findings:#?}");
        assert_eq!(findings[0].rule, RULE_RETIRED_SCRIPT_REFERENCE);
        assert!(
            findings[0]
                .message
                .contains("tools/check-downstream-authority.sh")
        );

        let exempt = retired_script_violations(&[SourceFile {
            path: "crates/rats-verify/src/hygiene.rs",
            contents: "\"tools/check-downstream-authority.sh\"\n",
        }]);
        assert!(exempt.is_empty(), "{exempt:#?}");
    }
}
