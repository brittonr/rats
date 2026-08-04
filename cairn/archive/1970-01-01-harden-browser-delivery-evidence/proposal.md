## Why

Rats browser evidence currently establishes exact development bundles and bounded Chromium behavior, but it is not a deployment-readiness rail. The Ratzilla entry page loads a font from a public CDN, bundle profiles do not enforce self-contained/offline assets or explicit base-path behavior, and there is no checked release-mode WASM size budget. Browser runtime claims are centered on one Chromium identity; another engine cannot be inferred from that receipt.

After functional Meteorite, Ratzilla, embedded, and browser-effect surfaces exist, delivery evidence should prove that selected bundles are reproducible, self-contained, bounded, and truthfully classified across exact engines. This remains narrower than product release, security, accessibility, or all-browser support.

## What Changes

- Inventory browser bundle entrypoints, generated JS/WASM/CSS/fonts/assets, external URLs, public/base paths, MIME requirements, runtime globals, and development-only dependencies.
- Remove or explicitly reject network-required runtime assets for maintained offline/self-contained profiles; vendor approved assets with license/source records or use bounded system fallbacks.
- Add deterministic release-mode builds, pinned optimizer/tool identities where used, per-entrypoint compressed/uncompressed size budgets, and meaningful size-regression diagnostics.
- Add base-path/subdirectory and restrictive deployment-header/CSP compatibility checks without claiming a security audit.
- Define exact browser-engine runtime cells and add at least one second maintained engine only after its render/interaction/effect scenarios have direct receipts; keep unsupported engines visible.
- Publish a browser delivery manifest and fail-closed profile separate from ordinary development smoke.

## Out of Scope

- PWA/service worker/offline cache semantics, app-store packaging, CDN operations, hosting accounts, TLS deployment, penetration testing, supply-chain certification, or universal CSP.
- Claiming every browser/version/OS/device, pixel identity, screen-reader behavior, performance on user hardware, or release eligibility.
- Moving asset acquisition, browser detection, optimizers, process execution, or deployment configuration into Ratcore or reusable component state.
- Hiding size regressions by raising budgets without reviewed evidence or treating gzip/Brotli size as runtime performance proof.

## Impact

- **Files**: Ratzilla/Meteorite HTML and asset configuration, checked license/source records, Dioxus/Trunk release commands, delivery manifest/budget tooling, browser harness engine adapters, workspace profile/CI/docs, and exact receipts.
- **Compatibility**: root and configured subpath deployment become explicit scenarios; external assets become forbidden or separately unsupported in maintained self-contained bundles.
- **Testing**: deterministic repeated release builds, manifest/hash/size checks, offline/no-network load, base-path/MIME/header cases, exact second-engine scenarios, stale/missing-tool negatives, and Cairn gates.
