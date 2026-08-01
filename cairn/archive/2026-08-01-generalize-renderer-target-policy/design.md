## Context

Renderer labels currently describe three different concepts:

- broad component families such as `subwayrat` and `meteorite` in feature and fixture parity;
- concrete runtime targets such as `subwayrat-terminal`, `subwayrat-ratzilla`, `meteorite-dom`, and specialized embedded surfaces;
- evidence adapters such as `subwayrat-typst` and `meteorite-dom` in snapshot manifests.

Those concepts sometimes share text but do not have the same identity or acceptance meaning. Generic validators hardcode Subwayrat and Meteorite, fixture coverage uses a two-axis enum, snapshot validation uses a separate supported-label array and family-to-adapter match, and specialized matrices each own fixed columns. Simply adding `Iced` to every array would blur family support, native runtime support, and generated artifact evidence.

## Decisions

### 1. Model three nominal identity domains

**Choice:** Ratcore defines compiler-distinct `RendererFamilyId`, `RendererTargetId`, and `EvidenceAdapterId` value types or equivalently explicit nominal types. Built-in values include the existing family, target, and adapter labels. A target references one family; an evidence adapter references one target and names its evidence kind.

**Rationale:** `meteorite-dom` may be both a concrete target label and an adapter label, but equal text must not permit an adapter to satisfy a runtime-target field. This follows the semantic identity policy without introducing one universal `Id(String)`.

### 2. Keep a pure built-in renderer registry

**Choice:** A renderer registry is plain deterministic data containing families, targets, evidence adapters, parent references, lifecycle state, labels, and optional replacement/reason metadata. Lifecycle is at least `experimental`, `maintained`, and `retired`. Construction or validation rejects empty IDs, duplicate IDs, unknown parents, duplicate adapter mappings for a single required evidence role, retired entries without reasons, and references to unregistered entries.

**Rationale:** The registry centralizes stable vocabulary while remaining testable without a renderer or file loader. A closed built-in registry is sufficient; this is not a runtime plugin API.

### 3. Make renderer requirements explicit per validation scope

**Choice:** Generic validators receive or resolve a named requirement scope containing the ordered renderer families or targets relevant to that matrix. Built-in default scopes preserve current behavior:

- general feature and fixture parity require Subwayrat and Meteorite families;
- the shared snapshot baseline maps those families to `subwayrat-typst` and `meteorite-dom` evidence adapters;
- specialized full-mouse, browser, and embedded-Ratzilla validators retain their current concrete target columns.

Scopes are validated for duplicate or unknown members, empty maintained scope where evidence is required, retired required members, and incompatible subject kind.

**Rationale:** Different matrices answer different questions. Explicit scopes make extension possible without forcing an Iced native target into a Ratzilla embedding row or silently omitting it from a pilot row.

### 4. Treat experimental coverage separately from maintained completion

**Choice:** An experimental renderer is required only by scopes that explicitly opt into it. Its status remains visible in pilot matrices and fixture projections, but it cannot satisfy or redefine an existing maintained parity completion claim. Promotion to maintained status and addition to global scopes require a follow-up Cairn with evidence.

**Rationale:** A compile-only prototype should not make global renderer parity broader or weaker. Lifecycle and scope together provide a bounded adoption path.

### 5. Replace two-axis source-of-truth projections with ordered cells

**Choice:** Generic fixture and parity source data expose ordered renderer cells keyed by typed family or target identity. `Shared`, `TuiOnly`, `MeteoriteOnly`, and structs with fixed Subwayrat/Meteorite fields may remain compatibility projections over the default scope, but validators and new consumers use scoped cells and explicit gaps.

**Rationale:** A fixed two-axis enum cannot truthfully represent a third family. Compatibility views avoid an unrelated immediate API break while preventing them from remaining the extensibility seam.

### 6. Register evidence adapters instead of matching families in code

**Choice:** Snapshot validation resolves required artifact evidence through registry mappings from family/target and evidence role to `EvidenceAdapterId`. Manifest entries with unknown or mismatched adapters fail deterministically. Existing labels, artifact paths, bytes, dimensions, generator metadata, and BLAKE3 hashes remain unchanged under the default scope.

**Rationale:** The current family-to-snapshot match cannot grow without another exhaustive branch. Registered mappings also prevent semantic replay summaries from masquerading as visual renderer snapshots.

### 7. Preserve specialized matrix semantics

**Choice:** Specialized validators adopt typed IDs or validated registry lookups, but their required columns remain named by their specifications. Adding a target to the registry never automatically expands an embedding, pointer, browser, or platform matrix. A focused Cairn must update such a matrix when the target is relevant.

**Rationale:** Extensibility is not the same as universal applicability. Automatic expansion would create meaningless cells and large unrelated migrations.

### 8. Keep Ratcore renderer-free

**Choice:** Registry, scope, lifecycle, mapping, validation, and projection logic remain pure Ratcore data. Ratatui, Ratzilla, Dioxus, Iced, windowing, graphics, DOM, terminal, filesystem, environment, clock, and executor types remain in their owning shells.

**Rationale:** This change generalizes metadata and validation, not rendering.

## Compatibility and migration strategy

1. Inventory all family, target, adapter, and specialized-column constants before editing public types.
2. Add nominal identities, registry validation, scopes, and compatibility conversion at raw string ingestion boundaries.
3. Migrate generic feature parity and fixture validation to explicit default scopes.
4. Migrate snapshot supported-renderer checks and family-to-adapter mapping to the registry.
5. Convert specialized validators only enough to validate identities while preserving required columns and diagnostics.
6. Compare generated artifacts and BLAKE3 hashes; unchanged behavior must not regenerate accepted files.
7. Deprecate fixed two-family projections only after current callers have an ordered-cell replacement.

## Validation strategy

- Positive tests cover the built-in registry, default feature/fixture scopes, default snapshot adapter mappings, and specialized scopes.
- Negative tests cover duplicate and empty IDs, cross-domain identity misuse, unknown parents, unknown scope members, duplicate cells, missing required cells, retired required targets, invalid adapter roles, and experimental evidence used as maintained completion.
- Compatibility tests compare current coverage rows, parity summaries, generated docs, artifact paths, and BLAKE3 hashes before and after default-scope migration.
- Static dependency checks prove Ratcore remains free of renderer/framework dependencies.
- Focused package, formatting, hygiene/quality, and Cairn validation run before closeout.

## Risks / Trade-offs

- Three identity levels add vocabulary. The inventory and rustdoc must explain when each is used.
- Compatibility projections can linger and recreate two-renderer assumptions. They need explicit ownership and a follow-up removal decision rather than becoming new source-of-truth APIs.
- Over-generalizing specialized matrices would weaken their evidence. Their fixed semantic scopes remain deliberate.
- Renderer lifecycle is roadmap metadata, not a runtime availability detector; applications still decide whether a platform/backend can launch.