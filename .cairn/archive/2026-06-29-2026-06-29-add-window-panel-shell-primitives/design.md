## Context

The current shared docking core owns logical panel layout, while renderers own visuals. That boundary is useful, but desktop applications still need a consistent frame shell around panels and floating windows. The shell should be reusable without forcing one renderer's drawing model on another.

## Decisions

### 1. Model frame semantics separately from docking tree mutations

**Choice:** Add a shell view model over panels/windows instead of expanding every docking operation with renderer-specific frame details.

**Rationale:** Docking answers where panels live. The shell answers how a panel frame exposes title, active state, controls, and client content slots.

### 2. Compute geometry through a pure core

**Choice:** Compute header, controls, borders, body, resize affordance regions, and fallback states from explicit dimensions and options.

**Rationale:** The core can be tested without DOM, terminal buffers, or mouse input.

### 3. Renderers own drawing and event binding

**Choice:** Meteorite and Subwayrat adapters consume the same shell model but render CSS/DOM or terminal cells locally.

**Rationale:** The shared model should not hard-code CSS, ARIA attributes, ratatui styles, or terminal glyphs.

### 4. Keep window controls declarative

**Choice:** Close, minimize, maximize, pin, float, dock, and custom controls are represented as action IDs or typed intents with enabled state and diagnostics.

**Rationale:** Control semantics should reuse the action registry and fail closed when an action is unavailable.

## Risks / Trade-offs

- This may overlap with `rat-chrome::DialogModel` or Meteorite cards. Keep this primitive focused on reusable desktop panel/window frames.
- Pointer hit testing and drag routing are separate concerns; this change should expose affordance metadata but not own event streams.
- Floating z-order can become application policy. The model should represent z-order and active state, while app reducers decide mutations.
