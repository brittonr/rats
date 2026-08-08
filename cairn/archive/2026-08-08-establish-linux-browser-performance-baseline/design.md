## Context

The workspace already has deterministic fixtures, bundle manifests, exact browser harnesses, and bounded collection models. These assets can define representative workloads.

Bundle byte counts do not measure startup or responsiveness. Unit tests also do not measure execution cost.

## Decisions

### 1. Measure selected user paths

The baseline contains five scenario families:

1. Ratcore transitions and replay.
2. Ratatui shell redraw and invalidation.
3. Large table and tree materialization and rendering.
4. Prompt-editor input and selection updates.
5. Browser startup and representative accepted interaction.

Each scenario uses a fixed dataset, explicit size, and stable scenario identity.

### 2. Separate deterministic work from elapsed time

Every scenario records operation counts, accepted outputs, and output hashes. Timing samples are additional runner-bound evidence.

A hash or operation count cannot prove speed. An elapsed sample cannot prove semantic correctness.

### 3. Use exact Linux and browser profiles

Native measurements use one declared Linux runner profile. Browser measurements use the maintained exact Chromium tool and release bundles.

No local measurement promotes another host, browser, build profile, or package slice.

### 4. Use finite statistical rules

Each elapsed benchmark declares warm-up count, sample count, aggregation method, dispersion limit, and timeout. Reports include median and a high percentile.

The initial baseline records current values. A timing gate fails only after the minimum sample count and dispersion checks pass.

### 5. Use reviewed regression budgets

Each scenario has a reviewed ceiling and rationale. Budget changes require an explicit source change and refreshed baseline evidence.

A noisy or undersampled run is blocked, not passed. It does not rewrite the baseline.

### 6. Keep benchmark code outside runtime defaults

Benchmark frameworks, CDP clients, allocators, and process measurement tools stay in benchmark or evidence packages. Ratcore and reusable crates gain no runtime dependency.

### 7. Protect privacy and reproducibility

Datasets contain synthetic bounded content. Reports exclude absolute paths, environment values, raw terminal bytes, user input, and browser profiles.

Reports include normalized tool versions, source hashes, scenario hashes, and aggregate measurements.

## Validation Strategy

- Self-test scenario inventory and dataset hashes.
- Compare repeated semantic outputs before timing is accepted.
- Seed missing scenarios, stale datasets, low sample counts, high dispersion, timeout, and budget failure.
- Run Linux native benchmarks with release settings.
- Run exact Chromium startup and interaction scenarios against release bundles.
- Check that benchmark dependencies do not enter public runtime graphs.

## Risks

- Shared CI can produce noisy timing. The dispersion and blocked-run policy prevents false passes.
- Microbenchmarks can reward irrelevant code. Each scenario maps to a documented user action.
- Benchmarks can become expensive. Keep a short gate set and a separate extended profile.
