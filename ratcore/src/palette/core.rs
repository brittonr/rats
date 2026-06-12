//! Shared Rats theme token validation and renderer projections.
//!
//! Theme source is authored in Nickel and checked in under
//! `themes/rats-theme-tokens.ncl`. Runtime code consumes checked-in generated
//! Rust/CSS projections and can use this module to validate semantic token
//! completeness, color syntax, variant uniqueness, renderer mappings, and
//! generated artifact freshness.

const REQUIRED_ROLES: &[&str] = &[
    "primary",
    "secondary",
    "background",
    "surface",
    "text",
    "text-muted",
    "success",
    "warning",
    "error",
];
const HEX_COLOR_LENGTH: usize = 7;
const HEX_PREFIX: char = '#';
const CSS_VAR_PREFIX: &str = "--rats-";
const SUPPORTED_THEME_GENERATOR: &str = "rats-theme-token-generator-v1";
const RENDERER_METEORITE_CSS: &str = "meteorite-css";
const RENDERER_RATATUI_RUST: &str = "ratatui-rust";
const THEME_ARTIFACT_ROOT: &str = "theme-artifacts";
const RENDERER_ARTIFACTS_PER_PRESET: usize = 2;
const PREVIEW_STATES: &[&str] = &[
    "semantic-colors",
    "emphasis",
    "variants",
    "disabled",
    "focused",
    "danger-warning-success",
];

/// Stable theme validation issue code.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum ThemeIssueCode {
    /// A required semantic token is missing.
    MissingToken,
    /// A color is not valid `#rrggbb` syntax.
    InvalidColor,
    /// A variant alias is duplicated.
    DuplicateVariant,
    /// Renderer mapping metadata is unsupported.
    UnsupportedRendererMapping,
    /// Generated artifacts do not match projected output.
    StaleGeneratedOutput,
    /// Generated artifact is missing.
    MissingGeneratedArtifact,
    /// Generator metadata is unsupported.
    UnsupportedGenerator,
}

/// Deterministic theme validation issue.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ThemeIssue {
    /// Stable issue code.
    pub code: ThemeIssueCode,
    /// Theme name or field associated with the issue.
    pub subject: String,
    /// Human-readable diagnostic.
    pub message: String,
}

impl ThemeIssue {
    fn new(code: ThemeIssueCode, subject: impl Into<String>, message: impl Into<String>) -> Self {
        Self {
            code,
            subject: subject.into(),
            message: message.into(),
        }
    }
}

/// Theme validation report.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ThemeValidationReport {
    /// Deterministic validation issues.
    pub issues: Vec<ThemeIssue>,
}

impl ThemeValidationReport {
    /// Returns true when the theme set validates.
    #[must_use]
    pub fn is_valid(&self) -> bool {
        self.issues.is_empty()
    }
}

/// Typed theme token source snapshot supplied by the imperative shell.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ThemeTokenSource {
    /// Source path or stable identity.
    pub path: String,
    /// Canonical source bytes.
    pub bytes: Vec<u8>,
    /// Generator identity expected to produce artifacts.
    pub generator: String,
}

impl ThemeTokenSource {
    /// Creates a theme token source snapshot.
    #[must_use]
    pub fn new(
        path: impl Into<String>,
        bytes: impl Into<Vec<u8>>,
        generator: impl Into<String>,
    ) -> Self {
        Self {
            path: path.into(),
            bytes: bytes.into(),
            generator: generator.into(),
        }
    }
}

/// Checked-in generated theme artifact supplied for freshness validation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ThemeGeneratedArtifact {
    /// Artifact path or stable identity.
    pub path: String,
    /// Renderer artifact label.
    pub renderer: String,
    /// Generator identity recorded in the artifact metadata.
    pub generator: String,
    /// BLAKE3 identity of the source bytes used to generate the artifact.
    pub source_blake3: String,
    /// Artifact content bytes.
    pub content: Vec<u8>,
}

impl ThemeGeneratedArtifact {
    /// Creates a generated theme artifact.
    #[must_use]
    pub fn new(
        path: impl Into<String>,
        renderer: impl Into<String>,
        generator: impl Into<String>,
        source_blake3: impl Into<String>,
        content: impl Into<Vec<u8>>,
    ) -> Self {
        Self {
            path: path.into(),
            renderer: renderer.into(),
            generator: generator.into(),
            source_blake3: source_blake3.into(),
            content: content.into(),
        }
    }
}

