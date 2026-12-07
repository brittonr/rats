//! Checked projection from shared semantic theme data into Iced-owned values.

use std::collections::{BTreeMap, BTreeSet};

use iced::{Border, Color, Shadow, Vector};
use ratcore::generated_theme_tokens::{GeneratedColorToken, GeneratedThemePreset};
use ratcore::theme_tokens::{
    AdaptiveMappingStatus, AdaptiveRendererTarget, DensityPreference, ThemeMetricUnit,
    project_control_metrics,
};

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
const EXPECTED_GENERATION: u64 = 1;
const DISABLED_ALPHA: f32 = 0.55;

/// Stable Iced theme projection diagnostic code.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum IcedThemeIssueCode {
    /// Shared source metadata does not match the checked-in generated source.
    StaleSource,
    /// Shared adaptive generation does not match the supported projection.
    StaleGeneration,
    /// A required semantic role is absent.
    MissingRole,
    /// A semantic role appears more than once.
    DuplicateRole,
    /// A color is not canonical `#rrggbb` syntax.
    MalformedColor,
    /// The preset variant is not supported by the Iced theme projection.
    UnsupportedVariant,
    /// Shared capability metadata still marks a required Iced family unsupported.
    UnsupportedMapping,
    /// Native logical-pixel metric projection failed or used another unit.
    InvalidMetric,
}

/// Deterministic Iced theme projection diagnostic.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IcedThemeIssue {
    /// Stable diagnostic code.
    pub code: IcedThemeIssueCode,
    /// Role, preset, mapping, or metadata subject.
    pub subject: String,
    /// Human-readable explanation.
    pub message: String,
}

impl IcedThemeIssue {
    fn new(
        code: IcedThemeIssueCode,
        subject: impl Into<String>,
        message: impl Into<String>,
    ) -> Self {
        Self {
            code,
            subject: subject.into(),
            message: message.into(),
        }
    }
}

/// Source metadata supplied with one shared theme preset.
#[derive(Debug, Clone, Copy)]
pub struct IcedThemeInput<'a> {
    /// Shared generated preset.
    pub preset: &'a GeneratedThemePreset,
    /// BLAKE3 identity observed by the caller.
    pub source_blake3: &'a str,
    /// Adaptive schema generation observed by the caller.
    pub generation: u64,
}

impl<'a> IcedThemeInput<'a> {
    /// Builds input using the checked-in shared source identity and generation.
    #[must_use]
    pub fn built_in(preset: &'a GeneratedThemePreset) -> Self {
        Self {
            preset,
            source_blake3: ratcore::generated_adaptive_theme_tokens::ADAPTIVE_THEME_SOURCE_BLAKE3,
            generation: ratcore::generated_adaptive_theme_tokens::GENERATED_ADAPTIVE_THEME
                .generation,
        }
    }
}

/// Iced-owned colors for component interaction states.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct IcedInteractionStyles {
    /// Normal foreground/accent.
    pub base: Color,
    /// Hovered accent.
    pub hovered: Color,
    /// Pressed accent.
    pub pressed: Color,
    /// Selected accent.
    pub selected: Color,
    /// Focus ring color.
    pub focused: Color,
    /// Disabled foreground.
    pub disabled: Color,
    /// Invalid or danger foreground.
    pub invalid: Color,
}

/// Checked Iced-owned style values for one shared preset.
#[derive(Debug, Clone, PartialEq)]
pub struct IcedThemeProjection {
    /// Stable shared preset name.
    pub name: String,
    /// Shared light/dark variant.
    pub variant: String,
    /// Semantic colors keyed by shared role.
    pub colors: BTreeMap<String, Color>,
    /// Component interaction state colors.
    pub interactions: IcedInteractionStyles,
    /// Container border resolved from the shared theme.
    pub border: Border,
    /// Raised surface shadow resolved from the shared theme.
    pub raised_shadow: Shadow,
    /// Comfortable native-logical-pixel control target.
    pub minimum_target: f32,
    /// Comfortable native-logical-pixel gap.
    pub gap: f32,
    /// Comfortable native-logical-pixel padding.
    pub padding: f32,
    /// Focus indicator width in native logical pixels.
    pub focus_width: f32,
}

impl IcedThemeProjection {
    /// Returns one required semantic color.
    #[must_use]
    pub fn color(&self, role: &str) -> Option<Color> {
        self.colors.get(role).copied()
    }
}

/// Projects every checked-in shared theme preset.
///
/// # Errors
///
/// Returns the diagnostics of every preset that is malformed or stale; no
/// partial set is returned.
pub fn built_in_iced_themes() -> Result<Vec<IcedThemeProjection>, Vec<IcedThemeIssue>> {
    let mut themes = Vec::new();
    let mut issues = Vec::new();
    for preset in ratcore::generated_theme_tokens::GENERATED_THEME_PRESETS {
        match project_iced_theme(IcedThemeInput::built_in(preset)) {
            Ok(projected) => themes.push(projected),
            Err(mut preset_issues) => issues.append(&mut preset_issues),
        }
    }
    if issues.is_empty() {
        Ok(themes)
    } else {
        Err(issues)
    }
}

