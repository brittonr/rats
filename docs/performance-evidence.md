# Linux and Chromium performance evidence

Rats keeps a short, bounded performance suite for selected user paths. The suite separates semantic output hashes and accepted operation counts from elapsed measurements. A semantic hash does not prove speed, and an elapsed sample does not prove correctness.

## Protocol

Native evidence uses the release profile on `x86_64-unknown-linux-gnu`. Each scenario has two warm-ups and nine direct samples. The report records median and p95 microseconds. One sample has a five-second timeout. A run is blocked if it has fewer than seven samples, exceeds 500% p95-to-minimum dispersion relative to the median, changes a semantic output, times out, or exceeds a reviewed ceiling.

Browser evidence uses the maintained exact Chromium in the Meteorite Nix shell and a release Trunk bundle. It takes seven fresh-profile samples for render and seven for an accepted Enter interaction. Injected measurement code records navigation-to-application-start, navigation-to-first-nonempty-grid, and dispatch-to-first-DOM-mutation. Existing smoke validation still requires the accepted render and interaction markers and rejects console/runtime errors. Browser processes and profiles are cleaned by the existing bounded smoke harness.

The checked scenario inventory is `docs/performance-scenarios.tsv`. Reviewed ceilings are in `docs/performance-native-budgets.tsv` and `docs/performance-browser-budgets.tsv`. Accepted reports are in `docs/generated/performance/`. Timing ceilings are deliberately wider than the first local baseline because shared-runner noise must block instead of causing an implicit baseline rewrite.

## Run the suite

Short Linux evidence:

```bash
./tools/check-workspace.sh performance-short
```

Extended exact Chromium evidence:

```bash
./tools/check-workspace.sh performance-extended
```

The extended profile rebuilds the release bundle and takes new browser samples. Neither profile rewrites the accepted reports or budget files. A baseline or ceiling update requires a reviewed source change and a new direct receipt.

## Scope and non-claims

The native scenarios cover starter transitions and replay, large table materialization and rendering, large tree rendering, bounded editor input/rendering, and the starter shell projection. The browser scenarios cover one maintained Ratzilla release bundle and one accepted Enter interaction.

These results do not prove performance on Windows, macOS, mobile devices, another browser, another CPU, another build profile, native Iced, downstream applications, physical input, PTY lifecycle, effect execution, GPU, battery, network transfer, accessibility, security, or release eligibility. They do not show that Rats is faster than another framework.

## Drain verification

The accepted Linux baseline contains seven scenarios with nine direct release samples each. The first accepted medians range from 223 microseconds for the starter shell path to 3,255 microseconds for large-table materialization and rendering. The accepted Chromium 149 baseline contains 14 startup/render samples and seven Enter-response samples. Its medians are 25 milliseconds to application start, 51 milliseconds to first accepted render, and 1 millisecond at the browser timer-resolution floor for the first accepted interaction mutation.

Both `performance-short` and `performance-extended` pass. They include 7 policy unit tests, 18 browser-smoke unit tests, semantic-output checks, accepted markers, fixed datasets, immutable-baseline negatives, missing bundle/browser failures, strict no-dependency Clippy, package metadata, and exact Linux/Chromium identities. The Subwayrat compatibility workspace now carries the same version/repository/homepage inheritance required by the unified manifests, so release Trunk metadata resolves from either supported workspace entrypoint.

The root `quality` profile remains blocked by Octet `integration-failure`. It reports 26 pre-existing errors in `rat-glyph` and no finding in `rat-performance-evidence`. This change does not weaken that gate, add baseline IDs, or treat the blocked run as performance evidence.
