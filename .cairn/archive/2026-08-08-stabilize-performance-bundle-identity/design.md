## Context

`check-performance-evidence.sh` hashes all files in the Trunk release directory. Two fresh builds from commit `c0710df` kept the same semantic and source hashes but produced different bundle hashes:

- `/tmp/rats-origin-verify-pi`: `1c9b7d4b7be63ebbb11b93d3441041ac056eaf43`
- `/home/brittonr/git/rats`: `77478110e1e2644897234f2a968ed7972013b7a4`

The accepted hash is `bb666216860023781a3977a546007b6518b44ff9`. The gate failed before it evaluated timing budgets.

The browser delivery profile already prevents this fault. It passes explicit path-remap flags to Rust before it builds the same Ratzilla bundle.

## Decisions

### 1. Remap build paths before compilation

Set Rust remap rules for the repository root, Cargo target, Cargo home, Nix store, and Rust toolchain paths. Map each host path to a stable logical path.

Cargo still includes the canonical package source in crate identity. Copy the filtered working tree to `/tmp/rats-performance-browser-source-v1` before compilation. A process lock serializes this fixed staging path. The build removes the staging copy after compilation.

Enable Cargo release-path trimming for all paths. This rule removes other checkout-specific paths from the artifact.

This approach preserves the exact compiled bundle. It does not modify the WASM file after compilation.

### 2. Isolate browser compilation and normalize generated names

Use a browser-only Cargo target below the performance target. Remove this target before each evidence build. Native or stale benchmark artifacts cannot enter the WASM build cache.

Trunk gives equal JavaScript and WASM content different generated names in different checkout paths. Rename the one generated pair to fixed release names and update `index.html` before measurement.

Hash each file as a pair of its relative path and Git object hash. Then hash the ordered pair list.

This approach detects file renames, additions, removals, and content changes. Absolute paths never enter the identity.

### 3. Prove the fix in two checkout paths

Build the same commit in the primary checkout and the dedicated change worktree. Require equal bundle identities before the baseline changes.

Run exact Chromium samples after the identity check. Keep the baseline immutable during all negative checks.

### 4. Reject weaker alternatives

Do not hash source files instead of the bundle. A source hash does not prove the delivered bytes.

Do not remove custom WASM sections after compilation. That action changes the measured artifact.

Do not require one fixed checkout path. Cairn worktrees and clean CI checkouts stage their source at the same internal build path.

## Risks / Trade-offs

- A compiler can add a new host path that the remap list does not cover. The two-checkout profile detects this fault.
- Concurrent profiles wait on one local staging lock. The profile removes stale staging content before each build.
- The refreshed bundle identity intentionally differs from the old path-sensitive identity.
- Exact timing values can vary. Existing sample, dispersion, and budget rules remain unchanged.
