# Terminal Glyph Protocol boundary

`rat-glyph` is the application-side emitter for Rio's Glyph Protocol. It
prepares complete APC frames; it does not parse a terminal reply, acquire a
terminal, register a glyph, rasterize OpenType data, or claim rendering.

## Wire contract

The audited reference is Rio `specs/glyph-protocol.md`, last updated
`2026-05-03`. The identifier is lowercase `25a1`; frames use
`ESC _ 25a1;verb;key=value ESC \\`. The supported verbs are `s` (format
negotiation), `q` (query), `r` (registration), and `c` (clear). The checked
writer emits canonical request frames for all four verbs. The byte vectors and
negative fixtures are in `docs/generated/terminal-glyph/compatibility-fixtures.tsv`.

Registration payloads are opaque bytes declared as `glyf`, `colrv0`, or
`colrv1`. The crate checks the declared encoding, PUA slot, payload budget,
base64/framing budget, and caller-paired fallback. It deliberately does not
validate the OpenType payload: terminal-side parsing remains the protocol
consumer's responsibility.

## Limits

| Value | Conservative default | Hard maximum |
|---|---:|---:|
| payload bytes | 8 KiB | 64 KiB |
| glyphs per registration | 64 | 1,024 |
| registered glyphs tracked by caller | 256 | 1,024 |
| prepared APC frame | 64 KiB | 128 MiB |
| fallback text | — | 4 KiB |
| slots | all protocol PUA ranges | U+10FFFD |

`GlyphProtocolLimits` stores private validated values. Zero, inconsistent,
over-hard-maximum, and overflowing profiles fail before frame allocation.
Every complete frame is materialized before a caller writer sees a byte.

## Capability and fallback policy

`GlyphCapabilitySnapshot` contains only application-supplied facts. `Unknown`
and `Denied` both retain fallback rendering; only `Supported` for the requested
format permits registration. No checked path reads an environment variable,
opens `/dev/tty`, probes a device, starts an executor, or reads a clock.

Fallback text is borrowed at admission and carried unchanged by a prepared
registration. Its contents are omitted from `Debug`, as are payload bytes.

## Writer and partial effects

`write_prepared_glyph_frames` accepts a caller-owned `Write`, loops over short
writes and `Interrupted`, and flushes only after the exact frame is accepted.
A failure returns the exact accepted prefix and `may_be_partial()`. It never
revalidates, decodes, retries, or promises rollback after external output.
Terminal acquisition and authorization belong to the application or a thin
named terminal adapter; there is no stdout or `/dev/tty` fallback.

## Allocation inventory and evidence

The checked coordinates, owners, and timing are recorded in
`docs/generated/terminal-glyph/allocation-inventory.tsv`. The specification
audit is in `docs/generated/terminal-glyph/spec-audit.tsv`. Generated tables
are content-free and do not vendor glyph binaries or fonts.

A successful writer outcome proves only that bytes were accepted by the
supplied writer. It does **not** prove that a terminal recognized, registered,
rasterized, or rendered a glyph. Tile's paired terminal-side implementation is
the canonical parser/registry/rendering owner. Tile compatibility, if selected,
is optional compile-only evidence under the existing clean `TILE_SOURCE`
revision discipline; it is never a normal Rats dependency or a support claim.

## Validation

```sh
cargo xtask check terminal-glyph-boundary
./subwayrat/.cargo-check.sh test -p rat-glyph
```

The boundary check also verifies that reusable code has no downstream imports,
no sibling checkout dependency, no terminal acquisition path, and that the
three generated audit tables remain present.
