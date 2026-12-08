# libghostty-vt 0.2.2 oracle provisioning

## Result

`libghostty-vt 0.2.2` was built out-of-tree from its pinned `libghostty-vt-sys`
source and exercised it against the #36/#37 Kitty corpus and the #47/#48 typst
page-change assertions. All 11 Kitty cases and the typst oracle pass.

This is an **evaluation receipt, not a repository dependency**. The workspace
still pins no `libghostty-vt` crate; `tools/check-terminal-integrity.sh` and
`ghostty_vt_oracle()` remain fail-closed with `ghostty_vt=unavailable`. Nothing
in the default build, release, or CI path downloads Zig or libghostty.

The machine-readable receipt is
`docs/generated/libghostty-oracle/receipt.txt`.

## Pinned source and build identity

| Item | Value |
| --- | --- |
| Crate | `libghostty-vt 0.2.2` (`crates.io`) |
| Crate archive SHA-256 | `16c7287a8dc35c3436224b39358af81ab9ea54bafa0f7ea2e068bd2a47bdcb2d` |
| Sys crate | `libghostty-vt-sys 0.2.2`; Cargo checksum `df233d9b287cded4bbebba3463c6df7a8bdb516c0341ed984e870ef5594c2e6f` |
| libghostty source | `https://github.com/ghostty-org/ghostty.git` at `a887df42c56f6de86c0fe6da9c4eeca37931e083` (pinned in `libghostty-vt-sys/build.rs`) |
| Zig | `0.15.2`; tarball SHA-256 `02aa270f183da276e5b5920b1dac44a63f1a49e55050ebde3aecc9eb82f93239` (the `minimum_zig_version` at the pinned Ghostty commit) |
| Rust | `rustc 1.96.1 (31fca3adb 2026-06-26)`; MSRV floor is 1.90 |
| Build | `-Demit-lib-vt=true -Doptimize=ReleaseFast -Dcpu=baseline -Demit-xcframework=false -Dapp-runtime=none`, features `kitty-graphics,png` |
| `libghostty-vt.a` | 15,624,088 bytes; SHA-256 `c8297d05782ccc087363dc9599d002c51bd9d4d5848302f119d838a2286f8e2e` |
| `libghostty-vt.so.0.1.0` | 8,271,720 bytes; SHA-256 `2ae9025a1911219f265fe5bdeabab61c7e31a60ce87adc7714672654d450fa1f` |
| `include/ghostty/vt.h` | SHA-256 `f7c34703a6fb354dca229cc5749b811b8d87a383c02b47b4584952d6c9501cbe` |

The build ran under `/tmp/wave11-ghostty-relax` with
`CARGO_TARGET_DIR=/tmp/wave11-ghostty-relax/ghostty-probe/target` and
`ZIG_GLOBAL_CACHE_DIR=/tmp/wave11-ghostty-relax/zig-global-cache`. The sys
crate's build script cloned the pinned Ghostty commit and ran the Zig build;
no Ghostty binary was installed and no repository file changed.

## Harness

Two out-of-tree bins used the real crate and `rat-image` from this tree:

- `ghostty-oracle` (source SHA-256 `5f88216e…`): the 11 `kitty-conformance`
  cases — tiny PNG, real-PTY transmit, chunked PNG, RGBA8, place/resize,
  delete lifecycle, replace, cleanup, Unicode placeholder, malformed input,
  and response suppression.
- `typst_oracle` (source SHA-256 `833e029d…`): compiles a two-page typst
  document with `rat-typst 0.15.1`, prepares the #37 Kitty replacement,
  changes pages and source, and checks image count, placement rectangle, and
  cleanup.

The PNG decoder adapter is a local `DecodePng` implementation over the `png`
crate because the crate's own `RustPngDecoder` has no public constructor in
0.2.2. This is a harness detail, not a change to the library.

## Measured results

```
kitty-oracle:   case tiny-png PASS; pty-transmit PASS; chunked PASS
                (png=4914 prepared=6601 chunks=3); rgba8 PASS
                place-resize PASS; delete-lifecycle PASS; replace PASS
                cleanup PASS; unicode-placeholder PASS (2 cells, fg=42,0,0)
                malformed PASS (4 captured log records; terminal recovered)
                response-suppression PASS
                pass=11 fail=0 exit=0

typst-oracle:   PASS pages=2 placement=80x24 changed=1 cleanup=empty
                responses=0 exit=0
```

Semantics observed through the real library:

- PNG and RGBA8 transmits decode to RGBA storage (`ImageFormat::Rgba`); the
  source-format and chunk/quiet counters the reference oracle reports are not
  exposed by the crate's public API.
- Placement columns/rows, image presence, delete/replace, virtual placement,
  and cleanup match the reference expectations.
- Malformed APC input produces no image and no APC response; libghostty logs
  four internal records (the crate's documented fail-soft path) and accepts a
  valid transmit afterwards.
- The Unicode placeholder cells render as `U+10EEEE U+0305 U+0305` twice with
  foreground `(42,0,0)`, matching the reference case.

## What remains

To turn this into a checked repository receipt, one of these is still needed:

1. Pin `libghostty-vt` and Zig in the devshell and add it as an optional
   dev-only feature of the terminal harness; or
2. Check in a prebuilt static `libghostty-vt.a` for the supported platforms and
   link it behind the same optional feature.

Until then, #36/#37/#47/#48 have an out-of-tree libghostty-backed evaluation
receipt but no checked dependency, and the checked `terminal-integrity` receipt
continues to report the reference oracle with `ghostty_vt=unavailable`. No
visual-correctness or non-oracle-terminal claim is made.
