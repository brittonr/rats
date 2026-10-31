//! Bounded semantic contracts for the raster-field Vault batch.
//!
//! These models deliberately stop at effect-specific state and intents. Cell
//! quantization, Canvas allocation, resources, and scheduling are renderer or
//! application concerns.

use super::{VaultPort, VaultPortBatch, catalog};

/// Effect-specific deterministic raster ports derived from the Arlan sources.
#[path = "ports.rs"]
mod ports;
pub use ports::{
    BrushPathPoint, BrushSpec, EmbroideryPatch, ImageSample, RasterCell, RasterField, RasterFrame,
    RasterPortRequest, ScanMode, TrailSample, project as project_raster_ports,
};

const MAX_DIMENSION: u16 = 4_096;
const MAX_SAMPLES: u32 = 1_000_000;
const MAX_ELAPSED_MILLIS: u32 = 60_000;

/// The reviewed raster-field effect identity.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum RasterEffect {
    /// `pixel-brushes` stamp path.
    PixelBrushes,
    /// `datamosh` block displacement.
    Datamosh,
    /// `dot-cut` negative-space mask.
    DotCut,
    /// `folder-embroidery` stitch placement.
    FolderEmbroidery,
    /// `badge-trail` decaying samples.
    BadgeTrail,
    /// `text-reveal` deterministic front.
    TextReveal,
    /// `lego-reveal` bounded reveal front.
    LegoReveal,
    /// `word-stickers` seeded layout.
    WordStickers,
    /// `design-tiles` seeded layout.
    DesignTiles,
    /// `image-sphere` sampled projection.
    ImageSphere,
    /// `image-galaxy` sampled projection.
    ImageGalaxy,
    /// `artefakt-ascii` glyph density.
    ArtefaktAscii,
    /// `jackandai-pixelize` density field.
    JackandaiPixelize,
    /// `pixel-scan` reveal front.
    PixelScan,
    /// `minecraft-fire` fixed sprite field.
    MinecraftFire,
    /// `humandelta-tilefield` light field.
    HumandeltaTilefield,
    /// `kinetic-typography` tile displacement.
    KineticTypography,
    /// `ransom-note` seeded cutout choices.
    RansomNote,
}

impl RasterEffect {
    /// Returns the stable Vault slug.
    #[must_use]
    pub const fn slug(self) -> &'static str {
        match self {
            Self::PixelBrushes => "pixel-brushes",
            Self::Datamosh => "datamosh",
            Self::DotCut => "dot-cut",
            Self::FolderEmbroidery => "folder-embroidery",
            Self::BadgeTrail => "badge-trail",
            Self::TextReveal => "text-reveal",
            Self::LegoReveal => "lego-reveal",
            Self::WordStickers => "word-stickers",
            Self::DesignTiles => "design-tiles",
            Self::ImageSphere => "image-sphere",
            Self::ImageGalaxy => "image-galaxy",
            Self::ArtefaktAscii => "artefakt-ascii",
            Self::JackandaiPixelize => "jackandai-pixelize",
            Self::PixelScan => "pixel-scan",
            Self::MinecraftFire => "minecraft-fire",
            Self::HumandeltaTilefield => "humandelta-tilefield",
            Self::KineticTypography => "kinetic-typography",
            Self::RansomNote => "ransom-note",
        }
    }

    /// Finds the catalog row for this effect.
    #[must_use]
    pub fn contract(self) -> Option<&'static VaultPort> {
        catalog()
            .iter()
            .find(|port| port.slug == self.slug() && port.batch == VaultPortBatch::RasterFields)
    }
}

/// Stable bounded raster validation failures.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RasterError {
    /// A dimension or allocation budget is invalid.
    InvalidBounds,
    /// A sample or state count exceeds the accepted bound.
    OverCapacity,
    /// The elapsed delta is too large for deterministic progression.
    ElapsedOutOfRange,
    /// A resource generation does not match the accepted state.
    StaleResource,
    /// A logical pointer sample is outside normalized coordinates.
    InvalidPointer,
    /// The requested effect is not in the raster batch.
    UnknownEffect,
}

/// Validated dimensions and allocation budget for a raster model.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RasterConfig {
    width: u16,
    height: u16,
    max_samples: u32,
}

