# Meteorite overlay semantics evidence

This matrix records where Meteorite overlay behavior shares Ratcore chrome semantics and where it intentionally remains browser-native or renderer-owned. The parity target is semantic evidence: action IDs, frame kind, diagnostics, caller-owned content, and ownership boundaries. It is not a requirement for pixel-identical DOM and terminal rendering.

The pure row contract lives in `ratcore::chrome_primitives::validate_meteorite_overlay_semantics`.

## Row contract

Each row names:

- stable surface ID;
- owner crate or module;
- role: shared chrome frame, web-native primitive, or renderer-owned adapter;
- shared chrome kind when role is shared;
- reason when role is not shared;
- evidence source;
- next action.

Rows fail validation when IDs are empty or duplicated, owner/evidence/next action are missing, shared rows omit `OverlayFrame` or `DialogFrame`, non-shared rows omit reasons, or non-shared rows claim a shared chrome kind.

## Matrix

| Surface ID | Owner | Role | Shared chrome kind | Reason for non-shared ownership | Evidence | Next action |
| --- | --- | --- | --- | --- | --- | --- |
| `met-widgets.overlay-frame` | `met-widgets::chrome` | Shared chrome frame | `OverlayFrame` |  | `ratcore::chrome_primitives::ChromeSurfaceKind::OverlayFrame`; `meteorite/crates/met-widgets/src/chrome.rs`; `meteorite/crates/met-showcase/src/chrome.rs` | Keep showcase and parity keys fresh when overlay-frame projection changes. |
| `met-widgets.dialog-frame` | `met-widgets::chrome` | Shared chrome frame | `DialogFrame` |  | `ratcore::chrome_primitives::ChromeSurfaceKind::DialogFrame`; `meteorite/crates/met-widgets/src/chrome.rs`; `meteorite/crates/met-showcase/src/chrome.rs` | Keep showcase and parity keys fresh when dialog-frame projection changes. |
| `met-overlay.dialog-modal` | `met-overlay::{Dialog, Modal, ModalShell}` | Web-native primitive |  | Dioxus/browser primitives own modal focus, DOM portal behavior, ARIA wiring, and open-state callbacks. Shared desktop chrome can be composed separately when an app wants `DialogFrame` semantics. | `meteorite/crates/met-overlay/src/dialog.rs`; `meteorite/crates/met-overlay/src/modal.rs`; `meteorite/crates/met-showcase/src/main.rs` Dialog demo | Keep browser-native modal behavior renderer-owned unless shared frame semantics are explicitly needed. |
| `met-overlay.popover-tooltip-context-menu` | `met-overlay::{Popover, Tooltip, ContextMenu}` | Web-native primitive |  | Anchoring, hover/focus timing, collision behavior, and pointer/keyboard integration are DOM primitive responsibilities. | `meteorite/crates/met-overlay/src/popover.rs`; `meteorite/crates/met-overlay/src/tooltip.rs`; `meteorite/crates/met-overlay/src/context_menu.rs`; `meteorite/crates/met-showcase/src/main.rs` overlay demos | Keep DOM primitive wrappers thin and avoid forcing terminal overlay geometry into browser-native anchored overlays. |
| `met-overlay.toast` | `met-overlay::toast` | Renderer-owned adapter |  | Toast positioning and DOM lifetime are renderer-owned; shared notification/activity semantics live in `ratcore::notification_activity_center` when an app uses them. | `meteorite/crates/met-overlay/src/toast.rs`; `.cairn/specs/notification-activity-center/spec.md`; `docs/desktop-shell-capabilities.md` | Reuse notification/activity projections for app state while leaving toast DOM placement in Meteorite. |
| `met-overlay.shortcuts` | `met-overlay::shortcuts` | Renderer-owned adapter |  | The shortcuts surface is a data-driven Meteorite overlay whose DOM shell owns layout and close behavior. Shared action/keybinding semantics should flow through `ratcore::action_registry` when applications need parity. | `meteorite/crates/met-overlay/src/shortcuts.rs`; `.cairn/specs/action-registry/spec.md` | Connect to shared action registry data in an app-owned slice if shortcut editing needs parity evidence. |
| `met-leaderkey.overlay` | `met-leaderkey::LeaderKeyOverlay` | Renderer-owned adapter |  | The overlay consumes shared `ratcore::leaderkey` menu state but owns Dioxus markup, commands, and close behavior. | `meteorite/crates/met-leaderkey/src/overlay.rs`; `docs/interaction-replay-fixtures.md` | Keep shared leader-key replay fixtures fresh while preserving Meteorite DOM shell ownership. |

## Validation evidence

Positive coverage: shared `OverlayFrame`/`DialogFrame`, web-native, and renderer-owned rows classify without diagnostics.

Negative coverage: missing surface ID, duplicate surface ID, empty owner, missing evidence, missing next action, missing shared kind, unsupported shared kind, missing reason, and unexpected shared kind all emit deterministic diagnostics.

Focused command:

```bash
./tools/check-workspace.sh ratcore
```

## Tooltip contract

`met-overlay::Tooltip` stays a thin wrapper around `dioxus_primitives::tooltip`. The primitive owns `role="tooltip"` on the content, `aria-describedby` from the trigger to that content, focus retention, and Escape dismissal. The wrapper adds no second focus path.

A tooltip is never the only accessible name of a control: an icon trigger must carry its own `aria-label` (or visible text), and the tooltip only adds a description. The `met-widgets::Button` `aria_label` prop is the supported path. A test mounts a tooltip trigger with an `aria_label` and asserts the rendered edits keep both the label and `aria-describedby`. Pointer movement onto the tooltip content is still owned by the pinned primitive; the showcase does not claim a hover bridge beyond it.
