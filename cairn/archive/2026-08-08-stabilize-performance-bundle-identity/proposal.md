## Why

The exact Chromium performance profile hashes its release bundle. The same source produces different hashes in different checkout paths because Rust records host paths in the WASM output.

This behavior blocks fresh verification from a required change worktree. It also makes a checkout path part of the accepted performance identity.

## What Changes

- Remap repository, Cargo home, Nix store, Rust toolchain, and Cargo target paths during the release WASM build.
- Stage source in a locked canonical build path so Cargo crate identity does not depend on the checkout path.
- Enable Cargo release-path trimming and use a browser-only Cargo target.
- Normalize Trunk asset names that include the checkout path even when the asset content is equal.
- Hash each bundle file with its relative path so the identity stays content-sensitive.
- Add failure checks for missing remap rules and path-dependent bundle identities.
- Refresh the reviewed browser baseline only after two distinct checkout paths produce one bundle identity.

## Out of Scope

- Changing performance ceilings or scenario datasets.
- Removing the exact bundle identity from browser evidence.
- Treating a source hash as bundle evidence.
- Changing browser, runner, profile, or semantic-output identities.

## Impact

- **Files**: performance evidence runner, browser baseline, performance documentation, and Cairn lifecycle files.
- **Testing**: two-path release builds, exact Chromium samples, stale-identity negatives, focused workspace checks, and Cairn gates.
