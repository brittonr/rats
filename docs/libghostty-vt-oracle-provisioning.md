# libghostty-vt 0.2.2 oracle provisioning

## Result

The libghostty-vt 0.2.2 oracle is now a checked, dev-only path in this
repository. `tools/host-portability-terminal-smoke` pins the crate and sys
crate exactly behind the opt-in `ghostty-vt` feature and ships two
feature-gated binaries:

- `kitty-ghostty-oracle`: the 13 Kitty cases through the real library,
  including a real-PTY transmit and a `rat-starter` terminal-shell PTY case.
- `typst-ghostty-oracle`: the two-page typst replacement/cleanup oracle.

The checked receipt is `docs/generated/libghostty-oracle/checked.txt`. The
gate is `tools/check-ghostty-oracle.sh`; its `policy` mode is dependency and
receipt-only, and its `runtime` mode builds the pinned library and runs both
oracles.

`docs/generated/libghostty-oracle/receipt.txt` is retained as the Wave 11
out-of-tree execution receipt; unlike `checked.txt`, it records
`repo.dependency_state=not-pinned`.

The default tools build and the root workspace do not enable the feature. The
tools manifest declares `default = []`, the binaries carry `required-features`,
and `tools/check-ghostty-oracle.sh policy` asserts that
`cargo metadata --no-deps` for the root workspace contains neither the tools
package nor `libghostty-vt`. `tools/check-terminal-integrity.sh` continues to
run the reference oracle with `ghostty_vt=unavailable`.

## Running the checked path

Use the devshell so Zig matches the pin:

```bash
nix develop .#ghostty-oracle
tools/check-ghostty-oracle.sh runtime
```

The devshell supplies `zig 0.15.2`, `git`, and CA certificates. The build uses
the host Rust toolchain; the checked run used `rustc 1.96.1`. The sys crate's
build script clones Ghostty at the pinned commit into Cargo's `OUT_DIR` and
runs `zig build`, so the first build needs network access. The devshell is not
a sandboxed Nix derivation: a `nix build` of this path would additionally need
fixed-output derivations for the Ghostty clone and Zig dependencies. That
sandbox packaging is intentionally out of scope; the devshell plus this gate
is the checked path.

If Zig is already on `PATH`, the equivalent direct command is:

```bash
export LIBGHOSTTY_VT_SYS_OPTIMIZE=ReleaseFast
export LIBGHOSTTY_VT_SYS_CPU=baseline
cargo build --locked --offline -p rat-starter
export RAT_STARTER_BIN="$CARGO_TARGET_DIR/debug/rat-starter"
cargo build --locked \
  --manifest-path tools/host-portability-terminal-smoke/Cargo.toml \
  --features ghostty-typst-oracle \
  --bin kitty-ghostty-oracle --bin typst-ghostty-oracle
```

`kitty-ghostty-oracle` fails its shell case when `RAT_STARTER_BIN` is unset
rather than skipping the clause; `runtime` builds the real `rat-starter`
binary and exports the path itself.

## Pinned source and build identity

| Item | Value |
| --- | --- |
| Crate | `libghostty-vt 0.2.2` (`crates.io`, exact `=0.2.2`) |
| Crate archive SHA-256 | `16c7287a8dc35c3436224b39358af81ab9ea54bafa0f7ea2e068bd2a47bdcb2d` |
| Sys crate | `libghostty-vt-sys 0.2.2`; Cargo checksum `df233d9b287cded4bbebba3463c6df7a8bdb516c0341ed984e870ef5594c2e6f` |
| libghostty source | `https://github.com/ghostty-org/ghostty.git` at `a887df42c56f6de86c0fe6da9c4eeca37931e083` (pinned in `libghostty-vt-sys/build.rs`) |
| Zig | `0.15.2`; tarball SHA-256 `02aa270f183da276e5b5920b1dac44a63f1a49e55050ebde3aecc9eb82f93239` |
| Rust | `rustc 1.96.1 (31fca3adb 2026-06-26)`; MSRV floor is 1.90 |
| Build | `-Demit-lib-vt=true -Doptimize=ReleaseFast -Dcpu=baseline -Demit-xcframework=false -Dapp-runtime=none`, features `kitty-graphics,png` |
| Runtime build info | `version=0.1.0-dev`, `optimize=ReleaseFast`, `kitty_graphics=true` |
| `include/ghostty/vt.h` | SHA-256 `f7c34703a6fb354dca229cc5749b811b8d87a383c02b47b4584952d6c9501cbe` |
| Exported symbols | 965 unique global definitions; sorted-name SHA-256 `69f54e989fe72414548915d8d84ea12d81104042572a5f045075fc1db1b95b51` |

The static archive and shared library bytes are not stable identity pins:
their debug/source-path metadata embeds the absolute Cargo target directory
and the Zig bootstrap's Clang patch revision. The Wave 11 receipt recorded
`libghostty-vt.a` SHA-256 `c8297d05…` (15,624,088 bytes) from its build root;
the checked build here produced a different archive hash with the same header,
runtime build facts, and normalized exported-symbol identity. The checked
receipt therefore pins the generated header and the exported symbol surface,
which are stable, and records no `.a`/`.so` hash. `tools/check-ghostty-oracle.sh
runtime` still finds both artifacts and verifies the header and symbol pins.

## Harness

The in-tree harness is:

- `src/ghostty.rs`: the adapter from `libghostty-vt`'s public `Terminal`,
  `RenderState`, `KittyGraphics`, and `build_info` APIs to
  `TerminalSnapshot`; the pinned constants; lock/crate pin verification; and
  the feature-gated `GhosttyTerminalOracle`.
