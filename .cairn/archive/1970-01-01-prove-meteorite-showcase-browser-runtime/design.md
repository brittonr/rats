## Context

`met-showcase` already enables Dioxus web features and has a checked `Dioxus.toml`. The existing browser accessibility harness proves one production semantic projection in pinned Chromium but intentionally does not prove the full showcase. The browser catalog records `met-showcase` as partial for exactly this reason.

## Decisions

### 1. Add a separate application runtime profile

Create `meteorite-showcase-web` rather than widening a component-library compile receipt or relabeling the focused accessibility fixture. Its compile grade names `met-showcase` and its runtime grade names the bundle, exact browser, runner host, interaction set, source hash, command identity, and freshness.

The profile may share bounded static serving and browser lifecycle utilities with an existing harness only if evidence classes and expected fields remain separate. Accessibility normalization, AX capture, and showcase interaction cannot substitute for one another.

### 2. Use production component paths with narrow evidence markers

The mounted page remains the real `met-showcase` application. Stable `data-*` readiness, fixture, action, and status markers may expose finite repository-owned facts needed by the harness. They cannot authorize actions, bypass disabled state, inject accepted model values, or create a second component implementation.

Representative scenarios are selected for behavior breadth rather than counting every rendered label: initial render; theme state transition; one overlay lifecycle; one keyboard-controlled component; one pointer-controlled component; and one rejected disabled/invalid action preserving prior state.

### 3. Browser lifecycle fails closed

The harness builds in an isolated target directory, serves only the generated bundle over loopback, uses a fresh temporary browser profile, waits under fixed deadlines, captures bounded DOM/status facts, rejects unexpected console and runtime errors, and terminates/reaps child processes. Missing `dx`, missing browser, build failure, missing assets, mount timeout, stale marker, interaction timeout, browser exit, and cleanup failure are distinct non-passing outcomes.

### 4. Portal and matrix claims follow evidence

The Meteorite browser portal row becomes complete only when typecheck/build, bundle validation, mounted render, required interactions, and evidence links are all current. A passing exact Chromium receipt does not claim Firefox/WebKit, screen readers, pixels, mobile, native Dioxus, or downstream product support.

## Validation Strategy

- Unit-test readiness/status marker generation and ensure rejected state cannot be labeled accepted.
- Self-test bundle path/MIME validation, HTML injection or CDP command construction if used, bounded output parsing, console filtering, timeout, and cleanup.
- Build `met-showcase` with `dx build --platform web` from the checked source.
- Run two fresh browser mounts and compare normalized scenario facts.
- Run render, keyboard, pointer, overlay, and rejected-action scenarios.
- Seed missing build tool, missing browser, stale source/marker, absent asset, console error, runtime error, and timeout failures and prove no passing receipt is published.
- Validate package/profile freshness, portal status, existing accessibility evidence separation, metadata, hygiene, and Cairn gates.
