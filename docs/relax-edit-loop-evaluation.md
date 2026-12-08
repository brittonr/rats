# Makepad Relax edit-loop evaluation

## Decision

**No-go for adoption.** Keep `rat-starter`, `rat-showcase` and `iced-showcase` on cargo/rustc. A default-off experimental run remains possible later, but no Rats build, test, release or CI workflow may depend on Relax.

This is a decision on the evidence available on 2026-12-07, not a claim that Relax can never run these crates. The pinned source was later built out-of-tree and each requested target was attempted; the per-crate results are in `docs/generated/relax-evaluation/execution.txt` and summarized below. The adoption decision is unchanged because the runner is not integrated, not because execution is unmeasured.

Measured on 2026-12-08 with the pinned revision: `rat-starter` runs and exits 0 on `q`, but no UI cells render and Relax reports 29 `E0539` items it cannot compile in `ratatui-core 0.1.2`; `rat-showcase` runs for at least 150 s and renders UI fragments under the same 29 diagnostics; `iced-showcase` reaches `main`/`run_cli`; winit first panics in its event-loop setup without host Wayland/X11 libraries (`NoWaylandLib`, `XKBNotFound`, then a 32-bit `libXi`), and with the 64-bit X11 libraries and `DISPLAY=:0` the event loop starts, Relax reports `E0491` in `roxmltree 0.20.0`, and the process is alive at the checkpoint. Source build: 10,974,791-byte archive, 46,581,132 bytes extracted, 958,955 Rust lines; release build 164.2 s plus a 2.8 s relink, 69,474,808-byte binary.

The earlier 579 MB/440k-line figures were an estimate for a full checkout, not this GitHub archive; the measured archive is 11 MB compressed and 47 MB extracted.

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
| `rat-starter` | crossterm 0.29 raw-mode terminal loop; binary crate | Ran under a 100x30 PTY and exited 0 on `q`, but rendered no UI cells; 29 `E0539` ratatui-core items. No live-edit test. |
| `rat-showcase` | ratatui/crossterm binary with a large application model and renderer | Ran for 150 s and rendered UI fragments under the same 29 diagnostics; `q` did not exit. No live-edit test. |
| `iced-showcase` | binary using the pinned `ibaryshnikov/iced` git fork at rev `1296490` | JIT-compiled and reached `main`/`run_cli`. Winit panics without host Wayland/X11 libraries; with the 64-bit X11 path the event loop starts, `E0491` is reported in `roxmltree 0.20.0`, and the process is alive at checkpoint. |
| `met-showcase` (Dioxus/browser) | wasm32/Dioxus; not one of the three requested targets | Not applicable: Relax targets host x86-64/aarch64 and does not supply a wasm32 path |

## Why adoption is a no-go now

1. **No integrated, reproducible runner.** The pinned source now builds out-of-tree with the recorded recipe and Zig-free `cargo` (see the execution receipt), but Relax is still absent from the devshell, PATH, release and CI. Adding a 69 MB JIT binary plus its target cache to developer machines or CI would not meet this repository's evidence rules.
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

## Execution addendum: 2026-12-08

The pinned archive `dec2c5b01e9ff22d2a34e34bd08b5202b5997109` was built under
`/tmp/wave11-ghostty-relax` with:

```sh
cargo build --release --jobs 8 --manifest-path Cargo.toml -p relax-runner --bin relax
```

The first link failed with `mold: fatal: library not found: crypto` on NixOS;
setting `LIBRARY_PATH` to the store's `openssl-3.6.1/lib` fixed it. The binary
is `relax 0.1.0 (experimental) ... build 654faefa8da5fddc638b8122329236820401fb5b`
and reports compiler `aa16fa43e0494871aed3399d6ea0faf2`.

Execution was measured under a fixed-size PTY. The exact per-crate commands,
exit statuses and screen observations are in
`docs/generated/relax-evaluation/execution.txt`; the checked matrix is
`docs/generated/relax-evaluation/targets.tsv`. No live-edit or state-preservation
claim is made. The no-go decision and the absence of any Relax build/CI
dependency are unchanged.
