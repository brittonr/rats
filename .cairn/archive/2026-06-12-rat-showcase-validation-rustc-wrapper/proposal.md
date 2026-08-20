## Why

`rat-showcase` validation is still blocked by the `ratcore` devshell's inherited `RUSTC_WRAPPER`. The wrapper points Cargo at the local sccache rustc wrapper, which can emit missing dependency artifact diagnostics while Cargo exits successfully. The root validation script now detects those diagnostics, but maintainers still cannot get a clean `rat-showcase` result through the documented command.

## What Changes

- Run workspace validation Cargo commands with the inherited rustc wrapper explicitly disabled.
- Keep the existing missing extern-location diagnostic guard so future artifact regressions still fail loudly.
- Update workspace validation docs to describe the clean `rat-showcase` path instead of naming the old blocker as current.

## Impact

- **Files**: `tools/check-workspace.sh`, `docs/workspace-validation.md`, `README.md`, `cairn/specs/workspace-validation/spec.md`.
- **Testing**: baseline failing `./tools/check-workspace.sh rat-showcase`, then rerun `rat-showcase`, `ratcore`, `met-showcase`, and Cairn validation after the fix.
