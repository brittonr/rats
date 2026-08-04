## Why

Rats has more browser-WASM-compatible library code than its maintained portability matrix records. A current `wasm32-unknown-unknown` sweep checks 27 reusable Subwayrat packages: 26 compile with their default features, while `rat-layers` fails because `uuid` v4 generation has no selected WASM randomness source. All current Meteorite production packages typecheck for the same target with the web feature, but the maintained `meteorite-web` package profile contains only `met-core` and `met-widgets`, and reusable Subwayrat WASM remains classified as irrelevant.

Simply enabling `uuid/js` everywhere would make the build green while leaving ambient identity generation inside reusable libraries. `rat-layers::LayerId::new` and Meteorite docking node generation should instead receive identity from an owning application/adapter so browser Web Crypto, native randomness, deterministic tests, and downstream identity remain separate authorities.

## What Changes

- Inventory every package in the reusable Subwayrat and Meteorite component profiles against `wasm32-unknown-unknown`, including exact default/feature selection and target-only dependencies.
- Replace reusable ambient UUID creation in the admitted profile with caller-supplied typed identity; keep random/Web Crypto acquisition at named application or backend-adapter edges.
- Add a maintained compile requirement for the complete reusable Subwayrat profile and a distinct Meteorite component-library WASM compile profile.
- Add repository-owned profile commands, generated package-set hashes, dependency checks, CI selection, malformed/stale-profile tests, and exact compile receipts.
- Keep native terminal adapters, application shells, examples, browser runtime, and downstream application support outside the compile-only claim.

## Out of Scope

- Making `rat-inline`, `rat-showcase`, native Crossterm examples, or PTY/process behavior compile for browser WASM.
- Adding a universal ID generator, platform trait, browser global, callback store, or `web-sys` dependency to Ratcore or reusable defaults.
- Claiming mounted browser behavior, visual parity, host effects, WASI, wasm threads, every feature combination, or all browser engines from a compile receipt.
- Silently preserving source compatibility through a fallback identity that can collide or infer authority.

## Impact

- **Files**: `rat-layers` identity and stack APIs, applicable Meteorite docking identity construction, package manifests, Ratcore portability profiles/requirements/tests, generated portability files, `tools/check-workspace.sh`, CI, and WASM/portability documentation.
- **Compatibility**: ambient `new`/`Default` conveniences that manufacture authoritative IDs may require an explicit source-breaking migration to constructors accepting caller-owned IDs. Existing serialization/backing UUID formats remain distinct from generation authority.
- **Testing**: exact package sweeps, default/no-default checks where supported, forbidden native dependency scans, caller-supplied identity tests, stale package-set negatives, and maintained matrix gates.
