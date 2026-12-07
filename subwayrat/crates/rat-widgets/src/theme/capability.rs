//! Pure colour-capability degradation for project themes.
//!
//! The application shell supplies a capability snapshot; this module never
//! reads `NO_COLOR`, `COLORTERM`, or `TERM`. Role colours degrade
//! truecolor -> 256 -> 16 -> none, contrast evidence is measured only where
//! the palette is known, and focus/error/selection keep non-colour cues.

use ratatui::style::{Color, Modifier, Style};

use super::WidgetTheme;

const ANSI_LEVELS: [u8; 6] = [0, 95, 135, 175, 215, 255];
const GRAYSCALE_BASE: u8 = 8;
const GRAYSCALE_STEP: u8 = 10;
const CUBE_BASE: u8 = 16;
const CUBE_LEVELS: u8 = 6;
const TEXT_CONTRAST_FLOOR: f64 = 4.5;
const MARK_CONTRAST_FLOOR: f64 = 3.0;
const LINE_CONTRAST_FLOOR: f64 = 1.5;
const SRGB_LINEAR_CUTOFF: f64 = 0.040_45;
const SRGB_LINEAR_DIVISOR: f64 = 12.92;
const SRGB_LINEAR_OFFSET: f64 = 0.055;
const SRGB_LINEAR_SCALE: f64 = 1.055;
const SRGB_LINEAR_EXPONENT: f64 = 2.4;
const LUMINANCE_RED: f64 = 0.2126;
const LUMINANCE_GREEN: f64 = 0.7152;
const LUMINANCE_BLUE: f64 = 0.0722;
const CONTRAST_SLOP: f64 = 0.05;
const CHANNEL_MAX: f64 = 255.0;

/// Terminal colour capability supplied by the application shell.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ColorCapability {
    /// 24-bit RGB.
    TrueColor,
    /// 256-colour indexed palette.
    Ansi256,
    /// 16-colour ANSI palette.
    Ansi16,
    /// No colour at all.
    None,
}

impl ColorCapability {
    /// Returns a short stable label for receipts and status lines.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::TrueColor => "truecolor",
            Self::Ansi256 => "256",
            Self::Ansi16 => "16",
            Self::None => "none",
        }
    }
}

/// Caller-supplied terminal colour facts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ColorCapabilitySnapshot {
    capability: ColorCapability,
    no_color: bool,
}

impl ColorCapabilitySnapshot {
    /// Creates a snapshot from explicit facts.
    #[must_use]
    pub const fn new(capability: ColorCapability, no_color: bool) -> Self {
        Self {
            capability,
            no_color,
        }
    }

    /// Parses explicit environment facts without reading the environment.
    ///
    /// `NO_COLOR` wins when set to a non-empty value. Otherwise
    /// `COLORTERM=truecolor|24bit` selects truecolor, and a `TERM` containing
    /// `256color` selects 256 colours. Everything else is the 16-colour tier.
    #[must_use]
    pub fn from_terminal_facts(
        no_color: bool,
        colorterm: Option<&str>,
        term: Option<&str>,
    ) -> Self {
        if no_color {
            return Self::new(ColorCapability::None, true);
        }
        let capability = if colorterm.is_some_and(|value| {
            value.eq_ignore_ascii_case("truecolor") || value.eq_ignore_ascii_case("24bit")
        }) {
            ColorCapability::TrueColor
        } else if term.is_some_and(|value| value.contains("256color")) {
            ColorCapability::Ansi256
        } else {
            ColorCapability::Ansi16
        };
        Self::new(capability, false)
    }

    /// Returns the declared capability before `NO_COLOR`.
    #[must_use]
    pub const fn declared(self) -> ColorCapability {
        self.capability
    }

    /// Returns whether `NO_COLOR` was supplied.
    #[must_use]
    pub const fn no_color(self) -> bool {
        self.no_color
    }

    /// Returns the effective tier after `NO_COLOR`.
    #[must_use]
    pub const fn effective(self) -> ColorCapability {
        if self.no_color {
            ColorCapability::None
        } else {
            self.capability
        }
    }

