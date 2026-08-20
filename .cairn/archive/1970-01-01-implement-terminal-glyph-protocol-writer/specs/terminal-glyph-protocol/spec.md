# Terminal Glyph Protocol Writer Specification

## Purpose

Defines finite admission, preparation, negotiation, effect, diagnostic, and
downstream-authority requirements for application-side Glyph Protocol
registration frames, reusing the terminal-image content boundary pattern
without claiming terminal rendering or protocol adoption.

## ADDED Requirements

### Requirement: Glyph Protocol specification audit

r[terminal_glyph_protocol.spec_audit] The change MUST record the pinned Glyph Protocol specification revision, verb set, APC framing, payload encodings, PUA restrictions, negotiation semantics, Rio reference behavior, licenses, and any copied regions with notices before the writer is accepted.

#### Scenario: Frame vectors are frozen from the specification

r[terminal_glyph_protocol.spec_audit.scenario]
- GIVEN the audited specification revision
- WHEN fixtures are recorded
- THEN byte-exact vectors for every verb plus malformed, truncated, non-PUA, and oversized cases MUST exist as deterministic in-memory fixtures and spec drift MUST surface as fixture mismatch.

### Requirement: Glyph writer allocation and effect inventory

r[terminal_glyph_protocol.inventory] The system MUST inventory encoded payload, base64 expansion, APC framing, fallback text, negotiation facts, writer acquisition, and terminal output with their bounds, allocation timing, and owner.

#### Scenario: Negotiation facts are supplied, not probed

r[terminal_glyph_protocol.inventory.scenario]
- GIVEN an application that has or lacks terminal capability information
- WHEN support is classified
- THEN every fact MUST enter as a supplied value and no checked-path code MUST read the environment, open a terminal, or probe a device.

### Requirement: Finite glyph protocol limits

r[terminal_glyph_protocol.limits] The checked API MUST use validated finite limits for payload bytes, glyphs per registration, PUA slot range, registered-glyph capacity, and prepared frame bytes, with checked arithmetic, conservative defaults, and hard maxima.

#### Scenario: Invalid limit profiles fail before work

r[terminal_glyph_protocol.limits.scenario]
- GIVEN a profile is zero where unsupported, inconsistent, above a hard maximum, or would overflow base64 or framing arithmetic
- WHEN it is constructed or applied
- THEN deterministic diagnostics MUST reject it before allocation, preparation, terminal acquisition, or external output.

### Requirement: Checked glyph registration request and diagnostics

r[terminal_glyph_protocol.checked_request] Glyph payloads and registration intent MUST enter through a checked request returning typed content-free outcomes for invalid, empty, oversized, non-PUA, unsupported-encoding, and over-capacity cases.

#### Scenario: Rejected registrations neither leak nor write

r[terminal_glyph_protocol.checked_request.scenario]
- GIVEN input is malformed, oversized, non-PUA, or otherwise rejected
- WHEN the checked request runs
- THEN no writer MUST receive a frame prefix, caller data MUST remain unchanged, and diagnostics MUST omit payload bytes, paths, environment values, terminal details, secrets, and unrestricted dependency errors.

### Requirement: Finite glyph frame preparation

r[terminal_glyph_protocol.preparation] Preparation MUST produce complete in-memory APC frames for the support-negotiation, query, register, and clear verbs with exact base64 and framing accounting before any external writer observes a prefix.

#### Scenario: Prepared frames match frozen vectors

r[terminal_glyph_protocol.preparation.scenario]
- GIVEN admitted requests and the frozen specification vectors
- WHEN preparation runs
- THEN prepared bytes MUST equal the vectors exactly and prepared debug output MUST report bounded metadata and byte counts, never payload bytes.

### Requirement: Glyph support negotiation classification

r[terminal_glyph_protocol.negotiation] The system MUST classify supplied capability facts as unknown, supported, or denied and MUST treat both unknown and denied as fallback-rendering outcomes, differing only in whether registration may be attempted.

#### Scenario: Unknown support never suppresses fallback

r[terminal_glyph_protocol.negotiation.scenario]
- GIVEN support is unknown because APC responses are unobservable
- WHEN a widget renders
- THEN the caller-paired fallback text MUST remain the rendering until positive support is supplied.

### Requirement: Mandatory caller-paired fallback text

r[terminal_glyph_protocol.fallback] Every registration request MUST carry caller-chosen fallback text, admission MUST reject registrations without it, and the prepared value MUST preserve it unchanged.

#### Scenario: Registration without fallback is rejected

r[terminal_glyph_protocol.fallback.scenario]
- GIVEN a registration request with empty fallback text
- WHEN admission runs
- THEN the request MUST be rejected before preparation with a stable diagnostic class.

### Requirement: Explicit glyph frame writer shell

r[terminal_glyph_protocol.writer] External output MUST occur only through an explicit caller-supplied writer that loops over short writes and `Interrupted`, flushes after all bytes, and reports exact completion or the exact written prefix with a partial flag.

#### Scenario: No validation error after the first external byte

r[terminal_glyph_protocol.writer.scenario]
- GIVEN a prepared value was admitted
- WHEN the writer runs and fails mid-frame
- THEN the outcome MUST report the exact prefix and `may_be_partial() == true`, MUST NOT decode, revalidate, retry, or promise rollback, and the convenience edge MUST remain the only path that acquires a terminal.

### Requirement: Glyph writer downstream authority

r[terminal_glyph_protocol.downstream_authority] Ratcore and reusable defaults MUST NOT import downstream core, protocol, storage, or effect types or require sibling checkouts; terminal-side parsing, registration, and rendering remain the downstream terminal's authority, and Tile compatibility remains optional compile-only evidence under the existing pinned-source discipline.

#### Scenario: Emitter never claims rendering

r[terminal_glyph_protocol.downstream_authority.scenario]
- GIVEN a completed writer outcome
- WHEN evidence is summarized
- THEN the record MUST claim frame emission only and MUST NOT claim any terminal parsed, registered, or rendered the glyph without paired terminal-side evidence.
