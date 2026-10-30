# On-demand component inspection evaluation

## Decision

**Defer a shared inspector contract and keep any current composition family-/renderer-local.** No production inspector API, `Inspectable` trait, registry, observer, common envelope, property bag, dynamic value, callback, or runtime sidecar is introduced.

The inventory finds useful existing typed facts but only a shallow common header—component/surface identity, generation, hash and diagnostic codes—between tabs and contextual workspace/actions. Their meaningful payloads differ: tabs explain controlled selection/focus/named parts, while workspace actions explain context routes, binding provenance and authorization gates. Wrapping both would add validation, privacy and public schema authority without removing measured production duplication because no maintained inspector consumer currently exists.

Revisit only when **two distinct maintained component families and both maintained adapters** have shipped or are blocked on duplicated on-demand presentation/validation of the same bounded facts, with at least 30 substantially equivalent non-style lines per family/adapter and a named product consumer. A follow-up must be a separate bounded Cairn; it must remeasure overlap and may choose family DTOs or a closed typed envelope. Until then, ordinary composition over existing projections is the stopping condition.

## Fact and authority inventory

`docs/generated/component-inspection/fact-inventory.tsv` records owner, generation, sensitivity, bound, idle cost, evidence role, consumers and next action for:

- family projections and typed diagnostics;
- semantic/focus snapshots;
- contextual action routes and key binding introspection;
- named parts and renderer capabilities;
- state/evidence hashes, replay receipts and simulation probes;
- renderer-local views and caller-supplied downstream diagnostics.

These remain distinct authorities. A diagnostic is not accepted state. A hash is deterministic identity, not runtime health. A capability row is not mounted or visual evidence. Semantic/action presence is not authorization. Replay and simulation receipts retain their own evidence classes.

## Alternatives

The checked comparison is `docs/generated/component-inspection/alternatives.tsv`.

| Alternative | Result |
| --- | --- |
| Direct renderer composition | Preferred now; no API/dependency/privacy expansion. |
| Ordinary family helper | Localize only after real duplicated renderer code appears. |
| Family-specific DTO | Safer than a universal schema but lacks a named consumer; defer. |
| Closed common header plus typed payload | Reviewable, but common validation is too shallow to justify a public envelope. |
| Universal trait/property bag/`Any`/dynamic value/debug schema | Rejected. It creates reflection, hidden schema authority and content leakage. |
| No new abstraction | Selected for this evaluation. |

## Private bounded candidate

`tools/component-inspection-evaluation.rs` is standalone evaluation evidence, not a workspace crate or public API. It models a closed private header and `Tabs | WorkspaceActions` payload with:

- non-empty component/surface and family identity;
- nonzero accepted generation and exact reference-generation joins;
- a 64-hex state identity;
- at most 16 combined references/diagnostics/omissions;
- maximum reference depth 4 and total textual material 512 bytes;
- unique stable references and deterministic input order;
- five typed content-free diagnostic codes;
- explicit allowlisted omissions.

Tests reject zero/stale generations, family/payload mismatch, duplicate/dangling-like references, excessive depth/items/text, forbidden paths/secrets/clipboard-like content and unknown omission labels. Candidate validation is atomic and has no previous accepted model to mutate. The fixture is intentionally private because successful evaluation does not approve an API.

## Privacy boundary

Allowed facts are stable repository/component IDs, typed roles/statuses/codes, bounded generations, hashes, named part IDs, route/binding provenance IDs, capability classifications and explicit omission codes.

Excluded facts include raw key/input text, prompts/history, documents, terminal or process output, clipboard data, pixels/screenshots, paths, environment, credentials, handles, callbacks, arbitrary debug/error strings, renderer/platform objects, retained histories, unknown metadata and inference that an unapproved private field exists. Existing downstream text must be normalized/redacted by its owner before it reaches a local presentation. Rejection returns a content-free typed code and does not echo the value.

## On-demand and observer neutrality