    /// Returns a stable status label.
    #[must_use]
    pub fn label(self) -> String {
        if self.no_color {
            "none (NO_COLOR)".to_string()
        } else {
            self.capability.label().to_string()
        }
    }
}

/// Semantic role whose colour and cue are projected.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ThemeRole {
    /// Primary accent.
    Primary,
    /// Secondary accent.
    Secondary,
    /// Base background.
    Background,
    /// Raised surface.
    Surface,
    /// Primary text.
    Text,
    /// Muted text.
    TextMuted,
    /// Disabled text.
    TextDisabled,
    /// Success status.
    Success,
    /// Warning status.
    Warning,
    /// Error status.
    Error,
    /// Focused border.
    BorderFocused,
    /// Normal border.
    BorderNormal,
    /// Selected row or range.
    Selection,
}

impl ThemeRole {
    /// Returns the authored colour from a project theme.
    #[must_use]
    pub const fn color(self, theme: &WidgetTheme) -> Color {
        match self {
            Self::Primary => theme.primary,
            Self::Secondary => theme.secondary,
            Self::Background => theme.background,
            Self::Surface => theme.background,
            Self::Text => theme.text,
            Self::TextMuted => theme.text_muted,
            Self::TextDisabled => theme.text_disabled,
            Self::Success => theme.success,
            Self::Warning => theme.warning,
            Self::Error => theme.error,
            Self::BorderFocused => theme.border_focused,
            Self::BorderNormal => theme.border_normal,
            Self::Selection => theme.text,
        }
    }

    /// Returns the non-colour cue modifier for this role.
    #[must_use]
    pub const fn cue_modifier(self) -> Modifier {
        match self {
            Self::BorderFocused => Modifier::BOLD.union(Modifier::UNDERLINED),
            Self::Error | Self::Warning | Self::Success | Self::Primary => Modifier::BOLD,
            Self::Selection => Modifier::REVERSED.union(Modifier::BOLD),
            Self::TextDisabled | Self::TextMuted | Self::Secondary => Modifier::DIM,
            Self::Background | Self::Surface | Self::Text | Self::BorderNormal => Modifier::empty(),
        }
    }

    /// Returns the non-colour text marker for this role, if one applies.
    #[must_use]
    pub const fn cue_marker(self) -> &'static str {
        match self {
            Self::BorderFocused => "[*]",
            Self::Error => "[!]",
            Self::Warning => "[!]",
            Self::Success => "[+]",
            Self::Selection => "[>]",
            Self::TextDisabled => "[-]",
            Self::Primary
            | Self::Secondary
            | Self::Background
            | Self::Surface
            | Self::Text
            | Self::TextMuted
            | Self::BorderNormal => "",
        }
    }

    /// Returns the contrast floor for this role when used as foreground.
    #[must_use]
    pub const fn contrast_floor(self) -> Option<f64> {
        match self {
            Self::Text | Self::TextMuted | Self::Selection => Some(TEXT_CONTRAST_FLOOR),
            Self::Primary
            | Self::Secondary
            | Self::Success
            | Self::Warning
            | Self::Error
            | Self::BorderFocused => Some(MARK_CONTRAST_FLOOR),
            Self::BorderNormal => Some(LINE_CONTRAST_FLOOR),
            Self::Background | Self::Surface | Self::TextDisabled => None,
        }
    }
}

/// Contrast evidence for one projected foreground role.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ContrastEvidence {
    /// The pair was measured against a known palette.
    Measured {
        /// Unrounded WCAG contrast ratio.
        ratio: f64,
        /// Declared floor for the role.
        floor: f64,
        /// Whether the ratio meets the floor.
        passes: bool,
    },
    /// The terminal palette is host-controlled and cannot be scored.
    Unverified(&'static str),
    /// The role or tier has no colour contrast obligation.
    NotApplicable,
}

/// One role after capability projection.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ProjectedRole {
    /// Semantic role.
    pub role: ThemeRole,
    /// Effective colour, `Reset` on the no-colour tier.
    pub color: Color,
    /// Non-colour cue modifier.
    pub modifiers: Modifier,
    /// Non-colour text marker.
    pub marker: &'static str,
    /// Contrast evidence for the tier.
    pub contrast: ContrastEvidence,
}

