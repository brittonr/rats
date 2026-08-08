# Consumer application test kit

`rat-test-kit` drives typed Rats application boundaries without a terminal or browser. The application supplies an adapter and keeps ownership of state, effects, private fields, rendering, authorization, and effect execution.

## Basic use

```rust
use rat_test_kit::{ApplicationAdapter, Driver, DriverInput};

# fn build_adapter() -> impl ApplicationAdapter<Message = ()> { todo!() }
let adapter = build_adapter();
let mut driver = Driver::try_new("counter.accepted", adapter, 16)?;
driver.step(DriverInput::Message(()))?;
# Ok::<(), Box<dyn std::error::Error>>(())
```

The public input vocabulary contains application messages, logical actions, resize facts, explicit tick sequences, effect outcomes, source closure, and quit. The driver has a maximum of 256 steps and each observation has at most 32 typed facts.

## Waits and assertions

`wait_for` searches only transition history that the caller already supplied. It requires a nonzero step budget and never sleeps. `assert_fact` checks closed fact classes for state, accepted actions, effects, diagnostics, invalidation, focus, and semantics.

A failure report contains the script identity, step index, input class, expected typed summary, and at most four observed facts. Fact values reject control characters, oversized values, and private-content labels for raw prompts, clipboard content, credentials, environment values, process output, and absolute paths.

## Snapshot roles

Snapshots use distinct roles for state, semantics, Ratatui cells, and Meteorite projections. The package hashes bounded normalized lines and returns a bounded diff. It never rewrites an expected snapshot.

A pure snapshot cannot use the `MountedRuntime` role. Exact Chromium, Linux PTY, accessibility, hardware-input, and effect-execution evidence stays in external runtime harnesses.

The starter owns its state and Ratatui projection adapters. `rat-showcase` drives accepted and rejected multi-step flows through the same public API. Meteorite owns its deterministic component projection adapter.

## Validation

Run from the repository root:

```bash
./tools/check-workspace.sh consumer-test-kit
```

The profile runs package self-tests, both application consumers, the Meteorite projection test, strict no-dependency Clippy, metadata and dependency boundaries, malformed/budget/privacy/snapshot negatives, and Cairn gates.

The test kit does not replace exact browser or PTY receipts. It does not inspect private state, acquire host resources, execute effects, create a universal application runtime, or claim Windows or macOS support.

## Drain verification

Pre-change `starter` and `rat-showcase` profiles passed. Post-change `consumer-test-kit` passes 13 package self-tests, 12 starter tests plus two adoption scripts, 53 `rat-showcase` tests plus three export tests, one Meteorite projection test, strict no-dependency Clippy, and the metadata/privacy/snapshot/dependency boundary rail.

The root `quality` profile remains infrastructure-blocked before lint findings by Octet `integration-failure` with Cargo exit 101 and no `results.jsonl`. No lint baseline or evidence role is weakened.
