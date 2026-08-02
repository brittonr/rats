## Why

Rats is a reusable MIT UI workspace, while downstream applications may own substantially stronger state and authority. Tile directly consumes Subwayrat crates at its `tile-tui` frontend edge and separately owns canonical workspace/resource/buffer/view/action identities, daemon and protocol revisions, focus/input/capture policy, persistence, process/job lifecycle, remote transport, recovery, accessibility reading context, diagnostics, and authorization. Similar conflicts can arise for any application that adapts Rats components over an external service or daemon.

Rats currently documents pure-core and renderer boundaries well, but it does not have one explicit downstream-application authority contract. New document/view, persistence, component-IR, inspection, accessibility, input-recovery, and structured-task ideas could otherwise create duplicate IDs, shadow persistence, frontend-local authorization, or APIs that tempt downstream core/protocol crates to depend on renderer libraries.

## What Changes

- Inventory current downstream dependency edges, beginning with a pinned clean Tile revision and its direct `tile-tui` path dependencies on Rats crates, without making Tile a Rats build prerequisite.
- Publish an ownership matrix separating Rats component state/projections/intents from downstream canonical identity, generations, domain state, protocol, persistence, policy, processes/jobs, transport, focus/input/capture, accessibility context, diagnostics, and effects.
- Define the one-way adapter pattern: downstream snapshot into frontend adapter, Rats projection/reducer, typed Rats intent, explicit translation to a current downstream command, then downstream authorization and commit.
- Require external application identity and generation to remain caller-owned through generic parameters, opaque values, or explicit adapters. Equal backing strings/integers never imply shared identity or authority.
- Forbid reusable Rats crates from importing downstream application crates/types or defining downstream wire/storage DTOs. Optional downstream compatibility checks remain external evidence and cannot affect normal metadata or support claims.
- Define controlled-component rules for focus, actions, accessibility reading/navigation, key recovery, diagnostics, and persistence so local UI behavior cannot silently become application or platform authority.
- Add source/dependency checks and compile-fail or plain type examples where useful, plus guidance for new Cairns to classify downstream authority before introducing shared state.
- Update `AGENTS.md`, Ratcore invariant/extraction guidance, and a new `docs/downstream-application-authority.md` with exact supported and forbidden mappings.

## Out of Scope

- Making Tile a workspace member, required sibling checkout, default test dependency, generated target, supported renderer family, or source of Rats public APIs.
- Moving Rats, Ratcore, Subwayrat, or Meteorite types into Tile core/protocol contracts or changing Tile code in this change.
- Guaranteeing source or binary compatibility with every downstream consumer, publishing a stable plugin ABI, or creating a generic application protocol.
- Reimplementing Tile's view lenses, semantic-action catalog, recoverable-input guard, activation/focus policy, accessibility reading context, content workers, jobs, persistence, diagnostics, transport, or daemon.
- Preventing applications from using pure Rats models as their authority when they explicitly choose to do so; the rule concerns already externally authoritative domains and hidden dual ownership.
- Treating optional downstream compilation as semantic, runtime, security, accessibility, release, or product-support evidence.

## Impact

- **Files**: downstream inventory, ownership matrix, architecture guidance, boundary/source checks, optional compatibility-check conventions, `AGENTS.md`, `docs/ratcore-invariants.md`, and `docs/downstream-application-authority.md`.
- **Dependencies**: no Tile/downstream crate or sibling path enters Rats metadata, lockfiles, Ratcore, reusable defaults, or normal checks. Optional compatibility commands require an explicit source path and clean pinned revision.
- **Compatibility**: existing Rats component ownership remains valid. Downstream applications continue adapting at renderer/frontend edges; no current Tile API or Rats runtime API is changed by the documentation/boundary contract alone.
- **Coordination**: document/view, persistence, component IR, and inspection changes consume this boundary. Parser hardening and browser accessibility may reference it without turning Tile into a consumer gate.
- **Testing**: inventory validation, dependency/source searches, identity/action/focus/persistence examples, seeded forbidden-import/type/persistence cases, optional downstream check classification, metadata/hygiene, and Cairn gates.
