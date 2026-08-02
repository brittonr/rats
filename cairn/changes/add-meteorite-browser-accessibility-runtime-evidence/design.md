## Context

The accepted semantic core deliberately separates three evidence layers:

1. Ratcore semantic snapshot validation, updates, action eligibility, and hashes;
2. Meteorite-owned DOM role/attribute projection records;
3. an actual browser accessibility tree and assistive-technology runtime.

Layers 1 and 2 are tested. Layer 3 is currently unverified. A browser may transform, merge, omit, infer, reorder, or hide DOM semantics, and accessibility protocol representations vary by browser version. The new rail therefore observes a pinned browser and reports a capability matrix rather than treating expected DOM spelling as the oracle.

## Decisions

### 1. Prove a mounted browser tree, not a screen reader

**Choice:** The first rail mounts production Meteorite semantic projection/component paths in a finite browser fixture and inspects the browser's accessibility tree through a pinned supported automation/protocol surface. Evidence class is `browser-accessibility-tree-runtime`, not screen-reader, native platform, visual, or certification evidence.

**Rationale:** This closes the current DOM-to-browser gap while keeping stronger usability claims honest.

### 2. Pin and isolate browser tooling

**Choice:** Record exact browser binary/revision, automation protocol/client, Dioxus/web build target, host package source, command, flags, and sandbox/display mode. Reuse the repository's browser-smoke infrastructure where it can expose the required accessibility protocol; otherwise add a tooling-only client with no runtime dependency leakage.

The rail fails visibly when the browser/protocol is unavailable or incompatible. It does not silently substitute DOM scraping.

**Rationale:** Accessibility-tree shape is browser-version-dependent, and fallback text extraction would not prove the intended layer.

### 3. Mount production semantics from accepted fixtures

**Choice:** Build the existing `accessibility.menu-dialog` and `accessibility.tree` semantic fixtures, validate them through production Ratcore, map them through `project_dom_semantics`, and mount those records through a Meteorite-owned fixture component. The fixture may add only the minimal stable DOM correlation attributes and interaction shell needed for observation.

No second hand-authored ARIA tree or test-only semantic decision logic is allowed. Rejected semantic snapshots mount a content-free diagnostic shell or no semantic subtree according to existing adapter policy.

**Rationale:** The rail should detect adapter/mount/browser drift, not compare one test fixture to a duplicate expected fixture.

### 4. Use an explicit field capability matrix

**Choice:** For each bounded semantic role, state, property, relation, collection fact, action exposure, focus join, and live announcement, classify browser observation as direct, transformed, omitted-by-design, unsupported, volatile/unreliable, or untested. Every non-direct cell includes a reason and next action.

Only fields with stable browser exposure become required receipt assertions. DOM-only facts remain DOM evidence; platform behavior not represented by the browser protocol stays unclaimed.

**Rationale:** Browsers do not expose every semantic input one-to-one, and false exactness would make the rail brittle or misleading.

### 5. Normalize volatile browser identity without rewriting meaning

**Choice:** Correlate browser nodes to stable semantic IDs through allowlisted fixture attributes or deterministic accepted name/role/relationship joins. Remove browser-assigned backend/node IDs, process data, raw object references, volatile order where the protocol does not guarantee semantic order, timestamps, geometry, and host paths.

Normalization may sort records only where order is not itself the tested reading/collection fact. It cannot add missing roles/states/names or rewrite browser output to match Ratcore.

**Rationale:** Checked artifacts need deterministic bytes, but normalization must not manufacture support.

### 6. Keep focus and actions carefully scoped

**Choice:** The rail may verify that a DOM focus operation through the mounted fixture yields the expected current browser accessibility focus correlation when the harness supports it. This remains browser focus evidence, not physical keyboard or screen-reader focus proof.

Semantic action tests continue to call the production generation/eligibility/contextual route seams. Browser accessibility-tree presence alone emits no action. Assistive action invocation through a platform API is deferred unless a separate rail can prove it without synthetic equivalence.

**Rationale:** Readability, focus observation, and action authority are separate capabilities.

### 7. Keep receipts finite and fixture-only

**Choice:** Receipts include schema, fixture ID, semantic generation/hash, renderer target/adapter, browser identity, normalized allowlisted node facts, capability status, diagnostics, and receipt hash. Bounds cover node count, depth, relation count, text bytes, and artifact bytes.

Artifacts contain only repository-owned fixture labels. Raw CDP messages remain ephemeral test diagnostics and are sanitized/truncated on failure.

**Rationale:** Accessibility trees can expose page content; the evidence rail must not become an ambient capture tool.

### 8. Separate lifecycle and evidence failures

**Choice:** Distinguish build/mount failure, browser unavailable, protocol unsupported, fixture rejected, accessibility tree missing, correlation ambiguous, expected fact absent, unexpected sensitive fact, normalization overflow, and artifact drift. None is passing evidence.

**Rationale:** A skipped browser check or a mounted DOM is not a successful accessibility-runtime receipt.

## Validation strategy

- Audit and pin browser/tooling sources and resolved dependencies.
- Reuse existing deterministic semantic hashes and prove fixture mounting comes from accepted snapshots.
- Exercise menu/dialog, tree/collection, disabled/hidden, values/actions, focus, and live-status cases according to the capability matrix.
- Seed adapter omission, stale generation, duplicate correlation, browser-node volatility, excessive tree, and sensitive/unexpected text failures.
- Run repeated captures and compare normalized bytes while retaining meaningful reading/collection order.
- Verify no browser/protocol types or dependencies enter Ratcore and normal component builds do not require the harness.
- Publish exact commands/results and keep screen-reader/native/platform statuses unchanged.

## Risks / Trade-offs

- Browser accessibility protocol output changes between revisions. Pin the evidence target and require explicit matrix/receipt migration rather than loose assertions.
- Correlation attributes can accidentally become production semantics. Keep them fixture-scoped or use existing stable IDs without exposing application authority.
- Headless mode may differ from a desktop browser/AT stack. State that limitation and do not promote screen-reader or physical-platform support.
- Some relations or live-region behavior may not be observable reliably. Keep those cells DOM-only or untested rather than inventing a proxy.
- Browser tooling can increase CI weight. Keep a focused profile and separate unavailable infrastructure from semantic failure while treating both as non-passing.
