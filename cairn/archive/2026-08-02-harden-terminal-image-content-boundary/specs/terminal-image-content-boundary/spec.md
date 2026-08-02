# Terminal Image Content Boundary Specification

## Purpose

Defines finite admission, decode, preparation, effect, diagnostic, and downstream-authority requirements for terminal image rendering without introducing a generic worker or claiming adversarial-file security.

## ADDED Requirements

### Requirement: Terminal image dependency and source audit

r[terminal_image_content.source_audit] The change MUST record the pinned `image` and base64 dependencies, enabled codec features, relevant decoder-limit and protocol references, licenses, MSRV, allocation/failure behavior, copied regions if any, and narrow security claims before the checked boundary is accepted.

#### Scenario: Memory-safe dependency is not isolation proof

r[terminal_image_content.source_audit.scenario]
- GIVEN selected codecs are implemented in Rust and finite tests pass
- WHEN source and security evidence is summarized
- THEN the record MUST distinguish library bounds, memory safety, codec correctness, process isolation, terminal-emulator safety, and adversarial-file support and MUST NOT promote one class from another without evidence.

### Requirement: Terminal image allocation and effect inventory

r[terminal_image_content.inventory] The system MUST inventory encoded input, source metadata, decode/resize, decoded pixels/bytes, palette and lookup work, Sixel/base64/framing/chunks, fallback, row estimation, environment detection, writer acquisition, and terminal output with their current bounds, allocation timing, and owner.

#### Scenario: Post-decode resize is not an input bound

r[terminal_image_content.inventory.scenario]
- GIVEN a source image is resized to a small terminal rectangle after decode
- WHEN resource behavior is classified
- THEN encoded size, source dimensions, decode expansion, intermediate allocation, preparation output, and external write MUST remain separate coordinates and an after-decode resize MUST NOT satisfy pre-allocation admission.

### Requirement: Finite terminal image content limits

r[terminal_image_content.limits] The checked API MUST use validated finite limits for encoded bytes, terminal dimensions and area, source dimensions and area, decoded pixels and bytes, prepared output bytes and chunks, palette/work, and admitted format/protocol, with checked arithmetic, conservative defaults, and hard maxima.

#### Scenario: Invalid or overflowing limit profile fails before work

r[terminal_image_content.limits.scenario]
- GIVEN a profile is zero where unsupported, inconsistent, above a hard maximum, or would overflow dimension, decoded-byte, base64, chunk, palette, or payload arithmetic
- WHEN it is constructed or applied
- THEN deterministic diagnostics MUST reject it before decode, large allocation, preparation, terminal acquisition, or external output.

### Requirement: Checked terminal image request and diagnostics

r[terminal_image_content.checked_request] Encoded bytes and presentation intent MUST enter through a checked request that returns typed content-free outcomes for invalid, empty, oversized, unsupported, decode-failed, preparation-failed, output-over-budget, writer-failed, and terminal-unavailable cases.

#### Scenario: Rejected content neither leaks nor writes

r[terminal_image_content.checked_request.scenario]
- GIVEN input is malformed, oversized, unsupported, expansion-heavy, or otherwise rejected
- WHEN the checked request runs
- THEN no external writer MUST receive a protocol prefix or partial payload, accepted caller data MUST remain unchanged, and diagnostics MUST omit source bytes, paths, environment values, terminal device details, secrets, and unrestricted dependency errors.

### Requirement: Decoder limits precede full decode

r[terminal_image_content.decoder_limits] For protocols requiring pixel decode, the implementation MUST inspect enforceable format and dimensions before full decode where supported, configure dependency decode limits, enforce source and decoded budgets throughout conversion, and fail closed when the selected codec cannot satisfy the admitted profile.

#### Scenario: Compressed expansion cannot bypass terminal bounds

r[terminal_image_content.decoder_limits.scenario]
- GIVEN a small encoded input declares or expands to excessive dimensions or decoded bytes while requested terminal bounds are small
- WHEN Sixel preparation is requested
- THEN the source MUST be rejected under source/decoded limits before unrestricted decode or RGBA allocation and MUST NOT rely on later resize as the only bound.

### Requirement: Bounded protocol preparation

r[terminal_image_content.preparation] Kitty, iTerm2, and Sixel preparation MUST account for protocol framing, base64 expansion, chunk count, pixel/palette work, and emitted bytes before external writing and MUST produce only a finite admitted prepared value or bounded staging plan without terminal, process, renderer, or decoder handles.

#### Scenario: Output expansion fails atomically

r[terminal_image_content.preparation.scenario]
- GIVEN source content fits its encoded/decode budget but its base64, framing, chunk, palette, or Sixel output would exceed the prepared-output profile
- WHEN preparation runs
- THEN preparation MUST fail with no externally visible bytes and MUST NOT silently truncate, stream an incomplete escape sequence, or switch protocols without explicit fallback policy.

### Requirement: Writer-owned terminal effect shell

r[terminal_image_content.writer] External terminal output MUST occur only after checked preparation through an explicit writer-owned effect shell with typed completion/failure, while environment detection and controlling-terminal acquisition remain optional convenience-edge behavior.

#### Scenario: Writer failure is distinct from decode failure

r[terminal_image_content.writer.scenario]
- GIVEN an admitted prepared image is written through a complete, short, interrupted, failing, or unavailable writer
- WHEN the writer shell executes
- THEN it MUST report the exact normalized writer outcome, MUST NOT rerun decode or authorization, and MUST distinguish potentially partial effect completion from pre-write rejection.

### Requirement: Terminal image compatibility boundary

r[terminal_image_content.compatibility] Existing valid bounded protocol and row-estimation behavior SHOULD remain compatible through conservative finite defaults, and any legacy `Option` convenience API MUST delegate to the checked path without providing an unbounded or partially writing bypass.

#### Scenario: Compatibility wrapper cannot weaken admission

r[terminal_image_content.compatibility.scenario]
- GIVEN a request would be rejected by the authoritative default checked profile
- WHEN the legacy convenience wrapper receives it
- THEN the wrapper MUST produce no terminal output and no content-derived fallback, MUST return its documented unavailable result, and MUST NOT decode or encode through a legacy unbounded path.

### Requirement: Downstream content authority remains application-owned

r[terminal_image_content.downstream_boundary] `rat-image` MUST NOT own file/network ingress, trust, capture/privacy policy, process isolation, worker admission, persistence, retries, scheduling, or canonical Tile daemon/resource/view authority; downstream applications MAY impose stronger policy or bypass/replace the library path.

#### Scenario: Rats limits do not replace Tile worker policy

r[terminal_image_content.downstream_boundary.scenario]
- GIVEN Tile or another application requires a role-isolated decoder, capture grant, or daemon-owned view lifecycle
- WHEN it considers the checked Rats image boundary
- THEN library limits MAY be used inside an admitted leaf, but success MUST NOT grant capture/view authority or satisfy process isolation, and Rats MUST NOT spawn or persist the application-owned worker or object.

### Requirement: Terminal image boundary verification

r[terminal_image_content.verification] Closeout MUST publish source/dependency, allocation inventory, limit table, malformed/oversized corpus, preparation/writer, compatibility, downstream-boundary, focused package, lint, metadata, and Cairn evidence with exact support and non-claim status.

#### Scenario: Passing corpus remains bounded evidence

r[terminal_image_content.verification.scenario]
- GIVEN checked limit, malformed-input, preparation, and writer tests pass
- WHEN closeout is reviewed
- THEN evidence MAY claim the tested finite library contract but MUST NOT claim arbitrary image safety, decoder correctness, process containment, terminal-emulator safety, visual correctness, or downstream product support.
