## Context

Development smoke proves the bundles can be served from loopback and interacted with in one selected Chromium. Delivery hardening has different evidence: all runtime files must be known, asset acquisition and licenses reviewed, release commands deterministic enough for checked manifests, size regressions bounded, deployment paths tested, and engine receipts kept nominally distinct.

## Decisions

### 1. Generate a per-entrypoint delivery manifest

Each maintained entrypoint (`rat-ratzilla`, `met-showcase`, and the combined embedding surface if distinct) records source/profile/command/tool identities; relative output paths; file roles; media types; byte sizes and content hashes; external URL inventory; base/public path policy; required runtime globals; and fixed non-claims. Paths are repository/output-relative and artifacts contain no build-host absolute paths.

Manifest comparison permits only reviewed volatile fields. Hashed bundle filenames may vary with content and are correlated through role and hash, not hard-coded names.

### 2. Maintained bundles are self-contained

A maintained self-contained profile performs browser load with outbound network disabled and rejects external HTTP(S), protocol-relative, ambient filesystem, or host-specific asset references. Fonts/icons/images are vendored with immutable source/license records or replaced by documented system fallbacks. This proves absence of required external fetch in the tested bundle, not permanent offline application semantics.

### 3. Release size budgets are explicit and reviewed

Release builds use pinned Dioxus/Trunk/Rust/wasm-bindgen and optional optimizer identities. Budgets are per role (WASM, JS glue, CSS, fonts/assets, total) and record raw plus one selected compression measurement using a pinned tool/settings. A regression fails with old/new counts and largest changed roles; changing the budget requires documented rationale and regenerated evidence.

Size evidence does not prove startup time, memory, responsiveness, or network performance.

### 4. Deployment and engine coordinates stay nominal

The harness tests root and one configured subpath with correct WASM/JS/CSS/font MIME handling and selected restrictive headers. CSP checks inventory required directives and reject unexpected inline/eval/network needs; they are compatibility evidence, not a security certification.

Browser engines receive separate identities and required scenario sets. A second engine is maintained only when tooling, exact version, lifecycle, render, input, effects used by the entrypoint, cleanup, and failure receipts pass. Missing engines remain unsupported/untested and cannot borrow Chromium evidence.

## Validation Strategy

- Generate manifests twice from clean isolated release builds and compare normalized role/hash/size facts.
- Run static external URL, absolute path, development server, source map/privacy, and unclassified asset scans.
- Load every maintained entrypoint with outbound network denied at root and configured subpath; verify MIME, readiness, representative interactions, effects required by that entrypoint, and no unexpected console/runtime output.
- Verify size budget success and seeded WASM/JS/CSS/asset overages, stale tool identity, missing optimizer/compressor, malformed manifest, and unreviewed budget changes.
- Run exact Chromium and one candidate second-engine adapter; promote only direct passing cells and keep feature differences explicit.
- Preserve existing development, accessibility, persistence, host-effect, native, and authority evidence as separate claims.
