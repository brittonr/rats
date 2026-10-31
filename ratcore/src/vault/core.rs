//! Static, renderer-neutral Arlan Vault port contract.
//!
//! The catalog is intentionally descriptive: it records bounded ownership and
//! evidence obligations without becoming a scene graph or acquiring resources.

mod interactive;
mod material;
mod raster;
pub use interactive::*;
pub use material::*;
pub use raster::*;

/// Whether a cell with reveal `threshold` is shown at progress `p` (0.0..=1.0).
///
/// Seeded noise perturbs thresholds, so a plain `threshold <= p` would hide
/// perturbed cells at full progress and show others before the reveal starts.
/// Progress 0 shows nothing and full progress shows everything.
fn is_revealed(p: f64, threshold: f64) -> bool {
    p >= 1.0 || (p > 0.0 && threshold <= p)
}

/// The implementation batch owning one Vault port.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum VaultPortBatch {
    /// Stamp, tile, sampled-image, and particle semantics.
    RasterFields,
    /// Material, shader, typography, and multipass semantics.
    MaterialEffects,
    /// Controlled geometry and interaction semantics.
    InteractiveComponents,
}

/// Evidence grade currently recorded for a port.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum VaultEvidenceGrade {
    /// Only the bounded semantic contract is recorded.
    SemanticOnly,
    /// Terminal output is an intentional cell approximation.
    Approximated,
    /// The target compiles but has no runtime receipt.
    CompileOnly,
    /// A deterministic renderer artifact exists.
    Snapshot,
    /// A matching mounted runtime receipt exists.
    Runtime,
    /// The target cannot perform the operation.
    Unsupported,
}

/// One complete Vault port-contract row.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VaultPort {
    /// Stable `vault.<slug>` identity.
    pub id: &'static str,
    /// Reference snapshot slug.
    pub slug: &'static str,
    /// Owning implementation batch.
    pub batch: VaultPortBatch,
    /// Reference source paths, relative to `references/arlan-vault/entries`.
    pub source_paths: &'static str,
    /// Bounded semantic input inventory.
    pub inputs: &'static str,
    /// Bounded mutable-state inventory.
    pub state: &'static str,
    /// Explicit time and entropy inputs.
    pub time_and_seed: &'static str,
    /// Logical interaction facts.
    pub pointer_intents: &'static str,
    /// Caller/renderer supplied resources.
    pub resources: &'static str,
    /// Required renderer capability facts.
    pub capabilities: &'static str,
    /// Reduced-motion/static decision.
    pub reduced_motion: &'static str,
    /// Honest terminal divergence or fallback.
    pub terminal_degradation: &'static str,
    /// Required evidence target.
    pub evidence_target: &'static str,
    /// Authority owner for acquisition and effects.
    pub owner: &'static str,
    /// Source adaptation class.
    pub adaptation_class: &'static str,
    /// Source notice disposition.
    pub notice_disposition: &'static str,
    /// Initial evidence grade; this does not claim runtime parity.
    pub evidence_grade: VaultEvidenceGrade,
}

const RASTER_INPUTS: &str = "viewport;elapsed_ms;seed;logical_pointer;resource_snapshot";
const RASTER_STATE: &str = "bounded field or tile state";
const RASTER_TIME: &str = "caller elapsed_ms and seed; no clock or RNG";
const RASTER_POINTER: &str = "normalized logical pointer/stroke intent";
const RASTER_RESOURCES: &str = "caller-supplied image/font/glyph/sprite facts";
const RASTER_CAPS: &str = "terminal-cells;canvas;reduced-motion";
const RASTER_MOTION: &str = "static completion or snap; hidden fields quiesce";
const RASTER_TERMINAL: &str = "cell approximation, static fallback, or unsupported";
const RASTER_EVIDENCE: &str = "semantic fixture;Rat snapshot;mounted Canvas where selected";
const MATERIAL_INPUTS: &str = "closed parameters;elapsed_ms;seed;logical_pointer;content_revision";
const MATERIAL_STATE: &str = "bounded progression, trails, bands, or material controls";
const MATERIAL_TIME: &str = "caller elapsed_ms and seed; no clock or RNG";
const MATERIAL_POINTER: &str = "normalized logical pointer intent";
const MATERIAL_RESOURCES: &str = "caller-supplied mask/font/audio/model/media facts";
const MATERIAL_CAPS: &str = "css-svg;canvas;webgl;terminal-cells;reduced-motion";
const MATERIAL_MOTION: &str = "static material description or deterministic snap";
const MATERIAL_TERMINAL: &str = "semantic/cell approximation or unsupported; never GPU parity";
const MATERIAL_EVIDENCE: &str =
    "semantic fixture;terminal fallback;exact mounted WebGL/CSS where selected";
