# Ratcore invariant catalog

Ratcore is the renderer-neutral functional core for Subwayrat and Meteorite. These invariants name the shared assumptions that can be tested without terminal, browser, filesystem, process, clock, or renderer setup.

## Invariants

| ID | Shared model / operation | Preconditions | Postconditions | Deterministic diagnostics | Renderer consumers |
| --- | --- | --- | --- | --- | --- |
| rc-inv-001 | `action_registry::build_registry` | Action IDs, labels, categories, source names, shortcut scopes, keys, and modifiers are non-empty after trimming. Enabled shortcuts are unique per scope/key/modifier tuple. | Valid descriptors appear in sorted projection snapshots. Malformed or duplicate-ID descriptors are omitted. Shortcut conflicts fail closed by disabling affected projections. | `ActionRegistryIssueCode::{EmptyId, EmptyLabel, EmptyCategory, EmptySource, EmptyShortcutScope, EmptyShortcutKey, EmptyShortcutModifier, DuplicateId, ShortcutConflict}`. | Subwayrat menus/keymaps/help, Meteorite command palettes/toolbars, shared action surfaces. |
| rc-inv-002 | `showcase_fixtures::validate_showcase_fixtures` | Fixture IDs and titles are non-empty, families are supported, each fixture has at least one state, state IDs/labels/data keys are non-empty, renderer metadata is present and unique, unsupported renderers include reasons. | Coverage is sorted by fixture ID and still reports visible gaps even when validation issues exist. Supported shared fixtures report `FixtureCoverageKind::Shared` with no gaps. | `FixtureIssueCode::{DuplicateFixtureId, MalformedFixture, UnsupportedFamily, MissingState, InvalidStateData, UnsupportedRenderer}`. | `rat-showcase` fixture tabs, `met-showcase` fixture sections, generated fixture docs. |
| rc-inv-003 | `showcase_fixtures::validate_fixture_parity_baseline` | Every parity row references a known accepted fixture, has a generated documentation target, includes Subwayrat and Meteorite renderer metadata, and matches current fixture family/support. Unsupported renderers include reasons. | Rows are sorted by fixture ID. Stale or malformed parity rows return diagnostics before renderer projection and do not hide referenced fixture coverage. | `FixtureIssueCode::{ParityDuplicateRow, ParityMissingRenderer, ParityMissingUnsupportedReason, ParityUnknownFixture, ParityRejectedFixture, ParityStaleCoverage, ParityMissingDocumentationTarget}`. | Cross-renderer showcase parity docs, release evidence, future parity matrix work. |
| rc-inv-004 | `docking`, `focus`, `query`, `tree`, `viewport`, `terminal_ide_kit` pure cores | Callers provide in-memory model state and explicit operation inputs; renderer adapters translate UI events before invoking Ratcore. | Operations return model updates, projections, or diagnostics without reading files, invoking processes, consulting clocks, or depending on renderer geometry except where geometry is an explicit value. | Module-specific validation issue enums or typed fallback values; new shared behavior must add stable diagnostic classes before renderer fallback logic. | Subwayrat ratatui adapters and Meteorite Dioxus adapters. |
| rc-inv-005 | `renderer_parity::validate_contract_candidates` | Candidate rows provide a feature ID, family, current Subwayrat/Meteorite status, proposed Ratcore owner or renderer-owned decision, extraction status, evidence, tests when extracted, reason when renderer-owned or divergent, and next action for incomplete work. | Candidate rows are sorted by feature ID; incomplete rows fail deterministically before they are treated as extraction approval. Extracted rows cannot omit test evidence, and renderer-owned rows cannot hide their reason. | `IssueCode::{DuplicateFeatureId, MissingRequiredField, MissingEvidence, MissingTests, MissingReason, MissingNextAction, UnknownStatus}`. | Renderer parity roadmap, modularity drain planning, future shared-contract extraction reviews. |
| rc-inv-006 | Typed application transition convention | A feature receives explicit model/message values and any logical elapsed/observation input; physical events and effects are normalized or executed by its renderer shell. | Accepted or preserved state, declarative effects, typed diagnostics, and logical invalidation remain observable without requiring one shared executor or runtime trait. Existing workspace-shell outputs and Dioxus command-model transitions satisfy feature-owned forms of this shape. | Feature-owned diagnostics; renderer execution failures return through typed completion/failure/cancellation/source-closure messages where adopted. | Subwayrat typed app-shell pilot and Meteorite Dioxus command-model binding; semantic parity compares state/effects/diagnostics, not event loops. |
| rc-inv-007 | `focus::{SemanticSnapshot, SemanticTree, route_semantic_action}` | Snapshots use stable typed identities, one declared root per surface, valid parent/relation/focus links, bounded compatible vocabulary, and monotonic generations; actions identify current visible enabled nodes and exposed typed targets. | Full replacements and deltas are atomic, invalid candidates preserve accepted state, valid deltas converge with full reconstruction, and only eligible semantic requests produce application intents. Renderer geometry and platform objects remain adapter-owned. | `SemanticIssueCode` covers identity/root/parent/relation/value/collection/state/action/focus/generation/evidence failures in stable order. | Meteorite DOM semantic adapter, Subwayrat structured role/status adapter, and a future renderer-owned native accessibility adapter. |
| rc-inv-008 | `renderer_target_policy::{RendererRegistry, RendererRequirementScope, validate_scoped_renderer_cells}` | Family, concrete target, and evidence-adapter identities remain nominally distinct; registry parent/role/lifecycle relationships and ordered scope members are explicit; consuming rows provide one cell per required subject. | Maintained scopes cannot be broadened or satisfied by implicit experimental entries; generic projections follow scope order; specialized target matrices retain explicit columns; visual evidence resolves only through registered visual adapters. | `RendererPolicyIssueCode` covers empty/duplicate/unknown identity relationships, lifecycle and mapping errors, invalid scopes, missing/duplicate/out-of-scope/order-invalid cells, and missing evidence/reason/next-action metadata. | Generic parity and fixture catalogs, full-mouse/browser/embedded specialized matrices, and snapshot documentation evidence gates. |
| rc-inv-009 | `action_registry::{accept_contextual_action_snapshot, probe_contextual_action, invoke_contextual_action}` | Context/action/registration/fact identities are valid, generations and focus links are current, the context graph and active chain are valid, predicates stay within fixed depth/node/type bounds, and propagation/modal policy is explicit. | Invalid candidates preserve the previous snapshot atomically; valid probes select the nearest eligible unambiguous registration; every command surface derives enablement from the same route; stale invocation produces no target or runtime message. | `ContextualActionDiagnosticCode` covers graph, identity, generation, focus, fact, predicate, owner/action, propagation, chain, disabled, blocked, ambiguous, unsupported, and unhandled failures. | Subwayrat and Meteorite workspace-shell activation adapters, command surfaces, pointer/semantic action joins, and the bounded Iced pilot when mounted. |
| rc-inv-010 | `action_registry::{accept_binding_catalog, resolve_key_sequence, reduce_key_sequence, dispatch_resolved_binding}` | Logical strokes/sequences are validated and bounded; action/binding/layer identities and replacement provenance are valid; catalog/layer/context generations and active layers are explicit; equal-precedence duplicate/exact-prefix conflicts are absent. | Invalid catalogs/edits preserve the prior snapshot; highest active precedence controls exact/prefix results; pending state cannot cross a generation change; resolved `ActionId` passes through contextual routing without storing/executing a callback. | `KeySequenceDiagnosticCode`, `BindingCatalogDiagnosticCode`, `BindingResolutionOutcome`, and `KeySequenceReducerOutcome` expose unsupported, conflict, reserved, limit, stale, blocked, ambiguous, pending, and unbound behavior. | Rat-keymap Crossterm normalization, Meteorite key-fact normalization, workspace typed dispatch, command/help/editor projections; legacy one-chord surfaces remain explicit compatibility gaps. |
| rc-inv-011 | `validated_values`, `caldate`, animation/notification/knowledge boundary models | Unit/range-bearing primitives cross operational boundaries only through named finite/range/calendar/timeline conversion; raw DTOs remain distinct and retain their documented scale. | Invalid values cannot enter accepted operational state by public field mutation or silent clamping; accepted animation/cache/layout/Typst/calendar output keeps documented scale and rounding; arithmetic primitives remain implementation-owned. | `ValueErrorKind`, `ClockTimeError`, `CalendarDateError`, `AnimationTimingError`, `AnimationProgressError`, and domain-local cache/layout/Typst/agenda errors name deterministic failure policy. | Ratcore reducers and knowledge workflow, `met-cache`, Meteorite layout/date inputs, Subwayrat agenda/date/progress widgets, and `rat-typst`; dynamic renderer ranges and docking split identity remain explicit exceptions. |

