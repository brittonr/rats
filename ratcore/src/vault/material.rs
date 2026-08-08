//! Bounded semantic contracts for the material/shader Vault batch.
//!
//! Shader source, masks, textures, audio, model loading, and graphics
//! lifecycle remain renderer/application-owned.

use super::{VaultPort, VaultPortBatch, catalog};

/// Effect-specific deterministic material projections derived from Arlan.
#[path = "material_ports.rs"]
mod ports;
pub use ports::{
    GlitchMode, LightSource, MaterialFrame, MaterialIntent, MaterialPortContext,
    MaterialPortRequest, MaterialSample, TrailPoint, WaveBand, project as project_material_ports,
};

const MAX_PASSES: u8 = 8;
const MAX_RADIUS: u16 = 256;
const MAX_BANDS: u16 = 256;
const MAX_GLYPHS: u16 = 4_096;
const MAX_ELAPSED_MILLIS: u32 = 60_000;

/// Reviewed material effect identity.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum MaterialEffect {
    /// `glitch-word` channel displacement.
    GlitchWord,
    /// `ai-lights` rim light.
    AiLights,
    /// `siri-wave` supplied audio ribbon.
    SiriWave,
    /// `fade-motion` bounded smear.
    FadeMotion,
    /// `chrome` material reflection.
    Chrome,
    /// `blur-glow` multipass glow.
    BlurGlow,
    /// `blur-reveal` masked reveal.
    BlurReveal,
    /// `gold-scar` model/audio intent.
    GoldScar,
    /// `chroma-glow` split glow.
    ChromaGlow,
    /// `emboss` material depth.
    Emboss,
    /// `sandbox` supplied media glyph field.
    Sandbox,
    /// `midjourney` text vortex/CRT.
    Midjourney,
}

impl MaterialEffect {
    /// Returns the stable Vault slug.
    #[must_use]
    pub const fn slug(self) -> &'static str {
        match self {
            Self::GlitchWord => "glitch-word",
            Self::AiLights => "ai-lights",
            Self::SiriWave => "siri-wave",
            Self::FadeMotion => "fade-motion",
            Self::Chrome => "chrome",
            Self::BlurGlow => "blur-glow",
            Self::BlurReveal => "blur-reveal",
            Self::GoldScar => "gold-scar",
            Self::ChromaGlow => "chroma-glow",
            Self::Emboss => "emboss",
            Self::Sandbox => "sandbox",
            Self::Midjourney => "midjourney",
        }
    }

    /// Finds the catalog row for this effect.
    #[must_use]
    pub fn contract(self) -> Option<&'static VaultPort> {
        catalog()
            .iter()
            .find(|port| port.slug == self.slug() && port.batch == VaultPortBatch::MaterialEffects)
    }
}

/// Stable material admission failures.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MaterialError {
    /// A parameter is outside its finite range.
    InvalidParameter,
    /// A pass, glyph, band, or resource budget is too large.
    OverBudget,
    /// The content revision is stale.
    StaleContent,
    /// A frame delta is too large.
    ElapsedOutOfRange,
    /// The requested effect is not in this batch.
    UnknownEffect,
}

/// Closed material parameters shared by the reviewed effect-specific models.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MaterialParameters {
    /// Number of renderer-owned passes requested.
    pub passes: u8,
    /// Blur/material radius.
    pub radius: u16,
    /// Ribbon, band, or scan count.
    pub bands: u16,
    /// Bounded text/glyph count.
    pub glyphs: u16,
}

impl MaterialParameters {
    /// Validates closed material budgets before renderer allocation.
    pub const fn validate(self) -> Result<Self, MaterialError> {
        if self.passes == 0 || self.passes > MAX_PASSES || self.radius > MAX_RADIUS {
            return Err(MaterialError::InvalidParameter);
        }
        if self.bands == 0 || self.bands > MAX_BANDS || self.glyphs == 0 || self.glyphs > MAX_GLYPHS
        {
            return Err(MaterialError::OverBudget);
        }
        Ok(self)
    }
}

