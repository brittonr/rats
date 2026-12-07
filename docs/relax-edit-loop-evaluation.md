# Makepad Relax edit-loop evaluation

## Decision

**No-go for adoption.** Keep `rat-starter`, `rat-showcase` and `iced-showcase` on cargo/rustc. A default-off experimental run remains possible later, but no Rats build, test, release or CI workflow may depend on Relax.

This is a decision on the evidence available on 2026-12-07, not a claim that Relax can never run these crates. The execution cell is **blocked**: there is no `relax` binary on the host or in the maintained devshells, the upstream project publishes no release binary, and building the pinned source (579 MB checkout, ~440k lines) was not done here. Therefore the per-crate "runs/fails" cell is honestly unmeasured.

## Pinned source

- Repository: <https://github.com/makepad/relax>
- Revision inspected: `dec2c5b01e9ff22d2a34e34bd08b5202b5997109` (`main`, pushed 2026-12-02; verified through the GitHub API on 2026-12-07).
- License: MIT.
- Upstream status: experimental AI-generated reimplementation of Rust, explicitly not covered by Rust's safety guarantees and not for release builds.

These are upstream claims, not Rats measurements.

## Target matrix

`docs/generated/relax-evaluation/targets.tsv` records every requested target. None ran; every row names its blocking fact.

| Target | Shape found in this tree | Evaluation |
| --- | --- | --- |
| `rat-starter` | crossterm 0.29 raw-mode terminal loop; binary crate | Execution blocked; a PTY run and a live body-edit test are required before claiming state preservation |
| `rat-showcase` | ratatui/crossterm binary with a large application model and renderer | Execution blocked; same PTY/live-edit requirement |
| `iced-showcase` | binary using the pinned `ibaryshnikov/iced` git fork at rev `1296490` | Execution blocked; upstream has no receipt for this forks/pinned-git workspace shape |
| `met-showcase` (Dioxus/browser) | wasm32/Dioxus; not one of the three requested targets | Not applicable: Relax targets host x86-64/aarch64 and does not supply a wasm32 path |

## Why adoption is a no-go now

1. **No pinned, reproducible runner.** Relax is absent from the devshell and PATH, and upstream ships source only. Adding an unpinned 579 MB toolchain build to developer machines or CI would not meet this repository's evidence rules.
2. **The live-edit boundary is narrow.** Upstream documents that function bodies patch live while struct layout, imports, trait/impl headers and macros require a restart. The evaluated applications carry state in model structs and borrow view/data types across the renderer, so many ordinary edits would not preserve the model.
3. **The requested renderer stacks are unverified upstream.** The Iced target is a pinned fork. Upstream says Relax is tested mostly in Makepad's own loop and lightly elsewhere. No external receipt covers ratatui/crossterm raw mode, this Iced fork, or Dioxus/wasm.
4. **Safety and release scope.** Upstream warns it does not inherit Rust's safety guarantees and is not a release build. That is acceptable only as an optional developer experiment, never as a checked build path.

## Reproducible receipt

```bash
bash tools/check-relax-evaluation.sh
```

The check:

- pins the inspected upstream revision, target list, blocked cells and no-adoption decision in `docs/generated/relax-evaluation/decision.txt`;
- verifies the target manifests still have the shapes named above (crossterm/ratatui, pinned Iced git rev, no Relax dependency);
- verifies no release or CI workflow references Relax;
- fails closed if a `relax` binary appears, because then the blocked matrix is stale and must be re-run rather than silently promoting a claim.

No release build, CI job or checked evidence workflow changes with this evaluation.
