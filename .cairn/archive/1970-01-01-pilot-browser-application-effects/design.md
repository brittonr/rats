## Context

`rat-selection` produces finite `ClipboardRequest` values, and reusable completion/diff/image/history paths consume supplied facts rather than opening resources. The browser adapter should preserve that one-way shape: application state requests an operation, the shell attaches current authority, the Web API runs once, and a typed outcome returns as a later message.

## Decisions

### 1. Use feature-specific authorized envelopes

Clipboard, file import, and export each receive their own request type or app-owned envelope. Common plain fields may include application operation ID, observed model generation, current target/resource reference where relevant, capability fact, explicit authorization decision, privacy class, byte/item limits, and user-activation observation. There is no universal callback bag or host service.

The final adapter revalidates generation/capability/authorization immediately before effect execution. A stale, denied, unsupported, malformed, or oversized request invokes no Web API and no fallback.

### 2. Keep Web APIs at the browser shell edge

Clipboard write uses the selected browser API only in a secure, focused, user-activated context when required. The pilot does not add clipboard read. File import uses a caller-created `<input type=file>` or equivalent finite user selection; it copies only admitted metadata and bounded bytes, then drops DOM/File handles. Export receives already prepared bounded bytes and a safe supplied filename/media type, creates a temporary Blob/object URL or equivalent, triggers only an authorized user download, then revokes resources.

Raw DOM events, `File`, `Blob`, clipboard promises, object URLs, and JS closures do not enter Ratcore or reusable state.

### 3. Preserve feature and downstream identity

Selected browser files are new caller-supplied content facts, not automatic resolution of display labels to downstream resources. An application adapter may construct a `DiffContentSnapshot`, image request, history import candidate, or another feature-specific DTO only after format/size/encoding/current-generation checks. The current downstream owner remains final validator for any command/effect using that content.

### 4. Evidence contains no user content

Runtime artifacts retain operation/scenario IDs, byte counts, bounded media/extension classes, outcome codes, capability/authorization facts, browser/adapter/source identity, and hashes where needed. They exclude clipboard/file bytes, arbitrary names, paths, object URLs, browser handles, permission payloads, exception text, and credentials.

## Validation Strategy

- Pure tests for current/stale generation, capability, authorization, user activation, secure context, bounds, format/media policy, and no-effect rejection.
- Browser harness performs one explicit clipboard write and validates through a test-owned finite observation path without publishing content; cancellation/denial/unsupported remain distinct.
- Import a tiny repository-owned fixture and verify bounded snapshot facts; reject multiple/oversized/malformed/unrepresentable selections.
- Export a tiny repository-owned payload and observe download initiation/completion where the browser harness supports it; ensure object URL/listener/input cleanup.
- Prove denied/unsupported operations do not use exec commands, OSC 52, stdout, hidden network requests, localStorage, or alternate APIs.
- Validate host-effect inventory/source scans, privacy bounds, package profiles, exact browser receipts, and existing reusable authority tests.
