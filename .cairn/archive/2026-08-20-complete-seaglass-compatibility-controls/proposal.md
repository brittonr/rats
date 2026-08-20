# Proposal: Complete downstream Meteorite control compatibility

## Why

Seaglass must remove direct `dioxus-primitives` dependencies from its UI adapters. The reviewed Meteorite controls own the required rendering, but some generic compatibility hooks are absent.

`Button` cannot receive an accessible label. `TextInput` cannot preserve read-only, required, change, focus, blur, or key events. `Textarea` cannot report change events.

These gaps force downstream applications to render raw controls or import the primitive backend directly.

## What Changes

- Add optional accessible-label support to `met-widgets::Button`.
- Add generic read-only, required, change, focus, blur, and key-event support to `met-widgets::TextInput`.
- Add generic change-event support to `met-widgets::Textarea`.
- Keep all new properties optional so existing consumers retain current behavior.
- Add positive and negative tests for property normalization and disabled behavior.
- Record the downstream authority boundary and exact Seaglass consumer scope.

## Impact

- **Files**: `meteorite/crates/met-widgets/src/{button,input,textarea}.rs`, focused tests, and lifecycle evidence.
- **Users**: Existing behavior remains the default. Downstream adapters can preserve accessibility and form-event contracts without primitive imports.
- **Authority**: The controls emit events only. Downstream applications retain validation, state, commands, and effects.
- **Testing**: Run focused `met-widgets` tests, metadata, formatting, Clippy, Octet, Cairn gates, and validation.

## Success Criteria

1. Existing control call sites compile without new required properties.
2. A consumer can provide an accessible button label.
3. A consumer can preserve input read-only, required, change, focus, blur, and key-event behavior.
4. A consumer can preserve textarea change behavior.
5. Disabled controls still reject protected event handling at the owning component boundary.
6. Positive and negative focused tests pass.
