# UCAN Biometric Lease Approval Pill Specification Delta

## Purpose

Extends `ratcore::arlan_vault` and `ratcore::popover` with a pure, renderer-neutral UCAN Biometric Lease Approval Pill model, native GPU Iced widget (`iced-widgets::lease_approval_pill`, mountable on `iced-layer-shell` `Overlay`), and TUI/Dioxus/mobile parity adapters.

## ADDED Requirements

### Requirement: Pure UCAN lease request projection and caller-clocked TTL expiry

r[ucan_lease_approval_pill.model_and_ttl] `ratcore::arlan_vault` MUST provide a pure `LeaseApprovalModel` (paired with `ratcore::popover::PopoverState` for optional scope-detail expansion) that stores request ID, capability scope badge (resource, action, audience), requesting host (with Canario host-space accent) and agent identity, caller-supplied `issued_at` and `expires_at` ticks, and current lifecycle state (`Pending`, `AwaitingBiometric`, `Approved`, `AttenuatedApproved`, `Denied`, `Expired`); advancing the explicit caller tick to `now >= expires_at` MUST transition any non-terminal request to `Expired` deterministically and reject subsequent approval attempts.

#### Scenario: Lease expiring during biometric prompt blocks late approval

r[ucan_lease_approval_pill.model_and_ttl.scenario]
- GIVEN a pending UCAN lease request (`expires_at = 30_000`) currently in `AwaitingBiometric` at generation 1
- WHEN caller tick `30_000` arrives before biometric confirmation, followed by a late `BiometricSucceeded { generation: 1 }` message
- THEN tick `30_000` MUST transition the state to `Expired` and emit an expiry audit receipt, and the late biometric success MUST be rejected with `LeaseApprovalDiagnostic::ExpiredLease` without changing state to `Approved`.

### Requirement: 1-click / biometric Approve, Attenuate, and Deny transitions

r[ucan_lease_approval_pill.decisions_and_attenuation] `LeaseApprovalModel` MUST support `Approve` (full requested scope), `Attenuate` (narrowing capability scope or reducing TTL strictly below the requested ceiling, rejecting any widening attempt with `LeaseApprovalDiagnostic::AttenuationMustNarrow`), and `Deny` (immediate terminal rejection without biometric wait); requests marked `requires_biometric = true` MUST emit a generation-guarded `BiometricChallengeEffect` and enter `Approved`/`AttenuatedApproved` only after a matching `BiometricOutcome::Verified` message arrives.

#### Scenario: Attenuation attempting to widen TTL or scope fails closed

r[ucan_lease_approval_pill.decisions_and_attenuation.scenario]
- GIVEN a UCAN lease requesting `fs:read` on `/etc/onix` for `300s`
- WHEN an attenuation command requests `fs:write` or TTL `600s`
- THEN the reducer MUST reject the command with `LeaseApprovalDiagnostic::AttenuationMustNarrow`, keep the lease `Pending`, and emit no approval effect; narrowing to `fs:read` for `60s` MUST succeed and record the exact attenuation delta.

### Requirement: Deterministic BLAKE3 audit receipt emission

r[ucan_lease_approval_pill.audit_receipt] Every terminal transition (`Approved`, `AttenuatedApproved`, `Denied`, `Expired`) MUST emit a deterministic `LeaseAuditReceipt` value containing request ID, requesting host and agent, original scope, granted scope (if any), verifier class (`OneClick`, `BiometricVerified`, `None`), decision tick, and canonical BLAKE3 digest, without performing any filesystem or network I/O inside `ratcore`.

#### Scenario: Identical lease approval transitions emit byte-identical audit digests

r[ucan_lease_approval_pill.audit_receipt.scenario]
- GIVEN two independent `rats-sim` runs executing the same attenuated biometric approval sequence on identical ticks
- WHEN both runs emit `LeaseAuditReceipt`
- THEN their serialized receipt payloads and BLAKE3 digests MUST be byte-identical, and altering the attenuated TTL by 1 tick MUST change the BLAKE3 digest.

### Requirement: Native floating pill widget and cross-surface parity

r[ucan_lease_approval_pill.multi_surface_adapters] `iced-widgets` MUST provide a native GPU floating pill adapter (rendering scope badge, live tabular-numeral TTL countdown, Canario host badge, and Approve/Attenuate/Deny controls with 120 Hz spring entrance via `ratcore::motion_twos` and optional `iced-layer-shell` `Overlay` hosting), while Subwayrat, Meteorite, and mobile adapters MUST delegate all state transitions to `ratcore::arlan_vault::LeaseApprovalModel` and reproduce the canonical `rats-sim` receipt byte for byte.

#### Scenario: Keyboard and pointer denial produces identical receipts across all surfaces

r[ucan_lease_approval_pill.multi_surface_adapters.scenario]
- GIVEN the canonical UCAN lease approval `rats-sim` fixture covering inspect, attenuate, biometric verify, and expiry paths
- WHEN Iced, Subwayrat, Meteorite, and mobile adapters run the fixture
- THEN all four model receipts MUST match byte for byte.
