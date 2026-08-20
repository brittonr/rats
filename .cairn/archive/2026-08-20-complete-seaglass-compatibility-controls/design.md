# Design: Complete downstream Meteorite control compatibility

## Context

Meteorite already owns the reviewed Dioxus primitive backend. Seaglass consumes Meteorite through `seaglass-ui`, but some compatibility properties are missing from the public controls.

The missing properties are renderer-shell facts and callbacks. They do not belong in Ratcore or downstream domain code.

## Authority Flow

```text
downstream display facts
  -> downstream compatibility adapter
  -> Meteorite control
  -> renderer event callback
  -> downstream current-state validation
  -> downstream command or effect decision
```

Meteorite does not validate Seaglass domain state and does not execute Seaglass effects.

## Decisions

### Decision 1: Extend existing narrow controls

**Choice:** Add optional properties to `Button`, `TextInput`, and `Textarea`.

**Rationale:** The existing components own the relevant DOM elements. Optional properties preserve source compatibility and avoid parallel wrappers.

### Decision 2: Keep event meaning downstream-owned

**Choice:** Meteorite forwards Dioxus events or normalized string values. It does not infer validation or command meaning.

**Rationale:** The application owns canonical state, validation, authorization, and effects.

### Decision 3: Preserve defaults

**Choice:** New booleans default to `false`. New handlers and accessible labels default to `None`.

**Rationale:** Existing call sites retain their current markup and event behavior.

### Decision 4: Test normalization and rejection paths

**Choice:** Extract small pure helpers for accessible-label normalization and enabled-state event admission.

**Rationale:** Direct tests can cover accepted and rejected values without browser setup.

## Risks and Controls

- **Risk:** New handlers can cause duplicate callback delivery.
  - **Control:** Each DOM event calls only its matching handler.
- **Risk:** Disabled inputs can forward callbacks.
  - **Control:** The rendered element remains disabled, and focused negative tests cover the admission helper.
- **Risk:** A downstream application can treat a callback as authority.
  - **Control:** The specification keeps callbacks as renderer events. The downstream shell must validate current state.

## Verification

- Baseline and post-change `cargo test -p met-widgets -p met-overlay`.
- `./tools/check-workspace.sh metadata`.
- Scoped `cargo fmt --check` for touched files.
- Focused Clippy and Octet checks for `met-widgets`.
- Cairn proposal, design, tasks, sync, archive, and validation gates.
