## Phase 1: Pure model and adapter surface

- [x] [serial] r[chrome_primitives.meteorite_chrome_models] Define Meteorite-facing pure chrome models for title bars, menus, toolbars, status bars, breadcrumbs, overlay frames, and dialog frames.
- [x] [parallel] r[chrome_primitives.meteorite_chrome_models.scenario] Add positive and negative model tests for disabled entries, separators, empty labels, truncation, tiny containers, and overflow.

## Phase 2: Dioxus components

- [ ] [serial] r[chrome_primitives.meteorite_chrome_components] Implement themed Dioxus components that consume the chrome models and emit typed intents.
- [x] [parallel] r[chrome_primitives.meteorite_chrome_components.scenario] Add component or projection tests proving caller content stays outside chrome ownership and disabled controls do not activate.

## Phase 3: Showcase and parity evidence

- [ ] [serial] r[chrome_primitives.meteorite_chrome_showcase] Add `met-showcase` coverage for normal and edge chrome states.
- [ ] [parallel] r[chrome_primitives.meteorite_chrome_showcase.scenario] Update renderer parity and snapshot/showcase evidence for the Meteorite chrome surface.
- [ ] [serial] [depends:verification] Run focused Meteorite checks, Ratcore checks if shared adapters change, and Cairn validation/gates.
