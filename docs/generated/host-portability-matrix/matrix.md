# Generated Rats host portability matrix

Only `supported` exact profile/target cells are claims. Missing, failed, stale, blocked, unsupported, partial, cross-only, and irrelevant states never promote another cell.

Non-claims: `not-all-os;not-other-architectures;not-release;not-downstream;not-security;not-accessibility`.

| Profile | Exact target | Status | Required grades | Reason |
| --- | --- | --- | --- | --- |
| `evidence-only` | `aarch64-apple-darwin` | **irrelevant** |  | `irrelevant` |
| `evidence-only` | `wasm32-unknown-unknown` | **irrelevant** |  | `irrelevant` |
| `evidence-only` | `x86_64-pc-windows-msvc` | **irrelevant** |  | `irrelevant` |
| `evidence-only` | `x86_64-unknown-linux-gnu` | **irrelevant** |  | `irrelevant` |
| `meteorite-components-wasm` | `aarch64-apple-darwin` | **irrelevant** |  | `irrelevant` |
| `meteorite-components-wasm` | `wasm32-unknown-unknown` | **stale** | compile | `compile=stale` |
| `meteorite-components-wasm` | `x86_64-pc-windows-msvc` | **irrelevant** |  | `irrelevant` |
| `meteorite-components-wasm` | `x86_64-unknown-linux-gnu` | **irrelevant** |  | `irrelevant` |
| `meteorite-showcase-web` | `aarch64-apple-darwin` | **irrelevant** |  | `irrelevant` |
| `meteorite-showcase-web` | `wasm32-unknown-unknown` | **stale** | browser-runtime, compile | `browser-runtime=stale,compile=stale` |
| `meteorite-showcase-web` | `x86_64-pc-windows-msvc` | **irrelevant** |  | `irrelevant` |
| `meteorite-showcase-web` | `x86_64-unknown-linux-gnu` | **irrelevant** |  | `irrelevant` |
| `meteorite-web` | `aarch64-apple-darwin` | **irrelevant** |  | `irrelevant` |
| `meteorite-web` | `wasm32-unknown-unknown` | **stale** | browser-runtime, compile | `browser-runtime=stale,compile=stale` |
| `meteorite-web` | `x86_64-pc-windows-msvc` | **irrelevant** |  | `irrelevant` |
| `meteorite-web` | `x86_64-unknown-linux-gnu` | **irrelevant** |  | `irrelevant` |
| `native-iced` | `aarch64-apple-darwin` | **missing** | compile, native-host-test, native-runtime-smoke | `compile=missing,native-host-test=missing,native-runtime-smoke=missing` |
| `native-iced` | `wasm32-unknown-unknown` | **irrelevant** |  | `irrelevant` |
| `native-iced` | `x86_64-pc-windows-msvc` | **missing** | compile, native-host-test, native-runtime-smoke | `compile=missing,native-host-test=missing,native-runtime-smoke=missing` |
| `native-iced` | `x86_64-unknown-linux-gnu` | **supported** | compile, native-host-test, native-runtime-smoke | `all-required-grades-passed` |
| `native-iced-wayland` | `aarch64-apple-darwin` | **irrelevant** |  | `irrelevant` |
| `native-iced-wayland` | `wasm32-unknown-unknown` | **irrelevant** |  | `irrelevant` |
| `native-iced-wayland` | `x86_64-pc-windows-msvc` | **irrelevant** |  | `irrelevant` |
| `native-iced-wayland` | `x86_64-unknown-linux-gnu` | **supported** | native-runtime-smoke | `all-required-grades-passed` |
| `native-terminal` | `aarch64-apple-darwin` | **missing** | compile, native-host-test, native-runtime-smoke | `compile=missing,native-host-test=missing,native-runtime-smoke=missing` |
| `native-terminal` | `wasm32-unknown-unknown` | **irrelevant** |  | `irrelevant` |
| `native-terminal` | `x86_64-pc-windows-msvc` | **missing** | compile, native-host-test, native-runtime-smoke | `compile=missing,native-host-test=missing,native-runtime-smoke=missing` |
| `native-terminal` | `x86_64-unknown-linux-gnu` | **supported** | compile, native-host-test, native-runtime-smoke | `all-required-grades-passed` |
| `pure-core` | `aarch64-apple-darwin` | **missing** | compile, native-host-test | `compile=missing,native-host-test=missing` |
| `pure-core` | `wasm32-unknown-unknown` | **stale** | compile | `compile=stale` |
| `pure-core` | `x86_64-pc-windows-msvc` | **missing** | compile, native-host-test | `compile=missing,native-host-test=missing` |
| `pure-core` | `x86_64-unknown-linux-gnu` | **supported** | compile, native-host-test | `all-required-grades-passed` |
| `ratzilla-web` | `aarch64-apple-darwin` | **irrelevant** |  | `irrelevant` |
| `ratzilla-web` | `wasm32-unknown-unknown` | **stale** | browser-runtime, compile | `browser-runtime=stale,compile=stale` |
| `ratzilla-web` | `x86_64-pc-windows-msvc` | **irrelevant** |  | `irrelevant` |
| `ratzilla-web` | `x86_64-unknown-linux-gnu` | **irrelevant** |  | `irrelevant` |
| `reusable-subwayrat` | `aarch64-apple-darwin` | **missing** | compile, native-host-test | `compile=missing,native-host-test=missing` |
| `reusable-subwayrat` | `wasm32-unknown-unknown` | **stale** | compile | `compile=stale` |
| `reusable-subwayrat` | `x86_64-pc-windows-msvc` | **missing** | compile, native-host-test | `compile=missing,native-host-test=missing` |
| `reusable-subwayrat` | `x86_64-unknown-linux-gnu` | **supported** | compile, native-host-test | `all-required-grades-passed` |

## Rejected receipt/policy diagnostics

- `PackageSetMismatch` / `receipt.reusable-subwayrat.wasm32-unknown-unknown.compile`
- `StaleSource` / `receipt.meteorite-components-wasm.wasm32-unknown-unknown.compile`
- `StaleSource` / `receipt.meteorite-showcase-web.wasm32-unknown-unknown.browser-runtime`
- `StaleSource` / `receipt.meteorite-showcase-web.wasm32-unknown-unknown.compile`
- `StaleSource` / `receipt.meteorite-web.wasm32-unknown-unknown.browser-runtime`
- `StaleSource` / `receipt.meteorite-web.wasm32-unknown-unknown.compile`
- `StaleSource` / `receipt.pure-core.wasm32-unknown-unknown.compile`
- `StaleSource` / `receipt.ratzilla-web.wasm32-unknown-unknown.browser-runtime`
- `StaleSource` / `receipt.ratzilla-web.wasm32-unknown-unknown.compile`
- `StaleSource` / `receipt.reusable-subwayrat.wasm32-unknown-unknown.compile`
