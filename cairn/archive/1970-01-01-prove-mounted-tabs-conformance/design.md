## Context

`ratcore::headless_components` owns accepted tab identities, controlled
selection, roving focus, transitions, named parts, semantics, diagnostics, and
fixtures. `MeteoriteTabsAdapter` and `SubwayTabsAdapter` translate renderer
input and expose the same projection, but the maintained evidence ends before a
mounted runtime. Meteorite's `SimpleTabs` and Subwayrat's `ProjectedTabBar` are
focused production consumers; neither current byte-identical adapter receipt
proves browser `activeElement`, browser accessibility focus, Crossterm delivery,
Ratatui focus presentation, redraw, or cleanup.

The reviewed Freya source is repository `marc2332/freya` revision
`e4d1b0df75db17206717fc697652c134fff59365` under MIT. The relevant pattern is
`crates/freya-testing/src/lib.rs`: one runner mounts the real component tree,
processes events and mutations, updates layout/accessibility, exposes bounded
queries, and can render. Rats has two intentionally different maintained
renderer stacks, so it cannot adopt that runner or its tree. It can adapt the
mount/deliver/settle/observe discipline in two renderer-local drivers over one
closed tabs scenario manifest.

## Decisions

### 1. Independently adapt the testing pattern; adopt no Freya code or crate

**Choice:** Record the exact Freya revision, file, license, concepts adapted,
and rejected coupling. Implement repository-native scenario and receipt logic;
copy no Freya source, tests, names, node model, or control flow.

Rejected coupling includes Freya's reactive core, Skia renderer, Torin layout,
Ragnarok events, AccessKit nodes, clipboard setup, arbitrary matcher closures and
downcasts, unbounded event channel, `Instant`/sleep polling, panic-oriented
snapshot APIs, and component-tree property exposure.

**Rationale:** Freya 0.4+ is a separate framework, not a Dioxus backend. Direct
adoption would create a third component/runtime authority and violate Ratcore
and reusable host-effect boundaries.

### 2. Keep the contract tabs-only and evidence-only

**Choice:** Define a closed versioned manifest for the existing tabs family. It
names fixture/scenario ID, orientation, activation policy, initial catalog and
accepted IDs, ordered logical objective, required target cells, and expected
shared transition/projection facts. It has no generic component value, callback,
selector language, arbitrary assertion, property bag, or driver trait.

The common schema may validate normalized receipts, but renderer launch,
physical event construction, querying, geometry, and lifecycle remain in the
two private drivers. It is not a public component inspection or automation API.

**Rationale:** A named tabs consumer and a concrete focus evidence gap justify a
bounded shared scenario. They do not satisfy the gates for universal component
inspection or code generation documented in `docs/component-inspection-evaluation.md`
and `docs/rats-component-ir.md`.

### 3. Exercise production ownership paths

**Choice:** Both fixtures construct the existing accepted tabs fixture, invoke
the production adapter, consume `TabsProjection`, and route
`SelectionProposed` through a focused caller that explicitly submits
`CommitSelection`. No harness may mutate `TabsState`, select a row, repair an
identity, or synthesize semantic output independently.

If runtime evidence exposes missing focus plumbing, the fix belongs in the
renderer adapter/component. Ratcore changes are limited to closed evidence data
or a demonstrated shared semantic defect and must preserve the controlled
selection contract.

**Rationale:** Testing a duplicate miniature component could pass while the
maintained component remained broken.

### 4. Use target-specific mounted drivers and truthful focus observations

**Choice:**

- The Meteorite driver builds and mounts a focused Dioxus web fixture, delivers
  browser key/pointer events through the selected browser automation boundary,
  and correlates `document.activeElement` and, where already supported, the
  pinned Chromium accessibility focus fact to stable fixture semantic IDs.
  Correlation attributes are fixture-only and grant no domain authority.
- The Subwayrat driver runs a focused terminal application in a real PTY on the
  exact admitted native target, sends bounded terminal input sequences, maps the
  resulting concrete Crossterm events through `SubwayTabsAdapter`, and proves an
  accepted post-event frame/focus marker. PTY lifecycle belongs to standalone
  evidence tooling. Raw escape/input/output bytes never enter checked receipts.

A browser event delivered by automation is mounted browser event evidence, not
hardware input. A PTY event path is direct native terminal runtime evidence for
its exact target, not evidence for another OS. A `TestBackend` may support unit
tests but cannot satisfy the PTY cell.

**Rationale:** Browser and terminal focus mechanisms are intentionally unequal;
the receipt must describe each actual mechanism rather than flattening both to
"physical focus."

### 5. Use a finite scenario set and stable identities

**Choice:** Version 1 requires at least:

1. horizontal manual Arrow navigation that skips disabled/hidden triggers and
   preserves selection until Enter;
2. horizontal automatic navigation with caller-observed proposal and explicit
   commit;
3. vertical Up/Down plus Home/End;
4. primary pointer activation proving focus change precedes selection proposal;
5. focus entry and loss without selection invention;
6. stale/unsupported input preserving accepted state;
7. remount or catalog replacement with deterministic identity repair; and
8. teardown proving no later input, listener, capture, task, or PTY resource can
   change the receipt.

Scenarios use `TabId`, `TabPanelId`, semantic/focus identities, adapter event
classes, and exact generations. Labels are finite repository fixture text and
never become selectors or authority.

