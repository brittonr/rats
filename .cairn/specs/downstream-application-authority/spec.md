# Downstream Application Authority Boundary Specification

## Purpose

Defines how Rats components, renderers, and optional compatibility evidence compose with applications that already own canonical identity, state, protocol, persistence, focus/input/accessibility policy, diagnostics, and effects.

## ADDED Requirements

### Requirement: Pinned downstream authority inventory

r[downstream_authority.inventory] The system MUST inventory a pinned clean Tile revision as the concrete current downstream consumer, including direct Rats dependency edges and the owners of canonical identity, generations, domain state, protocol, persistence, processes/jobs, transport, focus/input/capture, accessibility context, diagnostics, policy, authorization, and effects, without making Tile a Rats dependency.

#### Scenario: Frontend snapshot does not transfer daemon authority

r[downstream_authority.inventory.scenario]
- GIVEN `tile-tui` receives a complete daemon-authored workspace/view snapshot and renders it with Rats crates
- WHEN ownership is classified
- THEN Tile core/protocol/daemon MUST remain canonical, `tile-tui` MUST remain an edge adapter, Rats MUST remain a component dependency, and dirty/unpinned/compile-only evidence MUST NOT be reported as authority correctness or support.

### Requirement: Owner-relative authority matrix

r[downstream_authority.matrix] The system SHALL publish a generic matrix distinguishing Ratcore/component authority, renderer-adapter authority, application-shell authority, and externally authoritative daemon/service state, with exactly one canonical writer/effect owner and explicit allowed snapshot, projection, intent, command, outcome, and refresh directions.

#### Scenario: Ambiguous canonical ownership fails review

r[downstream_authority.matrix.scenario]
- GIVEN a proposed component and downstream service can both persist, repair, focus, authorize, or mutate the same semantic object
- WHEN the authority matrix is validated
- THEN the proposal MUST fail with a named dual-authority diagnostic or choose one owner and an explicit adapter direction before implementation.

### Requirement: Downstream identity and generation separation

r[downstream_authority.identity] Reusable Rats APIs MUST preserve externally owned identity and generation through generic caller values or explicit adapters and MUST NOT infer shared identity, registry, lifecycle, allocation, persistence, or authority from equal string/integer backing values.

#### Scenario: Rats view identity is not Tile ViewId

r[downstream_authority.identity.scenario]
- GIVEN a Rats component-local view/document/action ID and Tile `ViewId` or action identity have equal display or backing values
- WHEN a frontend adapts them
- THEN the types MUST remain nominally distinct, mapping MUST be explicit and generation-aware, and Rats MUST NOT allocate, retire, persist, repair, or rebind the Tile object.

### Requirement: One-way downstream intent translation

r[downstream_authority.intents] Externally authoritative applications MUST consume Rats through a one-way snapshot/event to frontend adapter to component projection/reducer to typed intent flow, and the downstream adapter MUST attach current identity, revisions, provenance, capabilities, and authorization context before producing or executing an application command.

#### Scenario: UI intent is not an authorized command

r[downstream_authority.intents.scenario]
- GIVEN a Rats key, pointer, semantic, generated, prompt, tab, or inspection interaction emits an activation, selection, focus, dismiss, navigation, or recovery intent
- WHEN a downstream application handles it
- THEN no direct callback/effect MAY execute from Rats, stale intent data MUST be revalidated, and only the downstream owner MAY accept and commit a current command.

### Requirement: Focus, input, and accessibility authority remain layered

r[downstream_authority.focus_accessibility] Rats MAY own component-local roving focus, modal traversal/restoration, semantic projection, and controlled navigation state, but downstream reveal, attention, workspace/seat focus, input ownership, capture, protected recovery, accessibility reading context, and assistive action authority MUST remain with their existing application/platform owner.

#### Scenario: Component focus cannot steal downstream focus