## Test coverage

`ratcore/src/invariant_tests.rs` exercises the catalog through public pure APIs:

- positive action registry and fixture inputs produce valid projections and shared coverage;
- duplicate action IDs report `DuplicateId`, omit the invalid ID, and keep unrelated actions available;
- malformed fixtures report duplicate, malformed, unsupported-family, invalid-state, and unsupported-renderer diagnostics while keeping coverage visible;
- stale parity rows report missing documentation, missing renderer metadata, and stale coverage deterministically;
- renderer policy tests preserve nominal equal-text identities, reject malformed registries/scopes/cells, isolate experimental targets, and prove three-family and specialized-scope behavior without a renderer;
- contextual action tests reject malformed graphs/facts/predicates/chains, prove nearest/priority/modal/propagation behavior and stale generation failure, and compare multi-surface workspace routes/messages without executing a handler;
- layered key-sequence tests reject malformed catalogs/sequences/edits, prove focused/transient/modal precedence, pending cancellation/expiry/staleness, introspection parity, renderer capability truth, and production contextual dispatch/replay without a callback;
- validated-value tests reject zero/overfull/non-finite/unit-mismatched/calendar-invalid inputs, preserve raw DTOs and prior accepted state, and prove animation, cache, layout, Typst, and calendar compatibility output.

