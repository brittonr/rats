## Why

Rats has a bounded renderer-neutral semantic tree and `met-widgets::project_dom_semantics`, but current evidence stops at pure DOM role/attribute records. `docs/accessibility-semantics.md` correctly marks browser accessibility-tree and screen-reader behavior untested. Generated attributes and semantic hashes do not prove that an actual browser exposes the expected accessible names, roles, states, relations, collection metadata, values, focus, or live-region behavior after Dioxus mounts the component.

Arcan's accessibility work reinforces that alternate semantic presentation must be tested as an end-to-end frontend concern while action authority remains separate. Rats should add a bounded browser accessibility-runtime evidence rail for Meteorite before considering native AccessKit or stronger accessibility claims. The rail must report exactly what the browser exposes and must not claim screen-reader usability, certification, assistive action delivery, or cross-platform parity from one headless browser.

## What Changes

- Pin and audit the browser automation/CDP accessibility-tree surface, browser revision/package, Dioxus/browser target, licenses, host requirements, and evidence limitations.
- Inventory every shared semantic fixture field against Meteorite DOM mapping and actual browser accessibility-tree observability, classifying direct, transformed, omitted, unsupported, or not reliably observable behavior.
- Add a browser-only mounted fixture page that constructs accepted shared semantic snapshots through production Meteorite projection/component paths rather than hand-authoring a second ARIA tree.
- Add a bounded headless-browser harness that captures normalized accessibility-tree records and selected DOM/runtime facts with stable fixture, semantic generation, renderer target, browser identity, adapter identity, and evidence classification.
- Validate roles, accessible names/descriptions, disabled/selected/checked/expanded/current/required/invalid states, values, collection metadata, relationships where exposed, hidden behavior, focus joins, and live-region structure according to an explicit capability matrix.
- Add negative fixtures proving malformed/rejected semantic snapshots produce no partial mounted semantic output and stale/disabled semantic actions do not become authorized browser effects.
- Normalize browser-generated volatile node IDs/order through stable semantic correlation and allowlisted fields; keep raw browser objects, process IDs, paths, timestamps, screenshots, page content beyond fixtures, and unrestricted protocol output out of checked receipts.
- Publish deterministic semantic-to-browser receipts separately from DOM-unit tests, visual snapshots, browser smoke, screen-reader/manual testing, and native accessibility evidence.
- Keep semantic action invocation, physical focus, browser event synthesis, and application effects behind existing semantic/contextual/application gates; add only observation/runtime checks justified by the mounted fixture.

## Out of Scope

- Claiming WCAG conformance, accessibility certification, screen-reader usability, speech/braille behavior, native platform accessibility, AccessKit support, or parity across Chromium, Firefox, WebKit, operating systems, and assistive technologies.
- Installing or automating a real screen reader, accessibility service, native bridge, browser extension, OCR, image description, cloud model, or capture pipeline.
- Moving browser/CDP/Dioxus/DOM/platform types, geometry, node IDs, focus handles, event objects, executors, or automation clients into Ratcore.
- Treating browser accessibility-tree observation as permission to invoke actions, synthesize input, move application focus, inspect sensitive text, or bypass contextual authorization.
- Replacing existing semantic fixtures, DOM projection tests, visual snapshots, Ratzilla smoke, or renderer-target policy with one browser receipt.
- Promoting Iced/native accessibility or changing maintained renderer scopes.

## Impact

- **Files**: a Meteorite mounted accessibility fixture/harness, browser runner integration, normalized receipt types or tooling outside Ratcore, generated browser accessibility receipts, capability matrix, boundary checks, and updated `docs/accessibility-semantics.md`/renderer evidence.
- **Dependencies**: browser automation dependencies remain in test/tooling or existing browser harness boundaries. Ratcore, ordinary `met-widgets`, Subwayrat, and default runtime packages gain no CDP, browser process, AccessKit, screen-reader, or native accessibility dependency.
- **Compatibility**: shared semantic snapshots, hashes, DOM projection records, and component APIs remain authoritative. Browser normalization adapts observed output and cannot change semantic state to make a receipt pass.
- **Privacy**: only repository-owned finite fixture text and allowlisted normalized accessibility fields enter artifacts. Receipts contain no ambient page data, user content, credentials, paths, browser handles, raw timestamps, or screenshots.
- **Testing**: source/tool audit, mounted positive/negative semantic fixtures, field capability matrix, stable correlation/normalization, rejected/stale/action separation, browser lifecycle/failure, artifact freshness, dependency boundaries, focused wasm/browser/package checks, and Cairn gates.
