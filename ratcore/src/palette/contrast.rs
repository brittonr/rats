//! Deterministic sRGB contrast model and unknown-palette classification for
//! authored theme tokens.
//!
//! Numeric contrast evidence applies only to explicit six-digit sRGB
//! (`#rrggbb`) tokens authored in the theme source. ANSI names, indexed
//! terminal colors, reset colors, and forced platform colors classify as
//! [`ContrastEvidence::Unverified`] because the user's host palette cannot be
//! observed from a theme token; no fixed RGB substitution is ever applied.
//!
//! The model linearizes sRGB channels, computes relative luminance, and
//! compares unrounded ratios against declared floors. Rounding is used only
//! when a diagnostic renders a ratio for display.

use super::{ThemeIssue, ThemeIssueCode};
use crate::generated_theme_tokens::GeneratedThemePreset;

/// Minimum contrast ratio for normal and muted text.
pub const TEXT_CONTRAST_FLOOR: f64 = 4.5;

/// Minimum contrast ratio for large text (24 px regular or 19 px semibold).
///
/// This is the Apple "18 pt / bold" and Carbon "24 px / 19 px semibold"
/// threshold. Normal-sized body text remains at [`TEXT_CONTRAST_FLOOR`].
pub const LARGE_TEXT_CONTRAST_FLOOR: f64 = 3.0;

/// Minimum contrast ratio for non-text indicators.
pub const NON_TEXT_CONTRAST_FLOOR: f64 = 3.0;

/// Authored roles checked as normal-sized text.
pub const CONTRAST_TEXT_ROLES: &[&str] = &["text", "text-muted"];

/// Authored roles that may use the large-text tier when rendered large.
pub const CONTRAST_LARGE_TEXT_ROLES: &[&str] = &["text", "text-muted"];

/// Authored roles checked as the focus indicator and status indicators.
///
/// `primary` carries the focus-indicator use (the adaptive theme's
/// `focus.role`); `success`, `warning`, and `error` carry status uses.
/// `secondary` is a decorative accent without a declared checked use and
/// stays out of the numeric floor set. It is never a control boundary.
pub const CONTRAST_INDICATOR_ROLES: &[&str] = &["primary", "success", "warning", "error"];

/// Text size tier used to select the authored contrast floor.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ContrastTextSize {
    /// Normal or muted text below the large-text thresholds.
    Normal,
    /// Large text at 24 px regular or 19 px semibold.
    Large,
}

impl ContrastTextSize {
    /// Returns the authored floor for this text tier.
    #[must_use]
    pub const fn floor(self) -> f64 {
        match self {
            Self::Normal => TEXT_CONTRAST_FLOOR,
            Self::Large => LARGE_TEXT_CONTRAST_FLOOR,
        }
    }
}

/// Roles every checked foreground is measured against.
pub const CONTRAST_SURFACE_ROLES: &[&str] = &["background", "surface"];

/// Decimal places used when a diagnostic renders a measured ratio.
const RATIO_DISPLAY_DECIMALS: usize = 2;

/// Authored sRGB color parsed from an explicit `#rrggbb` token.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Rgb {
    /// Red channel.
    pub red: u8,
    /// Green channel.
    pub green: u8,
    /// Blue channel.
    pub blue: u8,
}

/// Parses an explicit six-digit authored `#rrggbb` token.
///
/// Returns [`None`] for missing or extra digits, a missing `#`, or any
/// non-hexadecimal byte. Both ASCII letter cases are accepted.
#[must_use]
pub fn parse_authored_hex(value: &str) -> Option<Rgb> {
    let digits = value.strip_prefix('#')?;
    if digits.len() != 6 {
        return None;
    }
    let bytes = digits.as_bytes();
    if !bytes.iter().all(u8::is_ascii_hexdigit) {
        return None;
    }
    let red = u8::from_str_radix(&digits[0..2], 16).ok()?;
    let green = u8::from_str_radix(&digits[2..4], 16).ok()?;
    let blue = u8::from_str_radix(&digits[4..6], 16).ok()?;
    Some(Rgb { red, green, blue })
}

