//! Typed application-runtime and command-model dependency boundaries.
//!
//! These rules replace the retired application-runtime and command-model shell
//! rails. The rules are pure: callers supply Cargo package facts and source
//! text.

/// One package and its direct dependency names.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RuntimePackage {
    /// Cargo package name.
    pub name: String,
    /// Direct dependency names.
    pub dependencies: Vec<String>,
}

impl RuntimePackage {
    /// Builds one package fact row.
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

    fn depends_on(&self, dependency: &str) -> bool {
        self.dependencies
            .iter()
            .any(|candidate| candidate == dependency)
    }

}

/// One repository-relative source file used by a boundary scan.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceText {
    /// Repository-relative path with forward slashes.
    pub path: String,
    /// Full file text.
    pub contents: String,
}

/// One forbidden token or renderer write found in source.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct BoundaryFinding {
    /// Repository-relative path.
    pub path: String,
    /// One-based line number.
    pub line: usize,
    /// Matched text or a stable label.
    pub detail: String,
}

impl BoundaryFinding {
    fn new(path: &str, line: usize, detail: impl Into<String>) -> Self {
        Self {
            path: path.to_string(),
            line,
            detail: detail.into(),
        }
    }
}

/// Validates the application-runtime workspace metadata boundary.
#[must_use]
pub fn validate_application_runtime_metadata(packages: &[RuntimePackage]) -> Vec<String> {
    let mut violations = Vec::new();
    let find = |name: &str| packages.iter().find(|package| package.name == name);
    let workspace_has = |name: &str| find(name).is_some();

    if workspace_has("ratatui-elm") || workspace_has("iced") {
        violations.push("the workspace must not contain a member named ratatui-elm or iced".into());
    }
    for package in packages {
        if package.name.starts_with("iced-") {
            continue;
        }
        for forbidden in ["ratatui-elm", "iced"] {
            if package.depends_on(forbidden) {
                violations.push(format!(
                    "package '{}' must not depend on '{}' outside the Iced packages",
                    package.name, forbidden
                ));
            }
        }
    }
    for required in ["iced-showcase", "iced-widgets"] {
        match find(required) {
            Some(package) if package.depends_on("iced") => {}
            Some(_) => violations.push(format!(
                "package '{required}' must declare a direct 'iced' dependency"
            )),
            None => violations.push(format!("missing required workspace package '{required}'")),
        }
    }
    if let Some(ratcore) = find("ratcore") {
        for dependency in &ratcore.dependencies {
            if matches!(
                dependency.as_str(),
                "crossterm" | "ratatui" | "dioxus"
            ) || dependency.starts_with("met-")
                || dependency.starts_with("rat-showcase")
            {
                violations.push(format!(
                    "ratcore must not depend on renderer or application package '{dependency}'"
                ));
            }
        }
    }
    if let Some(showcase) = find("rat-showcase") {
        for dependency in &showcase.dependencies {
            if matches!(
                dependency.as_str(),
                "ratatui-elm" | "iced" | "tokio" | "futures" | "async-channel"
            ) {
                violations.push(format!(
                    "rat-showcase must not depend on executor or renderer package '{dependency}'"
                ));
            }
        }
    }
    for package in packages {
        if package.name.starts_with("met-") && package.depends_on("rat-showcase") {
            violations.push(format!(
                "package '{}' must not depend on rat-showcase",
                package.name
            ));
        }
    }
    violations
}

/// Validates the command-model workspace metadata boundary.
#[must_use]
pub fn validate_command_model_metadata(packages: &[RuntimePackage]) -> Vec<String> {
    let mut violations = Vec::new();
    let find = |name: &str| packages.iter().find(|package| package.name == name);
    if find("dioxus-tea").is_some() {
        violations.push("the workspace must not contain dioxus-tea".into());
    }
    for package in packages {
        if package.depends_on("dioxus-tea") {
            violations.push(format!(
                "package '{}' must not depend on dioxus-tea",
                package.name
            ));
        }
    }
    if let Some(ratcore) = find("ratcore") {
        for dependency in &ratcore.dependencies {
            if matches!(
                dependency.as_str(),
                "dioxus" | "dioxus-core" | "dioxus-signals"
            ) || dependency.starts_with("met-")
            {
                violations.push(format!(
                    "ratcore must not depend on browser or Meteorite package '{dependency}'"
                ));
            }
        }
    }
    if let Some(hooks) = find("met-hooks") {
        for dependency in &hooks.dependencies {
            if matches!(dependency.as_str(), "dioxus-tea" | "futures-util") {
                violations.push(format!(
                    "met-hooks must not depend on coroutine package '{dependency}'"
                ));
            }
        }
    }
    violations
}

