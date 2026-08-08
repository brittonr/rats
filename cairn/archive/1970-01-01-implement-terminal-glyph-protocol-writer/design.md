## Context

`rat-image` hardened terminal image output into two phases: finite checked
preparation (`prepare_terminal_image`) and an explicit writer
(`write_prepared_terminal_image`), with `ProtocolEnvironmentSnapshot` and
`TerminalImageWriterCapability` supplied by the application instead of ambient
detection. The Glyph Protocol has the same shape with smaller stakes: frames
are APC sequences with base64 payloads, payloads are opaque to the emitter,
and the worst case on an unsupported terminal is an ignored APC (applications
must still render fallback text because APC silence is not observable).

Rio's reference material:

- `specs/glyph-protocol.md` — wire format. APC transport, verbs `s` (support
  negotiation), `q` (query), `r` (register), `c` (clear); default payload is
  the OpenType `glyf` simple-glyph record; colour payloads are COLRv0/COLRv1;
  registrations restricted to Unicode Private Use Areas.
- `sugarloaf::glyph_protocol` — terminal-side registry and COLR rasterizer.
  Not a dependency of this change; it is the behavioral reference for frame
  semantics and the render target Tile will implement.
- `glyph-protocol-examples` — application-side usage in ratatui, bubbletea,
  and ink. The ratatui example is the closest prior art for widget integration
  shape.

## Goals

- A pure `rat-glyph` crate whose entire public surface is: checked limits,
  checked requests, finite prepared frames, a negotiation classifier over
  supplied facts, and an explicit writer shell.
- Byte-exact APC frame construction for all four verbs, frozen against spec
  vectors recorded in the audit.
- Rejection before any writer sees a prefix, with a stable content-free error
  vocabulary mirroring `TerminalImageErrorCode`.
- Caller-paired fallback text carried through preparation so widgets cannot
  register a glyph without naming its degradation rendering.
- Zero ambient authority: no environment reads, no terminal acquisition, no
  clocks, no filesystem in the checked path.

## Non-Goals

- No OpenType semantics: glyf/COLR payloads are admitted structurally (size,
  declared encoding, PUA target) and never parsed for glyph correctness.
- No query-response state machine beyond a bounded classification helper fed
  by application-captured bytes.
- No widget icon sets, no Nerd Font migration of existing widgets, no changes
  to `rat-image` protocols.
- No support claims about any terminal, including Tile, until paired evidence
  exists under Tile's own gates.

## Shape

```rust
let limits = GlyphProtocolLimits::conservative();
let prepared = rat_glyph::prepare_glyph_registration(
    CheckedGlyphRegistrationRequest { slot, encoding, payload, fallback },
    &limits,
)?;
let outcome = rat_glyph::write_prepared_glyph_frames(&mut application_writer, &prepared)?;
```

- `GlyphProtocolLimits`: private fields, validated construction only,
  conservative defaults, hard maxima. Rejects zero, inconsistent, and
  above-maximum profiles before any payload work.
- `CheckedGlyphRegistrationRequest`: borrows caller bytes; admission checks
  PUA slot range, declared encoding against the closed list, payload size
  against limits, and fallback presence.
- `PreparedGlyphFrames`: opaque finite value holding complete APC frames and
  bounded metadata (slot, encoding, byte counts). Debug output never includes
  payload bytes.
- Negotiation: `classify_glyph_support(&ProtocolEnvironmentSnapshot-like
  facts)` returns `Unknown | Supported | Denied`; `Unknown` and `Denied` both
  mean "render fallback", differing only in whether registration may be
  attempted.
- Writer shell: short-write loop, `Interrupted` handling, flush after all
  bytes, exact prefix accounting with `may_be_partial()`.

## Decisions

### Decision: APC frames are prepared as complete values, never streamed

**Choice:** Every verb frame is fully materialized in memory under checked
limits before the writer runs.

**Rationale:** Matches the terminal-image boundary; a partial APC can wedge a
terminal parser, so completeness-before-write is the safe default. Payload
limits keep materialization cheap.

### Decision: Payloads are opaque; no font parsing dependency

**Choice:** Admission validates structure and budgets only.

**Rationale:** A font parser in the emitter adds supply-chain weight for no
emitter-side guarantee — the terminal re-validates anyway. This is recorded
explicitly so future hardening is a separate audited decision.

### Decision: Fallback text is mandatory per registration

**Choice:** The checked request rejects registrations without fallback text.

**Rationale:** APC support is not observable in general; the only sound
default is that every widget keeps a working text rendering. Making fallback
structural prevents silent icon-only regressions.

## Risks / Trade-offs

- Spec drift: the Glyph Protocol is young and Rio-versioned. Mitigation: the
  audit pins the spec revision and frame fixtures; drift surfaces as fixture
  mismatch, not silent divergence.
- Terminals that echo or garble unknown APC: mitigated by negotiation-first
  usage guidance, not detectable by the crate; recorded as a non-claim.
- Payload opacity means a malformed glyf renders wrong rather than failing
  closed terminal-side; accepted and documented, since terminal-side
  validation belongs to Tile's registry.
