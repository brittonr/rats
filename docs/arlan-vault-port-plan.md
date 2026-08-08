# Arlan Vault port plan

This plan is generated from the immutable `references/arlan-vault` snapshot and
the checked-in typed catalog. It is a contract and ownership inventory, not a
claim that the 39 visuals already have renderer parity.

## Snapshot gate

- 39 entries, 125 extracted source files, 16 detail routes.
- 20 media/font/image/audio/model URLs are inventoried but not vendored and are
  not covered by the source MIT indication.
- `references/arlan-vault/CHECKSUMS.sha256` is checked before any catalog use.
- Source adoption is recorded in
  [`source-adoption.tsv`](generated/arlan-vault/source-adoption.tsv); every
  source row is currently a conceptual adaptation with a reference citation.
  A future substantially copied region must retain the MIT notice.

## Ownership contract

Ratcore owns only bounded effect-specific semantics, stable IDs, validated
inputs, explicit elapsed time/seed, logical pointer intents, controlled state,
reduced-motion decisions, and content-free diagnostics. Subwayrat owns cell
quantization and terminal scheduling. Meteorite owns DOM/CSS/SVG/Canvas/WebGL,
measurement, resources, device lifecycle, and browser scheduling. Applications
own media/font/image/audio acquisition, authorization, persistence, revisions,
and effects. Ratzilla is a delivery path for the Ratatui projection, not a
second graphics adapter.

No row may introduce a generic scene IR, arbitrary property bag, renderer
handle, shared pixel buffer, ambient clock/RNG, resource loader, or downstream
application authority.

## Batch partition

| Batch | Count | Stable IDs |
|---|---:|---|
| raster-fields | 18 | pixel-brushes, datamosh, dot-cut, folder-embroidery, badge-trail, text-reveal, lego-reveal, word-stickers, design-tiles, image-sphere, image-galaxy, artefakt-ascii, jackandai-pixelize, pixel-scan, minecraft-fire, humandelta-tilefield, kinetic-typography, ransom-note |
| material-effects | 12 | glitch-word, ai-lights, siri-wave, fade-motion, chrome, blur-glow, blur-reveal, gold-scar, chroma-glow, emboss, sandbox, midjourney |
| interactive-components | 9 | liquid-ui, squircle, cursors, typer, color-depth, ghosty-reveal, dia-gradient, vector-editor, amo |

## Generated contract tables

- [`port-catalog.tsv`](generated/arlan-vault/port-catalog.tsv) records every
  row's semantic inputs, state, explicit time/seed, logical interactions,
  resources, capabilities, reduced motion, terminal divergence, evidence
  target, and owner.
- [`evidence.tsv`](generated/arlan-vault/evidence.tsv) keeps semantic,
  approximated, compile-only, and runtime grades separate. The initial grade is
  semantic-only until an exact target receipt exists.
- `tools/check-arlan-vault-port-catalog.sh` rejects snapshot drift, missing or
  duplicate rows, cross-batch assignment, stale source checksums, conflated
  asset rights, and forbidden shared authority.

## Evidence policy

A deterministic semantic fixture is not a browser runtime receipt. A terminal
cell approximation is not browser visual parity. Each later batch must add its
own defining behavior, malformed fixture, resource fallback, accessibility and
reduced-motion path, target-specific adapter, and matching evidence before its
row can advance. The final showcase change must join these rows without hiding
unsupported states.

## Per-entry source and contract index

