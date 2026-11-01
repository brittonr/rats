## Context

`ScrollableList` stores a `ScrollableListModel`, a highlight symbol, and three styles on the instance. `render(&mut self, frame, area, block)` exists only because the pre-refactor version wrote the resolved offset back into the model; after the `ListView` split it already delegates without touching the model. `render_themed(&mut self, frame, area, block, theme)` additionally overwrote the instance styles from the theme.

Two consequences follow from keeping the shell: the boundary gate needs a named exemption for one file, and a themed caller silently changes the instance's future rendering by drawing once.

## Decisions

### 1. One rendering entry point, borrowed

**Choice:** `ScrollableList::render_ref(&self, frame, area, block)` and `render_themed_ref(&self, frame, area, block, theme)` build a `ListView` and render it.

**Rationale:** The model was already immutable in the paint path; the receiver was the only remaining mutability. Removing it deletes the gate exemption instead of documenting it forever.

### 2. Themed rendering resolves styles per draw

**Choice:** `render_themed_ref` passes the theme's highlight and muted styles into the `ListView` for that draw and leaves the instance fields untouched.

**Rationale:** A view must not change what a later view sees. A caller that wants a persistent restyle still has `with_highlight_style`/`with_normal_style`.

### 3. No compatibility shim

**Choice:** Delete `render` and `render_themed` outright; update the crate's tests and keep the showcase on `render_ref`.

**Rationale:** The ledger's item 21 is the retraction itself, and the only in-repo consumer already uses the borrowed path. A deprecated alias would keep the gate exemption alive and the API surface dishonest.

### 4. The gate loses its exemption

**Choice:** `check-application-runtime-boundaries.sh` rejects every `fn render|draw|view` that draws a `Frame`/`Buffer`/`Rect` from `&mut self`.

**Rationale:** The rule now has no known offender, so an exemption list would only invite new ones.