Inspection may be a pure request-time function over already accepted family projections plus explicitly supplied normalized context. It may not install an observer, poll, schedule, retain history, increment a canonical success counter, read a clock, trigger redraw/invalidation, execute an effect, repair state or enter the authoritative component model.

The private fixture clones one ordinary behavior receipt, derives inspection, and proves state, intents, effects, diagnostics, invalidation and ordinary projection identity remain byte/structurally identical. No-inspection has zero work beyond the caller not invoking the function.

## Family and renderer feasibility

`docs/generated/component-inspection/family-matrix.tsv` covers both required families and renderers:

- Tabs facts can be composed from the accepted headless projection and semantics in Subwayrat and Meteorite, but there is no mounted inspector or physical-focus evidence.
- Workspace/action facts can be composed from contextual route probes and binding introspection in both maintained stacks, but route explanation must remain non-authorizing.
- The overlap is header-level rather than meaningful family payload/validation duplication.
- Iced is maintained but has no component-inspection adapter, and its evidence stays separate from the Subwayrat and Meteorite feasibility evidence the gate requires.
- Existing semantic/replay bytes are not rendered inspector or runtime UX evidence.

Any current debug presentation belongs in its renderer/showcase and should call existing authoritative APIs rather than reconstructing decisions.

## Accessibility and action authority

Inspection may correlate semantic node, focus, action, binding and route IDs only under exact accepted generation rules. It cannot synthesize semantic nodes, move platform focus, invoke an action, bypass contextual routing, or satisfy browser/native/screen-reader evidence. Disabled, hidden, stale, unsupported, blocked and unhandled actions remain non-invocable even when a row describes the reason.

## Downstream authority

The pinned Tile boundary remains the one in `docs/downstream-application-authority.md`. Tile owns daemon/protocol/frame/pipeline/worker/process/capture/revision diagnostics and privacy/authorization. A Tile frontend may render a caller-supplied bounded redacted snapshot beside local component facts; Ratcore cannot poll Tile sockets/processes, derive counters, persist or repair Tile revisions, schedule Tile work, expose sensitive data or authorize effects.

Tile and Rats identities/generations remain nominally distinct. The current optional Tile compile is blocked and supplies no semantic or presentation evidence. This evaluation adds no Tile dependency.

## Dependency and claim boundary

No Ratcore/reusable dependency, feature, model or API changes. The evaluation uses only a standalone standard-library test fixture, TSV evidence, documentation and a shell freshness/boundary rail. It adds no tracing, reflection, serialization/dynamic value, filesystem/process/network/async/clock, renderer, plugin, platform or downstream dependency.

Private fixture determinism proves only the evaluated pure validation and neutrality properties. It does not prove mounted inspector UX, runtime health, visual fidelity, accessibility, authorization, downstream diagnostic correctness or product support.

## Closeout evidence

The accepted evaluation requirements are `.cairn/specs/component-inspection-evaluation/spec.md`; completed proposal/design/tasks are archived at `.cairn/archive/2026-08-02-evaluate-on-demand-component-inspection/`. The focused profile, metadata, hygiene and updated maintained `all` aggregate pass. Five strict private-fixture tests cover validation, stale/malformed joins, privacy/resource failures, deterministic closed vocabulary and observer neutrality. Strict Cairn validation passed before and after semantic sync/archive with no issues or findings.

Fail-closed root `quality` still reports the existing workspace stable IDs absent from `tools/octet-baseline-stable-ids.txt`; it names no component-inspection path. No baseline, lint, public API, dependency or maintained support scope changes here.

## Validation

```bash
./tools/check-workspace.sh component-inspection-evaluation
```

The profile format/tests the private fixture, validates inventory/alternative/family/decision artifacts, seeds malformed/private-content/authority/property-bag negatives, checks dependency and public-API absence, builds ordinary packages, and compares checked hashes. It is evaluation-only and included in `all` because it needs no runtime infrastructure.