| ID | Slug | Batch | Source files | Current grade |
|---|---|---|---|---|
| `vault.ai-lights` | `ai-lights` | `material-effects` | `ai-lights/mask.ts, ai-lights/use-ai-lights.ts, ai-lights/RimGlow.tsx, ai-lights/variants.tsx, ai-lights/AiLightsCard.tsx` | semantic-only |
| `vault.amo` | `amo` | `interactive-components` | `hover-video/HoverVideoButton.tsx, app/lib/video-sources.ts` | semantic-only |
| `vault.artefakt-ascii` | `artefakt-ascii` | `raster-fields` | `ascii-wordmark/shaders.ts, ascii-wordmark/atlas.ts, ascii-wordmark/word-points.ts, ascii-wordmark/renderer.ts` | semantic-only |
| `vault.badge-trail` | `badge-trail` | `raster-fields` | `badge-trail/badges.ts, badge-trail/BadgeTrailCard.tsx` | semantic-only |
| `vault.blur-glow` | `blur-glow` | `material-effects` | `blur-glow/params.ts, blur-glow/text-mask.ts, blur-glow/shaders.ts, blur-glow/engine.ts` | semantic-only |
| `vault.blur-reveal` | `blur-reveal` | `material-effects` | `blur-reveal/panels.ts, blur-reveal/text-texture.ts, blur-reveal/reveal-shader.ts, blur-reveal/gl.ts, blur-reveal/engine.ts` | semantic-only |
| `vault.chroma-glow` | `chroma-glow` | `material-effects` | `chroma/params.ts, chroma/text-mask.ts, chroma/shaders.ts, chroma/engine.ts, chroma/playground.tsx` | semantic-only |
| `vault.chrome` | `chrome` | `material-effects` | `chrome/params.ts, chrome/text-mask.ts, chrome/shaders.ts, chrome/engine.ts` | semantic-only |
| `vault.color-depth` | `color-depth` | `interactive-components` | `color-depth/standalone/color-depth.css, color-depth/standalone/color-depth.html, color-depth/standalone/color-depth.js, color-depth/standalone/SKILL.md` | semantic-only |
| `vault.cursors` | `cursors` | `interactive-components` | `cursors/FrostedWord.tsx, cursors/engine.ts` | semantic-only |
| `vault.datamosh` | `datamosh` | `raster-fields` | `datamosh/engine.ts, datamosh/DatamoshCard.tsx` | semantic-only |
| `vault.design-tiles` | `design-tiles` | `raster-fields` | `design-tiles/palette.ts, design-tiles/engine.ts` | semantic-only |
| `vault.dia-gradient` | `dia-gradient` | `interactive-components` | `dia-gradient/standalone/DiaGradient.tsx, dia-gradient/standalone/PeakedGradient.tsx, dia-gradient/standalone/DodgeGradient.tsx` | semantic-only |
| `vault.dot-cut` | `dot-cut` | `raster-fields` | `dotcut/scenes.ts, dotcut/engine.ts` | semantic-only |
| `vault.emboss` | `emboss` | `material-effects` | `emboss/params.ts, emboss/content-mask.ts, emboss/pg-shader.ts, emboss/pg-engine.ts, emboss/playground.tsx` | semantic-only |
| `vault.fade-motion` | `fade-motion` | `material-effects` | `smear/shaders.ts, smear/text-mask.ts, smear/engine.ts, smear/SmearCard.tsx` | semantic-only |
| `vault.folder-embroidery` | `folder-embroidery` | `raster-fields` | `folder-embroidery/patches.ts, folder-embroidery/scene.ts, folder-embroidery/shaders.ts, folder-embroidery/engine.ts` | semantic-only |
| `vault.ghosty-reveal` | `ghosty-reveal` | `interactive-components` | `ghosty-reveal/standalone/GhostReveal.tsx` | semantic-only |
| `vault.glitch-word` | `glitch-word` | `material-effects` | `glitch-word/engine.ts, glitch-word/GlitchWordCard.tsx` | semantic-only |
| `vault.gold-scar` | `gold-scar` | `material-effects` | `gold-scar/engine.ts` | semantic-only |
| `vault.humandelta-tilefield` | `humandelta-tilefield` | `raster-fields` | `tile-field/engine.ts` | semantic-only |
| `vault.image-galaxy` | `image-galaxy` | `raster-fields` | `image-galaxy/engine.ts` | semantic-only |
| `vault.image-sphere` | `image-sphere` | `raster-fields` | `image-sphere/engine.ts` | semantic-only |
| `vault.jackandai-pixelize` | `jackandai-pixelize` | `raster-fields` | `pixel-field/engine.ts` | semantic-only |
| `vault.kinetic-typography` | `kinetic-typography` | `raster-fields` | `kinetic-a/engine.ts, kinetic-a/KineticACard.tsx` | semantic-only |
| `vault.lego-reveal` | `lego-reveal` | `raster-fields` | `lego/shaders.ts, lego/engine.ts` | semantic-only |
| `vault.liquid-ui` | `liquid-ui` | `interactive-components` | `liquid/sdf.ts, liquid/marching-squares.ts, liquid/engine.ts, liquid/LiquidGroup.tsx, liquid/LiquidCard.tsx, liquid/scenes.tsx, liquid/playground.tsx` | semantic-only |
| `vault.midjourney` | `midjourney` | `material-effects` | `swirl/playground.tsx, swirl/experiments.tsx, swirl/controls.tsx, swirl/use-swirl-stage.ts, swirl/renderer.ts, swirl/glyph-atlas.ts, swirl/vortex-field.ts, swirl/trail-field.ts, swirl/crt-pass.ts, swirl/block-font.ts, swirl/figlet-fonts.ts, swirl/resolver.ts, swirl/color.ts, swirl/default-text.ts, swirl/experiment-stage.tsx` | semantic-only |
| `vault.minecraft-fire` | `minecraft-fire` | `raster-fields` | `fire-field/engine.ts` | semantic-only |
| `vault.pixel-brushes` | `pixel-brushes` | `raster-fields` | `pixel-brush/brushes.ts, pixel-brush/engine.ts, pixel-brush/PixelBrushCard.tsx` | semantic-only |
| `vault.pixel-scan` | `pixel-scan` | `raster-fields` | `pixel-scan/engine.ts` | semantic-only |
| `vault.ransom-note` | `ransom-note` | `raster-fields` | `ransom/manifest.ts, ransom/RansomLine.tsx, ransom/RansomNoteCard.tsx, ransom/playground.tsx` | semantic-only |
| `vault.sandbox` | `sandbox` | `material-effects` | `sandbox/shaders.ts, sandbox/glyphs.ts, sandbox/standalone/SymbolsEffect.ts` | semantic-only |
| `vault.siri-wave` | `siri-wave` | `material-effects` | `siri-wave/shaders.ts, siri-wave/audio.ts, siri-wave/engine.ts` | semantic-only |
| `vault.squircle` | `squircle` | `interactive-components` | `squircle/superellipse.ts, squircle/tokens.ts, squircle/Squircle.tsx, squircle/parts.tsx, squircle/playground.tsx` | semantic-only |
| `vault.text-reveal` | `text-reveal` | `raster-fields` | `text-reveal/reveal-gl.ts, text-reveal/TextRevealCard.tsx` | semantic-only |
| `vault.typer` | `typer` | `interactive-components` | `typer/standalone/typer.ts, typer/standalone/typer.css, typer/standalone/typer.html` | semantic-only |
| `vault.vector-editor` | `vector-editor` | `interactive-components` | `svg-editor/standalone/types.ts, svg-editor/standalone/parse.ts, svg-editor/standalone/FigmaFrame.tsx, svg-editor/standalone/VectorEditor.tsx` | semantic-only |
| `vault.word-stickers` | `word-stickers` | `raster-fields` | `word-stickers/stickers.ts, word-stickers/sticker-render.ts, word-stickers/engine.ts` | semantic-only |
