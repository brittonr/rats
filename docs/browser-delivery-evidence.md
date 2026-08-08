# Browser delivery evidence

`./tools/check-workspace.sh browser-delivery` is the fail-closed release-delivery rail for the maintained `rat-ratzilla` and `met-showcase` browser entrypoints. It is separate from development smoke, reusable WASM compilation, accessibility, persistence, application-effect, and embedding evidence.

## Maintained bundle contract

The profile performs repeated clean-output release builds and publishes normalized manifests under `docs/generated/browser-delivery/`. Each manifest records repository-relative artifacts, role, exact media type, raw and deterministic gzip (`gzip -n -9`) bytes, SHA-256, source and command hashes, tool identities, root and configured subpath policy, runtime globals, external URL inventory, and fixed non-claims. Generated hashed output names are discovered and then normalized to stable role names; content hashes and integrity values remain authoritative rather than a build-directory-specific filename token.

The configured paths are:

| Entrypoint | Root | Subpath |
|---|---|---|
| `rat-ratzilla` | `/` | `/rats/rat-ratzilla/` |
| `met-showcase` | `/` | `/rats/met-showcase/` |

Ratzilla uses only the documented system monospace fallback from `subwayrat/crates/rat-ratzilla/index.html`; the former public-CDN font dependency is removed. Meteorite's generated focus-trap JavaScript comes from the Cargo-locked Dioxus components revision and its license/source facts are checked in `docs/generated/browser-delivery/assets.tsv`. There are no maintained bundled font files.

Release Rust paths are remapped and a deterministic same-length sanitizer removes remaining build-home/store prefixes embedded by asset metadata before hashing. Absolute host paths, source maps, development assets, external HTTP(S), protocol-relative URLs, unknown file roles, and unclassified MIME types fail validation. This is self-contained bundle evidence, not PWA cache or permanent offline behavior.

## Optimizer, compression, and budgets

Trunk `0.21.14` uses its pinned Binaryen `wasm-opt version_123` release path for Ratzilla. The `dx 0.7.9` CLI is explicitly configured with `web.wasm_opt.level = "0"`; `tools/wasm-opt-o0` is a source-hashed fail-closed pass-through adapter because Dioxus still invokes the executable at O0. It rejects every optimization level other than O0. The Meteorite claim is therefore Rust release optimization with no Binaryen optimization, not an optimized-WASM claim.

`docs/generated/browser-delivery/budgets.tsv` contains reviewed per-role and total raw/gzip ceilings. A profile failure reports the entrypoint, role, observed count, and limit. Budget increases require changing the checked rationale and regenerate source-bound receipts. Raw/gzip size does not prove startup time, memory, responsiveness, transfer behavior, or user-hardware performance.

## Deployment-header compatibility

The release harness serves exact HTML, JavaScript, WASM, CSS, and WOFF2 media types with `X-Content-Type-Options: nosniff`, `Referrer-Policy: no-referrer`, and this selected CSP:

```text
default-src 'self'; script-src 'self' 'unsafe-inline' 'wasm-unsafe-eval'; style-src 'self' 'unsafe-inline'; connect-src 'self'; img-src 'self' data:; font-src 'self'; object-src 'none'; base-uri 'none'; frame-ancestors 'none'
```

`unsafe-inline` is explicitly required by generated Trunk bootstrap/style content; `wasm-unsafe-eval` is required for WebAssembly. No general `unsafe-eval` or network origin is permitted. Root and subpath loads, representative interaction, runtime cleanup, exact MIME, request confinement, and unexpected runtime errors are checked. This is compatibility with one reviewed header set, not CSP universality, penetration testing, or security certification.

## Exact engine matrix

`docs/generated/browser-delivery/engines.tsv` and `receipt.json` keep engine identities nominal. Chromium runs with background networking disabled and a host resolver rule that denies non-loopback names. Firefox runs through the exact Geckodriver identity with telemetry/captive-portal preferences disabled. Each maintained engine executes its own root/subpath build-load, mounted render, representative interaction, malformed-import effect rejection with unrelated state preserved, failure handling, and Ratzilla cleanup scenarios; no screenshot, semantic result, simulation, or other engine's output can promote a cell. Clipboard permission success, picker cancellation, download completion, and other application-effect mechanisms remain in their separate capability rails and are not inferred.

The matrix does not claim other browser versions, engines, operating systems, devices, pixel identity, accessibility, application-effect permissions, hosting/TLS correctness, downstream support, or release eligibility. Browser profiles, raw DOM, raw console output, random ports, and absolute artifact paths remain ignored under `target/`.
