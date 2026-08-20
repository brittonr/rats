## Context

Shortcut metadata is already part of the shared action registry, but editing shortcuts introduces state that should not live in each renderer. The shared core should own validation and projection while applications own persistence and policy for saving overrides.

## Decisions

### 1. Treat the editor as an action-registry projection

**Choice:** Build the keybinding editor from registry snapshots, default bindings, scopes, and optional user overrides.

**Rationale:** The editor should never drift from the command source of truth.

### 2. Keep shortcut capture pure

**Choice:** Normalize key presses into an explicit shortcut-capture input and validate with pure reducer functions.

**Rationale:** DOM keyboard events and terminal key events differ, but validation can be shared after normalization.

### 3. Persistence is application-owned

**Choice:** The editor returns accepted overrides and diagnostics; it does not write config files or read user settings directly.

**Rationale:** This follows the functional-core boundary and lets applications choose storage format and policy.

### 4. Make conflicts visible and recoverable

**Choice:** Conflicts, reserved bindings, disabled actions, unsupported keys, and malformed modifiers remain in the projection with specific recovery actions.

**Rationale:** A keybinding editor must explain failure and let users clear, reset, or choose a different shortcut.

## Risks / Trade-offs

- Shortcut representations vary across platforms. Use canonical shared descriptors and renderer-local display strings.
- Reserved shortcuts may be application policy. Provide policy hooks as explicit input data, not hard-coded global rules.
- Keyboard event capture can interfere with browser shortcuts or terminal controls. Renderer adapters should expose unsupported/reserved diagnostics instead of swallowing events silently.