impl RasterConfig {
    /// Constructs a finite raster budget.
    pub fn new(width: u16, height: u16, max_samples: u32) -> Result<Self, RasterError> {
        if width == 0 || height == 0 || width > MAX_DIMENSION || height > MAX_DIMENSION {
            return Err(RasterError::InvalidBounds);
        }
        let area = u32::from(width)
            .checked_mul(u32::from(height))
            .ok_or(RasterError::InvalidBounds)?;
        if max_samples == 0 || max_samples > MAX_SAMPLES || max_samples < area {
            return Err(RasterError::OverCapacity);
        }
        Ok(Self {
            width,
            height,
            max_samples,
        })
    }

    /// Returns the accepted width.
    #[must_use]
    pub const fn width(self) -> u16 {
        self.width
    }

    /// Returns the accepted height.
    #[must_use]
    pub const fn height(self) -> u16 {
        self.height
    }

    /// Returns the accepted sample capacity.
    #[must_use]
    pub const fn max_samples(self) -> u32 {
        self.max_samples
    }
}

/// Caller-supplied normalized pointer sample.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RasterPointerSample {
    /// Horizontal position in 0..=1000 per mille.
    pub x_per_mille: u16,
    /// Vertical position in 0..=1000 per mille.
    pub y_per_mille: u16,
}

impl RasterPointerSample {
    /// Creates a normalized pointer sample.
    pub const fn new(x_per_mille: u16, y_per_mille: u16) -> Result<Self, RasterError> {
        if x_per_mille > 1_000 || y_per_mille > 1_000 {
            Err(RasterError::InvalidPointer)
        } else {
            Ok(Self {
                x_per_mille,
                y_per_mille,
            })
        }
    }
}

/// Caller-owned resource snapshot generation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct RasterResourceGeneration(u64);

impl RasterResourceGeneration {
    /// Creates a resource generation.
    #[must_use]
    pub const fn new(value: u64) -> Self {
        Self(value)
    }

    /// Returns the generation number.
    #[must_use]
    pub const fn get(self) -> u64 {
        self.0
    }
}

/// Accepted semantic raster state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RasterState {
    effect: RasterEffect,
    generation: RasterResourceGeneration,
    elapsed_millis: u64,
    progress_per_mille: u16,
    samples: u32,
    pointer: Option<RasterPointerSample>,
}

impl RasterState {
    /// Creates the initial state for a reviewed raster effect.
    pub fn new(
        effect: RasterEffect,
        generation: RasterResourceGeneration,
    ) -> Result<Self, RasterError> {
        if effect.contract().is_none() {
            return Err(RasterError::UnknownEffect);
        }
        Ok(Self {
            effect,
            generation,
            elapsed_millis: 0,
            progress_per_mille: 0,
            samples: 0,
            pointer: None,
        })
    }

    /// Returns the effect identity.
    #[must_use]
    pub const fn effect(self) -> RasterEffect {
        self.effect
    }

    /// Returns the accepted resource generation.
    #[must_use]
    pub const fn generation(self) -> RasterResourceGeneration {
        self.generation
    }

    /// Returns deterministic semantic progress.
    #[must_use]
    pub const fn progress_per_mille(self) -> u16 {
        self.progress_per_mille
    }

    /// Returns the accepted sample count.
    #[must_use]
    pub const fn samples(self) -> u32 {
        self.samples
    }

    /// Returns the last accepted pointer sample.
    #[must_use]
    pub const fn pointer(self) -> Option<RasterPointerSample> {
        self.pointer
    }

    /// Replaces a caller-owned resource generation without retaining resources.
    pub fn replace_generation(self, generation: RasterResourceGeneration) -> (Self, RasterIntent) {
        (
            Self { generation, ..self },
            RasterIntent::ResourceGenerationChanged(generation),
        )
    }
}

/// Logical interaction accepted by a raster reducer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RasterIntent {
    /// A normalized pointer sample was accepted.
    Pointer(RasterPointerSample),
    /// The caller requests a bounded stroke/sample.
    Sample,
    /// The caller requests a clear/reset.
    Clear,
    /// The resource generation changed at an application edge.
    ResourceGenerationChanged(RasterResourceGeneration),
}