/// Computes sRGB relative luminance with the standard sRGB transfer curve.
///
/// Linearization uses the exact published threshold and constants so every
/// host computes the same value from the same channels.
#[must_use]
pub fn relative_luminance(color: Rgb) -> f64 {
    let red = linearize_channel(color.red);
    let green = linearize_channel(color.green);
    let blue = linearize_channel(color.blue);
    0.2126_f64.mul_add(red, 0.7152_f64.mul_add(green, 0.0722 * blue))
}

/// Linearizes one sRGB channel with the published transfer curve.
fn linearize_channel(value: u8) -> f64 {
    let scaled = f64::from(value) / 255.0;
    if scaled <= 0.040_45 {
        scaled / 12.92
    } else {
        ((scaled + 0.055) / 1.055).powf(2.4)
    }
}

/// Computes the contrast ratio between two colors.
///
/// The ratio is `(lighter + 0.05) / (darker + 0.05)` over relative
/// luminance and is order-independent.
#[must_use]
pub fn contrast_ratio(first: Rgb, second: Rgb) -> f64 {
    let first_luminance = relative_luminance(first);
    let second_luminance = relative_luminance(second);
    let (lighter, darker) = if first_luminance >= second_luminance {
        (first_luminance, second_luminance)
    } else {
        (second_luminance, first_luminance)
    };
    (lighter + 0.05) / (darker + 0.05)
}

/// Returns true when an unrounded ratio meets an unrounded floor.
#[must_use]
pub fn meets_floor(ratio: f64, floor: f64) -> bool {
    ratio >= floor
}

/// A color whose contrast evidence may be requested.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ContrastColorSource<'a> {
    /// Explicit authored `#rrggbb` token.
    Authored {
        /// Raw authored token text.
        hex: &'a str,
    },
    /// Named ANSI terminal color with a host-controlled palette.
    TerminalPalette {
        /// Palette name as authored.
        name: &'a str,
    },
    /// Indexed terminal color with a host-controlled palette.
    IndexedTerminalColor {
        /// Palette index as authored.
        index: u8,
    },
    /// Terminal reset color.
    Reset,
    /// Forced platform color that supersedes authored tokens.
    ForcedPlatform,
}

impl ContrastColorSource<'_> {
    /// Returns the unknown-palette label when this source has no observable
    /// RGB value.
    #[must_use]
    pub fn unknown_palette_label(&self) -> Option<&str> {
        match self {
            Self::Authored { .. } => None,
            Self::TerminalPalette { name } => Some(name),
            Self::IndexedTerminalColor { .. } => Some("indexed-terminal-color"),
            Self::Reset => Some("reset"),
            Self::ForcedPlatform => Some("forced-platform"),
        }
    }
}

/// Result of one contrast-evidence request.
#[derive(Debug, Clone, PartialEq)]
pub enum ContrastEvidence {
    /// Numeric evidence for two explicit authored RGB tokens.
    Numeric {
        /// Parsed foreground color.
        foreground: Rgb,
        /// Parsed background color.
        background: Rgb,
        /// Unrounded measured ratio.
        ratio: f64,
        /// Declared floor.
        floor: f64,
        /// True when the unrounded ratio meets the floor.
        passes: bool,
    },
    /// No numeric evidence can be produced for these sources.
    Unverified {
        /// Reason the pair stays unverified.
        reason: String,
    },
}

