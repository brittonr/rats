## Phase 1: Specification audit and fixtures

- [x] [serial] r[terminal_glyph_protocol.spec_audit] Audit the published Glyph Protocol (pinned Rio revision): APC framing, verb set, payload encodings, PUA restrictions, negotiation semantics, licenses, and Rio reference behavior; record conceptual adaptation versus copied material in `docs/generated/terminal-glyph/spec-audit.tsv`.
- [x] [parallel] r[terminal_glyph_protocol.spec_audit.scenario] Freeze byte-exact frame vectors for `s`, `q`, `r`, and `c` verbs plus malformed, truncated, non-PUA, and oversized cases as deterministic in-memory fixtures with no third-party binary corpus.
- [x] [serial] r[terminal_glyph_protocol.inventory] Inventory encoded payload, base64 expansion, APC framing, fallback text, negotiation facts, writer, and terminal acquisition coordinates with bounds and owners, mirroring the terminal-image allocation inventory.

## Phase 2: Checked admission

- [x] [serial] r[terminal_glyph_protocol.limits] Add private-field checked limits (payload bytes, glyphs per registration, slot range, registered-glyph capacity, prepared frame bytes) with validated construction, conservative defaults, and hard maxima.
- [x] [parallel] r[terminal_glyph_protocol.limits.scenario] Test zero, inconsistent, over-hard-maximum, and overflowing base64/framing arithmetic profiles rejected before allocation or output.
- [x] [serial] r[terminal_glyph_protocol.checked_request] Add the checked request boundary and content-free diagnostic vocabulary for invalid, empty, oversized, non-PUA, unsupported-encoding, and over-capacity cases.
- [x] [parallel] r[terminal_glyph_protocol.checked_request.scenario] Prove rejections expose only stable classes and bounded sizes, preserve caller bytes, and never retain payload bytes, paths, environment values, or dependency debug text.

## Phase 3: Preparation, negotiation, and writer shell

- [x] [serial] r[terminal_glyph_protocol.preparation] Implement finite prepared frame values for all four verbs with exact base64/framing accounting and opaque debug output.
- [x] [parallel] r[terminal_glyph_protocol.preparation.scenario] Verify prepared bytes equal the frozen spec vectors exactly and rejection precedes any writer-visible prefix.
- [x] [serial] r[terminal_glyph_protocol.negotiation] Add the negotiation classifier over supplied capability facts with `Unknown | Supported | Denied` outcomes and fallback-first guidance.
- [x] [parallel] r[terminal_glyph_protocol.negotiation.scenario] Prove no checked-path code reads the environment, opens a terminal, or probes; applications supply facts.
- [x] [serial] r[terminal_glyph_protocol.fallback] Require caller-paired fallback text at admission and carry it through the prepared value.
- [x] [parallel] r[terminal_glyph_protocol.fallback.scenario] Prove a registration without fallback is rejected and fallback survives preparation unchanged.
- [x] [serial] r[terminal_glyph_protocol.writer] Implement the explicit writer shell with short-write looping, `Interrupted` handling, flush, exact completion, and `may_be_partial` semantics; keep terminal acquisition in a thin documented convenience edge.
- [x] [parallel] r[terminal_glyph_protocol.writer.scenario] Exercise complete, short, interrupted, failed, and unavailable-writer cases and prove no validation error can occur after the first external byte.

## Phase 4: Documentation, boundaries, and gates

- [x] [serial] r[terminal_glyph_protocol.downstream_authority] Write `docs/terminal-glyph-protocol.md` with the contract, limit table, allocation inventory, compatibility fixtures, non-claims, and downstream authority section naming Tile as terminal-side owner.
- [x] [parallel] r[terminal_glyph_protocol.downstream_authority.scenario] Prove Ratcore and reusable defaults import no downstream types, require no sibling checkout, and keep Tile compatibility as optional compile-only evidence under the existing `TILE_SOURCE` discipline.
- [x] [serial] r[terminal_glyph_protocol.spec_audit] Wire `rat-glyph` into the workspace, `tools/check-workspace.sh` labels, and generated audit tables; run focused checks, hygiene, quality, and Cairn gates.

## Drain closeout

`rat-glyph` is a pure checked-preparation crate. Its seven unit tests cover
exact APC vectors, malformed admission, fallback retention, capability
classification, short/interrupted writes, and exact partial prefixes. The
boundary script proves no host acquisition or downstream dependency enters the
crate. The generated audit, allocation, and compatibility tables pin the Rio
reference and intentionally make no terminal-rendering claim. Tile remains the
paired terminal-side authority and compatibility remains optional compile-only
evidence.
