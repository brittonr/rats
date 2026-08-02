## Why

Rats already shares deterministic behavior through Ratcore, but equivalent renderer adapters are still handwritten. The Subwayrat and Meteorite tabs adapters repeat state ownership, projection, reduction, key normalization, pointer activation, selection commit, catalog replacement, and evidence wiring with mostly vocabulary-level differences. The experimental Iced pilot consumes the same shared semantics through another separately maintained shell. This repetition can drift, and adding another renderer currently means copying an adapter pattern by hand.

A machine-readable Rats component IR could generate that bounded glue while leaving Ratatui cells, Dioxus RSX, Iced `Element` trees, layout, text measurement, focus APIs, effects, and lifecycle in their owning crates. Without a constrained pilot, however, an IR could become a universal widget/paint language, hide unsupported renderer behavior, duplicate Ratcore models, or generate low-quality code that is harder to maintain than the repeated adapters.

## What Changes

- Inventory current Ratcore headless contracts and Subwayrat, Meteorite, and Iced adapter/view code, classify each region as semantic source, generation candidate, renderer-owned leaf, caller-owned slot, or intentional divergence, and measure the current tabs duplication baseline.
- Compare code generation with ordinary shared helpers, generics, and macros; retain codegen only where checked artifacts and target-specific naming remove meaningful repetition more clearly than those alternatives.
- Add a tool-only, versioned `rats.component-ir/v1` source format and validated in-memory IR for component identity, shared contract symbols, named parts, slots, semantic actions, theme roles, normalized input bindings, target capabilities, unsupported reasons, and generated artifact declarations.
- Keep the IR closed and data-only: contract symbols resolve through an allowlist, and source files cannot embed Rust, RSX, CSS, callbacks, executors, renderer objects, arbitrary properties, or backend escape snippets.
- Add a deterministic `rats-codegen` tool with explicit Subwayrat, Meteorite, and experimental Iced emitters. Generation is an author/CI action, not a Cargo build script or runtime service.
- Pilot the IR on the existing tabs headless contract. Generate checked-in adapter/binding modules for Subwayrat and Meteorite plus an isolated Iced pilot module while retaining renderer-owned view composition, physical event conversion, focus, layout, styling, and panel content.
- Preserve downstream application authority: generated adapters consume caller-supplied identities, generations, capabilities, projections, and state and return typed component intents; they do not allocate durable application objects, serialize protocol DTOs, persist caller state, select external handlers, or execute application effects.
- Preserve existing tabs public behavior and semantic receipts, add malformed-IR and unsupported-capability tests, and publish a manifest binding source hash, schema version, generator version, target, output path, and output hash.
- Add `generate` and `--check` workflows that fail on stale, missing, extra, edited, nondeterministic, or path-escaping outputs without network, clock, random, absolute-path, or ambient-environment input.
- Record whether the pilot reduces maintained duplication enough to justify a second component-family Cairn. Tabs success alone does not authorize universal view generation or wholesale component migration.

## Out of Scope

- Generating or replacing the Ratcore tabs model, reducer, semantic tree, diagnostics, domain logic, application state, or effect execution.
- Generating Tile or another downstream application's core/protocol types, canonical resource/view/action identity, revision fencing, focus/input/capture policy, persistence, daemon commands, authorization, or runtime effects.
- Defining a universal widget, component, view, scene, paint, layout, style, callback, property-bag, or renderer plugin API.
- Generating Ratatui buffer painting, Dioxus component lifecycle/RSX composition, Iced application lifecycle/`Task` execution, CSS, text shaping, geometry, hit testing, overlays, focus traps, IME, accessibility platform objects, or arbitrary caller content.
- Migrating command palettes, chrome, menus, dialogs, overlays, editors, date pickers, tables, trees, virtualized collections, nodegraphs, canvas, or application shells in this pilot.
- Promoting Iced from experimental status, changing maintained renderer scopes, or treating Iced compile/semantic evidence as maintained parity or visual evidence.
- Adding proc-macro expansion, build-script generation, runtime reflection, dynamic plugins, network-fetched schemas/templates, or hand-edited regions inside generated files.
- Publishing a stable external Rats DSL or generator API before a second component family proves the vocabulary is not tabs-specific.

## Impact

- **Files**: a tool-only codegen package, checked component IR source, generated tabs modules in the three renderer packages, a generated-artifact manifest, freshness/boundary scripts, focused tests, and `docs/rats-component-ir.md` closeout evidence.
- **Dependencies**: parsing, serialization, hashing, and formatting dependencies remain confined to the codegen tool. Ratcore gains no renderer, parser, codegen, macro, filesystem, process, or runtime dependency; maintained component crates gain no new framework family.
- **Compatibility**: existing public tabs names, accepted transitions, semantic projections, diagnostics, and maintained adapter receipts remain the baseline. Generated modules replace duplication only after byte/behavior/API checks pass; renderer-owned views remain available. Downstream path consumers such as Tile remain frontend-edge adapters and are not required to adopt generated identity or state types.
- **Coordination**: the pilot consumes the accepted headless-component, semantic-identity, accessibility, renderer-policy, scene-deferral, and experimental-Iced boundaries rather than redefining them.
- **Testing**: schema and semantic validation, deterministic generation, malformed and unsupported input, path safety, artifact freshness, public API/behavior preservation, adapter convergence, focused package compilation/tests, dependency boundaries, workspace metadata, hygiene/quality checks, and Cairn gates.
