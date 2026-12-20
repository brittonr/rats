# UCAN Biometric Lease Approval Pill Specification Delta

## Purpose

Extends `ratcore::arlan_vault` and `ratcore::popover` with a pure, renderer-neutral, Aspen-crate-free UCAN Biometric Lease Approval Pill model representing **Aspen Capability Authority (`molten-capability-authority-core`)** lease requests arriving over `onix.mesh.lease.v1` with hardware-rooted attenuation, instant mid-stream grant revocation feedback, and canonical BLAKE3 Preserves `LeaseAuditReceipt` values, paired with native GPU Iced widgets (`iced-widgets::lease_approval_pill`, mountable on `iced-layer-shell` `Overlay`) and thin TUI/Dioxus/mobile Aspen adapters.

## ADDED Requirements

### Requirement: Aspen Capability Authority (`onix.mesh.lease.v1`) lease projection, TTL expiry, and mid-stream revocation

r[ucan_lease_approval_pill.model_and_ttl] `ratcore::arlan_vault` MUST provide a pure `LeaseApprovalModel` (paired with `ratcore::popover::PopoverState` for optional scope-detail expansion) that projects **Aspen Capability Authority** lease requests (`onix.mesh.lease.v1`) via plain DTOs without importing Molten/Aspen crates, storing request ID, capability scope badge (resource, action, audience, hardware-root provenance), requesting host (with Canario host-space accent) and agent identity, caller-supplied `issued_at` and `expires_at` ticks, and lifecycle state (`Pending`, `AwaitingBiometric`, `Approved`, `AttenuatedApproved`, `Denied`, `Expired`, `Revoked`); advancing the explicit caller tick to `now >= expires_at` MUST transition any non-terminal request to `Expired` deterministically, and receiving a mid-stream Aspen Capability Authority revocation fact MUST immediately transition either an in-flight or active grant to `Revoked` with instant user-visible revocation feedback while rejecting subsequent stale approval attempts.

#### Scenario: Lease expiring or revoked mid-stream during biometric prompt blocks late approval

r[ucan_lease_approval_pill.model_and_ttl.scenario]
- GIVEN a pending `onix.mesh.lease.v1` request (`expires_at = 30_000`) currently in `AwaitingBiometric` at generation 1, and a second active approved lease receiving a mid-stream `GrantRevoked` fact from Aspen Capability Authority
- WHEN caller tick `30_000` arrives before biometric confirmation (followed by a late `BiometricSucceeded { generation: 1 }`), and the active lease receives `GrantRevoked { reason: "policy-revoked", tick: 12_000 }`
- THEN tick `30_000` MUST transition the first lease to `Expired`, reject the late biometric success with `LeaseApprovalDiagnostic::ExpiredLease`, and `GrantRevoked` MUST transition the active grant immediately to `Revoked` with visible revocation feedback and emit a canonical revocation receipt.

### Requirement: Hardware-rooted attenuation and 1-click / biometric Approve, Attenuate, and Deny transitions

r[ucan_lease_approval_pill.decisions_and_attenuation] `LeaseApprovalModel` MUST support `Approve` (full requested scope), hardware-rooted `Attenuate` (strictly narrowing capability scope, audience, or TTL below the requested ceiling and binding the attenuation proof request to the host hardware root, rejecting any widening attempt with `LeaseApprovalDiagnostic::AttenuationMustNarrow`), and `Deny` (immediate terminal rejection without biometric wait); requests marked `requires_biometric = true` MUST emit a generation-guarded `BiometricChallengeEffect` targeting the thin Aspen `onix.mesh.lease.v1` shell adapter and enter `Approved`/`AttenuatedApproved` only after a matching `BiometricOutcome::Verified` message arrives.

#### Scenario: Hardware-rooted attenuation attempting to widen TTL or scope fails closed

r[ucan_lease_approval_pill.decisions_and_attenuation.scenario]
- GIVEN an `onix.mesh.lease.v1` lease requesting `fs:read` on `/etc/onix` for `300s`
- WHEN an attenuation command requests `fs:write` or TTL `600s`
- THEN the reducer MUST reject the command with `LeaseApprovalDiagnostic::AttenuationMustNarrow`, keep the lease `Pending`, and emit no approval effect; narrowing to `fs:read` for `60s` MUST succeed and record the exact hardware-rooted attenuation delta.

### Requirement: Canonical BLAKE3 Preserves `LeaseAuditReceipt` emission

r[ucan_lease_approval_pill.audit_receipt] Every terminal transition (`Approved`, `AttenuatedApproved`, `Denied`, `Expired`, `Revoked`) MUST emit a deterministic canonical Preserves `LeaseAuditReceipt` value containing request ID, protocol (`onix.mesh.lease.v1`), requesting host and agent, original scope, granted/attenuated scope (if any), verifier class (`OneClick`, `BiometricHardwareRooted`, `None`), revocation reason (when `Revoked`), decision tick, and canonical BLAKE3 digest over the Preserves-encoded payload, without performing any filesystem, crypto-signing, or network I/O inside `ratcore`.

#### Scenario: Identical lease transitions emit byte-identical BLAKE3 Preserves audit receipts

r[ucan_lease_approval_pill.audit_receipt.scenario]
- GIVEN two independent `rats-sim` runs executing the same hardware-rooted attenuated biometric approval sequence and a mid-stream revocation sequence on identical ticks
- WHEN both runs emit `LeaseAuditReceipt`
- THEN their canonical Preserves payloads and BLAKE3 digests MUST be byte-identical, and altering the attenuated TTL by 1 tick MUST change the BLAKE3 digest.

### Requirement: Native floating pill widget and cross-surface Aspen adapter parity

r[ucan_lease_approval_pill.multi_surface_adapters] `iced-widgets` MUST provide a native GPU floating pill adapter (rendering scope badge, live tabular-numeral TTL countdown, Canario host badge, instant mid-stream revocation banner, and Approve/Attenuate/Deny controls with 120 Hz spring entrance via `ratcore::motion_twos` and optional `iced-layer-shell` `Overlay` hosting), while thin Aspen `onix.mesh.lease.v1` adapters in Wayland, Subwayrat, Meteorite, and mobile shells MUST delegate all state transitions to `ratcore::arlan_vault::LeaseApprovalModel` and reproduce the canonical `rats-sim` receipt byte for byte.

#### Scenario: Approve, attenuate, expiry, and mid-stream revocation produce identical receipts across all surfaces

r[ucan_lease_approval_pill.multi_surface_adapters.scenario]
- GIVEN the canonical UCAN lease approval `rats-sim` fixture covering `onix.mesh.lease.v1` inspect, hardware-rooted attenuate, biometric verify, mid-stream revocation, and expiry paths
- WHEN Iced, Subwayrat, Meteorite, and mobile adapters run the fixture
- THEN all four model receipts MUST match byte for byte.
