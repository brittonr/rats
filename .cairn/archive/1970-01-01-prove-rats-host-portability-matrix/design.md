## Context

The prerequisite changes define role/effect policy, remove ambient effects from reusable defaults, and make reusable key input backend-neutral. The remaining work is evidence. Existing workspace profiles provide strong Ratcore, Linux-native terminal, and Linux-hosted browser checks, but there is no maintained direct-host Windows/macOS matrix. The Iced pilot intentionally has only bounded Linux X11/Xvfb evidence and must remain experimental.

The workspace is heterogeneous. Ratcore and reusable projections should compile and test broadly; native terminal shells use Crossterm; Ratzilla and Meteorite web profiles target WASM/browser; Iced and accessibility/evidence harnesses have narrower prerequisites. The matrix therefore selects role-based package profiles rather than running every package for every target.

## Decisions

### 1. Start with four exact maintained targets

**Choice:** Define initial cells for:

- `x86_64-unknown-linux-gnu` on a matching Linux runner;
- `x86_64-pc-windows-msvc` on a matching Windows runner;
- `aarch64-apple-darwin` on a matching macOS runner;
- `wasm32-unknown-unknown` as a browser target, with its runtime harness host recorded separately.

Use separate host-family summary labels only as projections over exact cells. Additional architectures, libcs, browser engines, and native renderers require later policy updates.

**Rationale:** Exact triples are reproducible and avoid claiming all architectures or OS versions from one runner.

### 2. Generate profile membership from the accepted inventory

**Choice:** Checked profiles include at least pure Ratcore, reusable Subwayrat, native terminal adapters/shell, Ratzilla web, and Meteorite web. Each package has an ordered role and relevant targets. Experimental Iced, private tools, runtime accessibility fixtures, examples requiring external binaries, and downstream compatibility harnesses remain separate explicit rows.

The matrix fails freshness when profile membership, package manifests, default features, or role policy changes.

**Rationale:** Hand-maintained CI lists drift. `--workspace` overclaims intentionally irrelevant cells.

### 3. Make command profiles deterministic and host-usable

**Choice:** Add root wrapper labels that work without relying on Linux-only Nix commands when selected on Windows/macOS. Commands use locked resolution where the package contract permits, clear unsupported wrapper state, select exact packages/features/targets, and emit normalized status rather than treating a missing tool or unresolved dependency as success.

Audit SSH/private git dependencies and target-specific native build prerequisites. A missing credential, compiler, linker, browser, terminal capability, or target remains an environment blocker, not a passing skip.

**Rationale:** A matrix that only runs inside one Linux devshell is not direct host evidence. Toolchain accessibility is part of reproducible validation, though not proof of runtime correctness.

### 4. Separate compile, test, and runtime grades

**Choice:** For pure/reusable profiles, maintained native support requires direct compile plus native tests. Native terminal shell support additionally requires terminal runtime smoke. Browser support requires WASM typecheck/link plus the already declared mounted-browser grades. Cross compile may be retained as early diagnostics but never substitutes for direct-host tests/runtime.

**Rationale:** Different package roles have different meaningful runtime surfaces. Requiring terminal smoke for Ratcore is meaningless; allowing only compile for a terminal shell is too weak.

### 5. Use actual PTY/ConPTY terminal smoke

**Choice:** Build a bounded host-owned harness that launches the terminal shell or a minimal shared lifecycle fixture under a real PTY on Linux/macOS and ConPTY on Windows. It verifies successful setup, one finite frame receipt, one normalized resize/input event where stable, orderly restoration, and injected failure cleanup. Timeouts, child cleanup, and artifact bounds are explicit.

Recorder/`TestBackend` tests continue to cover deterministic failure combinations but are a lower evidence grade. If a runner cannot provide a real terminal boundary, the runtime cell fails closed.

**Rationale:** Crossterm compilation and fake operation recorders do not prove host terminal acquisition/restoration.

### 6. Test host semantics without putting them in reusable state

**Choice:** Native adapters test path parsing/insertion, separators, line endings, case policy, permissions, and names not representable under another host. Shared components receive normalized snapshots. Tests avoid global current-directory mutation where possible and serialize any unavoidable process-global fixture.

**Rationale:** The goal is not identical filesystems; it is stable reusable behavior with truthful adapter differences.

### 7. Use bounded checked receipts

**Choice:** A receipt records schema, source revision/hash, exact target, runner host scope, package-profile hash, feature/command identity, evidence grade, status, bounded diagnostic code/summary, and freshness inputs. It excludes raw logs, terminal bytes, absolute paths, environment dumps, and secrets. CI may retain raw local artifacts separately; checked support consumes only normalized receipts.

Receipts are generated by the command harness and validated before matrix aggregation. Copying or relabeling a receipt for another target fails nominal identity and hash checks.

**Rationale:** Checked evidence must be reviewable and fresh without publishing sensitive or machine-specific data.

### 8. Fail closed and keep experimental evidence isolated

**Choice:** Aggregate status is `supported` only when every role-required grade passes. Partial, unsupported, blocked, missing, failed, stale, cross-compiled-only, and experimental remain distinct. Iced receipts stay attached to the experimental renderer target and never satisfy maintained native profiles.

**Rationale:** The matrix exists to prevent broad claims, not produce a green summary by collapsing gaps.

### 9. Integrate CI without making CI authority part of Ratcore

**Choice:** Add provider configuration or an equivalent checked direct-host workflow that invokes repository-owned profile commands. CI scheduling, credentials, machines, and artifact retention remain infrastructure-owned. Ratcore validates plain receipt/matrix data only.

**Rationale:** The policy should be testable locally and portable across CI providers, while direct-host execution still needs infrastructure.

## Validation strategy

- Baseline all exact profile/target cells and record current blockers before fixes.
- Validate profile generation against Cargo metadata, role inventories, manifests, default features, and source revision.
- Run matching compile/tests on Linux, Windows, and macOS hosts; require no silent skips and preserve exact failure status.
- Run PTY/ConPTY terminal smoke with bounded startup, frame, input/resize, failure, cleanup, timeout, and child-process cases.
- Run WASM typecheck/link and maintained browser bundle/render/interaction checks; keep browser-host identity separate.
- Seed wrong-target, copied, stale, missing-grade, cross-compile-promoted, experimental-promoted, raw-log, oversized-diagnostic, and changed-package-set receipts.
- Check docs/generated matrix freshness, workspace metadata, package formatting/tests/lints, host portability boundary, renderer policy, and Cairn gates.

## Risks / Trade-offs

- Windows/macOS runners and PTY/ConPTY behavior may expose dependency or lifecycle bugs. Those are intended blockers, not reasons to weaken the scope.
- CI availability can delay closeout. Missing direct-host evidence remains visible; local Linux results cannot fill it.
- Exact target scope is narrower than the phrase "OS-agnostic." Documentation must lead with exact supported cells and use OS-family summaries only as convenience projections.
- Native terminal smoke can be flaky if unbounded. Fixed fixtures, finite timeouts, deterministic event sequences, strict cleanup, and explicit infrastructure-failure status are required.
- Private or SSH dependency resolution may block clean runners. Prefer eliminating unnecessary selected-package coupling or documenting required credentials; never publish credentials or convert the failure to a skip.
