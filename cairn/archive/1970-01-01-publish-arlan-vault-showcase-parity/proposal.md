## Why

Implementing 39 ports across three batches does not by itself make them usable
or keep future drift visible. Rats needs one discoverable showcase catalog with
shared fixture identities, controls, edge states, attribution, exact renderer
support, and evidence grades. Without a final integration change, individual
ports could be present in source while absent from `rat-showcase` or
`met-showcase`, terminal approximations could be presented as parity, and stale
reference/source mappings could go unnoticed.

## What Changes

- Register all 39 Vault ports in the existing renderer-neutral showcase fixture
  and browser showcase catalogs.
- Add a dedicated Vault section/gallery to `rat-showcase` and `met-showcase`,
  using renderer-owned navigation and presentation over shared catalog facts.
- Publish exact target support for Subwayrat native terminal,
  Subwayrat-through-Ratzilla browser buffer, and Meteorite browser, without
  counting Ratzilla as an independent graphics implementation.
- Add representative normal, edge, reduced-motion, missing-resource,
  unsupported-capability, and malformed states.
- Generate source-attribution, feature-coverage, terminal-divergence,
  accessibility, and evidence matrices plus deterministic artifact manifests.
- Require direct runtime evidence before runtime/visual cells become complete;
  compile, semantic, snapshot, screenshot, and simulation grades remain
  distinct.

## Out of Scope

- Requiring every effect to look identical across terminal and browser targets.
- Promoting Iced, Ratzilla, or test backends to maintained independent visual
  parity based on these fixtures.
- Shipping upstream media assets or turning showcase controls into persisted
  application settings.
- Claiming full browser/platform/GPU coverage from one Chromium receipt.

## Impact

- **Files**: Ratcore showcase catalog/fixtures, `rat-showcase`, `met-showcase`,
  browser portal data, generated docs/artifact manifests, validation tools,
  README/docs links, and this Cairn delta.
- **Dependencies**: no renderer dependency enters Ratcore. Showcase shells use
  their existing target-owned dependencies.
- **Testing**: catalog/coverage diagnostics, all-port presence, fixture replay,
  snapshots, browser mounts/interactions, resource/failure states,
  accessibility and reduced-motion checks, artifact freshness, workspace
  profiles, and Cairn gates.