/// Produces contrast evidence for two color sources.
///
/// Only two [`ContrastColorSource::Authored`] values with parseable tokens
/// produce [`ContrastEvidence::Numeric`]. Every other combination is
/// unverified; no fixed RGB value is substituted for an unknown palette.
#[must_use]
pub fn contrast_evidence(
    foreground: ContrastColorSource<'_>,
    background: ContrastColorSource<'_>,
    floor: f64,
) -> ContrastEvidence {
    let (
        ContrastColorSource::Authored {
            hex: foreground_hex,
        },
        ContrastColorSource::Authored {
            hex: background_hex,
        },
    ) = (foreground, background)
    else {
        return ContrastEvidence::Unverified {
            reason: unverified_palette_reason(foreground, background),
        };
    };
    let (Some(foreground_color), Some(background_color)) = (
        parse_authored_hex(foreground_hex),
        parse_authored_hex(background_hex),
    ) else {
        return ContrastEvidence::Unverified {
            reason: format!("malformed authored color `{foreground_hex}` or `{background_hex}`"),
        };
    };
    let ratio = contrast_ratio(foreground_color, background_color);
    ContrastEvidence::Numeric {
        foreground: foreground_color,
        background: background_color,
        ratio,
        floor,
        passes: meets_floor(ratio, floor),
    }
}

/// One caller-authored color token with a stable role name.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AuthoredColorToken<'a> {
    /// Caller-owned semantic role, such as `background`.
    pub role: &'a str,
    /// Explicit six-digit sRGB token.
    pub hex: &'a str,
}

impl<'a> AuthoredColorToken<'a> {
    /// Creates one caller-authored token.
    #[must_use]
    pub const fn new(role: &'a str, hex: &'a str) -> Self {
        Self { role, hex }
    }
}

/// One foreground/background role pair measured at a declared level.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ContrastPair<'a> {
    /// Foreground role.
    pub foreground: &'a str,
    /// Background role.
    pub background: &'a str,
}

impl<'a> ContrastPair<'a> {
    /// Creates one checked role pair.
    #[must_use]
    pub const fn new(foreground: &'a str, background: &'a str) -> Self {
        Self {
            foreground,
            background,
        }
    }
}

/// A caller-declared contrast level and the floor it requires.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DeclaredContrastLevel<'a> {
    /// Stable level name used in diagnostics, such as `normal`.
    pub name: &'a str,
    /// Unrounded minimum ratio for this level.
    pub floor: f64,
}

impl<'a> DeclaredContrastLevel<'a> {
    /// Creates one declared contrast level.
    #[must_use]
    pub const fn new(name: &'a str, floor: f64) -> Self {
        Self { name, floor }
    }
}

