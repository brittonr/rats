//! Plain adaptive theme definitions and resolved values.

/// Existing preset color-scheme selection.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum ColorSchemePreference {
    /// Keep the caller-selected preset.
    Preset,
    /// Select the built-in light preset.
    Light,
    /// Select the built-in dark preset.
    Dark,
}

/// Bounded control-density axis.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum DensityPreference {
    /// Dense keyboard-oriented controls.
    Compact,
    /// Default desktop controls.
    Comfortable,
    /// Larger pointer/touch targets.
    Touch,
}

/// Bounded contrast axis.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum ContrastPreference {
    /// Preset contrast.
    Standard,
    /// Stronger text and boundaries.
    Increased,
    /// Let platform forced-color values own authored color selection.
    ForcedPlatform,
}

/// Explicit user motion preference.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum MotionPreference {
    /// Normal animation policy.
    Full,
    /// Existing reduced-motion policy is enabled.
    Reduced,
}

/// Unit carried by an adaptive metric.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ThemeMetricUnit {
    /// Renderer-neutral bounded intent step.
    LogicalStep,
    /// Terminal cell.
    TerminalCell,
    /// CSS logical pixel.
    CssPixel,
    /// Native renderer logical pixel.
    NativeLogicalPixel,
}

/// Positive bounded adaptive metric candidate.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ThemeMetric {
    /// Numeric amount, validated as `1..=64`.
    pub amount: u16,
    /// Explicit unit.
    pub unit: ThemeMetricUnit,
}

/// Semantic surface hierarchy.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum SurfaceLevel {
    /// Application background.
    Base,
    /// Raised panel or control.
    Raised,
    /// Temporary overlay.
    Overlay,
    /// Modal surface.
    Modal,
}

/// Renderer-neutral elevation emphasis.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ElevationIntent {
    /// No elevation emphasis.
    Flat,
    /// Low separation.
    Low,
    /// Medium overlay separation.
    Medium,
    /// Highest modal separation.
    High,
}

/// Semantic typography role.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum TypographyRole {
    /// Primary body text.
    Body,
    /// Compact labels and metadata.
    Label,
    /// Section or surface headings.
    Heading,
    /// Code and fixed-width data.
    Code,
}

/// Typography emphasis independent of a concrete font.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TypographyEmphasis {
    /// Normal emphasis.
    Regular,
    /// Medium label emphasis.
    Medium,
    /// Strong heading emphasis.
    Strong,
    /// Monospace intent without a font handle.
    Monospace,
}

/// Semantic color role reused from generated palette meaning.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AdaptiveColorRole {
    /// Primary accent.
    Primary,
    /// Base surface.
    Surface,
    /// Primary text.
    Text,
    /// Muted text.
    TextMuted,
    /// Invalid/error state.
    Error,
}

/// State vocabulary used by deterministic precedence.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum InteractionState {
    /// Base state.
    Base,
    /// Pointer hover.
    Hovered,
    /// Active press.
    Pressed,
    /// Selected value.
    Selected,
    /// Independently visible focus.
    Focused,
    /// Invalid safety state.
    Invalid,
    /// Disabled safety state.
    Disabled,
}

/// Focus indicator visibility policy.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FocusVisibility {
    /// Show for keyboard/programmatic focus rather than pointer hover.
    KeyboardOrProgrammatic,
    /// Always show accepted focus.
    Always,
}

/// Semantic family covered by each renderer mapping.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum AdaptiveTokenFamily {
    /// Surface hierarchy and elevation.
    SurfaceElevation,
    /// Typography roles and emphasis.
    Typography,
    /// Density-aware control metrics.
    ControlMetrics,
    /// Focus indicator.
    FocusIndicator,
    /// Interaction state roles.
    InteractionState,
    /// Contrast behavior.
    Contrast,
    /// Motion preference bridge.
    Motion,
}

/// Renderer scope for adaptive mapping metadata.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum AdaptiveRendererTarget {
    /// Ratatui terminal projection.
    Ratatui,
    /// Meteorite CSS projection.
    MeteoriteCss,
    /// Mounted Iced native projection.
    IcedNative,
}

/// Truthful renderer capability status.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AdaptiveMappingStatus {
    /// Directly representable at the semantic level.
    Supported,
    /// Represented by a named renderer-specific fallback.
    Approximated,
    /// Platform values intentionally supersede authored values.
    DeferredToPlatform,
    /// Not represented by this renderer scope.
    Unsupported,
}

/// Surface token record.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SurfaceToken {
    /// Surface level.
    pub level: SurfaceLevel,
    /// Elevation intent.
    pub elevation: ElevationIntent,
}

/// Typography token record.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TypographyToken {
    /// Typography role.
    pub role: TypographyRole,
    /// Semantic emphasis.
    pub emphasis: TypographyEmphasis,
}

