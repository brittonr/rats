## Context

“Buffer” currently names several unrelated things:

1. application-owned editor content mentioned by `terminal_ide_kit` adapters;
2. `rat-editor`'s in-memory `Vec<String>` prompt content;
3. `rat-outline`'s embedded editor and heading/fold state;
4. streaming output storage;
5. Ratatui's render-cell `Buffer`;
6. replay and workspace content summaries.

A public shared abstraction introduced before these roles are separated could either be too weak to help or accidentally turn Ratcore into a text editor/storage runtime. This change is therefore evaluative. Candidate values and fixtures are evidence only until a closeout decision approves a bounded follow-up.

## Source adaptation decision

Before source-specific claims, record an immutable GNU Emacs source or documentation identity and licensing facts.

| Emacs concept | Evaluate for adaptation | Reject by default |
| --- | --- | --- |
| Buffer/window separation | Stable document identity independent of one or more per-view cursor/selection/viewport states | Mutable Lisp buffer/window objects, selected-global state, dynamic variables, or renderer ownership in shared logic |
| Point, mark, narrowing | Explicit position/range and per-view visibility candidates with revision checks | Assuming Emacs character indexing maps directly to UTF-8, terminal cells, DOM UTF-16, or app storage |
| Text properties/overlays | Revision-bound decoration snapshots separate from underlying text | Arbitrary Lisp properties, callbacks, mutable interval trees, or hidden application state in Ratcore |
| Undo boundaries | Explicit edit transactions and ownership criteria for a later focused change | Universal implicit command-loop undo, executable inverse closures, or one history spanning unrelated domains |

Prefer independent evaluation from documented behavior. Any copied code or test corpus requires an explicit license decision and notices.

Tile is reviewed separately as a downstream compatibility consumer, not as an implementation source. The inventory must pin the reviewed Tile revision and distinguish its daemon-owned `ResourceId`, `BufferId`, `ViewId`, lens, focus, protocol, and persistence semantics from Rats component-local or caller-owned document/view state. Reviewing a sibling checkout creates no source dependency and does not make Tile evidence a second maintained Rats renderer automatically.

## Decisions

### 1. Use document/view terminology during evaluation

**Choice:** Candidate terminology is:

- **document**: application-owned semantic content identity and metadata;
- **view**: one presentation's cursor, selection, viewport anchor, folds/narrowing, and decoration visibility if those facets are approved;
- **pane**: workspace/layout host for a view or another content kind;
- **prompt editor**: bounded text-input component, not automatically a document engine;
- **render buffer**: renderer-owned cells/pixels/DOM output.

The inventory may revise these terms, but it must not use one `BufferId` for all roles.

**Rationale:** Clear names prevent Ratatui render state and application documents from sharing accidental APIs.

### 2. Require consumers before a shared implementation

**Choice:** Promotion to Ratcore requires at least two maintained consumers with the same pure semantic need, one named application or renderer integration path, measurable duplication removed, and ownership evidence. If only `rat-editor` needs the behavior, the result belongs in that crate. If Meteorite has no editor consumer, the decision must not claim cross-renderer parity.

**Rationale:** A hypothetical future editor is not sufficient reason for a public shared contract.

### 3. Keep document content and I/O application-owned

**Choice:** Candidate shared data may include typed document identity, monotonic content revision, title/content-kind metadata, dirty/read-only/capability projection, and immutable adapter snapshots. Text bytes, file paths/handles, loading, saving, watchers, parsing, async work, and authorization remain application-owned. Malformed external snapshots stay diagnosable at raw ingestion boundaries.

**Rationale:** This extends the existing terminal IDE adapter promise without violating the extraction gate.

### 4. Evaluate independent views by stable identity without taking caller authority

**Choice:** Candidate fixtures model one document referenced by zero, one, or several typed view identities. Each view may hold independent accepted state and observed document revision. Pane-to-view attachment is explicit. Closing a pane does not imply deleting a document; replacing/removing a document or view yields generation-checked repair or stale diagnostics.

Where an application already owns canonical identities and generations, candidates use generic caller-owned identity parameters or an explicit ingestion/projection adapter. A Rats candidate may validate component-local references, but it does not allocate, serialize, persist, repair, focus, authorize, or route an external application's resource/view identity. Equal textual or numeric values do not collapse identity domains.

**Rationale:** Multi-view independence is the central behavior worth adapting from Emacs, while Tile demonstrates that a downstream daemon may already own a stronger resource/buffer/view lifecycle that a UI library must not shadow.

### 5. Do not choose text positions casually

