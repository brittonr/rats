## Context

`rat-image` currently has two broad paths:

1. Kitty/iTerm2 base64-encode caller bytes and write protocol sequences;
2. Sixel decodes all input with the `image` crate, resizes to terminal-derived pixel bounds, computes a palette/lookup, constructs a textual payload, and writes it.

`TerminalImageBounds` describes requested presentation dimensions but does not by itself prove that encoded input, source metadata, decode expansion, intermediate images, palette work, or protocol output fit a reviewed budget. `render_image_to_terminal` also discovers and writes `/dev/tty` and reduces all failures to `None`, which is convenient but unsuitable as the authoritative bounded-content contract.

## Decisions

### 1. Harden one concrete leaf instead of inventing a worker framework

**Choice:** This change owns only `rat-image` content admission, preparation, and writer behavior. It adds no generic role protocol, process manager, sandbox, async runtime, or Ratcore parser abstraction.

**Rationale:** The current concrete decoder is enough to justify bounds. Application-level isolation depends on threat, deployment, and policy that a widget library does not own; Tile already has a separate role-worker plan.

### 2. Use one checked limit profile with protocol-specific validation

**Choice:** Introduce a private-field checked limit profile covering at least:

- maximum encoded input bytes;
- maximum terminal columns, rows, and cell area;
- maximum source width, height, and pixel area;
- maximum decoded RGBA bytes/pixels;
- maximum prepared protocol bytes and chunks;
- maximum palette colors and bounded palette/nearest-color work;
- format/protocol admission.

Construction rejects zero where unsupported, arithmetic overflow, internally inconsistent limits, and values above hard library maxima. Protocol planners derive expansion estimates with checked arithmetic and reject before large allocation or terminal output.

**Rationale:** Separate unrelated primitive arguments allow one limit to be bypassed by another. A profile makes the complete resource decision reviewable while retaining protocol-specific behavior.

### 3. Admit encoded content before decode or encoding

**Choice:** A checked request validates byte count, protocol, terminal bounds, and profile first. For decoded formats, inspect dimensions and format under `image` decoder limits before full decode where supported, then enforce limits throughout decode and conversion. A metadata/decode mismatch, unsupported animation/multipage shape, or limit error rejects the request.

Dimension inspection is not advertised as complete validation; decode remains fallible and bounded by the same profile.

**Rationale:** Resizing after an unrestricted decode is too late to bound source expansion.

### 4. Bound prepared output before writing

**Choice:** Kitty/iTerm2 planning accounts for base64 expansion, protocol framing, and chunk count before allocation. Sixel planning bounds pixel dimensions, palette size, scan work, and emitted bytes. Implementations may stream to a bounded staging writer or build a finite prepared value, but no path may create or write an output beyond the admitted maximum.

If streaming preparation can fail after producing bytes, it writes only to bounded staging, not the terminal. The terminal writer receives a complete admitted plan or a stream whose remaining byte count and failure semantics guarantee no validation/decode error after the first external byte.

**Rationale:** Validation failure after a partial escape sequence can corrupt terminal presentation and makes retry ambiguous.

### 5. Separate preparation from the effect shell

**Choice:** Expose a checked preparation API returning typed metadata and a bounded opaque/prepared protocol value or writer plan. Expose a separate writer function that accepts an explicit `std::io::Write`-compatible edge and reports typed completion/failure. Environment detection and `/dev/tty` acquisition remain convenience-shell operations.

The prepared value exposes no decoder object, terminal handle, process state, or unrestricted mutable callback. Its debug output omits content and protocol bytes.

**Rationale:** Tests and applications need deterministic failure evidence without opening a terminal, and downstream applications may own a stronger writer/capture policy.

### 6. Use content-free stable diagnostics

**Choice:** Checked outcomes distinguish invalid limits/request, empty/oversized input, unsupported protocol/format, source dimensions over budget, decode failure, decoded/output budget exhaustion, preparation failure, writer failure, and unavailable terminal. Diagnostics may include bounded sizes, protocol, and limit class but never source bytes, paths, environment values, terminal device details, or library debug dumps.

**Rationale:** Failure classes are useful to callers; raw content and host details are not required and can leak sensitive data.

### 7. Preserve compatibility through conservative finite defaults

**Choice:** Existing valid fixtures remain accepted under a documented default profile. The existing `render_image_to_terminal` shape may remain as a compatibility wrapper that detects/acquires the writer, calls the checked path, and maps any failure to `None`. It is marked as lossy convenience behavior; new integration and conformance use typed APIs.

No rejected request writes a prefix, placeholder based on untrusted text, or partial protocol sequence. A caller may explicitly request a content-free textual placeholder through a separate admitted fallback policy.

**Rationale:** Immediate API removal is unnecessary, but the old return type cannot carry the new contract.

### 8. Keep Tile and other application authority outside the crate

**Choice:** The library accepts bytes and limits supplied by the caller and returns preparation/outcome data. It does not read files or networks, choose trust, authorize capture, spawn workers, persist content, schedule retries, or decide whether process isolation is required. A Tile frontend using this crate must still obey Tile worker, capture, view, and daemon policy.

**Rationale:** Library bounds complement but do not replace application isolation or authorization.

## Validation strategy

- Freeze current small valid Kitty, iTerm2, Sixel, placeholder, and row-estimation compatibility fixtures.
- Test every limit at below/equal/above boundaries plus checked multiplication/addition and base64/chunk expansion.
- Use malformed, truncated, dimension-heavy, metadata/decode-mismatch, multi-frame where relevant, and high-compressibility inputs without checking large adversarial artifacts into the repository.
- Prove rejection occurs before an external writer receives bytes; use recording, short-write, interrupted, and failing writers.
- Test decoder failure and output pressure without embedding input bytes or raw dependency errors in diagnostics.
- Audit dependency features and source for direct environment, terminal, filesystem, process, network, clock, async, and unbounded allocation paths.
- Run focused formatting, tests, Clippy/Octet as configured, metadata, dependency, and Cairn checks.

## Risks / Trade-offs

- Decoder APIs may not expose every desired preflight limit uniformly. Unsupported enforceable profiles must fail or disable the affected protocol rather than silently decode first.
- Conservative defaults may reject images that previously worked. Document explicit checked override construction under hard maxima rather than restoring unbounded behavior.
- A complete staged Sixel payload can still be sizeable. Streaming to bounded staging or exact output accounting may add implementation complexity.
- Compatibility `Option` behavior remains diagnostically weak. Keep it thin and make typed APIs the only conformance path.
- Limits reduce resource risk but do not establish decoder or terminal-emulator security. Keep claims narrow and allow applications to isolate or disable codecs independently.