/// Supplied capability facts for material projection.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MaterialCapabilities {
    /// CSS/SVG presentation is available.
    pub css_svg: bool,
    /// Canvas presentation is available.
    pub canvas: bool,
    /// WebGL presentation is available.
    pub webgl: bool,
    /// A terminal cell approximation is available.
    pub terminal_cells: bool,
    /// Reduced motion was requested.
    pub reduced_motion: bool,
}

/// Accepted material state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MaterialState {
    effect: MaterialEffect,
    content_revision: u64,
    elapsed_millis: u64,
    progress_per_mille: u16,
    parameters: MaterialParameters,
}

impl MaterialState {
    /// Creates an initial state after validating the effect and parameters.
    pub fn new(
        effect: MaterialEffect,
        content_revision: u64,
        parameters: MaterialParameters,
    ) -> Result<Self, MaterialError> {
        let parameters = parameters.validate()?;
        if effect.contract().is_none() {
            return Err(MaterialError::UnknownEffect);
        }
        Ok(Self {
            effect,
            content_revision,
            elapsed_millis: 0,
            progress_per_mille: 0,
            parameters,
        })
    }

    /// Returns the effect identity.
    #[must_use]
    pub const fn effect(self) -> MaterialEffect {
        self.effect
    }

    /// Returns the accepted content revision.
    #[must_use]
    pub const fn content_revision(self) -> u64 {
        self.content_revision
    }

    /// Returns deterministic progression.
    #[must_use]
    pub const fn progress_per_mille(self) -> u16 {
        self.progress_per_mille
    }

    /// Returns accepted closed parameters.
    #[must_use]
    pub const fn parameters(self) -> MaterialParameters {
        self.parameters
    }
}

/// Applies explicit progression and supplied content facts.
pub fn advance_material(
    state: MaterialState,
    content_revision: u64,
    elapsed_millis: u32,
    seed: u64,
    capabilities: MaterialCapabilities,
) -> Result<MaterialState, MaterialError> {
    if content_revision != state.content_revision {
        return Err(MaterialError::StaleContent);
    }
    if elapsed_millis > MAX_ELAPSED_MILLIS {
        return Err(MaterialError::ElapsedOutOfRange);
    }
    let next_elapsed = state
        .elapsed_millis
        .checked_add(u64::from(elapsed_millis))
        .ok_or(MaterialError::ElapsedOutOfRange)?;
    let _seed = seed;
    let progress = if capabilities.reduced_motion {
        1_000
    } else {
        u16::try_from(next_elapsed % 1_001).map_err(|_| MaterialError::ElapsedOutOfRange)?
    };
    Ok(MaterialState {
        elapsed_millis: next_elapsed,
        progress_per_mille: progress,
        ..state
    })
}

/// Renderer-facing grade that keeps GPU claims separate from semantics.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MaterialProjectionGrade {
    /// Pure parameters and progression only.
    SemanticOnly,
    /// CSS/SVG projection is available.
    CssSvg,
    /// Canvas projection is available.
    Canvas,
    /// WebGL projection is available and separately receipted.
    WebGlCompileOnly,
    /// Terminal cell approximation.
    TerminalApproximation,
    /// Static description/fallback.
    StaticFallback,
    /// The target cannot provide the operation.
    Unsupported,
}