/// A theme projected for one capability snapshot.
#[derive(Debug, Clone, PartialEq)]
pub struct ProjectedTheme {
    snapshot: ColorCapabilitySnapshot,
    roles: Vec<ProjectedRole>,
}

impl ProjectedTheme {
    /// Projects every semantic role in a theme.
    #[must_use]
    pub fn project(theme: &WidgetTheme, snapshot: ColorCapabilitySnapshot) -> Self {
        let tiers = [
            ThemeRole::Primary,
            ThemeRole::Secondary,
            ThemeRole::Background,
            ThemeRole::Surface,
            ThemeRole::Text,
            ThemeRole::TextMuted,
            ThemeRole::TextDisabled,
            ThemeRole::Success,
            ThemeRole::Warning,
            ThemeRole::Error,
            ThemeRole::BorderFocused,
            ThemeRole::BorderNormal,
            ThemeRole::Selection,
        ];
        let background = theme.background;
        let roles = tiers
            .into_iter()
            .map(|role| {
                let authored = role.color(theme);
                let color = degrade_color(authored, snapshot);
                let contrast = contrast_evidence(authored, background, role, snapshot);
                ProjectedRole {
                    role,
                    color,
                    modifiers: role.cue_modifier(),
                    marker: role.cue_marker(),
                    contrast,
                }
            })
            .collect();
        Self { snapshot, roles }
    }

    /// Returns the capability snapshot.
    #[must_use]
    pub const fn snapshot(&self) -> ColorCapabilitySnapshot {
        self.snapshot
    }

    /// Returns one projected role.
    #[must_use]
    pub fn role(&self, role: ThemeRole) -> &ProjectedRole {
        self.roles
            .iter()
            .find(|projected| projected.role == role)
            .expect("every semantic role is projected")
    }

    /// Returns a style with the projected colour and non-colour cue.
    #[must_use]
    pub fn style(&self, role: ThemeRole) -> Style {
        let projected = self.role(role);
        Style::default()
            .fg(projected.color)
            .add_modifier(projected.modifiers)
    }

    /// Returns a widget theme whose colours are degraded for this tier.
    #[must_use]
    pub fn widget_theme(&self) -> WidgetTheme {
        WidgetTheme {
            primary: self.role(ThemeRole::Primary).color,
            secondary: self.role(ThemeRole::Secondary).color,
            success: self.role(ThemeRole::Success).color,
            warning: self.role(ThemeRole::Warning).color,
            error: self.role(ThemeRole::Error).color,
            text: self.role(ThemeRole::Text).color,
            text_muted: self.role(ThemeRole::TextMuted).color,
            text_disabled: self.role(ThemeRole::TextDisabled).color,
            border_focused: self.role(ThemeRole::BorderFocused).color,
            border_normal: self.role(ThemeRole::BorderNormal).color,
            background: self.role(ThemeRole::Background).color,
        }
    }

    /// Returns the focus style, retaining a non-colour cue.
    #[must_use]
    pub fn focus_style(&self) -> Style {
        self.style(ThemeRole::BorderFocused)
    }

    /// Returns the error style, retaining a non-colour cue.
    #[must_use]
    pub fn error_style(&self) -> Style {
        self.style(ThemeRole::Error)
    }

    /// Returns the selection style, retaining reverse video.
    #[must_use]
    pub fn selection_style(&self) -> Style {
        self.style(ThemeRole::Selection)
    }
}

/// Degrades one colour to the snapshot's effective tier.
#[must_use]
pub fn degrade_color(color: Color, snapshot: ColorCapabilitySnapshot) -> Color {
    match snapshot.effective() {
        ColorCapability::TrueColor => color,
        ColorCapability::Ansi256 => match color {
            Color::Rgb(red, green, blue) => Color::Indexed(nearest_256(red, green, blue)),
            other => other,
        },
        ColorCapability::Ansi16 => match color {
            Color::Rgb(red, green, blue) => nearest_ansi16(red, green, blue),
            Color::Indexed(index) => indexed_to_ansi16(index),
            other => other,
        },
        ColorCapability::None => Color::Reset,
    }
}