/// Theme preview matrix row for one renderer and preset.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ThemePreviewRow {
    /// Theme preset name.
    pub theme_name: String,
    /// Renderer label.
    pub renderer: String,
    /// Preview state groups rendered by the showcase.
    pub states: Vec<String>,
    /// Semantic roles required by the preview.
    pub roles: Vec<String>,
}

impl ThemePreviewRow {
    /// Creates a theme preview row.
    #[must_use]
    pub fn new(
        theme_name: impl Into<String>,
        renderer: impl Into<String>,
        states: Vec<String>,
        roles: Vec<String>,
    ) -> Self {
        Self {
            theme_name: theme_name.into(),
            renderer: renderer.into(),
            states,
            roles,
        }
    }
}

/// Validates the checked-in generated theme presets.
#[must_use]
pub fn validate_generated_themes() -> ThemeValidationReport {
    validate_theme_presets(crate::generated_theme_tokens::GENERATED_THEME_PRESETS)
}

/// Validates generated theme presets.
#[must_use]
pub fn validate_theme_presets(
    presets: &[crate::generated_theme_tokens::GeneratedThemePreset],
) -> ThemeValidationReport {
    let mut issues = Vec::with_capacity(presets.len());
    let mut variants = std::collections::BTreeSet::new();
    for preset in presets {
        if !variants.insert(preset.variant) {
            issues.push(ThemeIssue::new(
                ThemeIssueCode::DuplicateVariant,
                preset.variant,
                "theme variant aliases must be unique",
            ));
        }
        issues.extend(token_issues(preset));
        issues.extend(css_freshness_issues(preset));
    }
    ThemeValidationReport { issues }
}

/// Exports a CSS custom property block for a generated theme preset.
#[must_use]
pub fn export_css(preset: &crate::generated_theme_tokens::GeneratedThemePreset) -> String {
    let mut css = format!(":root[data-rats-theme=\"{}\"] {{\n", preset.name);
    for color in preset.colors {
        css.push_str("  ");
        css.push_str(CSS_VAR_PREFIX);
        css.push_str(color.role);
        css.push_str(": ");
        css.push_str(color.hex);
        css.push_str(";\n");
    }
    css.push_str("}\n");
    css
}

/// Exports renderer-neutral role names preserved across ratatui and Meteorite.
#[must_use]
pub fn semantic_role_names(
    preset: &crate::generated_theme_tokens::GeneratedThemePreset,
) -> Vec<&'static str> {
    preset.colors.iter().map(|color| color.role).collect()
}

/// Computes the BLAKE3 identity for canonical theme source bytes.
#[must_use]
pub fn theme_source_blake3(source_bytes: &[u8]) -> String {
    crate::interaction_replay::blake3_hex(source_bytes)
}

/// Exports a deterministic ratatui-oriented token listing.
#[must_use]
pub fn export_ratatui_tokens(
    preset: &crate::generated_theme_tokens::GeneratedThemePreset,
) -> String {
    let mut output = format!("theme={}\n", preset.name);
    for color in preset.colors {
        output.push_str(color.role);
        output.push('=');
        output.push_str(color.hex);
        output.push('\n');
    }
    output
}

/// Returns expected generated artifacts for a theme source and preset set.
#[must_use]
pub fn expected_theme_artifacts(
    source: &ThemeTokenSource,
    presets: &[crate::generated_theme_tokens::GeneratedThemePreset],
) -> Vec<ThemeGeneratedArtifact> {
    let source_hash = theme_source_blake3(&source.bytes);
    let artifact_count = presets.len().saturating_mul(RENDERER_ARTIFACTS_PER_PRESET);
    let mut artifacts = Vec::with_capacity(artifact_count);
    for preset in presets {
        artifacts.push(ThemeGeneratedArtifact::new(
            theme_artifact_path(preset.name, RENDERER_METEORITE_CSS),
            RENDERER_METEORITE_CSS,
            SUPPORTED_THEME_GENERATOR,
            source_hash.clone(),
            export_css(preset).into_bytes(),
        ));
        artifacts.push(ThemeGeneratedArtifact::new(
            theme_artifact_path(preset.name, RENDERER_RATATUI_RUST),
            RENDERER_RATATUI_RUST,
            SUPPORTED_THEME_GENERATOR,
            source_hash.clone(),
            export_ratatui_tokens(preset).into_bytes(),
        ));
    }
    artifacts
}

