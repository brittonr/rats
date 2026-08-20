## Why

Rats now has a unified root Cargo workspace, but validation is still awkward: the root lacks a devshell, direct `cargo` is unavailable in the agent environment, `rat-showcase` checks can fail with missing extern-location diagnostics, and subproject flakes still assume their old standalone layouts. That makes every future showcase or snapshot slice harder to verify reliably.

## What Changes

- Add a root validation entrypoint that provides a Rust toolchain and runs focused workspace checks from the unified root.
- Document canonical root validation commands in `README.md`.
- Diagnose and stabilize the `rat-showcase` check path so missing dependency artifacts are not hidden behind ambiguous commands.
- Keep subproject compatibility intact while making the root workspace the normal validation surface.

## Impact

- **Files**: root Nix/devshell or validation script, README validation docs, optional package check metadata.
- **Testing**: baseline root validation commands and focused package checks for `ratcore`, `rat-showcase`, and `met-showcase`.