/// Returns the nearest xterm-256 palette index.
#[must_use]
pub fn nearest_256(red: u8, green: u8, blue: u8) -> u8 {
    let mut best = 0_u8;
    let mut best_distance = u32::MAX;
    for index in CUBE_BASE..=255_u8 {
        let (candidate_red, candidate_green, candidate_blue) = xterm_rgb(index);
        let distance = channel_distance(
            (red, green, blue),
            (candidate_red, candidate_green, candidate_blue),
        );
        if distance < best_distance {
            best_distance = distance;
            best = index;
        }
    }
    best
}

fn indexed_to_ansi16(index: u8) -> Color {
    if index < 16 {
        return ansi_from_index(index);
    }
    let (red, green, blue) = xterm_rgb(index);
    nearest_ansi16(red, green, blue)
}

fn nearest_ansi16(red: u8, green: u8, blue: u8) -> Color {
    let mut best = 0_u8;
    let mut best_distance = u32::MAX;
    for index in 0..16_u8 {
        let (candidate_red, candidate_green, candidate_blue) = ansi_rgb(index);
        let distance = channel_distance(
            (red, green, blue),
            (candidate_red, candidate_green, candidate_blue),
        );
        if distance < best_distance {
            best_distance = distance;
            best = index;
        }
    }
    ansi_from_index(best)
}

const fn ansi_from_index(index: u8) -> Color {
    match index {
        0 => Color::Black,
        1 => Color::Red,
        2 => Color::Green,
        3 => Color::Yellow,
        4 => Color::Blue,
        5 => Color::Magenta,
        6 => Color::Cyan,
        7 => Color::Gray,
        8 => Color::DarkGray,
        9 => Color::LightRed,
        10 => Color::LightGreen,
        11 => Color::LightYellow,
        12 => Color::LightBlue,
        13 => Color::LightMagenta,
        14 => Color::LightCyan,
        _ => Color::White,
    }
}

const fn ansi_rgb(index: u8) -> (u8, u8, u8) {
    match index {
        0 => (0, 0, 0),
        1 => (128, 0, 0),
        2 => (0, 128, 0),
        3 => (128, 128, 0),
        4 => (0, 0, 128),
        5 => (128, 0, 128),
        6 => (0, 128, 128),
        7 => (192, 192, 192),
        8 => (128, 128, 128),
        9 => (255, 0, 0),
        10 => (0, 255, 0),
        11 => (255, 255, 0),
        12 => (0, 0, 255),
        13 => (255, 0, 255),
        14 => (0, 255, 255),
        _ => (255, 255, 255),
    }
}

const fn xterm_rgb(index: u8) -> (u8, u8, u8) {
    if index < CUBE_BASE {
        ansi_rgb(index)
    } else if index < CUBE_BASE + CUBE_LEVELS * CUBE_LEVELS * CUBE_LEVELS {
        let offset = index - CUBE_BASE;
        let red = ANSI_LEVELS[(offset / 36) as usize];
        let green = ANSI_LEVELS[((offset / 6) % 6) as usize];
        let blue = ANSI_LEVELS[(offset % 6) as usize];
        (red, green, blue)
    } else {
        let level = GRAYSCALE_BASE
            + GRAYSCALE_STEP * (index - CUBE_BASE - CUBE_LEVELS * CUBE_LEVELS * CUBE_LEVELS);
        (level, level, level)
    }
}

fn channel_distance(first: (u8, u8, u8), second: (u8, u8, u8)) -> u32 {
    let red = u32::from(first.0).abs_diff(u32::from(second.0));
    let green = u32::from(first.1).abs_diff(u32::from(second.1));
    let blue = u32::from(first.2).abs_diff(u32::from(second.2));
    red.saturating_mul(red)
        .saturating_add(green.saturating_mul(green))
        .saturating_add(blue.saturating_mul(blue))
}