/// Validates generated artifact freshness against typed source and presets.
#[must_use]
pub fn validate_theme_artifact_freshness(
    source: &ThemeTokenSource,
    artifacts: &[ThemeGeneratedArtifact],
    presets: &[crate::generated_theme_tokens::GeneratedThemePreset],
) -> ThemeValidationReport {
    let mut issues = validate_theme_presets(presets).issues;
    if source.generator != SUPPORTED_THEME_GENERATOR {
        issues.push(ThemeIssue::new(
            ThemeIssueCode::UnsupportedGenerator,
            source.path.clone(),
            format!("unsupported theme generator `{}`", source.generator),
        ));
    }
    let expected = expected_theme_artifacts(source, presets);
    let artifact_map = artifacts
        .iter()
        .map(|artifact| {
            (
                (artifact.path.as_str(), artifact.renderer.as_str()),
                artifact,
            )
        })
        .collect::<std::collections::BTreeMap<_, _>>();
    for artifact in artifacts {
        issues.extend(single_artifact_metadata_issues(source, artifact));
    }
    for expected_artifact in &expected {
        match artifact_map.get(&(
            expected_artifact.path.as_str(),
            expected_artifact.renderer.as_str(),
        )) {
            Some(actual) => {
                if actual.content != expected_artifact.content {
                    issues.push(ThemeIssue::new(
                        ThemeIssueCode::StaleGeneratedOutput,
                        actual.path.clone(),
                        "generated theme artifact content is stale",
                    ));
                }
            }
            None => issues.push(ThemeIssue::new(
                ThemeIssueCode::MissingGeneratedArtifact,
                expected_artifact.path.clone(),
                "expected generated theme artifact is missing",
            )),
        }
    }
    ThemeValidationReport { issues }
}

/// Builds fixture-backed theme preview rows for each built-in renderer.
#[must_use]
pub fn theme_preview_matrix(
    presets: &[crate::generated_theme_tokens::GeneratedThemePreset],
) -> Vec<ThemePreviewRow> {
    let renderers = [RENDERER_RATATUI_RUST, RENDERER_METEORITE_CSS];
    presets
        .iter()
        .flat_map(|preset| {
            renderers.into_iter().map(move |renderer| {
                ThemePreviewRow::new(
                    preset.name,
                    renderer,
                    PREVIEW_STATES
                        .iter()
                        .map(|state| (*state).to_string())
                        .collect(),
                    REQUIRED_ROLES
                        .iter()
                        .map(|role| (*role).to_string())
                        .collect(),
                )
            })
        })
        .collect()
}

/// Validates theme preview rows against presets and renderer mappings.
#[must_use]
pub fn validate_theme_preview_matrix(
    rows: &[ThemePreviewRow],
    presets: &[crate::generated_theme_tokens::GeneratedThemePreset],
) -> ThemeValidationReport {
    let preset_map = presets
        .iter()
        .map(|preset| (preset.name, preset))
        .collect::<std::collections::BTreeMap<_, _>>();
    let mut issues = Vec::with_capacity(rows.len());
    for row in rows {
        if !supported_artifact_renderer(&row.renderer) {
            issues.push(ThemeIssue::new(
                ThemeIssueCode::UnsupportedRendererMapping,
                row.renderer.clone(),
                "theme preview renderer mapping is unsupported",
            ));
        }
        match preset_map.get(row.theme_name.as_str()) {
            Some(preset) => issues.extend(preview_role_issues(row, preset)),
            None => issues.push(ThemeIssue::new(
                ThemeIssueCode::MissingToken,
                row.theme_name.clone(),
                "theme preview references an unknown preset",
            )),
        }
    }
    ThemeValidationReport { issues }
}

fn single_artifact_metadata_issues(
    source: &ThemeTokenSource,
    artifact: &ThemeGeneratedArtifact,
) -> Vec<ThemeIssue> {
    let mut issues = Vec::new();
    if !supported_artifact_renderer(&artifact.renderer) {
        issues.push(ThemeIssue::new(
            ThemeIssueCode::UnsupportedRendererMapping,
            artifact.renderer.clone(),
            "generated theme artifact renderer is unsupported",
        ));
    }
    if artifact.generator != SUPPORTED_THEME_GENERATOR {
        issues.push(ThemeIssue::new(
            ThemeIssueCode::UnsupportedGenerator,
            artifact.path.clone(),
            format!("unsupported artifact generator `{}`", artifact.generator),
        ));
    }
    let source_hash = theme_source_blake3(&source.bytes);
    if artifact.source_blake3 != source_hash {
        issues.push(ThemeIssue::new(
            ThemeIssueCode::StaleGeneratedOutput,
            artifact.path.clone(),
            "generated theme artifact source identity is stale",
        ));
    }
    issues
}

