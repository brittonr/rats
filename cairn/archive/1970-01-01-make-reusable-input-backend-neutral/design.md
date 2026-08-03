## Context

The accepted layered key-sequence core already defines bounded logical keys, modifiers, strokes, sequences, binding catalogs, precedence, pending resolution, diagnostics, and adapter capability profiles. It deliberately leaves physical event extraction to renderers. However, the older `rat-keymap` one-stroke model uses Crossterm aliases internally and publicly, `rat-tree` constructs those aliases, and `rat-leaderkey` converts Crossterm events inside its reusable state wrapper.

The change must avoid two bad outcomes: creating a duplicate neutral key enum beside Ratcore, or pretending every widget-local one-stroke navigation map is already application-level layered action dispatch. It also must preserve existing terminal behavior while allowing browser and future adapters to feed the same reusable component transitions.

## Decisions

### 1. Reuse Ratcore logical key types

**Choice:** Use `ratcore::action_registry::{LogicalKey, KeyModifier, LogicalKeystroke, KeySequence}` and their validated constructors/capability diagnostics as canonical identities. Add focused accessors/builders only where current reusable consumers need them; do not create `PortableKeyCode` or encode backend numeric values.

**Rationale:** The accepted model already handles nominal identity, bounded modifiers, unsupported keys, and multi-stroke application semantics. Duplication would create conversion and equality ambiguity.

### 2. Convert `rat-keymap` into a backend-neutral compatibility map

**Choice:** Store logical strokes in `rat-keymap::Chord`/`Map` or migrate those aliases directly to the Ratcore type. `Map::resolve` accepts a logical stroke. Parsing and formatting use canonical logical names and deterministic modifier order. The map remains a bounded one-stroke component-local compatibility mechanism; layered `BindingCatalogSnapshot` remains authoritative for application actions.

**Rationale:** Existing widgets need a small generic map and override/help behavior. Removing it entirely is unnecessary, but accepting a Crossterm event makes backend extraction and resolution inseparable.

### 3. Put Crossterm conversion in a distinct adapter edge

**Choice:** Prefer the existing `rat-showcase::terminal::input` owner for application input. If external compatibility needs a library, use a narrowly named adapter package/module with explicit Crossterm dependency; reusable `rat-keymap`, `rat-tree`, and `rat-leaderkey` do not depend on it. Avoid a default feature in `rat-keymap` because Cargo feature unification can make backend coupling transitively appear in browser graphs.

**Rationale:** A separate dependency edge is easier to audit than a feature whose activation changes the package's public type surface.

### 4. Make tree defaults logical and data-driven

**Choice:** Build tree defaults from logical strokes and `TreeAction` values. Preserve the current vim/navigation behavior and deterministic help labels. Tree state consumes resolved `TreeAction` or a logical stroke through the backend-neutral map; it never sees physical location or backend event kind.

**Rationale:** Tree navigation is component behavior and should replay identically after equivalent logical normalization.

### 5. Make leader input explicit

**Choice:** `LeaderMenu` canonically handles `MenuInput` or an accepted logical stroke through a pure converter. Escape and unmodified/Shift character semantics remain explicit. Crossterm conversion moves to the terminal adapter. Unsupported modified/non-character input remains `Other` or a typed diagnostic according to the existing leader contract.

**Rationale:** The Ratcore leader state is already platform-neutral; the wrapper should not reintroduce backend ownership.

### 6. Keep renderer normalization independent

**Choice:** Crossterm, Ratzilla, DOM/Dioxus, and Iced adapters each extract only facts their backend provides, then call the shared normalization policy. They report event-kind, composition, repeat, modifier, key, and capability gaps. Backend events are not persisted, compared in shared equality, or included in action identities.

**Rationale:** Backends expose different event facts. A single physical event trait would either leak framework types or erase diagnostics.

### 7. Treat Ctrl/Meta and display labels as application policy

**Choice:** Binding catalogs or app profiles select Control, Meta, Super, and default sequences. Renderer capabilities determine whether a binding is expressible. Help labels are projections of accepted logical bindings. No reducer reads `target_os`, `TERM`, keyboard layout, or environment to rewrite modifiers.

**Rationale:** macOS convention, terminal Meta behavior, browser shortcuts, keyboard layouts, remote sessions, and reserved recovery bindings cannot be inferred reliably from OS alone.

### 8. Preserve explicit compatibility only

**Choice:** Document source migrations for `KeyCombo::new(KeyCode, ...)`, `Map::resolve(&KeyEvent)`, tree default-map callers, and `LeaderMenu::handle_key`. A Crossterm adapter may offer conversion helpers, but reusable signatures and examples become logical. Release/repeat policy and unavailable modifiers remain typed rather than silently accepted.

**Rationale:** Compatibility should preserve behavior where representable without retaining Crossterm as canonical identity.

## Validation strategy

- Freeze current parse/format strings, tree default actions, leader-menu behavior, and terminal accepted/rejected event cases.
- Test logical construction, equality, override parsing, deterministic descriptions, local map resolution, and malformed/unsupported keys.
- Feed equivalent logical strokes from fake Crossterm, Ratzilla, and DOM adapter facts and compare tree/leader state and diagnostics.
- Test release, repeat, composition, unknown key, unavailable Meta/Super/Hyper, and pending-sequence preservation.
- Inspect Cargo feature/dependency graphs to prove `rat-tree`, `rat-leaderkey`, and portable `rat-keymap` do not enable Crossterm.
- Compile web-consumed profiles for WASM and run native terminal/showcase tests plus shared layered replay tests.
- Run focused formatting/lints, Ratatui feature policy validation, host-portability boundary checks, metadata, and Cairn gates.

## Risks / Trade-offs

- Logical key API ergonomics may be more verbose than Crossterm constructors. Add small validated builders rather than backend aliases.
- Existing downstream callers will need an adapter import. Preserve clear migration examples and compatibility labels.
- Some Crossterm key variants may lack logical equivalents by policy. Report unsupported rather than extending the shared vocabulary from one backend alone.
- One-stroke widget maps remain alongside the layered resolver. Documentation and tests must keep local navigation versus application action authority explicit.
