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

    fn assert_issue(report: &ThemeValidationReport, code: ThemeIssueCode) {
        assert!(report.issues.iter().any(|issue| issue.code == code));
    }
}