/// Projects one shared preset into Iced-owned style values.
///
/// # Errors
///
/// Returns all deterministic source, role, color, variant, mapping, and metric
/// diagnostics before constructing an accepted projection.
pub fn project_iced_theme(
    input: IcedThemeInput<'_>,
) -> Result<IcedThemeProjection, Vec<IcedThemeIssue>> {
    let mut issues = metadata_issues(input);
    let parsed = parse_colors(input.preset.colors, &mut issues);
    issues.extend(mapping_issues());
    let metrics = projected_metrics(&mut issues);
    if !issues.is_empty() {
        issues.sort_by(|left, right| {
            format!("{:?}:{}", left.code, left.subject)
                .cmp(&format!("{:?}:{}", right.code, right.subject))
        });
        return Err(issues);
    }

    let colors = parsed;
    let primary = required_color(&colors, "primary");
    let text = required_color(&colors, "text");
    let muted = with_alpha(required_color(&colors, "text-muted"), DISABLED_ALPHA);
    let error = required_color(&colors, "error");
    let (minimum_target, gap, padding) = metrics.expect("metrics exist after validation");
    Ok(IcedThemeProjection {
        name: input.preset.name.to_string(),
        variant: input.preset.variant.to_string(),
        interactions: IcedInteractionStyles {
            base: text,
            hovered: primary,
            pressed: darken(primary),
            selected: primary,
            focused: primary,
            disabled: muted,
            invalid: error,
        },
        border: Border {
            color: primary,
            width: 1.0,
            radius: 4.0.into(),
        },
        raised_shadow: Shadow {
            color: with_alpha(Color::BLACK, 0.25),
            offset: Vector::new(0.0, 2.0),
            blur_radius: 6.0,
        },
        minimum_target,
        gap,
        padding,
        focus_width: f32::from(
            ratcore::generated_adaptive_theme_tokens::GENERATED_ADAPTIVE_THEME
                .focus
                .thickness
                .amount
                .saturating_mul(8),
        ),
        colors,
    })
}

fn metadata_issues(input: IcedThemeInput<'_>) -> Vec<IcedThemeIssue> {
    let mut issues = Vec::new();
    if input.source_blake3 != ratcore::generated_adaptive_theme_tokens::ADAPTIVE_THEME_SOURCE_BLAKE3
    {
        issues.push(IcedThemeIssue::new(
            IcedThemeIssueCode::StaleSource,
            "source-blake3",
            "Iced projection source identity is stale",
        ));
    }
    if input.generation != EXPECTED_GENERATION {
        issues.push(IcedThemeIssue::new(
            IcedThemeIssueCode::StaleGeneration,
            input.generation.to_string(),
            "Iced projection does not support this adaptive generation",
        ));
    }
    if !matches!(input.preset.variant, "light" | "dark") {
        issues.push(IcedThemeIssue::new(
            IcedThemeIssueCode::UnsupportedVariant,
            input.preset.variant,
            "Iced supports only the shared light and dark variants",
        ));
    }
    issues
}

fn parse_colors(
    tokens: &[GeneratedColorToken],
    issues: &mut Vec<IcedThemeIssue>,
) -> BTreeMap<String, Color> {
    let mut colors = BTreeMap::new();
    let mut seen = BTreeSet::new();
    for token in tokens {
        if !seen.insert(token.role) {
            issues.push(IcedThemeIssue::new(
                IcedThemeIssueCode::DuplicateRole,
                token.role,
                "semantic color role is duplicated",
            ));
            continue;
        }
        match parse_hex_color(token.hex) {
            Some(color) => {
                colors.insert(token.role.to_string(), color);
            }
            None => issues.push(IcedThemeIssue::new(
                IcedThemeIssueCode::MalformedColor,
                token.role,
                "semantic color must use canonical #rrggbb syntax",
            )),
        }
    }
    for role in REQUIRED_ROLES {
        if !seen.contains(role) {
            issues.push(IcedThemeIssue::new(
                IcedThemeIssueCode::MissingRole,
                *role,
                "required semantic role is missing",
            ));
        }
    }
    colors
}

fn mapping_issues() -> Vec<IcedThemeIssue> {
    ratcore::generated_adaptive_theme_tokens::GENERATED_ADAPTIVE_THEME
        .renderer_mappings
        .iter()
        .filter(|mapping| mapping.renderer == AdaptiveRendererTarget::IcedNative)
        .filter(|mapping| mapping.status == AdaptiveMappingStatus::Unsupported)
        .map(|mapping| {
            IcedThemeIssue::new(
                IcedThemeIssueCode::UnsupportedMapping,
                format!("{:?}", mapping.family),
                mapping
                    .reason
                    .unwrap_or("required Iced mapping is unsupported"),
            )
        })
        .collect()
}