/// Applies one explicit time/input step without host access.
pub fn reduce_raster(
    config: RasterConfig,
    state: RasterState,
    generation: RasterResourceGeneration,
    elapsed_millis: u32,
    seed: u64,
    intent: Option<RasterIntent>,
) -> Result<RasterState, RasterError> {
    if generation != state.generation {
        return Err(RasterError::StaleResource);
    }
    if elapsed_millis > MAX_ELAPSED_MILLIS {
        return Err(RasterError::ElapsedOutOfRange);
    }
    let _seed = seed;
    let samples = match intent {
        Some(RasterIntent::Sample) => state
            .samples
            .checked_add(1)
            .ok_or(RasterError::OverCapacity)?,
        Some(RasterIntent::Clear) => 0,
        Some(RasterIntent::Pointer(_pointer)) => state.samples,
        Some(RasterIntent::ResourceGenerationChanged(_)) | None => state.samples,
    };
    if samples > config.max_samples {
        return Err(RasterError::OverCapacity);
    }
    let next_elapsed = state
        .elapsed_millis
        .checked_add(u64::from(elapsed_millis))
        .ok_or(RasterError::ElapsedOutOfRange)?;
    // Clear restarts the animation clock too; otherwise the next step derives
    // the progress it just reset straight back from the old elapsed time.
    let cleared = matches!(intent, Some(RasterIntent::Clear));
    let progress = if cleared {
        0
    } else {
        u16::try_from(next_elapsed % 1_001).map_err(|_| RasterError::ElapsedOutOfRange)?
    };
    Ok(RasterState {
        elapsed_millis: if cleared { 0 } else { next_elapsed },
        progress_per_mille: progress,
        samples,
        pointer: match intent {
            Some(RasterIntent::Pointer(pointer)) => Some(pointer),
            _ => state.pointer,
        },
        ..state
    })
}

/// How a renderer reports a raster projection without claiming pixels.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RasterProjectionGrade {
    /// Shared semantic state only.
    SemanticOnly,
    /// Intentional terminal cell approximation.
    TerminalApproximation,
    /// A static fallback is available.
    StaticFallback,
    /// The target cannot perform the operation.
    Unsupported,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_raster_effect_has_a_catalog_contract() {
        let effects = [
            RasterEffect::PixelBrushes,
            RasterEffect::Datamosh,
            RasterEffect::DotCut,
            RasterEffect::FolderEmbroidery,
            RasterEffect::BadgeTrail,
            RasterEffect::TextReveal,
            RasterEffect::LegoReveal,
            RasterEffect::WordStickers,
            RasterEffect::DesignTiles,
            RasterEffect::ImageSphere,
            RasterEffect::ImageGalaxy,
            RasterEffect::ArtefaktAscii,
            RasterEffect::JackandaiPixelize,
            RasterEffect::PixelScan,
            RasterEffect::MinecraftFire,
            RasterEffect::HumandeltaTilefield,
            RasterEffect::KineticTypography,
            RasterEffect::RansomNote,
        ];
        assert!(
            effects
                .into_iter()
                .all(|effect| effect.contract().is_some())
        );
    }

    #[test]
    fn invalid_inputs_preserve_the_previous_state() {
        let config = RasterConfig::new(32, 16, 512).unwrap();
        let generation = RasterResourceGeneration::new(3);
        let state = RasterState::new(RasterEffect::PixelBrushes, generation).unwrap();
        assert_eq!(
            reduce_raster(config, state, RasterResourceGeneration::new(4), 1, 7, None),
            Err(RasterError::StaleResource)
        );
        assert_eq!(state.samples(), 0);
    }

    #[test]
    fn explicit_replay_is_deterministic() {
        let config = RasterConfig::new(32, 16, 512).unwrap();
        let generation = RasterResourceGeneration::new(1);
        let state = RasterState::new(RasterEffect::Datamosh, generation).unwrap();
        let left = reduce_raster(
            config,
            state,
            generation,
            17,
            42,
            Some(RasterIntent::Sample),
        )
        .unwrap();
        let right = reduce_raster(
            config,
            state,
            generation,
            17,
            42,
            Some(RasterIntent::Sample),
        )
        .unwrap();
        assert_eq!(left, right);
    }

    #[test]
    fn clear_restarts_progress_and_an_idle_step_keeps_it_at_zero() {
        let config = RasterConfig::new(32, 16, 512).unwrap();
        let generation = RasterResourceGeneration::new(1);
        let state = RasterState::new(RasterEffect::Datamosh, generation).unwrap();
        let running = reduce_raster(config, state, generation, 500, 7, None).unwrap();
        assert_eq!(running.progress_per_mille(), 500);

        let cleared =
            reduce_raster(config, running, generation, 0, 7, Some(RasterIntent::Clear)).unwrap();
        let idle = reduce_raster(config, cleared, generation, 0, 7, None).unwrap();

        assert_eq!(cleared.progress_per_mille(), 0);
        assert_eq!(idle.progress_per_mille(), 0);
    }
}
