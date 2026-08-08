# Arlan Vault Material Effects Specification

## Purpose

Defines bounded semantic models, Rust/WASM graphics adapters, and honest
terminal fallbacks for the 12 shader/material Vault entries.

## ADDED Requirements

### Requirement: Complete material effect batch

r[arlan_vault_material_ports.entries] The system SHALL implement the catalogued defining behavior for exactly `glitch-word`, `ai-lights`, `siri-wave`, `fade-motion`, `chrome`, `blur-glow`, `blur-reveal`, `gold-scar`, `chroma-glow`, `emboss`, `sandbox`, and `midjourney` as attributed Rust-hosted ports with one stable fixture and support row per entry.

#### Scenario: Effect identity requires its defining behavior

r[arlan_vault_material_ports.entries.scenario]
- GIVEN a component shares a title or generic animation with a Vault entry but lacks its reviewed material/control behavior, source mapping, fixture, fallback, or evidence
- WHEN completion is evaluated
- THEN the exact slug MUST remain incomplete and MUST NOT borrow another effect's support status.

### Requirement: Bounded material semantics

r[arlan_vault_material_ports.model] Shared material state MUST use closed validated controls, finite pass/texture/dimension/particle/glyph/trail budgets, explicit time/seed/pointer/content-revision inputs, pure progression, capability requirements, reduced-motion policy, and stable diagnostics without containing shader text, graphics commands, resource handles, or backend errors.

#### Scenario: Invalid material request fails before allocation

r[arlan_vault_material_ports.model.scenario]
- GIVEN controls are non-finite or out of range, budgets overflow, content is stale, or required capabilities are unavailable
- WHEN admission and projection run
- THEN they MUST return deterministic bounded diagnostics before a shader, texture, framebuffer, model, font, audio source, or animation loop is created.

### Requirement: Meteorite-owned graphics adapter

r[arlan_vault_material_ports.web_adapter] Meteorite MUST own Canvas/WebGL/CSS/SVG selection, shader compile/link, text masks, graphics resources, browser frame/resize/visibility/context lifecycle, and teardown; it MUST consume only accepted effect-specific semantics and MUST NOT expose arbitrary caller-supplied shaders.

#### Scenario: Context loss preserves shared state

r[arlan_vault_material_ports.web_adapter.scenario]
- GIVEN a mounted effect loses its graphics context or shader setup fails
- WHEN the Meteorite adapter handles the event
- THEN it MUST stop scheduling, release or invalidate renderer resources, preserve accepted semantic state, expose a stable fallback diagnostic without unrestricted driver text, and restore only after fresh capability/resource validation.

### Requirement: Honest Subwayrat material fallback

r[arlan_vault_material_ports.terminal_fallback] Subwayrat MAY provide deterministic cell/glyph/color approximations or static descriptions for material effects, but every target row MUST identify approximated, static-only, or unsupported operations and MUST NOT claim blur, bloom, blending, refraction, 3D, shader, or pixel parity from terminal output.

#### Scenario: Cell approximation remains an approximation

r[arlan_vault_material_ports.terminal_fallback.scenario]
- GIVEN a Ratatui fixture represents glitch, trails, glow, reveal, CRT, or material lighting with cells
- WHEN evidence is summarized
- THEN semantic identity and controls MAY be shared, but exact visual/GPU support MUST remain false and every omitted operation MUST retain a divergence reason and next action.

### Requirement: Material resource and host-effect boundary

r[arlan_vault_material_ports.resources] Shader assets and translated source MUST retain applicable notices, while images, models, audio, fonts, glyph atlases, video, uploads, export, and recording MUST remain renderer/application-owned with supplied bounded capability/content facts and typed intents at reusable boundaries.

#### Scenario: Media effect cannot self-authorize

r[arlan_vault_material_ports.resources.scenario]
- GIVEN `gold-scar`, `sandbox`, `siri-wave`, `midjourney`, or another effect needs media, audio, fonts, or user content
- WHEN reusable logic evaluates it
- THEN it MUST neither acquire nor persist the resource nor execute playback/import/export/recording, and denial or absence MUST yield a static fallback or explicit unsupported reason.

### Requirement: Material motion and accessibility behavior

r[arlan_vault_material_ports.accessibility] Material ports MUST provide deterministic reduced-motion/static behavior, stop unnecessary hidden/lost loops, hide decorative output from semantics, and expose labelled keyboard-operable controls and concise descriptions for meaningful state.

#### Scenario: Static fallback is usable

r[arlan_vault_material_ports.accessibility.scenario]
- GIVEN reduced motion, graphics denial, or a non-visual accessibility consumer
- WHEN the component is presented
- THEN its identity, description, accepted controls/state, and diagnostics MUST remain available without requiring the animated shader output.

### Requirement: Material port verification

r[arlan_vault_material_ports.verification] Completion MUST include all 12 source/notice mappings, defining and malformed fixtures, budget tests, shader-source checks, exact-target mounted browser receipts, lifecycle/context-loss/cleanup checks, Ratatui fallback artifacts, reduced-motion/accessibility evidence, support rows, dependency audits, package checks, docs, and Cairn gates.

#### Scenario: Compile evidence cannot claim GPU execution

r[arlan_vault_material_ports.verification.scenario]
- GIVEN Rust/WASM and shader source compile successfully
- WHEN a runtime support row is promoted
- THEN a fresh matching mounted-browser receipt MUST show the exact adapter path and capability profile; otherwise status MUST remain compile-only or unproven.
