# Makepad Relax edit-loop evaluation

## Decision

**No-go for adoption.** Keep `rat-starter`, `rat-showcase` and `iced-showcase` on cargo/rustc. A default-off experimental run remains possible later, but no Rats build, test, release or CI workflow may depend on Relax.

This is a decision on the evidence available on 2026-12-07, not a claim that Relax can never run these crates. The pinned source was later built out-of-tree and each requested target was attempted; the per-crate results are in `docs/generated/relax-evaluation/execution.txt` and summarized below. The adoption decision is unchanged because the runner is not integrated, not because execution is unmeasured.

Measured on 2026-12-08 with the pinned revision: `rat-starter` renders a full 100x30 frame and exits 0 on `q`; a function-body edit patched live in 92.2 ms while the running `Model` count was preserved (`Count: 3` -> `Tally: 4`). `rat-showcase` starts, emits the same 29 `E0539` ratatui-core diagnostics, and a function-body edit patched live in 198.0 ms while the typed `TextInput` value survived (`Current value: rats` -> `Kept value: rats!`). `iced-showcase` runs under an isolated Xvfb X11 display with the `tiny-skia` renderer; a function-body edit patched live in 33.8 ms with the running transition count carried through three further updates (`accepted-transitions=1` -> `kept-transitions=4`). Source build: 10,974,791-byte archive, 46,581,132 bytes extracted, 958,955 Rust lines; a fresh out-of-tree release build took 162 s, and the rebuilt binary is 6fd7412b0af6b63e7d3b8fce54901883cb2245e2e0050adeda6d21cdc1f0142e.

The earlier 579 MB/440k-line figures were an estimate for a full checkout, not this GitHub archive; the measured archive is 11 MB compressed and 47 MB extracted.

## Pinned source

- Repository: <https://github.com/makepad/relax>
- Revision inspected: `dec2c5b01e9ff22d2a34e34bd08b5202b5997109` (`main`, pushed 2026-12-02; verified through the GitHub API on 2026-12-07).
- License: MIT.
- Upstream status: experimental AI-generated reimplementation of Rust, explicitly not covered by Rust's safety guarantees and not for release builds.

These are upstream claims, not Rats measurements.

## Target matrix

`docs/generated/relax-evaluation/targets.tsv` records every requested target. Every row names the measured result or the exact remaining gap.

| Target | Shape found in this tree | Evaluation |
| --- | --- | --- |
| `rat-starter` | crossterm 0.29 raw-mode terminal loop; binary crate | Renders a full 100x30 frame and exits 0 on `q`; 29 `E0539` ratatui-core items still reported. A function-body edit patched live in 92.2 ms with `Model.count` preserved (`3` -> `4`). A struct field and an added `macro_rules!` item required a restart; relaunch reset the count to `0`. |
| `rat-showcase` | ratatui/crossterm binary with a large application model and renderer | Starts and emits the 29 diagnostics. A function-body edit patched live in 198.0 ms; the typed `TextInput` value survived (`Current value: rats` -> `Kept value: rats!`). No restart and no alt-screen re-entry. |
| `iced-showcase` | binary using the pinned `ibaryshnikov/iced` git fork at rev `1296490` | Runs under Xvfb (`tiny-skia+x11+wayland+winit`). A function-body edit patched live in 33.8 ms and kept the running transition count (`accepted-transitions=1` -> `kept-transitions=4` after three Ctrl+Enter updates). `E0491` in `roxmltree 0.20.0` and O3 inline-candidate notes are still reported. |
| `met-showcase` (Dioxus/browser) | wasm32/Dioxus; not one of the three requested targets | Not applicable: Relax targets host x86-64/aarch64 and does not supply a wasm32 path |

## Why adoption is a no-go now

1. **No integrated, reproducible runner.** The pinned source now builds out-of-tree with the recorded recipe and Zig-free `cargo` (see the execution receipt), but Relax is still absent from the devshell, PATH, release and CI. Adding a 69 MB JIT binary plus its target cache to developer machines or CI would not meet this repository's evidence rules.
2. **Live edits are real but not uniform.** In `rat-starter`, function-body, used-import, trait-default-method and function-signature edits patched live and kept the model; adding a `Model` field or a `macro_rules!` item required a restart, and `session relaunch` reset the model from `Count: 2` to `Count: 0`. The other two targets have no state-preservation measurement. A session survives many edits but not the common layout-changing ones, and the behavior is unverified on the other renderers.
3. **The requested renderer stacks are unverified upstream.** The Iced target is a pinned fork. Upstream says Relax is tested mostly in Makepad's own loop and lightly elsewhere. No external receipt covers ratatui/crossterm raw mode, this Iced fork, or Dioxus/wasm.
4. **Safety and release scope.** Upstream warns it does not inherit Rust's safety guarantees and is not a release build. That is acceptable only as an optional developer experiment, never as a checked build path.

