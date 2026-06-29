## Context

The current status is:

- `cargo check --target wasm32-unknown-unknown -p ratcore -p rat-canvas` passes.
- `cargo check --target wasm32-unknown-unknown -p rat-widgets` fails because crossterm is compiled through ratatui's default backend feature.
- Meteorite has a Dioxus web path, but that is a separate renderer stack and does not prove Subwayrat's ratatui widgets can run in a browser.
- Ratzilla `0.3.1` depends on ratatui `0.30.1`, which is compatible with the workspace's ratatui `0.30.2` surface.

## Decisions

### 1. Use Ratzilla as the Subwayrat web backend

**Choice:** Add a dedicated Ratzilla-backed Subwayrat web showcase instead of translating Subwayrat widgets into Meteorite/Dioxus components.

**Rationale:** The target is to prove ratatui cell rendering in the browser. Ratzilla already supplies the web backend, event integration, and Trunk setup for ratatui; Meteorite remains the native web component renderer.

### 2. Keep widget crates backend-neutral

**Choice:** Change reusable `rat-*` library dependencies on ratatui to disable default features and enable only renderer-neutral widget/layout features. Native binaries and examples opt into crossterm explicitly.

**Rationale:** Library crates should expose pure state and ratatui widget renderers without selecting a terminal backend. Backend ownership belongs to the application shell: crossterm for native terminal apps and Ratzilla for browser apps.

### 3. Add input adapters at the shell boundary

**Choice:** Convert `ratzilla::event::KeyEvent` and mouse events into platform-neutral action inputs at the web shell boundary. Do not make shared state depend on Ratzilla or crossterm.

**Rationale:** This preserves the functional-core / imperative-shell split. Input conversion is deterministic and testable, while browser event registration stays in the Ratzilla shell.

### 4. Start with a minimal web showcase slice

**Choice:** The first milestone renders a small set of existing Subwayrat widgets that already have deterministic state and rendering tests, then expands coverage through fixture/parity rows.

**Rationale:** A minimal visible browser render plus wasm checks catches backend-feature regressions without coupling the work to full `rat-showcase` modularization.

### 5. Treat web evidence as build/smoke evidence, not pixel parity

**Choice:** The web gate proves wasm compilation, Ratzilla shell startup, fixture identity, and logical widget content. Exact pixels, fonts, and browser layout remain renderer-specific.

**Rationale:** Terminal and browser cells can differ in font metrics. The important invariant is that the same Subwayrat widget state renders through ratatui into the web backend.

## Risks / Trade-offs

- Some existing crates import crossterm event types from `ratatui::crossterm`. Those crates need platform-neutral adapters or feature-gated native input helpers before they can compile for wasm.
- Disabling ratatui defaults may expose native binary dependencies that previously relied on transitive crossterm enablement. Native apps must opt in explicitly.
- Ratzilla uses browser APIs and Trunk conventions. The web crate should remain a shell and avoid leaking browser types into widget crates.
- WebGL2/canvas backends may vary by browser. The first implementation should use the simplest backend that proves the render path, then keep backend selection configurable.