fn contrast_evidence(
    foreground: Color,
    background: Color,
    role: ThemeRole,
    snapshot: ColorCapabilitySnapshot,
) -> ContrastEvidence {
    let Some(floor) = role.contrast_floor() else {
        return ContrastEvidence::NotApplicable;
    };
    match snapshot.effective() {
        ColorCapability::TrueColor => match (foreground, background) {
            (Color::Rgb(fr, fg, fb), Color::Rgb(br, bg, bb)) => {
                measured_contrast((fr, fg, fb), (br, bg, bb), floor)
            }
            _ => ContrastEvidence::Unverified("truecolor authored roles use terminal ANSI names"),
        },
        ColorCapability::Ansi256 => match (foreground, background) {
            (Color::Rgb(fr, fg, fb), Color::Rgb(br, bg, bb)) => measured_contrast(
                xterm_rgb(nearest_256(fr, fg, fb)),
                xterm_rgb(nearest_256(br, bg, bb)),
                floor,
            ),
            _ => ContrastEvidence::Unverified("256-colour palette is host-controlled"),
        },
        ColorCapability::Ansi16 => {
            ContrastEvidence::Unverified("ANSI 16-colour palette is host-controlled")
        }
        ColorCapability::None => ContrastEvidence::NotApplicable,
    }
}

fn measured_contrast(
    foreground: (u8, u8, u8),
    background: (u8, u8, u8),
    floor: f64,
) -> ContrastEvidence {
    let lighter = luminance(foreground).max(luminance(background));
    let darker = luminance(foreground).min(luminance(background));
    let ratio = (lighter + CONTRAST_SLOP) / (darker + CONTRAST_SLOP);
    ContrastEvidence::Measured {
        ratio,
        floor,
        passes: ratio >= floor,
    }
}

fn luminance((red, green, blue): (u8, u8, u8)) -> f64 {
    LUMINANCE_RED * linearize(red)
        + LUMINANCE_GREEN * linearize(green)
        + LUMINANCE_BLUE * linearize(blue)
}

fn linearize(channel: u8) -> f64 {
    let value = f64::from(channel) / CHANNEL_MAX;
    if value <= SRGB_LINEAR_CUTOFF {
        value / SRGB_LINEAR_DIVISOR
    } else {
        ((value + SRGB_LINEAR_OFFSET) / SRGB_LINEAR_SCALE).powf(SRGB_LINEAR_EXPONENT)
    }
}

