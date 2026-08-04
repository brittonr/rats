# Browser application effects pilot

## Boundary

The pilot is an application-owned `met-showcase` edge, not a reusable host service. `rat-selection` emits a bounded `ClipboardRequest`; `met-showcase::browser_effects` attaches the current operation/model/resource generation, mechanism-specific capability, privacy class, focus/secure-context/user-activation facts, and authorization immediately before execution. Typed outcomes return later to application signals. Ratcore and ordinary reusable components receive no `Window`, `Clipboard`, `File`, `Blob`, object URL, promise, callback, process, or automation handle.

File selection creates a feature-specific bounded snapshot containing only generation, byte count, media class, and content hash after one admitted `.rats` UTF-8 selection. It does not resolve a display filename to a downstream identity. Export accepts already prepared finite bytes and safe metadata, triggers one browser download initiation, and revokes the temporary object URL. The downstream/application owner remains final validator for any later command.

## Maintained evidence

```bash
./tools/check-workspace.sh browser-application-effects
```

The profile runs pure current/stale/capability/authorization/privacy/activation/bounds/format tests, all native `met-showcase` regressions, strict touched-source Clippy, exact WASM checking, and `dx build --platform web`. A standalone locked CDP harness then uses exact Chromium trusted pointer input and `Browser.setPermission` for the fixed clipboard-write origin, selects a tiny repository-owned file through `DOM.setFileInputFiles`, and observes typed production markers rather than event delivery:

- clipboard write returns `completed` from `navigator.clipboard.writeText`;
- one four-byte `.rats` selection returns a bounded feature snapshot;
- export returns `initiated` and object-URL cleanup is `pass`;
- an invalid binary selection is rejected with clipboard/export state and accepted byte count unchanged; and
- runtime exceptions and JavaScript/console errors fail closed.

Success and invalid scenarios run twice with fresh browser profiles and loopback origins; normalized results must be byte-identical. Missing browser/bundle, stale result, malformed capability data, privacy overflow, and cleanup are non-passing. Exact browser/CDP identity is retained in the checked receipt.

[`generated/browser-application-effects/capabilities.tsv`](generated/browser-application-effects/capabilities.tsv) distinguishes direct, simulated, unsupported, and untested mechanisms. [`generated/browser-application-effects/receipt.json`](generated/browser-application-effects/receipt.json) contains bounded identities, counts, hashes, outcome classes, and non-claims only. Raw selected/export/clipboard bytes, arbitrary names/paths, profiles, object URLs, permission payloads, exception text, DOM, browser logs, credentials, and ambient page data remain outside checked artifacts.

## Limits

Direct evidence is limited to clipboard **write**, one file-select/read class, export initiation, exact Chromium, the production showcase pilot, and the recorded bounds. File-picker cancellation remains simulated; download completion is untested; clipboard read, directories, persistent handles, network transfer, native/terminal effects, other engines/platforms, security certification, downstream authorization/recovery, and release support remain unsupported or unclaimed. A successful effect grants no external identity, revision, lifecycle, authorization, or persistence authority.