/// Scans typed application update files for renderer, executor, or ambient effects.
#[must_use]
pub fn scan_application_update_sources(sources: &[SourceText]) -> Vec<BoundaryFinding> {
    const TOKENS: &[&str] = &[
        "crossterm",
        "ratatui",
        "dioxus",
        "Instant::now",
        "event::poll",
        "event::read",
        "std::fs",
        "std::process",
        "std::thread",
    ];
    token_findings(sources, TOKENS)
}

/// Scans application-runtime sources for Iced or ratatui-elm coupling.
#[must_use]
pub fn scan_renderer_coupling(sources: &[SourceText]) -> Vec<BoundaryFinding> {
    token_findings(
        sources,
        &["ratatui_elm", "ratatui-elm", "iced::", "use iced"],
    )
}

/// Scans command-model sources for coroutine, channel, future, or task infrastructure.
#[must_use]
pub fn scan_command_model_binding(sources: &[SourceText]) -> Vec<BoundaryFinding> {
    token_findings(
        sources,
        &[
            "use_coroutine",
            "UnboundedSender",
            "UnboundedReceiver",
            "futures_util",
            "spawn(",
        ],
    )
}

/// Scans the Ratcore command palette for renderer or Meteorite coupling.
#[must_use]
pub fn scan_command_palette_core(sources: &[SourceText]) -> Vec<BoundaryFinding> {
    token_findings(
        sources,
        &["dioxus", "met_hooks", "met-hooks", "meteorite"],
    )
}

fn token_findings(sources: &[SourceText], tokens: &[&str]) -> Vec<BoundaryFinding> {
    let mut findings = Vec::new();
    for source in sources {
        for (index, line) in source.contents.lines().enumerate() {
            if let Some(token) = tokens.iter().find(|token| line.contains(**token)) {
                findings.push(BoundaryFinding::new(&source.path, index + 1, *token));
            }
        }
    }
    findings
}

/// Finds view renderers that take a mutable receiver.
#[must_use]
pub fn mutable_view_receivers(sources: &[SourceText]) -> Vec<BoundaryFinding> {
    let mut findings = Vec::new();
    for source in sources {
        for (index, line) in source.contents.lines().enumerate() {
            let Some(rest) = view_function_signature(line) else {
                continue;
            };
            let signature = rest.trim_start();
            if signature.contains("&mut self")
                && ["Frame", "Buffer", "Rect"]
                    .iter()
                    .any(|marker| signature.contains(marker))
            {
                findings.push(BoundaryFinding::new(
                    &source.path,
                    index + 1,
                    "fn render|draw|view takes &mut self",
                ));
            }
        }
    }
    findings
}

/// Finds field assignments and interior-mutability calls inside view bodies.
///
/// A view pass may read state but must report renderer facts from the host
/// instead of writing state.
#[must_use]
pub fn render_body_writes(sources: &[SourceText]) -> Vec<BoundaryFinding> {
    let mut findings = Vec::new();
    for source in sources {
        let mut in_function = false;
        let mut started = false;
        let mut is_view = false;
        let mut depth = 0_i64;
        for (index, line) in source.contents.lines().enumerate() {
            if view_function_signature(line).is_some() {
                in_function = true;
                started = false;
                is_view = false;
                depth = 0;
            }
            if !in_function {
                continue;
            }
            if !started
                && ["Frame", "Buffer", "Rect"]
                    .iter()
                    .any(|marker| line.contains(marker))
            {
                is_view = true;
            }
            let opened = line.matches('{').count();
            let closed = line.matches('}').count();
            depth += opened as i64 - closed as i64;
            if opened > 0 {
                started = true;
            }
            let trimmed = line.trim_start();
            if started && is_view && !trimmed.starts_with("//") && write_in_view(line) {
                findings.push(BoundaryFinding::new(
                    &source.path,
                    index + 1,
                    "view renderer writes state",
                ));
            }
            if started && depth <= 0 {
                in_function = false;
            }
        }
    }
    findings
}

fn view_function_signature(line: &str) -> Option<&str> {
    let rest = line.trim_start();
    let rest = rest.strip_prefix("pub").unwrap_or(rest).trim_start();
    let rest = if rest.starts_with('(') {
        let close = rest.find(')')?;
        rest[close + 1..].trim_start()
    } else {
        rest
    };
    let rest = rest.strip_prefix("fn")?;
    let rest = rest.trim_start();
    let name_end = rest
        .find(|character: char| !(character.is_ascii_alphanumeric() || character == '_'))
        .unwrap_or(rest.len());
    let name = &rest[..name_end];
    if !matches!(name, "render" | "draw" | "view") {
        return None;
    }
    let after = rest[name_end..].trim_start();
    after.starts_with('(').then_some(after)
}