fn projected_metrics(issues: &mut Vec<IcedThemeIssue>) -> Option<(f32, f32, f32)> {
    match project_control_metrics(
        &ratcore::generated_adaptive_theme_tokens::GENERATED_ADAPTIVE_THEME,
        DensityPreference::Comfortable,
        AdaptiveRendererTarget::IcedNative,
    ) {
        Ok(metrics)
            if metrics.minimum_target.unit == ThemeMetricUnit::NativeLogicalPixel
                && metrics.gap.unit == ThemeMetricUnit::NativeLogicalPixel
                && metrics.padding.unit == ThemeMetricUnit::NativeLogicalPixel =>
        {
            Some((
                f32::from(metrics.minimum_target.amount),
                f32::from(metrics.gap.amount),
                f32::from(metrics.padding.amount),
            ))
        }
        Ok(_) => {
            issues.push(IcedThemeIssue::new(
                IcedThemeIssueCode::InvalidMetric,
                "control-metrics",
                "Iced control metrics must use native logical pixels",
            ));
            None
        }
        Err(diagnostic) => {
            issues.push(IcedThemeIssue::new(
                IcedThemeIssueCode::InvalidMetric,
                diagnostic.subject,
                diagnostic.message,
            ));
            None
        }
    }
}

fn parse_hex_color(value: &str) -> Option<Color> {
    // Only ASCII hex digits: slicing a token with a multi-byte character at a boundary would
    // panic, and `from_str_radix` also accepts a leading `+`.
    let digits = value.strip_prefix('#')?;
    if digits.len() != 6 || !digits.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return None;
    }
    let red = u8::from_str_radix(&digits[0..2], 16).ok()?;
    let green = u8::from_str_radix(&digits[2..4], 16).ok()?;
    let blue = u8::from_str_radix(&digits[4..6], 16).ok()?;
    Some(Color::from_rgb8(red, green, blue))
}

fn required_color(colors: &BTreeMap<String, Color>, role: &str) -> Color {
    colors
        .get(role)
        .copied()
        .expect("required semantic role validated before construction")
}

fn with_alpha(color: Color, alpha: f32) -> Color {
    Color { a: alpha, ..color }
}

fn darken(color: Color) -> Color {
    Color {
        r: color.r * 0.8,
        g: color.g * 0.8,
        b: color.b * 0.8,
        ..color
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const BAD_COLORS: &[GeneratedColorToken] = &[
        GeneratedColorToken {
            role: "primary",
            hex: "not-a-color",
        },
        GeneratedColorToken {
            role: "primary",
            hex: "#ffffff",
        },
    ];

    #[test]
    fn light_and_dark_presets_project_required_semantics() {
        for preset in ratcore::generated_theme_tokens::GENERATED_THEME_PRESETS {
            let projected = project_iced_theme(IcedThemeInput::built_in(preset))
                .expect("built-in preset should project");
            assert_eq!(projected.name, preset.name);
            assert!(projected.color("success").is_some());
            assert!(projected.color("warning").is_some());
            assert_eq!(
                projected.interactions.invalid,
                projected.color("error").unwrap()
            );
            assert!(projected.focus_width > projected.border.width);
            assert!(projected.minimum_target > projected.padding);
            assert!(
                projected.minimum_target >= 24.0,
                "comfortable target {} is below the WCAG 2.5.8 floor",
                projected.minimum_target
            );
        }
    }

    #[test]
    fn malformed_missing_duplicate_unsupported_and_stale_input_fails_atomically() {
        let malformed = GeneratedThemePreset {
            name: "bad",
            variant: "sepia",
            colors: BAD_COLORS,
            css: "",
        };
        let issues = project_iced_theme(IcedThemeInput {
            preset: &malformed,
            source_blake3: "stale",
            generation: 99,
        })
        .expect_err("malformed input must fail");
        let codes = issues
            .iter()
            .map(|issue| issue.code)
            .collect::<BTreeSet<_>>();
        assert!(codes.contains(&IcedThemeIssueCode::StaleSource));
        assert!(codes.contains(&IcedThemeIssueCode::StaleGeneration));
        assert!(codes.contains(&IcedThemeIssueCode::UnsupportedVariant));
        assert!(codes.contains(&IcedThemeIssueCode::MalformedColor));
        assert!(codes.contains(&IcedThemeIssueCode::DuplicateRole));
        assert!(codes.contains(&IcedThemeIssueCode::MissingRole));
    }

    #[test]
    fn hex_colors_parse_only_canonical_six_digit_tokens() {
        assert_eq!(
            parse_hex_color("#0a1B2c"),
            Some(Color::from_rgb8(0x0a, 0x1b, 0x2c))
        );
        for malformed in [
            "#0é000",  // seven bytes, but a two-byte character straddles a slice boundary
            "#+f+f+f", // `from_str_radix` accepts a leading sign
            "#-1-1-1", "# 12345", "0a1b2c1", "#12345", "#1234567", "",
        ] {
            assert_eq!(parse_hex_color(malformed), None, "{malformed:?}");
        }
    }
}
