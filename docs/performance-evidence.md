# Linux and Chromium performance evidence

Rats keeps a short, bounded performance suite for selected user paths. The suite separates semantic output hashes and accepted operation counts from elapsed measurements. A semantic hash does not prove speed, and an elapsed sample does not prove correctness.

## Protocol

Native evidence uses the release profile on `x86_64-unknown-linux-gnu`. Each scenario has two warm-ups and nine direct samples. The report records median and p95 microseconds. One sample has a five-second timeout. A run is blocked if it has fewer than seven samples, exceeds 500% p95-to-minimum dispersion relative to the median, changes a semantic output, times out, or exceeds a reviewed ceiling.

Browser evidence uses the maintained exact Chromium in the Meteorite Nix shell and a release Trunk bundle. The build remaps host paths and normalizes Trunk asset names before it calculates the bundle identity. The identity contains each relative path and content hash. It stays equal across checkout paths but changes after a file rename or content change.

The profile takes seven fresh samples for render and seven for an accepted Enter interaction. Injected measurement code records application start, first nonempty grid, and first accepted DOM mutation. The smoke check requires accepted markers and rejects console or runtime errors. The bounded smoke harness removes browser processes and profiles.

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

## Splat CPU benchmark

The splat CPU path has a separate checked observation in
`docs/generated/splat/benchmark-receipt.txt`. Its 1M-Gaussian and
2,000,000-triangle fixtures are larger than the bounded scenario inventory in
this suite, so it is not part of the `performance-short` gate. It uses the same
release protocol: two warm-ups, nine direct samples, median and p95
microseconds, a five-second sample timeout, and a semantic output hash that
must remain equal for every sample.

The receipt covers Gaussian sort at 100k, 1M and 5M, Gaussian raster at `80x48`
and `400x120` pixels, the opaque-mesh submission decision and raster for
2,000,000 triangles at the same pixel viewports, the `rat-splat` half-block
frame path at `80x24` and `200x60` cells for 1M Gaussians, and the 5M-splat
LOD slice: `select_lod` with the Desktop profile plus LOD-rendered frames at
`80x48` and `400x120`. Fixtures are generated in memory from fixed seeds; no
captures or files are read. GPU sort order parity and single-run timings are
measured separately by `cargo test -p iced-splat --features gpu` on the RADV
device; GPU raster has parity (MAE) evidence but no frame-time receipt, and
WebP export and SOG loading stay blocked.

The 5M cells record a 65,415 us median Gaussian sort and a 1,134,080 us median
`select_lod` (Desktop profile, 4,999,671 of 5,000,000 primitives kept). Both
full LOD frames exceeded the five-second per-sample bound (5.286 s at `80x48`,
5.755 s at `400x120`) and are recorded as blocked, so no 5M frame is claimed
inside an interactive budget. The receipt was regenerated on a host shared
with parallel workspace lanes; its absolute times are inflated, while the
protocol, semantic hashes and the over-budget verdict are the checked facts.

`bash tools/check-splat-bench.sh policy` validates the receipt shape, fixture
bound and focused tests. `bash tools/check-splat-bench.sh bench` rebuilds the
release example, takes a fresh run, normalizes only the elapsed fields, and
requires the checked fixture identity, semantic hashes and blocked decisions
to match. The receipt records one local x86_64 Linux observation and is not a
cross-machine budget.

## Scope and non-claims

The native scenarios cover starter transitions and replay, large table materialization and rendering, large tree rendering, bounded editor input/rendering, and the starter shell projection. The browser scenarios cover one maintained Ratzilla release bundle and one accepted Enter interaction.

These results do not prove performance on Windows, macOS, mobile devices, another browser, another CPU, another build profile, native Iced, downstream applications, physical input, PTY lifecycle, effect execution, GPU, battery, network transfer, accessibility, security, or release eligibility. They do not show that Rats is faster than another framework. The splat receipt adds no GPU, browser, terminal-protocol, or cross-machine claim.

## Drain verification

The accepted Linux baseline contains seven scenarios with nine direct release samples each. The first accepted medians range from 223 microseconds for the starter shell path to 3,255 microseconds for large-table materialization and rendering. The accepted Chromium 149 baseline contains 14 startup and render samples. It also contains seven Enter-response samples. Its medians are 29 milliseconds for application start, 55 milliseconds for the first accepted render, and 1 millisecond for the first accepted mutation.

Two clean checkout paths produced equal bundles after canonical source staging, path trimming, path remapping, and name normalization. The full profile records path-and-content identity `245837badad6af631acf3917c25956793f4aa3be` for the measured bundle.

Both `performance-short` and `performance-extended` pass. They include 7 policy unit tests, 18 browser-smoke unit tests, bundle-identity checks, semantic-output checks, accepted markers, fixed datasets, immutable-baseline negatives, missing bundle or browser failures, strict Clippy, package metadata, and exact Linux and Chromium identities.

The root `quality` profile remains blocked by Octet `integration-failure`. It reports 26 pre-existing errors in `rat-glyph` and no finding in `rat-performance-evidence`. This change does not weaken that gate, add baseline IDs, or treat the blocked run as performance evidence.