/// Returns the RGB channels of an RGB colour, if it has any.
#[must_use]
pub fn rgb_of(color: Color) -> Option<(u8, u8, u8)> {
    match color {
        Color::Rgb(red, green, blue) => Some((red, green, blue)),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn snapshot(capability: ColorCapability) -> ColorCapabilitySnapshot {
        ColorCapabilitySnapshot::new(capability, false)
    }

    #[test]
    fn no_color_and_terminal_facts_select_the_effective_tier() {
        assert_eq!(
            ColorCapabilitySnapshot::from_terminal_facts(
                true,
                Some("truecolor"),
                Some("xterm-256color")
            ),
            ColorCapabilitySnapshot::new(ColorCapability::None, true)
        );
        assert_eq!(
            ColorCapabilitySnapshot::from_terminal_facts(false, Some("24bit"), None).declared(),
            ColorCapability::TrueColor
        );
        assert_eq!(
            ColorCapabilitySnapshot::from_terminal_facts(false, None, Some("screen-256color"))
                .declared(),
            ColorCapability::Ansi256
        );
        assert_eq!(
            ColorCapabilitySnapshot::from_terminal_facts(false, None, Some("xterm")).declared(),
            ColorCapability::Ansi16
        );
        assert_eq!(snapshot(ColorCapability::TrueColor).label(), "truecolor");
        assert_eq!(
            ColorCapabilitySnapshot::new(ColorCapability::TrueColor, true).label(),
            "none (NO_COLOR)"
        );
    }

    #[test]
    fn truecolor_preserves_rgb_and_degrades_through_known_palettes() {
        let red = Color::Rgb(255, 0, 0);
        assert_eq!(
            degrade_color(red, snapshot(ColorCapability::TrueColor)),
            red
        );
        assert_eq!(
            degrade_color(red, snapshot(ColorCapability::Ansi256)),
            Color::Indexed(196)
        );
        assert_eq!(
            degrade_color(red, snapshot(ColorCapability::Ansi16)),
            Color::LightRed
        );
        assert_eq!(
            degrade_color(red, snapshot(ColorCapability::None)),
            Color::Reset
        );
        assert_eq!(nearest_256(255, 255, 255), 231);
    }

    #[test]
    fn no_color_projection_keeps_non_colour_cues() {
        let theme = WidgetTheme::default();
        let projected = ProjectedTheme::project(
            &theme,
            ColorCapabilitySnapshot::new(ColorCapability::TrueColor, true),
        );
        for role in [
            ThemeRole::Text,
            ThemeRole::Error,
            ThemeRole::BorderFocused,
            ThemeRole::Selection,
        ] {
            assert_eq!(projected.role(role).color, Color::Reset);
        }
        assert!(
            projected
                .role(ThemeRole::BorderFocused)
                .modifiers
                .contains(Modifier::UNDERLINED)
        );
        assert!(
            projected
                .role(ThemeRole::Error)
                .modifiers
                .contains(Modifier::BOLD)
        );
        assert!(
            projected
                .role(ThemeRole::Selection)
                .modifiers
                .contains(Modifier::REVERSED)
        );
        assert_eq!(projected.role(ThemeRole::BorderFocused).marker, "[*]");
        assert_eq!(projected.role(ThemeRole::Error).marker, "[!]");
        assert_eq!(projected.role(ThemeRole::Selection).marker, "[>]");
        assert_eq!(
            projected.role(ThemeRole::Text).contrast,
            ContrastEvidence::NotApplicable
        );
    }

    #[test]
    fn truecolor_and_256_contrast_are_measured_but_ansi16_is_unverified() {
        let theme = WidgetTheme {
            text: Color::Rgb(255, 255, 255),
            background: Color::Rgb(0, 0, 0),
            ..WidgetTheme::default()
        };
        let truecolor = ProjectedTheme::project(&theme, snapshot(ColorCapability::TrueColor));
        match truecolor.role(ThemeRole::Text).contrast {
            ContrastEvidence::Measured {
                ratio,
                floor,
                passes,
            } => {
                assert!((ratio - 21.0).abs() < 0.01);
                assert!((floor - 4.5).abs() < f64::EPSILON);
                assert!(passes);
            }
            other => panic!("expected measured truecolor contrast, got {other:?}"),
        }
        let ansi256 = ProjectedTheme::project(&theme, snapshot(ColorCapability::Ansi256));
        assert!(matches!(
            ansi256.role(ThemeRole::Text).contrast,
            ContrastEvidence::Measured { passes: true, .. }
        ));
        let ansi16 = ProjectedTheme::project(&theme, snapshot(ColorCapability::Ansi16));
        assert!(matches!(
            ansi16.role(ThemeRole::Text).contrast,
            ContrastEvidence::Unverified(_)
        ));
    }

    #[test]
    fn ansi16_maps_named_rgb_roles_and_keeps_selection_cue() {
        let theme = WidgetTheme {
            text: Color::Rgb(220, 220, 220),
            background: Color::Rgb(10, 10, 10),
            warning: Color::Rgb(250, 200, 20),
            ..WidgetTheme::default()
        };
        let projected = ProjectedTheme::project(&theme, snapshot(ColorCapability::Ansi16));
        assert_eq!(projected.role(ThemeRole::Text).color, Color::Gray);
        assert_eq!(projected.role(ThemeRole::Warning).color, Color::LightYellow);
        let style = projected.selection_style();
        assert!(style.add_modifier.contains(Modifier::REVERSED));
        assert_eq!(style.fg, Some(Color::Gray));
        let widget = projected.widget_theme();
        assert_eq!(widget.text, Color::Gray);
        assert_eq!(widget.background, Color::Black);
    }

    #[test]
    fn low_contrast_measured_roles_are_reported_not_silently_accepted() {
        let theme = WidgetTheme {
            text: Color::Rgb(90, 90, 90),
            background: Color::Rgb(80, 80, 80),
            ..WidgetTheme::default()
        };
        let projected = ProjectedTheme::project(&theme, snapshot(ColorCapability::TrueColor));
        match projected.role(ThemeRole::Text).contrast {
            ContrastEvidence::Measured { passes, .. } => assert!(!passes),
            other => panic!("expected measured contrast, got {other:?}"),
        }
    }
}