**Choice:** The evaluation compares at least UTF-8 byte offsets, scalar indices, grapheme indices, line plus intra-line units, UTF-16 positions for DOM/LSP boundaries, and terminal display-cell columns. It tests conversion cost, malformed boundaries, combining marks, emoji/ZWJ, tabs, wide cells, CRLF, edits before/inside ranges, and revision mismatch.

No candidate position/range type is promoted until its canonical unit, conversion ownership, complexity, and stale-edit policy are documented. Renderer display columns cannot silently become document offsets.

**Rationale:** The current prompt editor uses byte offsets while rendering uses width calculations; broadening that representation without evidence would make Unicode bugs public.

### 6. Treat decorations as derived revision-bound projections

**Choice:** The evaluation models diagnostics, search hits, links, selections, folds, and annotations as separate candidate sources with stable identity, document/range reference, source/layer, priority, semantic role, and observed revision. Renderer styling, hit geometry, tooltip content, and arbitrary domain payload remain local. Accessibility/semantic output must consume accepted roles rather than duplicate them.

**Rationale:** Decorations should not mutate document text or become a generic property bag.

### 7. Keep edits, transactions, and undo as follow-up seams

**Choice:** The evaluation records candidate edit intents and transaction facts only far enough to decide ownership: revision precondition, operation group identity, accepted revision, inverse/checkpoint availability, coalescing boundary, dirty-state effect, and diagnostics. It does not implement an edit engine or universal undo manager.

A promotion decision separates at least:

- document edit core, if justified;
- editor transaction/undo history;
- workspace/layout history;
- persistence/save effects.

**Rationale:** Docking undo and text undo have different state and failure semantics. One generic stack would erase domain invariants.

### 8. Keep persistence and live view state separate

**Choice:** The persistence evaluation classifies durable document identity, optional durable view preferences, and layout references separately from live cursor/focus/capture, transient decorations, undo internals, renderer caches, and application handles. This change does not define a durable schema.

**Rationale:** Buffer/view separation should not imply that every live editor field is safe or useful to persist.

### 9. Require an explicit closeout decision

**Choice:** Closeout chooses one of:

- **promote**: open named bounded implementation Cairns with consumers, types, ownership, compatibility, and evidence;
- **localize**: improve a renderer/editor crate without a Ratcore abstraction;
- **defer**: name missing consumers or unresolved position/ownership triggers;
- **reject**: document why application-owned adapters are sufficient.

Evaluation fixtures cannot become public APIs or parity claims without the follow-up.

**Rationale:** A no-go outcome is useful and prevents speculative editor architecture.

## Evaluation strategy

- Inventory every current type and code path using buffer/document/view/editor/content/selection/history terminology and classify authority and renderer coupling.
- Pin and review Tile's downstream object/view boundary, record exact mapping or non-mapping to candidate terms, and verify no Rats fixture or adapter becomes a canonical Tile ID, revision, focus, persistence, input, capture, or authorization owner.
- Validate candidate identity/revision fixtures for duplicate, stale, missing, multi-view, close, replacement, and pane reattachment scenarios.
- Build a Unicode corpus covering ASCII, multibyte scripts, combining sequences, emoji/ZWJ, tabs, wide cells, zero-width characters, CRLF, and invalid boundary requests; compare position candidates without adding a production dependency.
- Evaluate decoration overlap, stale revision, missing source, hidden layer, semantic role, and renderer mapping.
- Compare transaction ownership against `rat-editor`, outline edits, docking undo, workspace commands, application effects, and persistence.
- Publish a renderer/application matrix that distinguishes model feasibility, editing implementation, rendering, input, accessibility, and persistence evidence.
- Prove metadata/dependencies remain unchanged except plain evaluation support explicitly approved by this Cairn.

## Risks / Trade-offs

- An evaluation can drift into designing a full editor. Keep candidate types private to evidence and force follow-up promotion.
- A downstream application's similarly named `ViewId` can tempt direct reuse or duplicate allocation. Keep identity ownership nominal, use explicit adapters, and never infer authority from equal backing values.
- Requiring two consumers may defer useful Subwayrat work. Localization is an acceptable outcome and can proceed with its own focused Cairn.
- No single text-position unit is ideal across storage, LSP, DOM, and terminal display. Conversion boundaries may be preferable to one universal unit.
- Decorations can become an untyped property system. Keep the candidate vocabulary semantic and bounded.
- Emacs semantics are mature but tied to its runtime and indexing assumptions. Adapt relationships and inspectability, not object implementation.
