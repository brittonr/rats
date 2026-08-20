# Browser Delivery Evidence Specification Delta

## Purpose

Defines self-contained, size-bounded, deployment-path-aware, exact-engine evidence for maintained Rats browser entrypoints without converting it into a whole-product release or security claim.

## ADDED Requirements

### Requirement: Browser delivery manifest

r[browser_delivery_evidence.manifest] Every maintained browser entrypoint MUST publish a normalized delivery manifest naming exact source/profile/command/tool identities, relative output files, roles, media types, byte sizes, content hashes, external URL inventory, base/public path policy, required runtime globals, and fixed non-claims.

#### Scenario: Unknown or stale artifact fails manifest validation

r[browser_delivery_evidence.manifest.scenario]
- GIVEN a bundle adds, removes, changes, misclassifies, or stale-copies an artifact, tool, command, entrypoint, media type, external URL, or base path
- WHEN delivery manifest validation runs
- THEN the manifest MUST be non-passing and MUST NOT expose absolute host paths or accept unknown output as an ignored file.

### Requirement: Self-contained maintained assets

r[browser_delivery_evidence.self_contained_assets] A maintained self-contained browser profile MUST load all required runtime code, styles, fonts, icons, images, and fixture assets from the checked bundle or documented system fallbacks and MUST record immutable source/license facts for vendored third-party assets.

#### Scenario: Required external fetch is rejected

r[browser_delivery_evidence.self_contained_assets.scenario]
- GIVEN an entrypoint references a CDN, protocol-relative URL, ambient filesystem path, host-specific asset, or another unclassified external resource
- WHEN the profile loads with outbound network denied
- THEN readiness MUST fail and the resource MUST be removed, vendored with provenance, or kept explicitly outside maintained self-contained support.

### Requirement: Reviewed release size budgets

r[browser_delivery_evidence.release_budgets] Browser delivery validation MUST use exact release build and optional optimizer/compression tool identities and MUST enforce reviewed per-entrypoint raw and selected compressed budgets for WASM, JavaScript, CSS, fonts/assets, and total output.

#### Scenario: Size regression is visible

r[browser_delivery_evidence.release_budgets.scenario]
- GIVEN a bundle exceeds one role or total budget, changes optimizer/compression settings, lacks a required tool, or raises a budget without reviewed rationale
- WHEN release evidence runs
- THEN the profile MUST fail with bounded old/new role counts and MUST NOT treat compressed size as startup, memory, responsiveness, or network-performance proof.

### Requirement: Root and subpath deployment compatibility

r[browser_delivery_evidence.deployment_paths] Each maintained entrypoint SHALL load from repository-defined root and configured subpath scenarios with correct asset resolution, WASM/JS/CSS/font media types, and selected restrictive header/CSP compatibility.

#### Scenario: Deployment compatibility is not security certification

r[browser_delivery_evidence.deployment_paths.scenario]
- GIVEN the bundle loads under the selected headers and CSP directives
- WHEN evidence is published
- THEN it MAY claim only tested path/header compatibility, while broken paths, wrong MIME, missing assets, and unexpected inline/eval/network requirements MUST fail and no penetration-testing or universal-CSP claim may be made.

### Requirement: Exact browser-engine matrix

r[browser_delivery_evidence.engine_matrix] Browser runtime support MUST identify exact browser engine/version and runner coordinates, required entrypoint scenarios, feature differences, result, and freshness, and one engine's receipt MUST NOT satisfy another engine.

#### Scenario: Second engine requires direct scenarios

r[browser_delivery_evidence.engine_matrix.scenario]
- GIVEN Chromium passes and Firefox, WebKit, or another engine is considered
- WHEN that engine's cell is evaluated
- THEN only its own direct build-load, render, required interaction/effect, failure, and cleanup receipts MAY pass the cell; screenshots, semantics, simulations, or Chromium output MUST leave it partial, unsupported, or untested.

### Requirement: Browser delivery verification

r[browser_delivery_evidence.verification] The workspace MUST provide repeated isolated release builds, manifest/hash/size freshness, no-network asset loading, root/subpath/MIME/header scenarios, exact-engine runtime and failure tests, privacy scans, missing-tool negatives, CI selection, portal documentation, and fail-closed aggregation.

#### Scenario: Delivery evidence remains a bounded claim

r[browser_delivery_evidence.verification.scenario]
- GIVEN all maintained delivery cells pass
- WHEN closeout is published
- THEN Rats MAY claim only the exact entrypoints, bundles, budgets, paths, headers, assets, engines, and scenarios recorded and MUST NOT claim PWA offline semantics, all browsers/devices, performance, accessibility, security certification, hosting correctness, downstream support, or release eligibility.