Run the focused profile from the repository root:

```bash
./tools/check-workspace.sh ratcore
```

Evidence for the original invariant slice: `./tools/check-workspace.sh ratcore` passed after adding the invariant catalog tests, including 145 unit tests and 6 doc tests.

## Shared contract extraction gate

Behavior may move into `ratcore` only when it is expressible as pure deterministic data plus one or more of: validation, reduction, projection, layout calculation, or stable diagnostic assembly. The accepted core MUST NOT depend on ratatui buffers, Dioxus scopes, DOM nodes, terminal handles, browser handles, filesystem traversal, process execution, clocks, environment variables, network access, or async runtimes.

| Gate item | Required evidence | Reject when |
| --- | --- | --- |
| Pure inputs/outputs | Function signatures take explicit model/input values and return model/output/diagnostic values. | The candidate reads ambient process, filesystem, terminal, browser, clock, environment, or network state. |
| Renderer-free dependencies | Dependency-direction search over the candidate module has no ratatui, Dioxus, DOM, terminal, browser, process, filesystem, clock, environment, or async runtime imports. | The contract needs renderer-owned buffers, widgets, component lifecycles, or handles. |
| Stable diagnostics | Invalid states map to named issue codes or typed fallback values. | Each renderer would need ad hoc error strings or divergent fallback behavior. |
| Positive tests | Valid inputs produce stable model updates, projections, or layout values. | The only evidence is a renderer screenshot or manual interaction. |
| Negative tests | Malformed data, duplicate identifiers, unsupported actions, empty required collections, impossible geometry, or missing adapters fail closed as applicable. | The candidate can panic, mutate accepted state on invalid input, or silently drop diagnostics. |
| Thin adapters | Subwayrat and Meteorite modules only translate renderer events/geometry into shared inputs and translate shared outputs into renderer effects. | Renderer adapters mutate shared state directly or recompute shared decisions outside `ratcore`. |

`renderer_parity::validate_contract_candidates` is the inventory guard for this gate. It rejects duplicate feature IDs, missing proposed owners, unknown extraction statuses, extracted rows without tests, renderer-owned rows without reasons, and incomplete rows without next actions.

## Shared contract tests

New shared contracts must add positive and negative tests at the pure `ratcore` seam before or alongside renderer adapter changes. For current candidates, the required negative cases are:

- workspace shell: duplicate IDs, stale live IDs, disabled actions, unsupported restore shapes, missing status adapters, and unknown pane/tab/workspace references;
- pointer routing: stale targets, disabled regions, unsupported buttons, unsupported wheel/meta capabilities, and impossible drag geometry;
- renderer parity/shared-core inventory: duplicate feature IDs, missing renderer status, missing proposed owner, missing evidence, missing tests, renderer-owned rows without reasons, and gaps without next actions.

## Adapter boundary

Renderer crates should remain thin imperative shells:

1. translate terminal/browser events into explicit Ratcore inputs;
2. call a pure Ratcore operation;
3. render the returned model, projection, or diagnostics;
4. keep filesystem, process, clock, environment, terminal, and browser side effects outside Ratcore.

When a renderer needs shared decision logic, add or extend a Ratcore invariant first, then test it with plain in-memory inputs and both positive and negative cases.