fn preview_role_issues(
    row: &ThemePreviewRow,
    preset: &crate::generated_theme_tokens::GeneratedThemePreset,
) -> Vec<ThemeIssue> {
    let roles = preset
        .colors
        .iter()
        .map(|color| color.role)
        .collect::<std::collections::BTreeSet<_>>();
    row.roles
        .iter()
        .filter(|role| !roles.contains(role.as_str()))
        .map(|role| {
            ThemeIssue::new(
                ThemeIssueCode::MissingToken,
                role.clone(),
                format!("theme preview role `{role}` is missing from preset"),
            )
        })
        .collect()
}

fn theme_artifact_path(theme_name: &str, renderer: &str) -> String {
    format!("{THEME_ARTIFACT_ROOT}/{theme_name}/{renderer}.generated")
}

fn supported_artifact_renderer(renderer: &str) -> bool {
    matches!(renderer, RENDERER_METEORITE_CSS | RENDERER_RATATUI_RUST)
}

fn token_issues(preset: &crate::generated_theme_tokens::GeneratedThemePreset) -> Vec<ThemeIssue> {
    let roles = preset
        .colors
        .iter()
        .map(|color| color.role)
        .collect::<std::collections::BTreeSet<_>>();
    let issue_bound = REQUIRED_ROLES
        .len()
        .saturating_add(preset.colors.len())
        .saturating_add(1);
    let mut issues = Vec::with_capacity(issue_bound);
    debug_assert!(roles.len() <= preset.colors.len());
    debug_assert!(issues.capacity() >= issue_bound);
    for required in REQUIRED_ROLES {
        if !roles.contains(required) {
            issues.push(ThemeIssue::new(
                ThemeIssueCode::MissingToken,
                preset.name,
                format!("missing semantic role `{required}`"),
            ));
        }
    }
    for color in preset.colors {
        if !is_hex_color(color.hex) {
            issues.push(ThemeIssue::new(
                ThemeIssueCode::InvalidColor,
                color.role,
                format!("invalid color `{}`", color.hex),
            ));
        }
    }
    if preset.colors.is_empty() {
        issues.push(ThemeIssue::new(
            ThemeIssueCode::UnsupportedRendererMapping,
            preset.name,
            "theme must project at least one renderer color token",
        ));
    }
    issues
}

fn css_freshness_issues(
    preset: &crate::generated_theme_tokens::GeneratedThemePreset,
) -> Vec<ThemeIssue> {
    let expected = export_css(preset);
    if expected == preset.css {
        Vec::new()
    } else {
        vec![ThemeIssue::new(
            ThemeIssueCode::StaleGeneratedOutput,
            preset.name,
            "generated CSS projection is stale",
        )]
    }
}