/// Validates caller-authored role pairs at one declared contrast level.
///
/// Every token must be an explicit `#rrggbb` value and every role must appear
/// once. Each pair is measured with the same unrounded sRGB model used for
/// generated presets. Issues name the theme, the level, the role pair, and the
/// measured ratio so a lowered token identifies itself in the failure.
#[must_use]
pub fn validate_authored_contrast(
    theme: &str,
    level: DeclaredContrastLevel<'_>,
    tokens: &[AuthoredColorToken<'_>],
    pairs: &[ContrastPair<'_>],
) -> super::ThemeValidationReport {
    let mut issues = Vec::new();
    if !level.floor.is_finite() || level.floor < 0.0 {
        issues.push(super::ThemeIssue::new(
            super::ThemeIssueCode::InvalidContrastFloor,
            format!("{theme}/{}", level.name),
            format!(
                "declared contrast floor {:?} for level `{}` must be finite and non-negative",
                level.floor, level.name
            ),
        ));
        return super::ThemeValidationReport { issues };
    }
    let mut colors = std::collections::BTreeMap::new();
    for token in tokens {
        if colors.insert(token.role, token.hex).is_some() {
            issues.push(super::ThemeIssue::new(
                super::ThemeIssueCode::DuplicateToken,
                format!("{theme}/{}/{}", level.name, token.role),
                format!(
                    "token role `{}` is declared more than once in theme `{theme}`",
                    token.role
                ),
            ));
        }
        if parse_authored_hex(token.hex).is_none() {
            issues.push(super::ThemeIssue::new(
                super::ThemeIssueCode::InvalidColor,
                format!("{theme}/{}/{}", level.name, token.role),
                format!(
                    "color `{}` for role `{}` is not an explicit six-digit sRGB token",
                    token.hex, token.role
                ),
            ));
        }
    }
    let mut missing = std::collections::BTreeSet::new();
    for pair in pairs {
        for role in [pair.foreground, pair.background] {
            if !colors.contains_key(role) && missing.insert(role) {
                issues.push(super::ThemeIssue::new(
                    super::ThemeIssueCode::MissingToken,
                    format!("{theme}/{}/{}", level.name, role),
                    format!(
                        "missing token `{role}` required by pair `{}-on-{}`",
                        pair.foreground, pair.background
                    ),
                ));
            }
        }
    }
    for pair in pairs {
        let (Some(foreground_hex), Some(background_hex)) =
            (colors.get(pair.foreground), colors.get(pair.background))
        else {
            continue;
        };
        let (Some(foreground_color), Some(background_color)) = (
            parse_authored_hex(foreground_hex),
            parse_authored_hex(background_hex),
        ) else {
            continue;
        };
        let ratio = contrast_ratio(foreground_color, background_color);
        if !meets_floor(ratio, level.floor) {
            issues.push(super::ThemeIssue::new(
                super::ThemeIssueCode::InsufficientContrast,
                format!(
                    "{theme}/{}/{}-on-{}",
                    level.name, pair.foreground, pair.background
                ),
                format!(
                    "contrast ratio {ratio:.RATIO_DISPLAY_DECIMALS$} between `{}` and `{}` is below the required {:.RATIO_DISPLAY_DECIMALS$} at level `{}`",
                    pair.foreground, pair.background, level.floor, level.name
                ),
            ));
        }
    }
    super::ThemeValidationReport { issues }
}

fn unverified_palette_reason(
    foreground: ContrastColorSource<'_>,
    background: ContrastColorSource<'_>,
) -> String {
    let unknown = foreground
        .unknown_palette_label()
        .or_else(|| background.unknown_palette_label());
    match unknown {
        Some(label) => {
            format!(
                "unknown host palette `{label}` has no observable RGB value; no substitution is applied"
            )
        }
        None => "both colors must be explicit authored RGB tokens".to_string(),
    }
}

/// Validates the declared contrast floors and surface rule for one preset.
///
/// Each checked role is measured against `background` and `surface`:
/// text and muted text at [`TEXT_CONTRAST_FLOOR`], the focus and status
/// indicators at [`NON_TEXT_CONTRAST_FLOOR`]. Background and surface must not
/// use equal RGB values. Pairs whose roles are missing or malformed are
/// skipped here because the token checks already report them.
pub(super) fn contrast_issues(preset: &GeneratedThemePreset) -> Vec<ThemeIssue> {
    let mut hex_by_role = std::collections::BTreeMap::new();
    for color in preset.colors {
        hex_by_role.insert(color.role, color.hex);
    }
    let mut issues = Vec::new();
    if let Some(equal_surface_issue) = equal_surface_issue(preset, &hex_by_role) {
        issues.push(equal_surface_issue);
    }
    for role in CONTRAST_TEXT_ROLES {
        extend_pair_issues(preset, &hex_by_role, role, TEXT_CONTRAST_FLOOR, &mut issues);
    }
    for role in CONTRAST_INDICATOR_ROLES {
        extend_pair_issues(
            preset,
            &hex_by_role,
            role,
            NON_TEXT_CONTRAST_FLOOR,
            &mut issues,
        );
    }
    issues
}

fn equal_surface_issue(
    preset: &GeneratedThemePreset,
    hex_by_role: &std::collections::BTreeMap<&str, &str>,
) -> Option<ThemeIssue> {
    let background = hex_by_role.get("background").copied()?;
    let surface = hex_by_role.get("surface").copied()?;
    let (Some(background_color), Some(surface_color)) =
        (parse_authored_hex(background), parse_authored_hex(surface))
    else {
        return None;
    };
    (background_color == surface_color).then(|| {
        ThemeIssue::new(
            ThemeIssueCode::EqualBackgroundSurface,
            preset.name,
            "background and surface must not use equal RGB values",
        )
    })
}

fn extend_pair_issues(
    preset: &GeneratedThemePreset,
    hex_by_role: &std::collections::BTreeMap<&str, &str>,
    role: &str,
    floor: f64,
    issues: &mut Vec<ThemeIssue>,
) {
    let Some(foreground_hex) = hex_by_role.get(role).copied() else {
        return;
    };
    for surface_role in CONTRAST_SURFACE_ROLES {
        let Some(surface_hex) = hex_by_role.get(surface_role).copied() else {
            continue;
        };
        let ContrastEvidence::Numeric { ratio, passes, .. } = contrast_evidence(
            ContrastColorSource::Authored {
                hex: foreground_hex,
            },
            ContrastColorSource::Authored { hex: surface_hex },
            floor,
        ) else {
            continue;
        };
        if !passes {
            issues.push(insufficient_contrast_issue(
                preset,
                role,
                surface_role,
                ratio,
                floor,
            ));
        }
    }
}

fn insufficient_contrast_issue(
    preset: &GeneratedThemePreset,
    role: &str,
    surface_role: &str,
    ratio: f64,
    floor: f64,
) -> ThemeIssue {
    let name = preset.name;
    ThemeIssue::new(
        ThemeIssueCode::InsufficientContrast,
        format!("{name}/{role}-on-{surface_role}"),
        format!(
            "contrast ratio {ratio:.RATIO_DISPLAY_DECIMALS$} between `{role}` and `{surface_role}` is below the required {floor:.RATIO_DISPLAY_DECIMALS$}"
        ),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    const WHITE: Rgb = Rgb {
        red: 255,
        green: 255,
        blue: 255,
    };
    const BLACK: Rgb = Rgb {
        red: 0,
        green: 0,
        blue: 0,
    };

    #[test]
    fn parser_accepts_only_explicit_six_digit_tokens() {
        for value in ["#ffffff", "#FFFFFF", "#000000", "#5ea1ff"] {
            assert!(parse_authored_hex(value).is_some(), "`{value}` must parse");
        }
        for value in [
            "", "#", "ffffff", "#fff", "#12345", "#1234567", "#gggggg", "#12 456", " #123456",
        ] {
            assert!(
                parse_authored_hex(value).is_none(),
                "`{value}` must not parse"
            );
        }
        assert_eq!(
            parse_authored_hex("#5eA1Ff"),
            Some(Rgb {
                red: 0x5e,
                green: 0xa1,
                blue: 0xff
            })
        );
    }

    #[test]
    fn luminance_matches_published_srgb_values() {
        let white = relative_luminance(WHITE);
        let black = relative_luminance(BLACK);
        assert!((white - 1.0).abs() < 1e-9, "white luminance {white}");
        assert!(black.abs() < 1e-9, "black luminance {black}");
        // #767676 is the canonical WCAG 4.54:1-on-white gray.
        let gray = parse_authored_hex("#767676").unwrap();
        assert!(
            (relative_luminance(gray) - 0.180_9).abs() < 1e-3,
            "gray luminance {}",
            relative_luminance(gray)
        );
    }

    #[test]
    fn ratio_matches_published_golden_vectors() {
        let white_black = contrast_ratio(WHITE, BLACK);
        assert!(
            (white_black - 21.0).abs() < 1e-3,
            "white/black ratio {white_black}"
        );
        assert_eq!(
            contrast_ratio(WHITE, BLACK).to_bits(),
            contrast_ratio(BLACK, WHITE).to_bits(),
            "the ratio must be order-independent"
        );
        let same = contrast_ratio(WHITE, WHITE);
        assert!((same - 1.0).abs() < 1e-12, "equal colors ratio {same}");
        let gray = parse_authored_hex("#767676").unwrap();
        let passing = contrast_ratio(gray, WHITE);
        assert!(
            (passing - 4.54).abs() < 6e-3,
            "#767676 on white ratio {passing}"
        );
        assert!(meets_floor(passing, TEXT_CONTRAST_FLOOR));
        let darker_gray = parse_authored_hex("#777777").unwrap();
        let failing = contrast_ratio(darker_gray, WHITE);
        assert!(
            (failing - 4.48).abs() < 6e-3,
            "#777777 on white ratio {failing}"
        );
        assert!(!meets_floor(failing, TEXT_CONTRAST_FLOOR));
    }

    #[test]
    fn floor_acceptance_uses_the_unrounded_ratio() {
        let ratio = contrast_ratio(WHITE, BLACK);
        // A floor exactly at the measured ratio passes; one step above fails.
        assert!(meets_floor(ratio, ratio));
        let next_after = f64::from_bits(ratio.to_bits() + 1);
        assert!(!meets_floor(ratio, next_after));
        // Display rounding cannot rescue a below-floor ratio.
        assert!(!meets_floor(4.499_999, TEXT_CONTRAST_FLOOR));
    }

    #[test]
    fn large_text_uses_the_three_to_one_tier_without_lowering_body_text() {
        // A mid gray between the two floors is legal large text and illegal body text.
        let gray = parse_authored_hex("#949494").expect("gray token");
        let ratio = contrast_ratio(gray, WHITE);
        assert!(ratio >= LARGE_TEXT_CONTRAST_FLOOR, "ratio {ratio}");
        assert!(ratio < TEXT_CONTRAST_FLOOR, "ratio {ratio}");
        assert_eq!(ContrastTextSize::Large.floor(), 3.0);
        assert_eq!(ContrastTextSize::Normal.floor(), 4.5);
        let large = contrast_evidence(
            ContrastColorSource::Authored { hex: "#949494" },
            ContrastColorSource::Authored { hex: "#ffffff" },
            ContrastTextSize::Large.floor(),
        );
        let normal = contrast_evidence(
            ContrastColorSource::Authored { hex: "#949494" },
            ContrastColorSource::Authored { hex: "#ffffff" },
            ContrastTextSize::Normal.floor(),
        );
        assert!(matches!(
            large,
            ContrastEvidence::Numeric { passes: true, .. }
        ));
        assert!(matches!(
            normal,
            ContrastEvidence::Numeric { passes: false, .. }
        ));
    }

    #[test]
    fn the_tightest_accepted_margin_and_secondary_boundary_stay_unrounded() {
        assert!(meets_floor(3.0449, NON_TEXT_CONTRAST_FLOOR));
        let below = f64::from_bits(NON_TEXT_CONTRAST_FLOOR.to_bits() - 1);
        assert!(!meets_floor(below, NON_TEXT_CONTRAST_FLOOR));
        assert!(!CONTRAST_INDICATOR_ROLES.contains(&"secondary"));
        assert!(CONTRAST_LARGE_TEXT_ROLES.contains(&"text-muted"));
    }

    #[test]
    fn unknown_palettes_stay_unverified_without_rgb_substitution() {
        for (foreground, background) in [
            (
                ContrastColorSource::TerminalPalette { name: "ansi-blue" },
                ContrastColorSource::Authored { hex: "#ffffff" },
            ),
            (
                ContrastColorSource::Authored { hex: "#101216" },
                ContrastColorSource::IndexedTerminalColor { index: 4 },
            ),
            (
                ContrastColorSource::Reset,
                ContrastColorSource::Authored { hex: "#ffffff" },
            ),
            (
                ContrastColorSource::ForcedPlatform,
                ContrastColorSource::Authored { hex: "#ffffff" },
            ),
            (
                ContrastColorSource::Reset,
                ContrastColorSource::ForcedPlatform,
            ),
        ] {
            let ContrastEvidence::Unverified { reason } =
                contrast_evidence(foreground, background, TEXT_CONTRAST_FLOOR)
            else {
                panic!(
                    "unknown palette {foreground:?} on {background:?} produced numeric evidence"
                );
            };
            let unknown = foreground
                .unknown_palette_label()
                .or_else(|| background.unknown_palette_label())
                .unwrap_or("both");
            assert!(
                reason.contains(unknown),
                "reason `{reason}` must name the unknown palette `{unknown}`"
            );
            assert!(
                !reason.contains('#'),
                "reason `{reason}` must not substitute an RGB value"
            );
        }
    }

    #[test]
    fn authored_pair_produces_numeric_evidence() {
        let ContrastEvidence::Numeric {
            ratio,
            passes,
            floor,
            ..
        } = contrast_evidence(
            ContrastColorSource::Authored { hex: "#111827" },
            ContrastColorSource::Authored { hex: "#ffffff" },
            TEXT_CONTRAST_FLOOR,
        )
        else {
            panic!("authored pair must produce numeric evidence");
        };
        assert!(passes);
        assert_eq!(floor.to_bits(), TEXT_CONTRAST_FLOOR.to_bits());
        assert!(ratio > 15.0, "dark text on white ratio {ratio}");
    }

    #[test]
    fn malformed_authored_tokens_stay_unverified() {
        let ContrastEvidence::Unverified { reason } = contrast_evidence(
            ContrastColorSource::Authored { hex: "blue" },
            ContrastColorSource::Authored { hex: "#ffffff" },
            TEXT_CONTRAST_FLOOR,
        ) else {
            panic!("malformed token must stay unverified");
        };
        assert!(reason.contains("malformed"));
    }

    #[test]
    fn authored_tokens_pass_at_their_declared_level() {
        let tokens = [
            AuthoredColorToken::new("background", "#ffffff"),
            AuthoredColorToken::new("text", "#111827"),
        ];
        let pairs = [ContrastPair::new("text", "background")];
        let report = validate_authored_contrast(
            "sample",
            DeclaredContrastLevel::new("normal", TEXT_CONTRAST_FLOOR),
            &tokens,
            &pairs,
        );
        assert!(
            report.is_valid(),
            "shipped sample pair must pass: {:?}",
            report.issues
        );
    }

    #[test]
    fn lowered_token_fails_naming_theme_level_pair_and_ratio() {
        let tokens = [
            AuthoredColorToken::new("background", "#ffffff"),
            AuthoredColorToken::new("text", "#999999"),
        ];
        let pairs = [ContrastPair::new("text", "background")];
        let report = validate_authored_contrast(
            "sample",
            DeclaredContrastLevel::new("normal", TEXT_CONTRAST_FLOOR),
            &tokens,
            &pairs,
        );
        let issue = report
            .issues
            .iter()
            .find(|issue| issue.subject == "sample/normal/text-on-background")
            .expect("the lowered pair must be reported by theme, level, and pair");
        assert_eq!(
            issue.code,
            super::super::ThemeIssueCode::InsufficientContrast
        );
        assert!(
            issue.message.contains("2.85") && issue.message.contains("4.50"),
            "the diagnostic must carry the measured and required ratios: {}",
            issue.message
        );
        assert!(
            issue.message.contains("normal"),
            "the diagnostic must name the level: {}",
            issue.message
        );
    }

    #[test]
    fn malformed_missing_and_duplicate_tokens_are_reported() {
        let tokens = [
            AuthoredColorToken::new("background", "white"),
            AuthoredColorToken::new("text", "#111827"),
            AuthoredColorToken::new("text", "#111827"),
        ];
        let pairs = [
            ContrastPair::new("text", "background"),
            ContrastPair::new("muted", "background"),
        ];
        let report = validate_authored_contrast(
            "sample",
            DeclaredContrastLevel::new("normal", TEXT_CONTRAST_FLOOR),
            &tokens,
            &pairs,
        );
        let codes = report
            .issues
            .iter()
            .map(|issue| issue.code)
            .collect::<Vec<_>>();
        assert!(codes.contains(&super::super::ThemeIssueCode::InvalidColor));
        assert!(codes.contains(&super::super::ThemeIssueCode::DuplicateToken));
        assert!(codes.contains(&super::super::ThemeIssueCode::MissingToken));
    }

    #[test]
    fn a_non_finite_floor_is_rejected_without_measuring_pairs() {
        let tokens = [AuthoredColorToken::new("text", "#111827")];
        let report = validate_authored_contrast(
            "sample",
            DeclaredContrastLevel::new("normal", f64::NAN),
            &tokens,
            &[],
        );
        assert_eq!(
            report.issues.first().map(|issue| issue.code),
            Some(super::super::ThemeIssueCode::InvalidContrastFloor)
        );
    }
}