/// Selects an honest renderer grade from supplied capability facts.
#[must_use]
pub const fn select_material_projection_grade(
    effect: MaterialEffect,
    capabilities: MaterialCapabilities,
) -> MaterialProjectionGrade {
    if capabilities.reduced_motion {
        return MaterialProjectionGrade::StaticFallback;
    }
    if capabilities.webgl
        && matches!(
            effect,
            MaterialEffect::Chrome
                | MaterialEffect::BlurGlow
                | MaterialEffect::BlurReveal
                | MaterialEffect::GoldScar
                | MaterialEffect::ChromaGlow
                | MaterialEffect::Emboss
                | MaterialEffect::Sandbox
                | MaterialEffect::Midjourney
        )
    {
        return MaterialProjectionGrade::WebGlCompileOnly;
    }
    if capabilities.canvas
        && matches!(
            effect,
            MaterialEffect::GlitchWord
                | MaterialEffect::SiriWave
                | MaterialEffect::FadeMotion
                | MaterialEffect::BlurGlow
                | MaterialEffect::BlurReveal
                | MaterialEffect::Sandbox
        )
    {
        return MaterialProjectionGrade::Canvas;
    }
    if capabilities.css_svg && matches!(effect, MaterialEffect::AiLights) {
        return MaterialProjectionGrade::CssSvg;
    }
    if capabilities.terminal_cells {
        return if matches!(
            effect,
            MaterialEffect::GlitchWord
                | MaterialEffect::SiriWave
                | MaterialEffect::FadeMotion
                | MaterialEffect::BlurReveal
                | MaterialEffect::Midjourney
        ) {
            MaterialProjectionGrade::TerminalApproximation
        } else {
            MaterialProjectionGrade::StaticFallback
        };
    }
    MaterialProjectionGrade::Unsupported
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_material_effect_has_a_catalog_contract() {
        let effects = [
            MaterialEffect::GlitchWord,
            MaterialEffect::AiLights,
            MaterialEffect::SiriWave,
            MaterialEffect::FadeMotion,
            MaterialEffect::Chrome,
            MaterialEffect::BlurGlow,
            MaterialEffect::BlurReveal,
            MaterialEffect::GoldScar,
            MaterialEffect::ChromaGlow,
            MaterialEffect::Emboss,
            MaterialEffect::Sandbox,
            MaterialEffect::Midjourney,
        ];
        assert!(
            effects
                .into_iter()
                .all(|effect| effect.contract().is_some())
        );
    }

    #[test]
    fn material_admission_rejects_budgets_stale_content_and_elapsed_spikes() {
        assert_eq!(
            MaterialParameters {
                passes: 0,
                radius: 0,
                bands: 1,
                glyphs: 1,
            }
            .validate(),
            Err(MaterialError::InvalidParameter)
        );
        assert_eq!(
            MaterialParameters {
                passes: 1,
                radius: 1,
                bands: 257,
                glyphs: 1,
            }
            .validate(),
            Err(MaterialError::OverBudget)
        );
        let parameters = MaterialParameters {
            passes: 1,
            radius: 4,
            bands: 4,
            glyphs: 8,
        };
        let state = MaterialState::new(MaterialEffect::Chrome, 4, parameters).unwrap();
        let caps = MaterialCapabilities {
            css_svg: false,
            canvas: false,
            webgl: false,
            terminal_cells: false,
            reduced_motion: false,
        };
        assert_eq!(
            advance_material(state, 5, 1, 17, caps),
            Err(MaterialError::StaleContent)
        );
        assert_eq!(
            advance_material(state, 4, 60_001, 17, caps),
            Err(MaterialError::ElapsedOutOfRange)
        );
        assert_eq!(
            select_material_projection_grade(MaterialEffect::Chrome, caps),
            MaterialProjectionGrade::Unsupported
        );
    }

    #[test]
    fn reduced_motion_completes_without_a_renderer_loop() {
        let parameters = MaterialParameters {
            passes: 1,
            radius: 4,
            bands: 4,
            glyphs: 8,
        };
        let state = MaterialState::new(MaterialEffect::BlurGlow, 4, parameters).unwrap();
        let next = advance_material(
            state,
            4,
            1,
            17,
            MaterialCapabilities {
                css_svg: false,
                canvas: false,
                webgl: false,
                terminal_cells: true,
                reduced_motion: true,
            },
        )
        .unwrap();
        assert_eq!(next.progress_per_mille(), 1_000);
    }
}
