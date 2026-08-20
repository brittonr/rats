# Workspace hygiene inventory

This inventory classifies high-signal cleanup findings for the combined Rats workspace. It separates accepted compatibility from actionable cleanup so retained subproject files and legacy notes are not deleted without evidence.

## Classification rules

- `accepted compatibility`: keep the file or instruction because it supports a documented local workflow, historical archive, or compatibility path.
- `actionable cleanup`: update or remove the finding in the current workspace because it contradicts the root workflow.
- `blocked`: leave active until a named prerequisite or owner decision is available.
- `follow-up Cairn work`: keep visible and create a separate lifecycle change before behavior-affecting cleanup.

## Inventory

| ID | Status | Evidence path | Decision | Next action |
| --- | --- | --- | --- | --- |
| wh-001 | accepted compatibility | `AGENTS.md`; retained `subwayrat/` and `meteorite/` subproject files | The unified workspace intentionally keeps original subproject files for local compatibility. They are not cleanup targets by default. | Reclassify only if a focused change proves the compatibility path is obsolete. |
| wh-002 | accepted compatibility | `Cargo.toml`; `subwayrat` manifests | `ratcore` is a workspace path dependency. Direct SSH `ratcore` dependencies are forbidden in active manifests. | Run `./tools/check-workspace.sh hygiene` after manifest edits. |
| wh-003 | actionable cleanup | Current docs and manifests | The split package name `showcase` must not be reintroduced in active manifests or current commands. Use `rat-showcase` and `met-showcase`. | The hygiene checker reports `name = "showcase"`, `cargo check -p showcase`, `cargo test -p showcase`, and `cargo run -p showcase` outside archives. |
| wh-004 | accepted compatibility | `docs/workspace-validation.md` | The legacy `subwayrat/flake.nix` blocker is documented as a known compatibility caveat, not a cleanup target for this slice. | Keep using the root wrapper until a separate change updates that flake. |
| wh-005 | follow-up Cairn work | `subwayrat/openspec/`; archived Cairn packages | Historical OpenSpec/Cairn archives include old commands and package names as historical evidence. | Exclude archives from stale-pattern checks unless a migration change explicitly targets archive normalization. |
| wh-006 | follow-up Cairn work | Broad TODO/FIXME scan | Most TODO matches are domain data, historical archives, generated hook samples, or source terminology such as TODO keywords in outline/agenda widgets. | Create a focused cleanup change before changing source TODO semantics. |
| wh-007 | actionable cleanup | `tools/check-workspace-hygiene.sh` | Current-workspace hygiene has deterministic guards for SSH `ratcore` dependencies, old showcase package names, and outdated showcase package commands. | Keep the checker self-test passing and cite it as positive/negative cleanup evidence. |

## Guard checks

Run the focused hygiene profile from the repository root:

```bash
./tools/check-workspace.sh hygiene
```

The profile delegates to `tools/check-workspace-hygiene.sh`, which checks active files while pruning `.git/`, `.local-history/`, `.pi/`, `target/`, `.cairn/archive/`, and archived `subwayrat/openspec` changes.

Positive coverage:

- active docs include this inventory with status classes, evidence paths, decisions, and next actions;
- active manifests keep `ratcore = { path = "ratcore" }` instead of a direct SSH dependency;
- active showcase package references use `rat-showcase` or `met-showcase`.

Negative coverage:

- direct SSH `ratcore` dependencies in active `Cargo.toml` files fail with a deterministic diagnostic;
- active `Cargo.toml` files with `name = "showcase"` fail with a deterministic diagnostic;
- active Markdown commands using `cargo check -p showcase`, `cargo test -p showcase`, `cargo run -p showcase`, or `cargo run -- showcase` fail with a deterministic diagnostic.

The checker also has built-in fixture tests:

```bash
./tools/check-workspace-hygiene.sh --self-test
```

The self-test creates one positive fixture and three negative fixtures covering SSH `ratcore` dependency drift, old showcase package names, and outdated showcase commands.

## Evidence for this slice

| Check | Result | Notes |
| --- | --- | --- |
| Baseline TODO/FIXME scan | Recorded | High-signal current matches are either archive/history noise or TODO-domain widget terminology, so source cleanup is follow-up work. |
| Baseline SSH `ratcore` scan | Recorded | Only ignored/local-history data matched; active manifests keep `ratcore` as a path dependency. |
| Baseline old showcase command scan | Recorded | Historical archives and ignored prompt history matched; current root docs use `rat-showcase` and `met-showcase`. |
| `./tools/check-workspace-hygiene.sh --self-test` | Passed | Positive fixture plus negative SSH `ratcore`, old showcase package name, and outdated showcase command fixtures all behaved as expected. |
| `./tools/check-workspace.sh hygiene` | Passed | Repository profile passed after pruning archives, ignored local state, and the inventory document's deliberate negative examples. |
