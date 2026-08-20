## Phase 1: Adapter contract and fixtures

- [x] [serial] r[subwayrat_web_renderer.knowledge_workflow_adapter] Map shared knowledge documents, topology, panels, navigation, search, and intents to a read-only Subwayrat adapter.
- [x] [parallel] r[subwayrat_web_renderer.knowledge_workflow_adapter.scenario] Add valid capture, outline, tags, backlinks, agenda, markdown, search, and graph-summary fixture tests.
- [x] [serial] r[subwayrat_web_renderer.knowledge_workflow_state] Define adapter-owned focus, viewport, panel, layout, measurement generation, and hit-region state.
- [x] [parallel] r[subwayrat_web_renderer.knowledge_workflow_state.scenario] Reject empty, duplicate, stale, disabled, missing-target, narrow, malformed, and out-of-bounds inputs without partial state changes.

## Phase 2: Rendering and interaction

- [x] [serial] r[subwayrat_web_renderer.knowledge_workflow_rendering] Compose matching Subwayrat components and add terminal-local rendering for unmatched shared knowledge facts.
- [x] [parallel] r[subwayrat_web_renderer.knowledge_workflow_rendering.scenario] Add native Ratatui buffer tests for normal, empty, narrow, selected, disabled, and diagnostic states.
- [x] [serial] r[subwayrat_web_renderer.knowledge_workflow_interaction] Add logical keyboard and pointer navigation that emits typed knowledge intents and no application effect.
- [x] [parallel] r[subwayrat_web_renderer.knowledge_workflow_interaction.scenario] Test focus, movement, selection, activation intent, resize, stale generation, disabled target, and invalid geometry.

## Phase 3: Ratzilla registry and runtime evidence

- [x] [serial] r[subwayrat_web_renderer.knowledge_workflow_registry] Admit `knowledge.workflow` through one real Ratzilla implementation registry entry.
- [x] [parallel] r[subwayrat_web_renderer.knowledge_workflow_registry.scenario] Reject label-only, duplicate, missing, unsupported-complete, and evidence-free registry rows.
- [x] [serial] r[subwayrat_web_renderer.knowledge_workflow_runtime] Add exact WASM, bundle, and mounted Chromium render, keyboard, pointer, resize, rejection, remount, and cleanup evidence.
- [x] [parallel] r[subwayrat_web_renderer.knowledge_workflow_runtime.scenario] Prove accepted intents, zero authorized effects, post-unmount inertness, and missing-tool failure behavior.

## Phase 4: Boundaries and closeout

- [x] [serial] r[subwayrat_web_renderer.knowledge_workflow_boundary] Check that geometry, renderer types, physical events, callbacks, effects, and document authority remain outside Ratcore.
- [x] [parallel] r[subwayrat_web_renderer.knowledge_workflow_boundary.scenario] Seed renderer leakage, direct document mutation, fabricated effect success, and shared-scene promotion negatives.
- [x] [serial] r[subwayrat_web_renderer.knowledge_workflow_verification] Update portal, parity, showcase, and knowledge docs and run focused package, browser, quality, and Cairn gates.
- [x] [parallel] r[subwayrat_web_renderer.knowledge_workflow_verification.scenario] Keep whole-Subwayrat, pixel-parity, hardware-input, accessibility, and downstream claims explicitly unsupported.
