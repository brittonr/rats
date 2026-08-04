## Context

The hook synchronously obtains `window.localStorage`, decodes the initial value, blocks the first effect write for missing/denied/malformed initial states, and writes after a changed signal is observed. These semantics need browser lifecycle evidence because native tests cannot prove Dioxus effect timing, Web Storage exceptions, origin behavior, or reload persistence.

## Decisions

### 1. Use a focused production-linked fixture

A small evidence-only Dioxus package mounts `use_local_storage_checked` directly. It accepts a fixed repository-owned key and bounded integer/string DTO, exposes current value/status and a finite update action, and contains no alternate storage implementation. The browser harness prepares storage through the same loopback origin before mount and observes only allowlisted fixture facts.

The full `met-showcase` may later display status, but the focused fixture keeps storage failure setup deterministic and does not make showcase state depend on previous runs.

### 2. Separate direct and simulated failure grades

Direct browser scenarios cover missing, valid preseed, changed write, reload, clear, malformed preservation, and any denial/quota behavior the selected browser can enforce without privileged ambient state. Security denial may use a sandboxed opaque-origin fixture if supported. Quota behavior must use a bounded reviewed mechanism; it may remain simulated/partial rather than allocate unbounded bytes.

The capability matrix records `direct`, `simulated`, `unsupported`, or `untested` per case. Simulated denial/quota unit tests cannot be relabeled direct.

### 3. Preserve source and application authority

Mounting malformed or unreadable storage keeps the in-memory default and status but does not overwrite stored bytes. Only an explicit accepted local change may request a write. The fixture does not persist canonical application/downstream state; it proves one frontend-local preference mechanism.

Storage status/outcomes enter component/application update as values. Web Storage handles and exceptions remain in the target adapter and diagnostics remain content-free.

### 4. Evidence is isolated and privacy-bounded

Every run uses a fresh browser profile and unique loopback origin/port policy or clears only the fixed fixture key. Artifacts retain schema, browser/adapter/source identity, scenario, bounded value class/status, and hash—not raw arbitrary storage, profiles, paths, exception text, credentials, or user content.

## Validation Strategy

- Unit-test fixture marker/status projection and no alternate codec/storage implementation.
- Build exact WASM fixture and run repeated fresh-browser scenarios.
- Observe valid preseed on initial mount, explicit update write, same-origin reload, clear/missing, and malformed byte preservation.
- Exercise real denial/security and bounded quota only where the browser harness can do so deterministically; otherwise keep current simulated evidence visibly partial.
- Reject stale fixture/source hash, wrong key/origin, missing browser, mount timeout, unexpected storage mutation, unexpected console/runtime output, and artifact overflow.
- Keep native hook tests, strict target check, persistence authority/security inventory, and browser profile separation passing.