- `src/bin/kitty-ghostty-oracle.rs`: the 13 cases — tiny PNG, libghostty-backed
  real-PTY transmit, `rat-starter` terminal-shell PTY, resize read-back,
  chunked PNG, RGBA8, place/resize, delete lifecycle, replace, cleanup,
  Unicode placeholder, malformed input, and response suppression.
- `src/bin/typst-ghostty-oracle.rs`: compiles a two-page typst document with
  `rat-typst`'s pinned `typst 0.15.1` compiler feature, prepares Kitty
  replacements, changes pages and source, and checks image count, placement
  rectangle, and cleanup.

The PNG decoder adapter is a local `DecodePng` implementation over the `png`
crate because the crate's own `RustPngDecoder` has no public constructor in
0.2.2. It is harness code, not a change to the library.

`ghostty_vt_oracle()` returns the real backend only when the feature is
enabled. Without the feature it fails closed with the existing
`GhosttyVtUnavailable` diagnostic; the checked `terminal-integrity` receipt
still names `rats-reference-vt-oracle-v1` and `ghostty_vt=unavailable`.
`PtySession` is generic over `TerminalStateOracle` and keeps the reference
interpreter as its default, so existing scenarios are unchanged. The
`pty-transmit` case now selects `GhosttyTerminal` directly, and
`GhosttyTerminal` implements the oracle trait (feed, resize, snapshot).

`CellReadback` captures the visible lines, scrollback, dimensions, cursor,
alternate-screen flag, image/placement counts and a stable fingerprint. A
read-back captured before a resize, redraw, stream update or image lifecycle
change is stale against the current oracle; #27's resize/redraw/streaming
scenarios use this instead of rebuilding a second read-back layer.

## Measured results

The checked receipt records:

```
kitty.cases=13
kitty.pass=13
kitty.fail=0
kitty.pty_capture=pass
kitty.pty_oracle=libghostty-vt-0.2.2
kitty.pty_images=1
kitty.pty_placement=0,0;4x2
kitty.pty_responses=0
kitty.shell_pty=rat-starter
kitty.shell_initial=40x12
kitty.shell_resized=60x20
kitty.shell_stale=yes
kitty.resize_readback=20x4,40x8
kitty.resize_stale=yes
kitty.placeholder_cells=2
kitty.placeholder_fg=42,0,0
typst.pages=2
typst.placement=80x24
typst.result=pass
```

Runtime output observed:

```
ghostty-pins crate=0.2.2 ... zig=0.15.2 ... version=0.1.0-dev optimize=ReleaseFast kitty_graphics=true lock=verified
pty-transmit: oracle=libghostty-vt-0.2.2 images=1 placement=0,0;4x2 responses=0
pty-shell: target=rat-starter initial=40x12 resized=60x20 stale=yes cells=yes oracle=libghostty-vt-0.2.2
resize-readback: oracle=libghostty-vt-0.2.2 from=20x4 to=40x8 scrollback=1 stale=yes
chunked: png=4914 prepared=6601 m1=2
placeholder first_fg=Some(Rgb(42, 0, 0))
malformed: captured_logs=4 responses=0
ghostty-oracle pass=13 fail=0
typst-oracle: PASS pages=2 placement=80x24 changed=1 cleanup=empty responses=0
```

Semantics observed through the real library:

- PNG and RGBA8 transmits decode to RGBA storage (`ImageFormat::Rgba`); the
  source-format and chunk/quiet counters the reference oracle reports are not
  exposed by the crate's public API. The adapter reports decoded format 32,
  decoded payload length, and zero for chunks/quiet, as documented on
  `ImageRecord`.
- Placement columns/rows, image presence, delete/replace, virtual placement,
  and cleanup match the reference expectations.
- The real-PTY `pty-transmit` case spawns the emitter under a PTY and feeds
  the captured bytes into `GhosttyTerminal`. It asserts one image id 42, the
  placement cell rectangle `0,0;4x2`, and zero response chunks; the assertion
  uses the library snapshot stored in `PtyOutcome`, not a post-hoc reparse.
- The `pty-subwayrat-shell` case spawns the real `rat-starter` terminal shell
  under a 40x12 PTY, interprets its alternate-screen UI through
  `GhosttyTerminal`, reads back the visible `Count: 0` cell, resizes the PTY
  and terminal to 60x20, waits for the shell's `60x20` indicator, and proves
  the pre-resize `CellReadback` is stale while the post-resize read-back still
  holds the rendered count. `rat-starter` does not emit Kitty images; the
  image clause stays with the `rat-image`-prepared transmit case.
- The `resize-readback` case feeds eight lines into a 20x4 terminal, captures
  cells and scrollback, resizes to 40x8, proves the old read-back is stale,
  and confirms the visible tail and scrollback survive. A later streamed line
  makes the post-resize read-back stale, covering the redraw/streaming hook
  #27 needs.
- Malformed APC input produces no image and no APC response; libghostty logs
  four internal records and accepts a valid transmit afterwards.
- The Unicode placeholder cells render as `U+10EEEE U+0305 U+0305` twice with
  foreground `(42,0,0)`, matching the reference case.
- The typst replacement path keeps one placement across page changes, reports
  80x24 bounds, suppresses replies, and deletes the image data on cleanup.

No visual-correctness, non-oracle-terminal, tmux, or cross-platform claim is
made. The shell case proves cell read-back and resize staleness for one real
Subwayrat terminal shell; it is not screenshot, pixel or accessibility
evidence. The receipt proves the pinned library executed the checked cases; it
does not claim parity with every Ghostty release or every emulator.