const INTERACTIVE_INPUTS: &str = "validated geometry;caller snapshot;logical input;elapsed_ms";
const INTERACTIVE_STATE: &str = "bounded controlled state and derived geometry";
const INTERACTIVE_TIME: &str = "caller elapsed_ms; no ambient clock";
const INTERACTIVE_POINTER: &str = "logical pointer, keyboard, focus, and typed intent";
const INTERACTIVE_RESOURCES: &str = "caller-owned text, document, poster, and media facts";
const INTERACTIVE_CAPS: &str = "focus;keyboard;pointer;css-svg;terminal-cells;reduced-motion";
const INTERACTIVE_MOTION: &str = "static state;keyboard path;poster or description";
const INTERACTIVE_TERMINAL: &str =
    "effect-specific cell/static fallback; visual divergence is explicit";
const INTERACTIVE_EVIDENCE: &str =
    "semantic fixture;pointer/keyboard replay;target runtime where selected";

/// The reviewed 39-entry catalog.
#[must_use]
pub const fn catalog() -> &'static [VaultPort] {
    &PORTS
}

/// Validates exact batch counts, stable IDs, and bounded contract fields.
#[must_use]
pub fn validate_catalog() -> Vec<&'static str> {
    let mut issues = Vec::new();
    let mut raster = 0_u16;
    let mut material = 0_u16;
    let mut interactive = 0_u16;
    let ports = catalog();
    if ports.len() != 39 {
        issues.push("catalog must contain exactly 39 rows");
    }
    for (index, port) in ports.iter().enumerate() {
        if !port.id.starts_with("vault.") || port.slug.is_empty() {
            issues.push("port ID must be vault.<slug>");
        }
        if ports[..index].iter().any(|previous| previous.id == port.id) {
            issues.push("port IDs must be unique");
        }
        if port.source_paths.is_empty()
            || port.inputs.is_empty()
            || port.state.is_empty()
            || port.time_and_seed.is_empty()
            || port.pointer_intents.is_empty()
            || port.resources.is_empty()
            || port.capabilities.is_empty()
            || port.reduced_motion.is_empty()
            || port.terminal_degradation.is_empty()
            || port.evidence_target.is_empty()
            || port.owner.is_empty()
            || port.adaptation_class.is_empty()
            || port.notice_disposition.is_empty()
        {
            issues.push("port contract fields must be non-empty");
        }
        match port.batch {
            VaultPortBatch::RasterFields => raster += 1,
            VaultPortBatch::MaterialEffects => material += 1,
            VaultPortBatch::InteractiveComponents => interactive += 1,
        }
    }
    if raster != 18 || material != 12 || interactive != 9 {
        issues.push("batch partition must be 18/12/9");
    }
    issues
}

const fn raster(id: &'static str, slug: &'static str, source_paths: &'static str) -> VaultPort {
    VaultPort {
        id,
        slug,
        batch: VaultPortBatch::RasterFields,
        source_paths,
        inputs: RASTER_INPUTS,
        state: RASTER_STATE,
        time_and_seed: RASTER_TIME,
        pointer_intents: RASTER_POINTER,
        resources: RASTER_RESOURCES,
        capabilities: RASTER_CAPS,
        reduced_motion: RASTER_MOTION,
        terminal_degradation: RASTER_TERMINAL,
        evidence_target: RASTER_EVIDENCE,
        owner: "application resources;Ratcore semantics;renderer paint/scheduling",
        adaptation_class: "concept",
        notice_disposition: "cite MIT reference;assets remain separate",
        evidence_grade: VaultEvidenceGrade::SemanticOnly,
    }
}

const fn material(id: &'static str, slug: &'static str, source_paths: &'static str) -> VaultPort {
    VaultPort {
        id,
        slug,
        batch: VaultPortBatch::MaterialEffects,
        source_paths,
        inputs: MATERIAL_INPUTS,
        state: MATERIAL_STATE,
        time_and_seed: MATERIAL_TIME,
        pointer_intents: MATERIAL_POINTER,
        resources: MATERIAL_RESOURCES,
        capabilities: MATERIAL_CAPS,
        reduced_motion: MATERIAL_MOTION,
        terminal_degradation: MATERIAL_TERMINAL,
        evidence_target: MATERIAL_EVIDENCE,
        owner: "application resources;Ratcore semantics;Meteorite graphics;Subwayrat fallback",
        adaptation_class: "concept",
        notice_disposition: "cite MIT reference;shader/media rights remain separate",
        evidence_grade: VaultEvidenceGrade::SemanticOnly,
    }
}

