## Phase 1: Source, compatibility, and allocation inventory

- [ ] [serial] r[terminal_image_content.source_audit] Pin and audit the `image` crate/version/features, base64 dependency, enabled formats, decode-limit APIs, protocol specifications used by current code, licenses, MSRV, and relevant failure/allocation behavior.
- [ ] [parallel] r[terminal_image_content.source_audit.scenario] Record conceptual adaptation versus copied material, preserve required notices for any approved copy, and reject unsupported claims that safe Rust or process-local limits prove adversarial-image security.
- [ ] [serial] r[terminal_image_content.inventory] Inventory encoded input, metadata, decode, resize, RGBA, palette/lookup, Sixel/base64 payload, chunk, fallback, row, environment, writer, and terminal allocation/work/effect coordinates with current bounds and owners.
- [ ] [parallel] r[terminal_image_content.inventory.scenario] Identify unbounded or post-allocation checks, direct effect coupling, raw diagnostic leakage, unsupported codec behavior, and every path that could write after partial validation.
- [ ] [serial] r[terminal_image_content.compatibility] Freeze representative bounded Kitty, iTerm2, Sixel, placeholder, row-estimation, protocol-detection, and failure compatibility fixtures before restructuring.

## Phase 2: Checked admission and decode bounds

- [ ] [serial] r[terminal_image_content.limits] Add private-field checked encoded-byte, terminal dimension/area, source dimension/area, decoded pixel/byte, prepared output/chunk, palette/work, and protocol/format limits with documented finite defaults and hard maxima.
- [ ] [parallel] r[terminal_image_content.limits.scenario] Test zero, equal-bound, over-bound, inconsistent, overflow, excessive expansion, unsupported format/protocol, and hard-maximum construction without allocation or terminal output.
- [ ] [serial] r[terminal_image_content.checked_request] Add a checked request/ingestion boundary and typed content-free diagnostics/outcomes for invalid, oversized, unsupported, decode, preparation, output-pressure, writer, and terminal availability failures.
- [ ] [parallel] r[terminal_image_content.checked_request.scenario] Prove rejected requests expose stable classes and bounded sizes only, preserve caller data, and never include bytes, paths, environment values, device details, or raw dependency debug text.
- [ ] [serial] r[terminal_image_content.decoder_limits] Inspect selected image format/dimensions under enforceable decoder limits before full decode, apply source/decoded budgets throughout decode/resize/conversion, and fail closed where a codec cannot satisfy the profile.
- [ ] [parallel] r[terminal_image_content.decoder_limits.scenario] Test malformed/truncated data, oversized dimensions/area, compressed expansion, metadata/decode mismatch, unsupported animation/multipage cases where relevant, and exact-bound valid decode.

## Phase 3: Bounded preparation and effect shell

- [ ] [serial] r[terminal_image_content.preparation] Split checked bounded protocol preparation from external writing and expose finite prepared metadata/value or a bounded staging plan without decoder, renderer, process, or terminal handles.
- [ ] [parallel] r[terminal_image_content.preparation.scenario] Test exact Kitty/iTerm2 base64/framing/chunk accounting, Sixel palette/scan/payload pressure, deterministic preparation, and rejection before an external writer receives any byte.
- [ ] [serial] r[terminal_image_content.writer] Add an explicit writer-owned effect shell with typed complete/failure outcomes; retain environment detection and controlling-terminal acquisition only in a thin convenience wrapper.
- [ ] [parallel] r[terminal_image_content.writer.scenario] Exercise complete, short, interrupted, failed, unavailable-terminal, and retry-forbidden partial-write cases and prove decode/validation errors cannot occur after the first external byte.
- [ ] [serial] r[terminal_image_content.compatibility] Route the legacy `render_image_to_terminal` convenience API through conservative finite defaults, preserve accepted fixtures, document lossy `Option` diagnostics, and ensure rejection writes no fallback unless explicitly admitted.

## Phase 4: Downstream boundary and verification

- [ ] [parallel] r[terminal_image_content.downstream_boundary] Prove `rat-image` owns no file/network ingress, trust decision, capture policy, process worker, sandbox, persistence, scheduling, retry, Tile daemon/view authority, or Ratcore content state.
- [ ] [parallel] r[terminal_image_content.downstream_boundary.scenario] Show a downstream application can supply limits and an explicit writer or bypass the codec while its worker/capture/policy boundary remains authoritative; library success alone does not promote application support.
- [ ] [serial] r[terminal_image_content.verification] Publish `docs/terminal-image-content-boundary.md`, limits and compatibility tables, source/dependency audit, corpus strategy, exact focused formatting/test/lint/metadata/boundary results, and Cairn evidence.
- [ ] [parallel] r[terminal_image_content.verification.scenario] Verify no unbounded compatibility escape, partial-write-on-rejection, hidden format expansion, raw-content diagnostic, new process/async dependency, Tile authority leak, or security/visual overclaim remains at closeout.