**Rationale:** The set covers the existing behavioral claim and the missing
runtime seam without expanding to unrelated widgets.

### 6. Settle by accepted generations, not delays

**Choice:** Drivers wait for explicit mount/readiness, accepted generation,
rendered-frame, and cleanup markers under finite lifecycle timeouts. Normalized
receipts contain no timestamp or elapsed host duration. Animations are disabled,
reduced, or driven by explicit inputs for the focused fixture. Repeated runs
must produce byte-identical normalized receipts.

Timeouts classify infrastructure/lifecycle failure only. A sleep, stale file,
DOM text scrape, terminal transcript, or screenshot cannot be the success
oracle.

**Rationale:** This follows Rats deterministic-simulation and browser evidence
policy while acknowledging that external browser and PTY processes need bounded
failure deadlines.

### 7. Keep evidence roles and claims separate

**Choice:** The normalized receipt records schema, scenario version/ID, source
identity, target and adapter identity, event-delivery class, initial/final
accepted generation, focused and selected `TabId`, ordered transition classes,
semantic snapshot hash, renderer-local focus observation, diagnostics, cleanup
status, and canonical body hash. Target-specific metadata records the pinned
browser/protocol or exact Rust/runner target and PTY mechanism.

Evidence classifications are distinct:

- existing pure tabs semantic/adapter receipt;
- mounted Meteorite browser input and DOM-focus receipt;
- direct Subwayrat native PTY input/render-focus receipt;
- browser accessibility-tree runtime receipt;
- visual snapshot; and
- hardware/assistive-technology evidence.

No class promotes another. The default maintained renderer-family scope remains
Subwayrat and Meteorite; exact target receipts attach only to their existing
registered targets and do not imply all targets in a family.

**Rationale:** Equal focused IDs prove a join, not equivalent platform behavior.

### 8. Fail closed and preserve privacy

**Choice:** Unknown scenarios, source/hash drift, duplicate/missing events,
unexpected transition order, wrong focus/selection, ambiguous DOM correlation,
missing frame, unsupported target, browser/PTY failure, timeout, overflow,
cleanup failure, and stale receipts are non-passing. The direct runtime profile
must regenerate and compare artifacts; checked old bytes are not fallback
success.

Allow only finite repository IDs, closed status/diagnostic codes, bounded tool
identities, generations, and hashes. Exclude raw DOM, HTML, accessibility
objects, terminal bytes, arbitrary labels, screenshots, paths, environment,
credentials, process output, handles, timestamps, and unrestricted errors.

**Rationale:** A conformance harness must not become an ambient component or
terminal inspection channel.

### 9. Preserve dependency and authority boundaries

**Choice:** Ratcore receives no renderer, Freya, browser, PTY, process, executor,
clock, filesystem, or platform type. Reusable Meteorite/Subwayrat crates receive
no process/browser lifecycle owner. Browser and PTY acquisition remain in
focused fixture shells or standalone tooling and return typed bounded outcomes.

Mounted focus can propose a local selection only through the production tabs
contract. It cannot invoke application actions, effects, persistence, or
downstream commands. Current application IDs/revisions/capabilities and final
authorization remain application/downstream-owned.

**Rationale:** Runtime evidence is observation, not a new effect or authority
path.

## Validation strategy

- Add source-adoption and pre-change inventory artifacts with exact hashes and
  no copied-region declaration.
- Validate the closed scenario manifest and malformed duplicate, unknown,
  excessive, stale-generation, impossible-expectation, and unsupported-target
  seeds.
- Keep existing Ratcore tabs and byte-identical adapter receipt tests passing.
- Add focused adapter/component tests proving event conversion, controlled
  commit, focus correlation, no alternate reducer, and rejected-input
  preservation.
- Run the mounted Meteorite fixture twice against the pinned browser and compare
  normalized receipts; test missing browser, stale source, ambiguous focus,
  missing generation/frame, and cleanup failure.
- Run the Subwayrat fixture twice through the standalone PTY harness on the exact
  native target and compare normalized receipts; test regular-file/test-backend
  substitution, malformed input, early exit, timeout, stale artifact, and
  cleanup failure.
- Check ordinary package builds and metadata without evidence tooling, plus
  Ratcore/reusable host, input, accessibility, renderer-target, privacy, and
  downstream-authority boundaries.
- Publish a lightweight policy/freshness profile suitable for maintained
  aggregate checks and a direct runtime profile that remains explicitly
  infrastructure-dependent. Only a fresh passing direct runtime run can close
  the corresponding exact target evidence cell.

## Risks / Trade-offs

- A direct PTY and pinned browser rail is heavier than unit replay. Keep it
  focused and out of ordinary component dependency graphs; do not weaken the
  evidence requirement to make it cheap.
- Browser focus behavior can vary by engine revision. Pin the first target and
  migrate receipts explicitly rather than claiming browser universality.
- Terminal widgets have application-logical focus rather than an OS per-widget
  focus API. Name the accepted Crossterm/Ratatui observation precisely and do
  not equate it with DOM or native accessibility focus.
- Fixture-only correlation can drift toward an inspector API. Enforce the closed
  tabs schema, finite text allowlist, and absence of arbitrary queries.
- Wiring fixes may change renderer output. Preserve semantic hashes and treat
  any visual change under the existing snapshot evidence policy rather than
  relabeling runtime focus evidence as a visual snapshot.
