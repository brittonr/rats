## Context

`ratcore::interaction_replay` already drives logical scripts for selected models. Application-runtime fixtures already expose state, effects, diagnostics, and invalidation.

Existing browser and PTY harnesses prove exact runtime cells. They are maintainer tools, not a small application-author API.

## Decisions

### 1. Test typed application boundaries

The test kit drives application messages and logical input through an application-supplied adapter. It does not own authoritative application state or effect policy.

The adapter exposes bounded typed projections for assertions. The test kit does not inspect private fields or require serialization of the complete model.

### 2. Use explicit controlled sources

Tests supply ticks, resize values, effect outcomes, subscription items, and source closure. The driver reads no clock, terminal, browser global, or channel.

A wait evaluates supplied transition history with an explicit step budget. It never sleeps.

### 3. Keep assertions typed and bounded

Assertions cover state identity, accepted action, effects, diagnostics, invalidation, focus, and semantic facts. Applications can add family-specific assertion adapters.

There is no unrestricted string query, reflection trait, dynamic value, or callback registry in Ratcore.

### 4. Separate logical and renderer snapshots

State and semantic snapshots come from pure projections. Ratatui cell snapshots use `TestBackend` in a Subwayrat-owned adapter.

Meteorite snapshots use deterministic component projections or HTML fixtures in a Meteorite-owned adapter. Neither adapter proves mounted runtime behavior.

### 5. Produce useful failure reports

A failed step reports the script identity, step index, message class, typed assertion, and bounded observed summary. Snapshot diffs use deterministic line output.

Reports exclude raw prompts, clipboard contents, process output, paths, environment values, credentials, and arbitrary private model fields.

### 6. Require two application consumers

The Linux starter uses the complete basic flow. `rat-showcase` uses the kit for one accepted and one rejected multi-step application path.

The test kit does not replace specialized component replays until an adapter proves equivalent coverage.

## Validation Strategy

- Self-test ordering, budgets, waits, and stable diagnostics.
- Drive the starter through accepted, rejected, effect, resize, and quit paths.
- Drive one `rat-showcase` workflow through the same public API.
- Compare deterministic state, semantic, and Ratatui snapshots.
- Seed stale generations, unsupported input, unmet waits, excessive steps, and mismatched snapshots.

## Risks

- The test kit can become a second application runtime. It only calls accepted application adapters and stores test history.
- Generic assertions can become reflection. Keep the vocabulary closed and support family-specific adapters.
- Snapshot updates can hide regressions. Validation never rewrites accepted snapshots without an explicit update command.