const fn interactive(
    id: &'static str,
    slug: &'static str,
    source_paths: &'static str,
) -> VaultPort {
    VaultPort {
        id,
        slug,
        batch: VaultPortBatch::InteractiveComponents,
        source_paths,
        inputs: INTERACTIVE_INPUTS,
        state: INTERACTIVE_STATE,
        time_and_seed: INTERACTIVE_TIME,
        pointer_intents: INTERACTIVE_POINTER,
        resources: INTERACTIVE_RESOURCES,
        capabilities: INTERACTIVE_CAPS,
        reduced_motion: INTERACTIVE_MOTION,
        terminal_degradation: INTERACTIVE_TERMINAL,
        evidence_target: INTERACTIVE_EVIDENCE,
        owner: "caller authority;Ratcore reducer;renderer layout/paint/lifecycle",
        adaptation_class: "concept",
        notice_disposition: "cite MIT reference;media rights remain separate",
        evidence_grade: VaultEvidenceGrade::SemanticOnly,
    }
}

const PORTS: [VaultPort; 39] = [
    material(
        "vault.ai-lights",
        "ai-lights",
        "ai-lights/mask.ts|ai-lights/use-ai-lights.ts|ai-lights/RimGlow.tsx|ai-lights/variants.tsx|ai-lights/AiLightsCard.tsx",
    ),
    interactive(
        "vault.amo",
        "amo",
        "hover-video/HoverVideoButton.tsx|app/lib/video-sources.ts",
    ),
    raster(
        "vault.artefakt-ascii",
        "artefakt-ascii",
        "ascii-wordmark/shaders.ts|ascii-wordmark/atlas.ts|ascii-wordmark/word-points.ts|ascii-wordmark/renderer.ts",
    ),
    raster(
        "vault.badge-trail",
        "badge-trail",
        "badge-trail/badges.ts|badge-trail/BadgeTrailCard.tsx",
    ),
    material(
        "vault.blur-glow",
        "blur-glow",
        "blur-glow/params.ts|blur-glow/text-mask.ts|blur-glow/shaders.ts|blur-glow/engine.ts",
    ),
    material(
        "vault.blur-reveal",
        "blur-reveal",
        "blur-reveal/panels.ts|blur-reveal/text-texture.ts|blur-reveal/reveal-shader.ts|blur-reveal/gl.ts|blur-reveal/engine.ts",
    ),
    material(
        "vault.chroma-glow",
        "chroma-glow",
        "chroma/params.ts|chroma/text-mask.ts|chroma/shaders.ts|chroma/engine.ts|chroma/playground.tsx",
    ),
    material(
        "vault.chrome",
        "chrome",
        "chrome/params.ts|chrome/text-mask.ts|chrome/shaders.ts|chrome/engine.ts",
    ),
    interactive(
        "vault.color-depth",
        "color-depth",
        "color-depth/standalone/color-depth.css|color-depth/standalone/color-depth.html|color-depth/standalone/color-depth.js|color-depth/standalone/SKILL.md",
    ),
    interactive(
        "vault.cursors",
        "cursors",
        "cursors/FrostedWord.tsx|cursors/engine.ts",
    ),
    raster(
        "vault.datamosh",
        "datamosh",
        "datamosh/engine.ts|datamosh/DatamoshCard.tsx",
    ),
    raster(
        "vault.design-tiles",
        "design-tiles",
        "design-tiles/palette.ts|design-tiles/engine.ts",
    ),
    interactive(
        "vault.dia-gradient",
        "dia-gradient",
        "dia-gradient/standalone/DiaGradient.tsx|dia-gradient/standalone/PeakedGradient.tsx|dia-gradient/standalone/DodgeGradient.tsx",
    ),
    raster(
        "vault.dot-cut",
        "dot-cut",
        "dotcut/scenes.ts|dotcut/engine.ts",
    ),
    material(
        "vault.emboss",
        "emboss",
        "emboss/params.ts|emboss/content-mask.ts|emboss/pg-shader.ts|emboss/pg-engine.ts|emboss/playground.tsx",
    ),
    material(
        "vault.fade-motion",
        "fade-motion",
        "smear/shaders.ts|smear/text-mask.ts|smear/engine.ts|smear/SmearCard.tsx",
    ),
    raster(
        "vault.folder-embroidery",
        "folder-embroidery",
        "folder-embroidery/patches.ts|folder-embroidery/scene.ts|folder-embroidery/shaders.ts|folder-embroidery/engine.ts",
    ),
    interactive(
        "vault.ghosty-reveal",
        "ghosty-reveal",
        "ghosty-reveal/standalone/GhostReveal.tsx",
    ),
    material(
        "vault.glitch-word",
        "glitch-word",
        "glitch-word/engine.ts|glitch-word/GlitchWordCard.tsx",
    ),
    material("vault.gold-scar", "gold-scar", "gold-scar/engine.ts"),
    raster(
        "vault.humandelta-tilefield",
        "humandelta-tilefield",
        "tile-field/engine.ts",
    ),
    raster(
        "vault.image-galaxy",
        "image-galaxy",
        "image-galaxy/engine.ts",
    ),
    raster(
        "vault.image-sphere",
        "image-sphere",
        "image-sphere/engine.ts",
    ),
    raster(
        "vault.jackandai-pixelize",
        "jackandai-pixelize",
        "pixel-field/engine.ts",
    ),
    raster(
        "vault.kinetic-typography",
        "kinetic-typography",
        "kinetic-a/engine.ts|kinetic-a/KineticACard.tsx",
    ),
    raster(
        "vault.lego-reveal",
        "lego-reveal",
        "lego/shaders.ts|lego/engine.ts",
    ),
    interactive(
        "vault.liquid-ui",
        "liquid-ui",
        "liquid/sdf.ts|liquid/marching-squares.ts|liquid/engine.ts|liquid/LiquidGroup.tsx|liquid/LiquidCard.tsx|liquid/scenes.tsx|liquid/playground.tsx",
    ),
    material(
        "vault.midjourney",
        "midjourney",
        "swirl/playground.tsx|swirl/experiments.tsx|swirl/controls.tsx|swirl/use-swirl-stage.ts|swirl/renderer.ts|swirl/glyph-atlas.ts|swirl/vortex-field.ts|swirl/trail-field.ts|swirl/crt-pass.ts|swirl/block-font.ts|swirl/figlet-fonts.ts|swirl/resolver.ts|swirl/color.ts|swirl/default-text.ts|swirl/experiment-stage.tsx",
    ),
    raster(
        "vault.minecraft-fire",
        "minecraft-fire",
        "fire-field/engine.ts",
    ),
    raster(
        "vault.pixel-brushes",
        "pixel-brushes",
        "pixel-brush/brushes.ts|pixel-brush/engine.ts|pixel-brush/PixelBrushCard.tsx",
    ),
    raster("vault.pixel-scan", "pixel-scan", "pixel-scan/engine.ts"),
    raster(
        "vault.ransom-note",
        "ransom-note",
        "ransom/manifest.ts|ransom/RansomLine.tsx|ransom/RansomNoteCard.tsx|ransom/playground.tsx",
    ),
    material(
        "vault.sandbox",
        "sandbox",
        "sandbox/shaders.ts|sandbox/glyphs.ts|sandbox/standalone/SymbolsEffect.ts",
    ),
    material(
        "vault.siri-wave",
        "siri-wave",
        "siri-wave/shaders.ts|siri-wave/audio.ts|siri-wave/engine.ts",
    ),
    interactive(
        "vault.squircle",
        "squircle",
        "squircle/superellipse.ts|squircle/tokens.ts|squircle/Squircle.tsx|squircle/parts.tsx|squircle/playground.tsx",
    ),
    raster(
        "vault.text-reveal",
        "text-reveal",
        "text-reveal/reveal-gl.ts|text-reveal/TextRevealCard.tsx",
    ),
    interactive(
        "vault.typer",
        "typer",
        "typer/standalone/typer.ts|typer/standalone/typer.css|typer/standalone/typer.html",
    ),
    interactive(
        "vault.vector-editor",
        "vector-editor",
        "svg-editor/standalone/types.ts|svg-editor/standalone/parse.ts|svg-editor/standalone/FigmaFrame.tsx|svg-editor/standalone/VectorEditor.tsx",
    ),
    raster(
        "vault.word-stickers",
        "word-stickers",
        "word-stickers/stickers.ts|word-stickers/sticker-render.ts|word-stickers/engine.ts",
    ),
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalog_has_the_reviewed_partition() {
        assert!(validate_catalog().is_empty());
        assert_eq!(
            catalog()
                .iter()
                .filter(|port| port.batch == VaultPortBatch::RasterFields)
                .count(),
            18
        );
        assert_eq!(
            catalog()
                .iter()
                .filter(|port| port.batch == VaultPortBatch::MaterialEffects)
                .count(),
            12
        );
        assert_eq!(
            catalog()
                .iter()
                .filter(|port| port.batch == VaultPortBatch::InteractiveComponents)
                .count(),
            9
        );
    }

    #[test]
    fn catalog_has_no_renderer_authority_in_shared_contract() {
        for port in catalog() {
            assert!(!port.inputs.contains("DOM"));
            assert!(!port.inputs.contains("Canvas"));
            assert!(!port.inputs.contains("WebGL"));
            assert!(!port.resources.contains("handle"));
            assert!(!port.resources.contains("clock"));
        }
    }
}