fn write_in_view(line: &str) -> bool {
    if [".set(", ".write(", ".borrow_mut(", ".resize("]
        .iter()
        .any(|operation| line.contains(operation))
    {
        return true;
    }
    for receiver in ["state.", "self."] {
        let mut offset = 0;
        while let Some(found) = line[offset..].find(receiver) {
            let start = offset + found + receiver.len();
            let rest = &line[start..];
            let ident_end = rest
                .find(|character: char| {
                    !(character.is_ascii_alphanumeric()
                        || character == '_'
                        || character == '.')
                })
                .unwrap_or(rest.len());
            let rest = rest[ident_end..].trim_start();
            for operator in ["+=", "-=", "*="] {
                if rest.starts_with(operator) {
                    return true;
                }
            }
            if let Some(after) = rest.strip_prefix('=') {
                if !after.starts_with('=') {
                    return true;
                }
            }
            offset = start;
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::{
        RuntimePackage, SourceText, mutable_view_receivers, render_body_writes,
        scan_application_update_sources, validate_application_runtime_metadata,
        validate_command_model_metadata,
    };

    fn package(name: &str, dependencies: &[&str]) -> RuntimePackage {
        RuntimePackage::new(name, dependencies)
    }

    fn source(path: &str, contents: &str) -> SourceText {
        SourceText {
            path: path.into(),
            contents: contents.into(),
        }
    }

    #[test]
    fn application_runtime_metadata_accepts_the_checked_graph() {
        let packages = vec![
            package("ratcore", &["blake3"]),
            package("rat-showcase", &["ratcore", "rat-widgets"]),
            package("iced-widgets", &["iced", "ratcore"]),
            package("iced-showcase", &["iced", "iced-widgets"]),
            package("met-widgets", &["ratcore"]),
        ];
        assert_eq!(
            validate_application_runtime_metadata(&packages),
            Vec::<String>::new()
        );
    }

    #[test]
    fn application_runtime_metadata_rejects_renderer_and_executor_edges() {
        let packages = vec![
            package("ratcore", &["ratatui"]),
            package("rat-showcase", &["tokio"]),
            package("met-widgets", &["rat-showcase"]),
            package("iced-widgets", &["ratcore"]),
            package("iced-showcase", &["iced"]),
        ];
        let violations = validate_application_runtime_metadata(&packages);
        assert!(
            violations.iter().any(|violation| violation.contains("ratcore")),
            "{violations:?}"
        );
        assert!(
            violations
                .iter()
                .any(|violation| violation.contains("rat-showcase") && violation.contains("tokio")),
            "{violations:?}"
        );
        assert!(
            violations
                .iter()
                .any(|violation| violation.contains("met-widgets")),
            "{violations:?}"
        );
    }

    #[test]
    fn command_model_metadata_rejects_coroutine_and_renderer_edges() {
        let packages = vec![
            package("ratcore", &["dioxus"]),
            package("met-hooks", &["futures-util"]),
            package("met-widgets", &["dioxus-tea"]),
        ];
        let violations = validate_command_model_metadata(&packages);
        assert_eq!(violations.len(), 3, "{violations:?}");
    }

    #[test]
    fn update_source_scan_names_the_ambient_effect() {
        let findings = scan_application_update_sources(&[source(
            "subwayrat/crates/rat-showcase/src/application.rs",
            "use std::time::Instant;\nlet now = Instant::now();\n",
        )]);
        assert_eq!(findings.len(), 1, "{findings:?}");
        assert!(findings.iter().any(|finding| finding.detail == "Instant::now"));
    }

    #[test]
    fn mutable_view_receiver_is_rejected() {
        let findings = mutable_view_receivers(&[source(
            "subwayrat/crates/rat-widgets/src/lib.rs",
            "impl App {\n    pub fn render(&mut self, frame: &mut Frame) {}\n}\n",
        )]);
        assert_eq!(findings.len(), 1, "{findings:?}");
        let immutable = mutable_view_receivers(&[source(
            "subwayrat/crates/rat-widgets/src/lib.rs",
            "impl App {\n    pub fn render(&self, frame: &mut Frame) {}\n}\n",
        )]);
        assert!(immutable.is_empty(), "{immutable:?}");
    }

    #[test]
    fn view_body_state_write_is_rejected() {
        let findings = render_body_writes(&[source(
            "subwayrat/crates/rat-widgets/src/lib.rs",
            "impl App {\n    pub fn render(&self, frame: &mut Frame) {\n        self.count += 1;\n    }\n}\n",
        )]);
        assert_eq!(findings.len(), 1, "{findings:?}");
        let immutable = render_body_writes(&[source(
            "subwayrat/crates/rat-widgets/src/lib.rs",
            "impl App {\n    pub fn render(&self, frame: &mut Frame) {\n        let count = self.count;\n    }\n}\n",
        )]);
        assert!(immutable.is_empty(), "{immutable:?}");
    }
}
