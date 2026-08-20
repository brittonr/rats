## Phase 1: Capability and authority contracts

- [x] [serial] r[browser_application_effects.capabilities] Define separate clipboard-write, file-select/read, and file-export capability facts, limits, user-activation requirements, and typed outcomes.
- [x] [parallel] r[browser_application_effects.capabilities.scenario] Test unsupported, denied, insecure, unfocused, missing activation, malformed, and over-limit requests execute no mechanism or fallback.
- [x] [serial] r[browser_application_effects.authority] Define application-owned envelopes attaching current operation/model/resource generation, capability, privacy class, and authorization immediately before execution.
- [x] [parallel] r[browser_application_effects.authority.scenario] Test stale generation, wrong identity domain, revoked capability/authorization, duplicate outcome, and downstream revalidation without shadow authority.

## Phase 2: Target-gated adapters

- [x] [serial] r[browser_application_effects.clipboard_write] Implement a browser clipboard-write pilot consuming bounded `ClipboardRequest` and returning typed later-message outcomes.
- [x] [parallel] r[browser_application_effects.clipboard_write.scenario] Exercise direct success plus cancellation/denial/unsupported/failure and prove no clipboard read, process, OSC 52, stdout, or fallback path runs.
- [x] [serial] r[browser_application_effects.file_import] Implement bounded explicit user file selection/read that drops browser handles and produces only feature-specific supplied facts.
- [x] [parallel] r[browser_application_effects.file_import.scenario] Test one admitted repository fixture plus cancel, multiple, oversized, malformed, decode failure, stale, and unauthorized selections.
- [x] [serial] r[browser_application_effects.file_export] Implement explicit authorized export/download from already prepared finite bytes with safe supplied metadata and deterministic cleanup.
- [x] [parallel] r[browser_application_effects.file_export.scenario] Test accepted download plus invalid filename/media, oversized bytes, revoked activation, browser failure, and object URL/listener cleanup.

## Phase 3: Mounted pilot and evidence

- [x] [serial] r[browser_application_effects.mounted_pilot] Wire one bounded production-linked Meteorite showcase surface for clipboard and one file import/export flow through typed application messages.
- [x] [parallel] r[browser_application_effects.privacy] Prove receipts/artifacts exclude clipboard/file content, arbitrary names/paths, handles, URLs, exceptions, credentials, and ambient page data.
- [x] [serial] r[browser_application_effects.verification] Update host-effect inventory/docs and run pure/native/WASM/mounted browser success/failure, no-fallback, cleanup, authority, privacy, profile freshness, and Cairn gates plus strict validation.
