# Iced Upstream Tracking Specification Delta

## Purpose

Records the Iced fork delta, chooses a path to publishable upstream Iced, enforces one pin across every Iced manifest, and defines the AccessKit adoption boundary.

## ADDED Requirements

### Requirement: Fork delta audit

r[iced_upstream.fork_audit] `docs/iced-fork-delta.md` MUST list every commit between the upstream `iced-rs/iced` merge base and fork commit `12964902550c35bd984d7628d646cd8190a92af6` with files, purpose, the Rats behavior that needs it, and status `upstream`, `upstreamable`, or `rats-local`, and each `upstreamable` commit MUST link an upstream pull request or a recorded reason it was not filed.

#### Scenario: An unclassified fork commit fails the rail

r[iced_upstream.fork_audit.scenario]
- GIVEN a fork commit missing from the audit table
- WHEN the Iced boundary check compares the audit against the pinned commit range
- THEN it MUST fail naming the commit.

### Requirement: Path to publishable Iced

r[iced_upstream.tracking_decision] The change MUST record a decision to either track an upstream `iced-rs/iced` release or commit, or keep `iced-widgets` on upstream Iced and isolate `rats-local` Android glue in a Rats-owned platform crate used only by Android shells; in either case `iced-widgets` MUST NOT depend on the fork once the decision is executed, and the exact-pin rule and five-step upgrade procedure MUST remain.

#### Scenario: iced-widgets resolves only upstream Iced

r[iced_upstream.tracking_decision.scenario]
- GIVEN the executed decision
- WHEN `cargo tree -p iced-widgets` resolves Iced sources
- THEN every `iced*` package MUST come from upstream `iced-rs/iced` or crates.io, and every Iced visual and replay artifact MUST be regenerated with passing rails and smokes.

### Requirement: One Iced pin across manifests

r[iced_upstream.single_pin] The Iced boundary check MUST compare Iced source and revision in the root `Cargo.toml`, `mobile/folio/app/Cargo.toml`, and `mobile/iced-showcase-mobile/Cargo.toml`, and MUST fail on any difference.

#### Scenario: A mobile manifest drifts

r[iced_upstream.single_pin.scenario]
- GIVEN `mobile/iced-showcase-mobile/Cargo.toml` pinning a different Iced revision
- WHEN the Iced boundary check runs
- THEN it MUST fail naming both manifests and revisions.

### Requirement: AccessKit adoption boundary

r[iced_upstream.accesskit_boundary] Native accessibility for Iced MUST remain `unsupported` until the pinned upstream Iced exposes an accessibility API, `iced-widgets` maps validated Ratcore `SemanticSnapshot` nodes to it by stable identity without recomputing meaning, each claimed exact target has an assistive-technology receipt, and a separate Cairn adopts it; no fork-only accessibility patch MUST be accepted and `project_iced_semantics` output MUST NOT be classified as native accessibility evidence.

#### Scenario: Semantic projection cannot promote native accessibility

r[iced_upstream.accesskit_boundary.scenario]
- GIVEN a passing `project_iced_semantics` receipt and no assistive-technology receipt
- WHEN the Iced capability matrix is published
- THEN native accessibility MUST be `unsupported` with the revisit trigger and owner `iced-maintainers`.
