## Phase 1: Inventory and compatibility baseline

- [ ] [serial] r[renderer_target_policy.taxonomy] Inventory every renderer family, runtime target, evidence adapter, hardcoded required-renderer list, fixed renderer field, family-to-adapter match, generated label, artifact path, and specialized matrix column.
- [ ] [serial] r[renderer_target_policy.taxonomy.scenario] Classify each use as family, target, adapter, or intentionally specialized column and document ambiguous equal-text labels instead of merging them by spelling.
- [ ] [parallel] r[renderer_target_policy.compatibility] Capture default feature/fixture coverage, parity summaries, snapshot manifest entries, generated documentation, artifact paths, and BLAKE3 hashes before migration.
- [ ] [parallel] r[renderer_parity_matrix.renderer_scope_policy] Map generic and specialized parity matrices to explicit required family/target scopes and identify which existing columns must remain fixed.

## Phase 2: Registry and scope core

- [ ] [serial] r[renderer_target_policy.catalog] Add nominal family, target, and evidence-adapter identities plus pure registry descriptors, parent mappings, lifecycle, evidence roles, and built-in entries.
- [ ] [parallel] r[renderer_target_policy.catalog.scenario] Test valid built-ins and invalid empty/duplicate IDs, unknown parents, adapter/target mismatches, retired entries without reasons, and cross-domain construction at raw boundaries.
- [ ] [serial] r[renderer_target_policy.scopes] Add named ordered requirement scopes and default policies for general parity, fixture parity, snapshot evidence, full mouse, browser, and embedded-Ratzilla surfaces.
- [ ] [parallel] r[renderer_target_policy.scopes.scenario] Test duplicate, unknown, empty, retired, wrong-kind, and experimental scope members and deterministic ordering.
- [ ] [serial] r[renderer_target_policy.validation] Add shared registry/scope validation diagnostics and policy-aware required-cell validation without framework or I/O dependencies.
- [ ] [parallel] r[renderer_target_policy.validation.scenario] Test missing required cells, duplicate cells, unregistered cells, unsupported cells without reasons, complete cells without evidence, and experimental evidence presented as maintained completion.

## Phase 3: Generic consumer migration

- [ ] [serial] r[showcase_fixtures.renderer_scope_policy] Migrate fixture validation, coverage gaps, parity baselines, and generic showcase summaries to ordered scoped renderer cells while retaining bounded default-scope compatibility projections.
- [ ] [parallel] r[showcase_fixtures.renderer_scope_policy.scenario] Prove the default scope still reports current Subwayrat/Meteorite facts and a three-family test scope reports supported, unsupported, and missing cells without silent omission.
- [ ] [serial] r[renderer_parity_matrix.renderer_scope_policy] Migrate general feature parity validation to a supplied family scope and migrate concrete target matrices only to validated IDs, not automatic all-target expansion.
- [ ] [parallel] r[renderer_target_policy.specialized_matrices] Verify full-mouse, browser, and embedded-Ratzilla matrices retain their required columns and reject irrelevant or unknown target claims according to their own policy.
- [ ] [parallel] r[renderer_target_policy.specialized_matrices.scenario] Test that registering an experimental native target does not add it to an embedding or browser matrix and does require it in a pilot scope that names it.
- [ ] [serial] r[snapshot_docs.evidence_adapter_registry] Replace hardcoded supported snapshot labels and family-to-adapter matching with registry evidence mappings while preserving current built-in artifact bytes.
- [ ] [parallel] r[snapshot_docs.evidence_adapter_registry.scenario] Test unknown adapters, wrong-target mappings, duplicate evidence roles, missing manifest entries, stale hashes, and unchanged default manifest hashes.

## Phase 4: Boundary and verification

- [ ] [parallel] r[renderer_target_policy.boundary] Add dependency-direction checks proving the registry and validators contain no Ratatui, Ratzilla, Dioxus, Iced, DOM, terminal, windowing, graphics, filesystem, clock, environment, or executor types.
- [ ] [parallel] r[renderer_target_policy.boundary.scenario] Construct and validate all policies from plain in-memory data without mounting or initializing a renderer.
- [ ] [serial] r[renderer_target_policy.compatibility.scenario] Compare pre/post default-scope summaries, generated docs, paths, dimensions, bytes, and BLAKE3 hashes and document any intentional compatibility migration.
- [ ] [serial] r[renderer_target_policy.verification] Update renderer policy, parity, fixture, snapshot, and invariant evidence; run focused formatting, Ratcore tests, generated-doc freshness, metadata, hygiene/quality, dependency searches, and Cairn validation/gates without weakening existing specialized matrix assertions.