## Why

`met-hooks::use_local_storage_checked` now performs real target-gated `window.localStorage` reads and writes and returns explicit availability/failure status. Native tests cover codec/status classification and the exact package compiles for `wasm32-unknown-unknown`, but there is no mounted browser receipt proving initialization, changed-value writes, reload, malformed-value preservation, or actual Web Storage failure behavior.

The existing application-persistence documentation deliberately labels this compile-plus-simulated evidence. A small mounted fixture can close the direct cases without pulling Amethystate into the browser, making storage authoritative domain state, or claiming durable database semantics.

## What Changes

- Add a focused Dioxus browser fixture that mounts the production checked local-storage hook and exposes only bounded test status/value/generation facts.
- Drive clean/missing initial state, preseeded valid JSON, changed-value write, reload, malformed JSON, storage clearing, and supported denial/security/quota failure cases through a real browser origin.
- Verify malformed or denied reads do not overwrite source bytes merely by mounting and explicit user/application change is required before a new write.
- Add exact browser/backend/target receipts, repeated-run isolation, finite artifact/privacy bounds, and stale/missing infrastructure negatives.
- Keep direct runtime, simulated failure, and unsupported cases separate in a browser-storage capability matrix.

## Out of Scope

- Adopting Amethystate, IndexedDB, Service Workers, cloud sync, cross-device conflict handling, secret storage, or a universal persistence service.
- Persisting downstream canonical objects, revisions, policy, process state, focus/input/capture, authorization, or recovery data.
- Claiming storage retention across browser profile deletion, private mode, eviction, origin changes, every engine, or every quota policy.
- Adding browser storage handles, DOM objects, executors, or callbacks to Ratcore or ordinary component models.

## Impact

- **Files**: a focused Meteorite storage runtime fixture, browser harness scenarios, target-gated test package dependencies, application-persistence artifacts/docs, workspace validation profile, and exact receipts.
- **Behavior**: production hook semantics remain; runtime status evidence becomes stronger and any browser-observed discrepancy must change the capability row rather than be normalized away.
- **Testing**: fresh profile/origin isolation, preseed/read/write/reload/clear/malformed cases, direct supported failures, simulated-only labeling, stale marker/source and missing browser negatives, privacy bounds, and Cairn gates.
