## Why

Reusable Rats contracts can already emit bounded clipboard requests and consume caller-supplied completion, diff, history, and image facts, but there is no maintained browser application executor for clipboard or user-selected file import/export. Browser compilation therefore does not let an application truthfully claim these mechanisms.

A browser pilot should attach current application identity, generation, capability, privacy policy, and authorization at the final edge; use a concrete Web API only after user activation/policy checks; and return typed outcomes through application messages. It must not introduce a universal `Platform` service or make widgets acquire browser resources themselves.

## What Changes

- Add a private or application-owned browser clipboard adapter that consumes an authorized `ClipboardRequest`, checks secure context/focus/user activation/capability, invokes `navigator.clipboard` where supported, and returns typed outcomes.
- Add bounded browser file-selection/import and explicit export/download adapters that convert selected bytes/metadata into feature-specific supplied snapshots or prepared export values.
- Define separate capability facts and outcomes for clipboard write, file select/read, and file export/download; unsupported or denied mechanisms execute no fallback.
- Wire one bounded `met-showcase` pilot for clipboard and one import/export flow without persisting content or granting downstream authority.
- Add mounted exact-browser success, cancellation, denial, stale generation, oversized content, malformed input, write/read failure, missing user activation, and cleanup evidence.

## Out of Scope

- A universal host trait, ambient browser API discovery in reusable components, automatic permission prompts, clipboard read, directory traversal, drag-and-drop directories, network upload/download, background sync, or persistent file handles.
- Storing arbitrary selected file content, credentials, raw terminal/process output, browser handles, callbacks, or user paths in checked artifacts.
- Treating a display filename or equal request ID as canonical resource identity, bypassing current application/downstream authorization, or silently falling back to another mechanism.
- Claiming all browser engines, native clipboard/filesystem support, security certification, or downstream product integration.

## Impact

- **Files**: a target-gated Meteorite/app-shell browser effects module or private package, typed authorized envelopes/outcomes, a bounded showcase fixture, Web API dependencies, browser harness scenarios, host-effect inventory rows, docs, and receipts.
- **Authority**: reusable contracts remain unchanged where sufficient; application adapters attach current identity/revision/capability/privacy/authorization immediately before the effect and validate outcomes afterward.
- **Testing**: pure authorization/staleness/limit tests, direct mounted user-activation flows, cancellation/denial/failure negatives, no-fallback checks, privacy/artifact bounds, and Cairn gates.
