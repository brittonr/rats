## Phase 1: Material contracts and graphics shell

- [x] [serial] r[arlan_vault_material_ports.model] Add closed validated material controls, explicit time/seed/pointer/content inputs, pass/texture/particle/trail budgets, capability selection, reduced-motion decisions, and content-free diagnostics.
- [x] [parallel] r[arlan_vault_material_ports.model.scenario] Test non-finite controls, excessive dimensions/passes/resources, stale content, unsupported capabilities, deterministic progression, and rejection before graphics allocation.
- [x] [serial] r[arlan_vault_material_ports.web_adapter] Add a lifecycle-safe Meteorite graphics shell for checked shader setup, Canvas/text-mask facts, frame scheduling, resize, visibility, context loss/restore, bounded diagnostics, and idempotent teardown.
- [x] [serial] r[arlan_vault_material_ports.terminal_fallback] Add reviewed Subwayrat approximation/static/unsupported adapters with explicit capability and evidence grades.

## Phase 2: Typography, light, trail, and reveal effects

- [x] [parallel] r[arlan_vault_material_ports.entries] Port `glitch-word` with deterministic burst/channel displacement semantics and a terminal glyph-corruption approximation.
- [x] [parallel] r[arlan_vault_material_ports.entries] Port `ai-lights` with closed component variants, rim-light parameters, and CSS/Canvas projection owned by Meteorite.
- [x] [parallel] r[arlan_vault_material_ports.entries] Port `siri-wave` with finite ribbon bands and supplied audio-level facts, never ambient microphone/audio acquisition.
- [x] [parallel] r[arlan_vault_material_ports.entries] Port `fade-motion` with bounded trail history and deterministic smear progression.
- [x] [parallel] r[arlan_vault_material_ports.entries] Port `blur-glow` and `blur-reveal` with finite pass/radius budgets, renderer-produced masks, and static/reveal fallbacks.

## Phase 3: Materials and resource-sensitive effects

- [x] [parallel] r[arlan_vault_material_ports.entries] Port `chrome`, `chroma-glow`, and `emboss` with validated light/material parameters, bounded passes, and explicit terminal divergence.
- [x] [parallel] r[arlan_vault_material_ports.entries] Port `gold-scar` with supplied model/audio capability facts, bounded interaction state, and application-authorized audio intents.
- [x] [parallel] r[arlan_vault_material_ports.entries] Port `sandbox` with finite threshold/glyph/color controls over an application-authorized media snapshot; keep import, export, and recording effects application-owned.
- [x] [parallel] r[arlan_vault_material_ports.entries] Port `midjourney` with bounded text/glyph counts, supplied atlas facts, deterministic vortex/morph/CRT progression, and no shared font acquisition.
- [x] [serial] r[arlan_vault_material_ports.resources] Audit shader and source adaptation notices and prove media/model/font/audio/upload acquisition, authorization, caching, persistence, and cleanup stay outside Ratcore.

## Phase 4: Accessibility, evidence, and gates

- [x] [parallel] r[arlan_vault_material_ports.accessibility] Add effect descriptions, labelled keyboard-operable controls, decorative semantics, deterministic static/reduced-motion paths, and quiescent hidden/lost scheduling.
- [x] [parallel] r[arlan_vault_material_ports.web_adapter.scenario] Add exact-target mounted browser tests for representative Canvas paint, checked shader setup, context-loss/restore events, reduced motion, denial, and cleanup without exposing driver text; retain multipass, resize, injected compile failure, driver-induced loss, and visual parity at their lower unproven grades.
- [x] [parallel] r[arlan_vault_material_ports.terminal_fallback.scenario] Add deterministic Ratatui snapshots and negative fixtures proving approximations and unsupported effects cannot claim exact visual parity.
- [x] [serial] r[arlan_vault_material_ports.verification] Validate all 12 defining fixtures/source mappings, package and WASM builds, browser receipts, dependency/source audits, support matrix rows, docs, quality, and Cairn gates.

## Current status

The 12 effect-specific Ratcore material projections, reviewed terminal grades,
Meteorite Canvas/fixed-WebGL shell, six-state fixtures, deterministic mounted
receipts, resource ownership, and lifecycle closeout are complete. The receipt
proves fixed shader compile/link/clear and handled context events under pinned
software WebGL, not multipass or per-effect visual parity.

## Validation notes

- `tools/check-arlan-vault-runtime.sh runtime` passed twice-run Linux PTY and pinned-Chromium comparison, exact WASM build, fixed-WebGL lifecycle, focused package tests, artifact freshness, privacy, and failure-path checks.
- `./tools/check-workspace.sh hygiene` passed.
- `./tools/check-workspace.sh quality` ran and remains fail-closed on 4,256 workspace findings (2,114 unique unbaselined IDs across 145 files); no baseline, lint, or stable-ID policy was weakened for closeout.
