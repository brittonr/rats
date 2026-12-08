# Host Portability Evidence Specification Delta

## Purpose

Names the owner of the host-portability policy and the receipt-writing command
after moving the policy out of Ratcore.

## MODIFIED Requirements

### Requirement: Host portability matrix is a maintained workspace gate

r[host_portability_evidence.verification] The workspace MUST provide deterministic profile commands, direct-host CI selection, package-set and receipt freshness checks, malformed receipt/matrix seeds, documentation generation, and a fail-closed aggregate gate that can run ordinary metadata and pure checks without requiring a downstream checkout. The policy MUST live in `rats_verify::host_portability`, receipt-writing commands MUST remain in `cargo xtask matrix run`, and Ratcore MUST retain no host-portability policy.

#### Scenario: Matrix closeout remains a bounded claim

r[host_portability_evidence.verification.scenario]
- GIVEN every maintained required cell passes
- WHEN closeout is published
- THEN Rats MAY claim the exact listed target/package/evidence scope but MUST NOT claim all operating systems, architectures, renderers, terminals, browsers, downstream products, distribution readiness, security, accessibility action delivery, or release eligibility.
