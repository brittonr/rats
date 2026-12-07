# Rats Xtask Specification Delta

## Purpose

Replaces the workspace's Bash verification rails with a typed Rust `cargo xtask` CLI that keeps every existing check, receipt field, and fail-closed rule.

## ADDED Requirements

### Requirement: Typed workspace CLI

r[rats_xtask.cli] The workspace MUST provide the unpublished `rats-xtask` package, reachable as `cargo xtask` through a `.cargo/config.toml` alias, with subcommands `check <name>...`, `bless [<view>] [--check]`, `matrix <check|run|render>`, `hygiene`, and `list`, and `list` MUST print every check name with its owning document.

#### Scenario: Unknown checks are rejected

r[rats_xtask.cli.scenario]
- GIVEN `cargo xtask check no-such-check`
- WHEN the command runs
- THEN it MUST exit nonzero with the list of supported names and MUST NOT run any other check.

### Requirement: Check parity before script retirement

r[rats_xtask.check_parity] `cargo xtask check` MUST support every name in the current `tools/check-workspace.sh` `SUPPORTED_CHECKS`, MUST emit receipts with the same check, phase, status, and diagnostic columns, and a script MUST be deleted only after a parity test shows matching receipts for its pass case and its negative probes.

#### Scenario: A retired script has a matching xtask receipt

r[rats_xtask.check_parity.scenario]
- GIVEN the `downstream-authority` check and its planted-violation probe
- WHEN both `tools/check-downstream-authority.sh` and `cargo xtask check downstream-authority` run on the clean tree and on the probe
- THEN their receipts MUST match on every column except command identity, and the script MUST be deleted only in the commit that records that result.

### Requirement: xtask fails closed

r[rats_xtask.fail_closed] A missing tool, target, browser, display, PTY, toolchain, or private dependency MUST produce a `blocked` receipt with a stable diagnostic code and a nonzero exit, and no subcommand MUST report success for a check it did not execute; xtask MUST NOT invoke `cargo test --workspace`, root `cargo fmt --check`, or workspace-wide clippy.

#### Scenario: Missing Chromium blocks a browser check

r[rats_xtask.fail_closed.scenario]
- GIVEN no exact Chromium binary on `PATH`
- WHEN `cargo xtask check meteorite-showcase-web` runs
- THEN it MUST exit nonzero with a `blocked` receipt naming the missing tool, and `check all` MUST NOT report overall success.

### Requirement: Bless regenerates views without minting evidence

r[rats_xtask.bless] `cargo xtask bless` MUST regenerate checked generated views deterministically, `bless --check` MUST fail on any drift, and `bless` MUST NOT write or refresh host-portability receipts, native-smoke receipts, or visual captures for a target other than the runner's exact target.

#### Scenario: Bless refuses to write receipts

r[rats_xtask.bless.scenario]
- GIVEN stale `pure-core` receipts after a source change
- WHEN `cargo xtask bless` runs
- THEN the receipts file MUST be unchanged and the regenerated matrix view MUST still show those cells as stale.

### Requirement: Shell rails are retired

r[rats_xtask.script_retirement] After cutover, `tools/check-*.sh`, `tools/run-*.sh`, `tools/host-portability-source-hash.sh`, `tools/render-backend-neutral-input-inventory.sh`, `subwayrat/check-application-runtime-boundaries.sh`, and `meteorite/check-command-model-boundaries.sh` MUST NOT exist, and docs, `AGENTS.md`, and `.github/workflows/host-portability.yml` MUST name xtask commands; `tools/build-mobile-*.sh` MAY remain as invoked packaging steps.

#### Scenario: No retired script is referenced

r[rats_xtask.script_retirement.scenario]
- GIVEN the repository after the final cutover commit
- WHEN `cargo xtask hygiene` scans tracked files for retired script paths
- THEN it MUST find none outside `.cairn/archive/` and git history.
