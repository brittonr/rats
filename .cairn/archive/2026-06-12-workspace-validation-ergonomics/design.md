## Context

The combined workspace root is the intended entrypoint, but the only flake/devshells live under subprojects. `ratcore`'s devshell can run root Cargo for some packages, while `subwayrat` and `meteorite` retain standalone compatibility assumptions. A root-owned validation entrypoint should make routine checks deterministic without forcing users to remember subproject-specific workarounds.

## Decisions

### 1. Add root-owned validation commands

**Choice:** Provide a root check entrypoint that runs from `/home/brittonr/git/rats` and uses a Nix-provided Rust toolchain when host `cargo` is unavailable.

**Rationale:** Future agents and maintainers should have one documented path for package-scoped validation.

### 2. Keep checks package-scoped by default

**Choice:** Document and automate focused checks for `ratcore`, `rat-showcase`, and `met-showcase` rather than a full workspace check.

**Rationale:** Root formatting has known pre-existing Meteorite diffs, and full showcase builds are heavier. Package-scoped checks match the project's AGENTS guidance.

### 3. Preserve subproject flakes

**Choice:** Do not rewrite legacy subproject flakes as part of this slice; document any remaining compatibility limits.

**Rationale:** The root workspace is the normal path, but the old flakes still serve local compatibility and should be changed only when needed.

## Risks / Trade-offs

- A root devshell can drift from subproject flakes. Mitigation: keep it minimal and document it as the root workspace validation shell.
- Some legacy package checks may still expose pre-existing dependency artifact issues. Mitigation: capture the blocker and make the new entrypoint fail clearly instead of hiding it.
