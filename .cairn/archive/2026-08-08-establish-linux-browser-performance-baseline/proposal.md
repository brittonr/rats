## Why

Rats checks browser bundle sizes but has no maintained benchmark suite. It cannot state redraw cost, transition throughput, large-collection behavior, startup time, or interaction latency.

Peer frameworks make explicit performance claims. Rats needs measured Linux and browser evidence before it makes similar claims or accepts performance regressions.

## What Changes

- Add a reviewed performance scenario inventory for pure core, terminal rendering, large collections, editor input, and browser startup and interaction.
- Add repeatable benchmarks for the Linux starter and representative reusable components.
- Measure Ratcore transition and replay throughput with fixed data and operation counts.
- Measure Ratatui table, tree, editor, and shell rendering with fixed terminal sizes and datasets.
- Measure exact Chromium bundle startup, first accepted render, and representative interaction response for maintained browser entrypoints.
- Record tool, source, runner, profile, dataset, warm-up, sample, and statistical identities.
- Add reviewed regression budgets and a noise policy that fails only from sufficient direct samples.
- Publish baseline reports and explicit non-claims.

## Out of Scope

- Windows, macOS, mobile device, or native Iced benchmarks.
- Claims that Rats is faster than another framework.
- GPU, battery, network transfer, server capacity, or downstream application benchmarks.
- Unbounded stress tests or benchmarks that execute application effects.
- Adding benchmark dependencies to public runtime dependency graphs.

## Impact

- **Files**: benchmark packages, fixed datasets, Linux and Chromium runners, generated reports, performance documentation, and validation profiles.
- **Dependencies**: benchmark and measurement dependencies remain development-only or evidence-only.
- **Testing**: benchmark self-tests, dataset freshness, repeated sample checks, regression-policy negatives, missing-tool failures, and Cairn gates.
- **Claims**: results apply only to exact scenarios, tools, profiles, and Linux or browser runners.
