## Context

`met-showcase` and `rat-ratzilla` prove that both renderer stacks can run in a browser, but they are separate entrypoints with separate launch knowledge. The accepted `showcase-fixtures` spec already defines shared fixture and parity data, and the accepted `subwayrat-web-renderer` spec already defines the Ratzilla web-renderer boundary. This change connects those contracts into a discoverable browser showcase portal.

## Decisions

### 1. Put web showcase facts in a pure catalog

**Choice:** Add a Ratcore-owned browser showcase catalog with entries for web-capable surfaces. Each entry records a stable ID, renderer label, package name, crate path, title, launch command, bundle command, validation profile, fixture IDs, evidence links, and unsupported/native-only reasons.

**Rationale:** Catalog validation can be tested without Dioxus, Ratzilla, Trunk, Chromium, filesystem reads, or process execution. Renderer shells consume already-validated facts instead of duplicating command strings and fixture metadata.

### 2. Keep browser shells renderer-owned

**Choice:** The portal may render as static documentation, a generated HTML page, or a thin Meteorite section, but it must not make Ratcore depend on DOM APIs or bundlers. `met-showcase` remains the Dioxus app shell; `rat-ratzilla` remains the Ratzilla ratatui web shell.

**Rationale:** Ratcore stays a functional core. Browser initialization, bundling, DOM lifecycle, and smoke-runner I/O belong in the imperative shells and validation scripts.

### 3. Treat unsupported web paths as visible catalog rows

**Choice:** Native-only terminal behavior, unsupported browser input, missing bundlers, and fixtures without browser support stay visible as diagnostics or unsupported rows.

**Rationale:** A portal that only lists successful demos can hide parity gaps. The showcase should be useful for choosing future renderer work, so gaps need stable IDs and reasons.

### 4. Validate before presenting complete status

**Choice:** A browser showcase entry may claim complete evidence only when its package checks, bundle build, and relevant smoke tests have passing evidence or an explicit unsupported reason.

**Rationale:** Existing web evidence already separates typecheck, link, bundle, and smoke. The portal should preserve that accuracy instead of flattening everything into a single "works" label.

## Risks / Trade-offs

- A single portal can imply that Meteorite and Ratzilla bundles share one runtime. Keep entries as links or separately bundled targets unless a later change approves a combined runtime.
- Browser smoke coverage can be environment-dependent. Missing Trunk or Chromium should fail closed with setup diagnostics, not silently downgrade evidence.
- Command strings in catalog data can drift. Prefer shared constants and validation tests that assert README/docs references match catalog entries where practical.
