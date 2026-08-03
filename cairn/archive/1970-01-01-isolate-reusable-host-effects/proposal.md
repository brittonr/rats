## Why

Reusable Rats crates currently mix in-memory component behavior with ambient host operations. `rat-selection::copy_to_clipboard` reads `WAYLAND_DISPLAY`, spawns `wl-copy`, and writes OSC 52 to process stdout. `rat-image` contains pure bounded preparation but also reads process environment and opens the Unix-only `/dev/tty`. `rat-widgets::path_complete` reads directories and hardcodes `/`; `rat-diff::DiffView::compute` reads files; command-history persistence is enabled by default and silently ignores filesystem failures; notification convenience paths read the ambient monotonic clock.

Most of these functions compile on more than one OS, but compilation does not make their semantics host-neutral, deterministic, browser-usable, or correctly owned. Adding Windows and macOS branches inside the same reusable functions would increase hidden policy and still leave downstream applications unable to authorize, virtualize, deny, or replace the effects.

## What Changes

- Introduce narrow data-only requests, snapshots, capabilities, diagnostics, and outcomes for clipboard, directory completion, content diffing, command-history persistence, terminal-image host access, and observed time.
- Make selection behavior emit a bounded clipboard intent; move Wayland process launch, OSC 52 output, native clipboard integration, and writer choice to an application-shell or explicitly named terminal adapter.
- Keep `rat-image` admission and protocol preparation reusable, while moving process-environment discovery and controlling-terminal acquisition out of its default reusable surface. Preserve explicit supplied-writer semantics in a named adapter edge.
- Replace widget-owned directory reads and raw separator parsing with caller-supplied completion context and directory-entry snapshots; application adapters retain opaque path identity and host-specific parsing.
- Make text-to-text diff construction authoritative and move file reads to the caller edge.
- Keep command history in-memory by default, separate pure encoding/decoding from storage, and return typed load/save outcomes from the owning application persistence adapter.
- Make explicit observed-time APIs canonical and keep timer scheduling/clock reads in shells.
- Remove effectful default features, silent I/O failure, ambient fallback selection, and unbounded compatibility bypasses while documenting migration paths.

## Out of Scope

- Selecting a universal clipboard, filesystem, persistence, or clock crate for every renderer.
- Adding a universal `Platform` trait, service locator, global runtime, callback registry, or executor to Ratcore.
- Persisting command history as part of the existing application-persistence pilot; retention/privacy/export/delete policy remains deferred until a named application adopts it.
- Changing downstream canonical path/resource identities, authorizing file access, discovering daemon objects, or shadow-persisting external state.
- Claiming that OSC 52, `wl-copy`, `/dev/tty`, browser storage, or any native clipboard mechanism works on an untested host.
- Removing bounded terminal-image preparation or weakening its existing content limits and no-partial-write contract.

## Impact

- **Files**: `rat-selection`, `rat-image`, `rat-widgets` path completion/history/notification modules, `rat-diff`, consuming showcase/application-shell adapters, Cargo features, focused boundary scripts, and `docs/host-portability.md` evidence.
- **Dependencies**: reusable defaults lose ambient host/backend dependencies; any native clipboard/process/storage dependency must be target-scoped and owned by a named adapter or shell.
- **Compatibility**: effectful convenience APIs receive a documented adapter or feature migration and cannot remain an unbounded default path. Pure selection, image preparation, path filtering, history navigation, diff rendering, and notification behavior remain source-of-truth behavior.
- **Authority**: shells decide whether and how to execute requests and return typed outcomes; downstream applications attach current identity, policy, capability, and authorization.
- **Testing**: pure snapshot/intents, unsupported/denied/failure outcomes, no-effect-on-rejection, path separator/non-Unicode boundaries, default-feature dependency checks, WASM compilation, native shell adapter checks, and Cairn gates.
