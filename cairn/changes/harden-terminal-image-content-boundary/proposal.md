## Why

`rat-image` accepts caller-provided encoded PNG/JPEG/GIF/WebP bytes and can base64-encode them for Kitty/iTerm2 or decode them through `image::load_from_memory` before resizing and generating a Sixel payload. Terminal cell bounds limit intended presentation size, but they are not a complete encoded-byte, decoded-dimension, pixel-work, allocation, or output-byte budget. The public convenience path also combines format processing with direct controlling-terminal output and collapses failure to `Option`.

Arcan's role-worker design reinforces the useful rule to bound risky content before allocation and keep effects outside parsing. Rats should apply that rule to its own terminal image leaf without adding a process supervisor or claiming that safe Rust and limits prove adversarial-file security. Tile already owns any application-level role-isolated worker, policy, capture, and process boundary; Rats must provide a bounded library seam that a downstream frontend may use or bypass without creating competing authority.

## What Changes

- Audit the pinned `image` dependency, enabled codecs, decode-limit facilities, protocol encoders, terminal writer path, license, MSRV, and malformed-input behavior.
- Inventory every encoded input, metadata probe, decode/resize, RGBA, palette/lookup, Sixel payload, base64, chunk, fallback, row-estimation, and terminal-write allocation or work coordinate.
- Add checked terminal-image content limits for encoded bytes, terminal dimensions/area, source dimensions/area, decoded pixels/bytes, prepared output bytes/chunks, palette work, and protocol-specific expansion.
- Add a typed checked request and stable diagnostic/outcome vocabulary. Invalid, oversized, unsupported, decode-failed, output-over-budget, writer-failed, and unavailable-protocol cases produce no partial terminal sequence.
- Inspect format and dimensions under decoder limits before full decode where the selected codec permits it; apply limits during decode and reject dimensions or expansion that cannot fit the admitted budget.
- Bound Kitty/iTerm2 base64 and Sixel payload growth before allocating or writing, using checked arithmetic and bounded streaming/chunking where practical.
- Separate bounded preparation from the imperative writer shell. Direct `/dev/tty` output remains an optional convenience edge, while tests and applications can supply an explicit writer and observe typed completion without ambient terminal setup.
- Keep the existing convenience API only as a documented compatibility wrapper over conservative finite defaults; the checked API is authoritative evidence and the wrapper never sends output after a rejected request.
- Add deterministic malformed/oversized corpus, writer failure, zero/maximum dimension, expansion, and no-partial-write evidence plus dependency and downstream-boundary checks.

## Out of Scope

- A generic parser service, plugin system, codec registry, process broker, sandbox, seccomp profile, Hermit worker, or VM isolation framework.
- Moving Tile's decoder-worker admission, capture/privacy, daemon policy, process isolation, or content authority into Rats.
- Claiming arbitrary untrusted-image security, memory-exhaustion impossibility, native-code isolation, codec correctness, or terminal-emulator safety from Rust and resource limits alone.
- Adding new image formats, animation playback, color-management policy, GPU upload, remote transfer, caching, OCR, image description, or graphical-renderer APIs.
- Moving terminal handles, environment detection, writer objects, codec state, decoded pixels, or prepared protocol bytes into Ratcore.
- Treating a placeholder, compile check, or malformed corpus as visual correctness or live terminal protocol evidence.

## Impact

- **Files**: `subwayrat/crates/rat-image` request/limit/outcome types, protocol preparation and writer shells, decoder/encoder tests, dependency/source audit, boundary checks, and `docs/terminal-image-content-boundary.md`.
- **Dependencies**: retain the pinned `image` dependency and current codec feature set unless the audit requires an explicit separately justified change. Ratcore, Meteorite, and unrelated Subwayrat crates gain no codec, process, async, or sandbox dependency.
- **Compatibility**: valid bounded requests preserve current Kitty/iTerm2/Sixel/placeholder behavior and row semantics through the checked path. The legacy `Option` API becomes a finite-default compatibility wrapper and is not the preferred diagnostic contract.
- **Coordination**: applications remain responsible for trust, file/network ingress, capture policy, worker/process isolation, scheduling, and writer lifecycle. Tile may adapt the bounded output at its frontend edge but its role-worker and daemon contracts remain authoritative.
- **Testing**: checked arithmetic, all resource limits, metadata/decode mismatch, decompression expansion, malformed codecs, base64/Sixel output pressure, writer short/failure behavior, no partial write after rejection, compatibility fixtures, source/dependency audits, focused package checks, and Cairn gates.