/// Density-aware logical metrics.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DensityProfile {
    /// Density identity.
    pub density: DensityPreference,
    /// Minimum control target intent.
    pub minimum_target: ThemeMetric,
    /// Inter-control gap intent.
    pub gap: ThemeMetric,
    /// Internal padding intent.
    pub padding: ThemeMetric,
}

/// CSS pixels in one authored logical step.
pub const LOGICAL_STEP_CSS_PX: u16 = 8;
/// WCAG 2.5.8 minimum target edge in CSS pixels.
pub const MINIMUM_TARGET_CSS_PX: u16 = 24;

/// Renderer unit a density target is projected into.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DensityRendererUnit {
    /// Meteorite CSS layout.
    CssPixels,
    /// Iced layout in CSS-pixel-equivalent points.
    IcedPixels,
    /// Ratatui terminal cells.
    TerminalCells,
}

impl DensityProfile {
    /// Projects the authored minimum target into one renderer unit.
    ///
    /// Logical steps map to eight CSS pixels; the Iced projection uses the same
    /// CSS-pixel-equivalent scale. Terminal cells keep the logical step count
    /// because a cell has no fixed physical size.
    #[must_use]
    pub const fn minimum_target_in(self, unit: DensityRendererUnit) -> u16 {
        match unit {
            DensityRendererUnit::CssPixels | DensityRendererUnit::IcedPixels => self
                .minimum_target
                .amount
                .saturating_mul(LOGICAL_STEP_CSS_PX),
            DensityRendererUnit::TerminalCells => self.minimum_target.amount,
        }
    }

    /// Returns true when the projected target meets the WCAG 24 px floor.
    #[must_use]
    pub const fn meets_minimum_target(self, unit: DensityRendererUnit) -> bool {
        match unit {
            DensityRendererUnit::CssPixels | DensityRendererUnit::IcedPixels => {
                self.minimum_target_in(unit) >= MINIMUM_TARGET_CSS_PX
            }
            DensityRendererUnit::TerminalCells => false,
        }
    }

    /// Returns true when the target relies on WCAG 2.5.8's spacing exception.
    ///
    /// A terminal cell is always the spacing-exception case because the host
    /// font, not the theme, decides its physical size. Pointer renderers rely on
    /// the exception only when the compact profile projects below 24 px.
    #[must_use]
    pub const fn uses_spacing_exception(self, unit: DensityRendererUnit) -> bool {
        match unit {
            DensityRendererUnit::CssPixels | DensityRendererUnit::IcedPixels => {
                !self.meets_minimum_target(unit)
            }
            DensityRendererUnit::TerminalCells => true,
        }
    }
}

/// Contrast profile semantics.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ContrastProfile {
    /// Contrast identity.
    pub contrast: ContrastPreference,
    /// Relative text emphasis in `1..=3`.
    pub text_emphasis: u8,
    /// Relative boundary emphasis in `1..=3`.
    pub boundary_emphasis: u8,
    /// Whether platform colors intentionally own color values.
    pub is_platform_color_deferred: bool,
}

#[cfg(test)]
mod density_tests {
    use super::*;

    fn profile(amount: u16) -> DensityProfile {
        DensityProfile {
            density: DensityPreference::Comfortable,
            minimum_target: ThemeMetric {
                amount,
                unit: ThemeMetricUnit::LogicalStep,
            },
            gap: ThemeMetric {
                amount: 2,
                unit: ThemeMetricUnit::LogicalStep,
            },
            padding: ThemeMetric {
                amount: 2,
                unit: ThemeMetricUnit::LogicalStep,
            },
        }
    }

    #[test]
    fn comfortable_and_touch_meet_the_css_target_floor_while_compact_uses_spacing() {
        let comfortable = profile(3);
        assert_eq!(
            comfortable.minimum_target_in(DensityRendererUnit::CssPixels),
            MINIMUM_TARGET_CSS_PX
        );
        assert!(comfortable.meets_minimum_target(DensityRendererUnit::CssPixels));
        assert!(!comfortable.uses_spacing_exception(DensityRendererUnit::CssPixels));

        let touch = profile(4);
        assert_eq!(touch.minimum_target_in(DensityRendererUnit::IcedPixels), 32);
        assert!(touch.meets_minimum_target(DensityRendererUnit::IcedPixels));

        let compact = profile(2);
        assert_eq!(
            compact.minimum_target_in(DensityRendererUnit::CssPixels),
            16
        );
        assert!(!compact.meets_minimum_target(DensityRendererUnit::CssPixels));
        assert!(compact.uses_spacing_exception(DensityRendererUnit::CssPixels));
    }

    #[test]
    fn a_terminal_target_stays_a_cell_count_and_always_uses_the_spacing_exception() {
        let touch = profile(4);
        assert_eq!(
            touch.minimum_target_in(DensityRendererUnit::TerminalCells),
            4
        );
        assert!(!touch.meets_minimum_target(DensityRendererUnit::TerminalCells));
        assert!(touch.uses_spacing_exception(DensityRendererUnit::TerminalCells));
    }
}
