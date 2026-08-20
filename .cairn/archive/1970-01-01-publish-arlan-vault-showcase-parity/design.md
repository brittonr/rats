## Context

The accepted showcase-fixture and renderer-target policies already provide
stable fixture IDs, support scopes, diagnostics, edge states, browser catalog
facts, snapshot evidence status, and explicit unsupported reasons. Animation
parity compares logical state rather than pixels. This change extends those
contracts; it does not create a competing Vault-only registry.

## Catalog integration

Each extracted slug maps to one stable `vault.<slug>` fixture family with:

- reference manifest/source checksums and attribution link;
- implementation batch and Rust module/component paths;
- defining behavior and bounded controls;
- normal, reduced-motion/static, missing-resource, capability-denied, and
  relevant malformed/oversized states;
- explicit required renderer-family/target scope;
- accessibility description and interaction availability;
- support grade, divergence reason, evidence artifact/receipt, and next action.

Generation rejects any mismatch between the 39-entry reference manifest, the
accepted port catalog, implementation receipts, fixtures, source mappings, and
coverage rows.

## Showcase surfaces

`rat-showcase` presents terminal-supported ports and keeps approximate/static/
unsupported rows visible with reasons. It must not hide shader effects merely
because they cannot render exactly. Ratzilla may expose the same Ratatui buffer
surface in the browser; its receipt proves delivery/input for that exact target,
not a second graphics implementation.

`met-showcase` presents supported DOM/CSS/SVG/Canvas/WebGL ports and visible
fallback/error states. Browser resource acquisition remains controlled by the
showcase application. Both surfaces derive labels, controls, state names,
source links, and support facts from shared validated data while renderer shells
own layout and paint.

## Evidence

Evidence is recorded per fixture, state, exact target, adapter, build profile,
source hash, command hash, and artifact hash:

1. semantic reducer/replay evidence;
2. compile/bundle evidence;
3. deterministic renderer snapshot/artifact evidence;
4. mounted interaction/runtime evidence;
5. visual screenshot evidence where useful;
6. platform/GPU-specific evidence only for the exact captured profile.

No grade promotes another. Artifact manifests use BLAKE3 as required by existing
runtime-evidence policy; reference integrity continues using the checked-in
SHA-256 file list. Stale source, command, profile, target, or artifact hashes
remove completion.

## Representative runtime suite

Running all animated effects continuously would make tests expensive and flaky.
Every port still needs deterministic semantic and adapter evidence. Direct
mounted suites select at least one representative from each mechanism family:
Canvas raster/interaction, terminal cells, CSS/SVG, WebGL multipass/context
loss, media denial, pointer/keyboard interaction, reduced motion, and missing
resource. Entries not directly mounted retain a non-runtime grade unless their
exact path is covered by a parameterized mounted harness with matching receipt.

## Accessibility and scheduling

The gallery exposes effect descriptions, control labels, focus order, keyboard
routes, reduced-motion state, and unsupported reasons. Tests verify hidden cards
and reduced-motion/static states do not retain active frame loops, media, pointer
capture, observers, or graphics contexts. Decorative output is not duplicated
in semantic trees.

## Failure behavior

Unknown/duplicate fixtures, missing implementation receipts, stale source or
artifacts, unsupported targets without reasons, complete status without evidence,
unbounded edge data, renderer initialization failure, and missing resources
remain visible diagnostics. The catalog never silently drops a port.
