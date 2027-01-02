# Agent Notes

## Layout
- This is the combined Cargo workspace for `ratcore`, `subwayrat`, and `meteorite`.
- Root members live under `ratcore/`, `subwayrat/crates/rat-*`, `subwayrat/crates/rat-showcase`, `meteorite/crates/met-*`, `meteorite/crates/meteorite`, and `meteorite/crates/met-showcase`.
- `ratcore` is the shared pure-logic crate used by both UI stacks.

## Build
- Zero-Nix Mantle devshell (default): `nu tools/mantle_shell.nu --check --json` and `nu tools/mantle_shell.nu --exec <cmd...>` (`mantle.devshell.ncl` / `mantle.ncl`). Entrypoints (`tools/check-workspace.sh`, `tools/pre-commit-octet.sh`) default to Mantle with `nix_invocations == 0` (legacy `nix develop` fallback requires `RATS_USE_NIX=1`).
- Kiln & Cairn governance: narrow claim-unit manifest at `.cairn/claim-units.ncl` (70/70 workspace crates mapped 1:1), Kiln dispatch profiles in `kiln/{verification-profile,mantle-build-profile}.ncl`, and `cairn check --root .` policy in `cairn-policy/`.
- Lattice workflow DAGs: parallel verification pipelines live under `workflows/{shared_contracts,verify-workspace,performance-suite,browser-and-portability,quality-and-octet,mantle-kiln-ratchet,rats-master}.ncl`; validate with `lattice lint --strict` and `lattice sim --all-branches`. See `docs/kiln-lattice-mantle.md`.
- Quick workspace shape check: `cargo metadata --no-deps --format-version 1`.
- Showcase package names are `rat-showcase` and `met-showcase`; old package name `showcase` was split to avoid duplicate Cargo package names in the unified workspace.

## LLM test loop
- For each bug fix, add the smallest regression test before the implementation change. Run it and record the expected failure.
- For each behavior change, identify one boundary, invariant, or invalid input that nearby tests do not cover.
- If a new test cannot fail before the change, state why it still adds distinct evidence.
- Run the focused test first. Then run the smallest affected package suite after the implementation passes.
- Prefer deterministic tables, state-machine sequences, and property tests. Do not use an LLM response as an expected value or test oracle.
- For mutation testing, classify each survivor as a test gap, equivalent mutant, or unclear contract before changing code.
- Report the red and green commands, decisive failure, final test count, mutation result, and any unrelated warnings or blockers.

## Downstream application authority
- Treat downstream applications as consumers, not Rats architecture layers. Ratcore and reusable defaults must not import downstream core/protocol/storage/effect types or require sibling checkouts.
- When a daemon/service already owns identity or state, use a one-way frontend adapter: fresh snapshot into a Rats projection, typed Rats intent out, then attach current downstream IDs/revisions/capabilities/authorization before any command or effect.
- Equal backing strings or integers do not merge identity domains. Do not shadow-persist, repair, poll, authorize, or execute externally authoritative state from a Rats component.
- Authority-sensitive Cairns must name one canonical writer and final validator/effect owner. See `docs/downstream-application-authority.md`.
- Tile compatibility is optional compile-only evidence. It requires an explicit clean `TILE_SOURCE` at revision `62df72ca1ebbb33d96ca3c2714efed15054afe99` and is never a normal workspace dependency or support claim.

## Gotchas
- Ratcore prompt sessions consume only committed text and immutable generation-bound snapshots. Providers, history persistence/privacy, validators, focus/text controls, payload lookup, authorization, and effects remain application/renderer-owned; see `docs/prompt-completion-sessions.md`.
- Host portability is classified by package slice, exact target, and evidence grade. Only fresh direct receipts matching profile/target/runner/grade/source/command hashes satisfy maintained cells; cross, simulated, browser-host, test-backend, semantic, screenshot, experimental, stale, blocked, or missing evidence never promotes another cell. See `docs/host-portability.md`, `cargo xtask check host-portability`, and `tools/check-host-portability-matrix.sh`.
- Reusable clipboard, terminal-image, completion, diff, command-history, and notification paths exchange supplied facts and typed outcomes only. Applications own resource acquisition, authorization, persistence, writers, clocks, and mechanism support; see `docs/reusable-host-effects.md`.
- Reusable keymaps, tree defaults, and leader menus consume Ratcore logical strokes or `MenuInput`; physical Crossterm, Ratzilla, DOM/Dioxus, and Iced facts are normalized only at named adapters. Local one-stroke maps never authorize application effects; see `docs/backend-neutral-input.md`.
- `rat-spreadsheet` logical coordinates use distinct `ColumnIndex`, `RowIndex`, `ColumnCount`, and `RowCount` types. Use `CellAddr`, `CellRange`, and `HeaderTarget` across module/public boundaries; raw `usize`/`u16` are only for classified storage, local iteration, or terminal geometry.
- Keep `ratcore` as a path dependency in workspace manifests; do not reintroduce the old SSH git dependency inside `subwayrat`.
- The subdirectories still carry their original flake/workspace files for local compatibility, but the root `Cargo.toml` is the unified workspace entrypoint.
- Root `cargo fmt --check` currently reports pre-existing meteorite formatting diffs; use package-scoped fmt checks for touched crates unless intentionally normalizing meteorite formatting.
- Root Octet config lives in `dylint.toml`; `.cargo/config.toml` supplies `DYLINT_RUSTFLAGS` so Octet lints are promoted to deny during `cargo-octet` runs.

## Cross-Repo Rising-Tide Mandate

- **Never work around upstream bugs locally — fix them upstream:** Whenever an experiment, workflow, or integration uncovers a bug, missing primitive, performance bottleneck, or ergonomic gap in any of our repositories (`OnixResearch/*`, `onixcomputer/*`, `brittonr/*` — including `lattice`, `kiln`, `mneme`, `cairn`, `vein`, `octet`, `noble-lang`, `onix-core`, `OnixOS`, `rsi-lab`, and all `*-lab` repos), spawn a dedicated swarm worker (with a narrow Kiln claim) to fix it upstream in that repository with regression tests and merge to `main`, then immediately update the consuming repository and verify end-to-end.
- **No silent local workarounds:** Do not leave permanent monkey-patches or copy-pasted fallbacks in one repo for defects that belong in another owned repo; every improvement compounds across the entire ecosystem (*rising tides raise all ships*).

## Lattice-First Orchestration Mandate

- **Orchestrate multi-step & multi-lab workflows in Lattice (`*.ncl`), not Python or Bash glue:** Whenever a workflow chains two or more stages, invokes multiple `OnixResearch/*-lab` or fleet binaries, fans out parallel checks/arms, or branches on pass/fail/promotion gates, author and run it as a typed **Lattice Nickel DAG (`*.ncl`)** via `lattice` (calling compiled Rust CLIs directly from Lattice nodes, using native `Condition`, `Merge(All)`, and `Merge(First)` edges) rather than writing sequential Python or Bash orchestrator scripts.
- **Keep leaf helpers thin and atomic:** Python or shell scripts are strictly for single-node atomic compute/adapters (e.g., thin JSON formatting, GPU worker kernels, or single-stage unit logic), never for multi-stage pipeline orchestration, ad-hoc retry loops, or stringing together multiple lab tools.
- **Fix Lattice upstream when orchestration hits a gap:** If a workflow cannot be expressed cleanly in Lattice (e.g., missing node policy, timeout/resume behavior, or conditional merge edge case), apply the **Cross-Repo Rising-Tide Mandate** — fix it upstream in `OnixResearch/lattice` with regression tests and merge to `main` instead of falling back to Python/Bash orchestration.