r[downstream_authority.focus_accessibility.scenario]
- GIVEN a Rats component requests focus, dismisses a local modal, navigates semantics, or presents a recovery action inside a Tile frontend
- WHEN the intent crosses the frontend edge
- THEN it MUST NOT directly move Tile daemon/host-seat focus, clear Tile/client capture, mutate daemon reading context, disable protected bindings, or invoke an assistive action without Tile's current policy and revisions.

### Requirement: No shadow persistence or diagnostics authority

r[downstream_authority.persistence_diagnostics] A Rats frontend over externally authoritative state MUST NOT shadow-persist or restore canonical downstream objects/revisions/policy/recovery and MUST NOT independently poll, derive, repair, or authorize downstream daemon/frame/pipeline/worker/process diagnostics; only named frontend-local preferences and caller-supplied redacted facts MAY be stored or displayed under explicit policy.

#### Scenario: Restart requires fresh downstream state

r[downstream_authority.persistence_diagnostics.scenario]
- GIVEN a frontend previously rendered and optionally inspected a Tile workspace
- WHEN the frontend restarts
- THEN it MUST obtain a fresh Tile snapshot before acting, local Rats storage MUST NOT fabricate workspace/view/process continuity, and displayed diagnostics MUST neither become canonical counters nor authorize repair/effects.

### Requirement: Reusable Rats dependency boundary

r[downstream_authority.dependency_boundary] Ratcore and reusable Rats default packages MUST NOT depend on Tile or another downstream application, import downstream core/protocol/storage/effect types, require a sibling checkout, or generate downstream authority types; downstream adaptation belongs in the downstream frontend edge.

#### Scenario: Rats builds without downstream checkout

r[downstream_authority.dependency_boundary.scenario]
- GIVEN Tile and every optional downstream source are absent
- WHEN normal Rats metadata, Ratcore, Subwayrat, Meteorite, Iced-pilot, and selected workspace checks run
- THEN dependency resolution and public APIs MUST remain valid and no generated file, build script, environment lookup, or hidden path MAY require the downstream application.

### Requirement: Optional downstream compatibility evidence

r[downstream_authority.compatibility_evidence] Any downstream compile compatibility check MUST be explicitly selected, non-mutating, bound to a clean immutable revision and source path, bounded in diagnostics, independent of normal metadata, and classified only as source compatibility for the selected packages/revision.

#### Scenario: Compile success does not promote integration

r[downstream_authority.compatibility_evidence.scenario]
- GIVEN a pinned Tile checkout compiles against current Rats path crates
- WHEN the receipt is published
- THEN it MUST NOT claim semantic parity, runtime behavior, authority correctness, accessibility, security, release eligibility, product support, or compatibility with other revisions, and absent/dirty/stale/failed/skipped checks MUST remain non-passing.

### Requirement: Downstream authority review guidance

r[downstream_authority.guidance] Repository guidance MUST require future Cairns involving shared identity/state, persistence, actions, focus/input/recovery, accessibility navigation, diagnostics, code generation, jobs/processes, or protocol-like shapes to classify downstream ownership and prevent hidden dual authority while permitting applications that explicitly choose Rats as their sole canonical model.

#### Scenario: Sole Rats authority remains valid when explicit

r[downstream_authority.guidance.scenario]
- GIVEN a standalone application explicitly adopts a bounded Ratcore model as its sole canonical owner and has no competing daemon/service state
- WHEN the boundary is applied
- THEN the design MAY use Ratcore authority directly, but persistence, effects, renderer/platform operations, and unsupported claims MUST still follow their existing boundaries.

### Requirement: Downstream authority verification

r[downstream_authority.verification] Closeout MUST publish downstream inventory, owner matrix, identity, intent, focus/accessibility, persistence/diagnostics, dependency, optional compatibility, guidance, focused package, metadata, quality, and Cairn evidence with unresolved compatibility named separately.

#### Scenario: Boundary evidence makes no Tile support promise

r[downstream_authority.verification.scenario]
- GIVEN the authority checks and optional pinned compile pass
- WHEN closeout is reviewed
- THEN Rats MAY claim the documented owner-relative contract and selected source compatibility only, while Tile behavior/support/release and all untested downstream revisions remain outside the claim.