## Reproducible receipt

```bash
bash tools/check-relax-evaluation.sh
```

The check:

- pins the inspected upstream revision, target list, measured cells, remaining gaps and no-adoption decision in `docs/generated/relax-evaluation/decision.txt`;
- verifies the target manifests still have the shapes named above (crossterm/ratatui, pinned Iced git rev, no Relax dependency);
- verifies no release or CI workflow references Relax;
- fails closed if a `relax` binary appears, because then the measured matrix is stale and must be re-run rather than silently promoting a claim.

No release build, CI job or checked evidence workflow changes with this evaluation.

## Live-edit receipt: 2026-12-08

`tools/relax-live-edit-harness.py` ran the pinned binary under a fixed 100x30
PTY with a JSON timeline. The checked record is
`docs/generated/relax-evaluation/live-edit.txt`; the raw captures were kept
under `/tmp/wave12-relax-live` and their SHA-256 values are in that receipt.

`rat-starter`, measured:

- The first frame rendered `Rats Linux starter`, the `Starter` border and
  `Count: 0` at 6.456 s cold and 0.24 s warm. This corrects the wave-11
  "no UI cells" observation, which came from a run that quit immediately.
- Three `i` presses produced `Count: 1`, `Count: 2`, `Count: 3`.
- Saving the `view` body with `Count:` changed to `Tally:` made Relax report
  `patched (1 item(s) changed, 2 fn(s) installed) in 92.2 ms` and
  `the borrow checker passed its 2 fn(s)`. The next `i` press rendered
  `Tally: 4`: the patched function ran and `Model.count` survived the edit.
  No alternate-screen re-entry occurred and the process stayed the same.
- Adding a field to `Model` was refused with
  `struct Model changed its layout ... restart the app ... the app keeps running meanwhile`.
  The old code kept running and the next `i` press moved `Count: 2` to
  `Count: 3`. `relax inspect <pid> session relaunch` restarted in place and
  the first frame showed `Count: 0`, so that edit class loses state.
- Adding a `macro_rules!` item was also refused live with the restart offer;
  the app kept running the old code.
- Splitting a used import, adding an unused import, adding a default trait
  method, and adding a function parameter (with its caller updated) all
  patched live and kept the count.

The five named edit classes were then measured in `rat-starter` (raw captures
and SHA-256 values are in the receipt):

| Edit class | Result |
| --- | --- |
| enum-layout | Restart required. Adding `Diagnostic::Overflow` made Relax report that the enum changed its layout and that `drive_with` held a frame for the old variants; the old code kept running and the next `i` moved `Count` 3 -> 4. |
| static-const | Patched live. `MAX_COUNT: 999 -> 0` patched in 34.6 ms with 2 fns installed; the next `i` no longer incremented `Count`, so the new value ran. |
| derive-attribute-change | Patched live. Adding `Hash` to `Model`'s derive list patched in 27.0 ms with 0 fns installed; the next `i` moved `Count` 3 -> 4. |
| proc-macro-definition | Not applied live. A local `#[proc_macro_derive(Tally)]` body edit reported `patched (0 item(s) changed, 0 fn(s) installed)` and `no loaded source items changed`; the running app kept its state, and only a restart can change an expansion. |
| iced-and-rat-showcase-state | Measured above: both targets preserved their model across a function-body patch with no restart. |

`iced-showcase` needs 64-bit X11 libraries the default shell path does not
provide (`libXi`, `libXcursor`, `libXinerama`, `libXxf86vm`, `libXdmcp`); the
receipt records the Xvfb display and window. These are host prerequisites, not
Relax gaps: with them the event loop, renderer and live patch all work.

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

The state-preservation measurements below rebuilt the same pinned archive at
`/tmp/w13-relax` with the same command (162 s, `LIBRARY_PATH` set); that
binary is `6fd7412b0af6b63e7d3b8fce54901883cb2245e2e0050adeda6d21cdc1f0142e`
and reports compiler `aa16fa43e0494871aed3399d6ea0faf2`. The archive hash is
unchanged (`7e907a46...`), so only the out-of-tree build id differs.

Execution was measured under a fixed-size PTY. The exact per-crate commands,
exit statuses and screen observations are in
`docs/generated/relax-evaluation/execution.txt`; the checked matrix is
`docs/generated/relax-evaluation/targets.tsv`. The separate live-edit receipt
records the measured state-preservation result; the execution cells above
remain execution evidence only. The no-go decision and the absence of any
Relax build/CI dependency are unchanged.