fn is_hex_color(value: &str) -> bool {
    value.len() == HEX_COLOR_LENGTH
        && value.starts_with(HEX_PREFIX)
        && value[1..].bytes().all(|byte| byte.is_ascii_hexdigit())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generated_presets_validate() {
        let outcome = validate_generated_themes();

        assert!(outcome.is_valid());
        assert!(
            semantic_role_names(&crate::generated_theme_tokens::GENERATED_THEME_PRESETS[0])
                .contains(&"primary")
        );
    }

    #[test]
    fn css_export_preserves_semantic_roles() {
        let css = export_css(&crate::generated_theme_tokens::GENERATED_THEME_PRESETS[0]);

        assert!(css.contains("--rats-primary"));
        assert!(css.contains("--rats-warning"));
    }

    #[test]
    fn invalid_theme_reports_missing_bad_color_duplicate_and_stale() {
        let bad_colors = &[crate::generated_theme_tokens::GeneratedColorToken {
            role: "primary",
            hex: "blue",
        }];
        let presets = &[
            crate::generated_theme_tokens::GeneratedThemePreset {
                name: "bad",
                variant: "dark",
                colors: bad_colors,
                css: "stale",
            },
            crate::generated_theme_tokens::GeneratedThemePreset {
                name: "duplicate",
                variant: "dark",
                colors: crate::generated_theme_tokens::RATS_LIGHT_COLORS,
                css: crate::generated_theme_tokens::RATS_LIGHT_CSS,
            },
        ];

        let outcome = validate_theme_presets(presets);

        assert!(!outcome.is_valid());
        assert!(!outcome.issues.is_empty());
        assert_issue(&outcome, ThemeIssueCode::MissingToken);
        assert_issue(&outcome, ThemeIssueCode::InvalidColor);
        assert_issue(&outcome, ThemeIssueCode::DuplicateVariant);
        assert_issue(&outcome, ThemeIssueCode::StaleGeneratedOutput);
    }

    #[test]
    fn empty_renderer_projection_is_rejected() {
        let presets = &[crate::generated_theme_tokens::GeneratedThemePreset {
            name: "empty",
            variant: "empty",
            colors: &[],
            css: ":root[data-rats-theme=\"empty\"] {\n}\n",
        }];

        let outcome = validate_theme_presets(presets);

        assert_issue(&outcome, ThemeIssueCode::UnsupportedRendererMapping);
    }

    #[test]
    fn fresh_theme_artifacts_validate_against_source_identity() {
        let source = theme_source();
        let artifacts = expected_theme_artifacts(
            &source,
            crate::generated_theme_tokens::GENERATED_THEME_PRESETS,
        );

        let outcome = validate_theme_artifact_freshness(
            &source,
            &artifacts,
            crate::generated_theme_tokens::GENERATED_THEME_PRESETS,
        );

        assert!(outcome.is_valid());
        assert_eq!(
            artifacts.len(),
            crate::generated_theme_tokens::GENERATED_THEME_PRESETS
                .len()
                .saturating_mul(RENDERER_ARTIFACTS_PER_PRESET)
        );
    }

    #[test]
    fn theme_artifact_guard_rejects_missing_stale_and_unsupported_metadata() {
        let bad_source = ThemeTokenSource::new(
            "themes/rats-theme-tokens.ncl",
            theme_source_bytes(),
            "old-generator",
        );
        let mut artifacts = expected_theme_artifacts(
            &bad_source,
            crate::generated_theme_tokens::GENERATED_THEME_PRESETS,
        );
        artifacts.pop();
        if let Some(first) = artifacts.first_mut() {
            first.content = b"stale".to_vec();
            first.source_blake3 = "stale-source".to_string();
        }
        artifacts.push(ThemeGeneratedArtifact::new(
            "theme-artifacts/bad/browser.generated",
            "browser",
            "old-generator",
            "stale-source",
            b"bad".to_vec(),
        ));

        let outcome = validate_theme_artifact_freshness(
            &bad_source,
            &artifacts,
            crate::generated_theme_tokens::GENERATED_THEME_PRESETS,
        );

        assert!(!outcome.is_valid());
        assert_issue(&outcome, ThemeIssueCode::MissingGeneratedArtifact);
        assert_issue(&outcome, ThemeIssueCode::StaleGeneratedOutput);
        assert_issue(&outcome, ThemeIssueCode::UnsupportedGenerator);
        assert_issue(&outcome, ThemeIssueCode::UnsupportedRendererMapping);
    }

    #[test]
    fn theme_preview_matrix_covers_built_in_renderers_and_states() {
        let rows = theme_preview_matrix(crate::generated_theme_tokens::GENERATED_THEME_PRESETS);

        let outcome = validate_theme_preview_matrix(
            &rows,
            crate::generated_theme_tokens::GENERATED_THEME_PRESETS,
        );

        assert!(outcome.is_valid());
        assert!(rows.iter().any(|row| row.renderer == RENDERER_RATATUI_RUST));
        assert!(
            rows.iter()
                .any(|row| row.renderer == RENDERER_METEORITE_CSS)
        );
        assert!(
            rows.iter()
                .all(|row| row.states.len() == PREVIEW_STATES.len())
        );
    }

    #[test]
    fn theme_preview_matrix_rejects_missing_roles_and_renderer_mapping() {
        let rows = vec![ThemePreviewRow::new(
            "rats-light",
            "browser",
            vec!["focused".to_string()],
            vec!["missing-role".to_string()],
        )];

        let outcome = validate_theme_preview_matrix(
            &rows,
            crate::generated_theme_tokens::GENERATED_THEME_PRESETS,
        );

        assert!(!outcome.is_valid());
        assert_issue(&outcome, ThemeIssueCode::MissingToken);
        assert_issue(&outcome, ThemeIssueCode::UnsupportedRendererMapping);
    }

    fn theme_source() -> ThemeTokenSource {
        ThemeTokenSource::new(
            "themes/rats-theme-tokens.ncl",
            theme_source_bytes(),
            SUPPORTED_THEME_GENERATOR,
        )
    }

    fn theme_source_bytes() -> Vec<u8> {
        include_bytes!("../../../themes/rats-theme-tokens.ncl").to_vec()
    }

    fn assert_issue(report: &ThemeValidationReport, code: ThemeIssueCode) {
        assert!(report.issues.iter().any(|issue| issue.code == code));
    }
}
