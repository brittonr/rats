//! Checked per-renderer density target mapping.
//!
//! The Nickel source keeps logical-step intent and an explicit projection for
//! each renderer. This table mirrors that source and is tested against the
//! generated profiles so a bare logical-step amount cannot silently become the
//! only contract.

use super::model::DensityPreference;

/// One density profile projected into every supported renderer unit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RendererDensityTarget {
    /// Accepted density identity.
    pub density: DensityPreference,
    /// Meteorite target in CSS pixels.
    pub meteorite_css_px: u16,
    /// Iced target in native logical pixels (CSS-pixel equivalent).
    pub iced_px: u16,
    /// Ratatui target in terminal cells.
    pub ratatui_cells: u16,
}

const TARGETS: [RendererDensityTarget; 3] = [
    RendererDensityTarget {
        density: DensityPreference::Compact,
        meteorite_css_px: 16,
        iced_px: 16,
        ratatui_cells: 2,
    },
    RendererDensityTarget {
        density: DensityPreference::Comfortable,
        meteorite_css_px: 24,
        iced_px: 24,
        ratatui_cells: 3,
    },
    RendererDensityTarget {
        density: DensityPreference::Touch,
        meteorite_css_px: 32,
        iced_px: 32,
        ratatui_cells: 4,
    },
];

/// Returns the checked renderer target table.
#[must_use]
pub const fn density_renderer_targets() -> &'static [RendererDensityTarget] {
    &TARGETS
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::palette_core::adaptive::model::{
        DensityProfile, DensityRendererUnit, MINIMUM_TARGET_CSS_PX,
    };
    use crate::theme_tokens::DensityPreference;

    fn profile(density: DensityPreference) -> DensityProfile {
        crate::generated_adaptive_theme_tokens::GENERATED_ADAPTIVE_THEME
            .density_profiles
            .iter()
            .copied()
            .find(|profile| profile.density == density)
            .expect("generated density profile")
    }

    #[test]
    fn each_renderer_projection_matches_the_generated_profile() {
        for target in density_renderer_targets() {
            let profile = profile(target.density);
            assert_eq!(
                profile.minimum_target_in(DensityRendererUnit::CssPixels),
                target.meteorite_css_px,
                "{:?} CSS target",
                target.density
            );
            assert_eq!(
                profile.minimum_target_in(DensityRendererUnit::IcedPixels),
                target.iced_px,
                "{:?} Iced target",
                target.density
            );
            assert_eq!(
                profile.minimum_target_in(DensityRendererUnit::TerminalCells),
                target.ratatui_cells,
                "{:?} terminal target",
                target.density
            );
        }
    }

    #[test]
    fn the_nickel_source_declares_the_same_renderer_amounts() {
        let source = include_str!("../../generated/theme/source/rats-theme-tokens.ncl");
        for line in [
            "meteorite_css = { amount = 16, unit = \"css-pixel\" }",
            "meteorite_css = { amount = 24, unit = \"css-pixel\" }",
            "meteorite_css = { amount = 32, unit = \"css-pixel\" }",
            "iced = { amount = 16, unit = \"native-logical-pixel\" }",
            "iced = { amount = 24, unit = \"native-logical-pixel\" }",
            "iced = { amount = 32, unit = \"native-logical-pixel\" }",
            "ratatui = { amount = 2, unit = \"cell\" }",
            "ratatui = { amount = 3, unit = \"cell\" }",
            "ratatui = { amount = 4, unit = \"cell\" }",
        ] {
            assert!(source.contains(line), "missing Nickel target line: {line}");
        }
    }

    #[test]
    fn pointer_targets_meet_the_wcag_floor_or_record_the_spacing_exception() {
        for target in density_renderer_targets() {
            let profile = profile(target.density);
            let meets = profile.meets_minimum_target(DensityRendererUnit::CssPixels);
            let exception = profile.uses_spacing_exception(DensityRendererUnit::CssPixels);
            assert_eq!(meets, target.meteorite_css_px >= MINIMUM_TARGET_CSS_PX);
            assert_eq!(exception, !meets);
        }
    }
}
