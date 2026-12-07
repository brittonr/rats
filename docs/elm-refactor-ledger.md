# Elm Architecture refactor ledger

One item per commit. Take the lowest-numbered unchecked item, do only that, stop.

## Invariants

1. One authoritative model per app.
2. `update` is pure: `(model, msg) -> model + effect values`. No clock, fs, net, or env reads.
3. `view` takes `&Model` and never writes the model, anything reachable from it, or a cache that changes later output.
4. Effects are values; a runtime executes them; results return as messages.
5. External facts (time, viewport, storage) enter through messages.
6. No second copy of a value another owner holds, and no effect that exists only to reconcile two copies.

## Default for new widgets

The controlled shape is the default, not a one-day migration:

- Inputs arrive as props (`items`, `expanded`, `selected`, `open`, `value`); changes leave through typed callbacks. Do not copy a prop into a local signal and write it back.
- Local state is limited to what is genuinely local: the focused row inside a closed popup, a composition flag, or an open flag the caller does not own.
- Reducers keep `update(&mut Model, msg) -> Transition`; a rejected message returns the previous model.
- External facts (reduced motion, viewport size, storage, native events) enter as messages or subscription tasks, never as reads inside `view` or `render`.
- Do not add a universal `App` or `Runtime` trait.

`Tree`, `SearchableSelect`, the command palette, and the showcase model are the reference implementations. A new component that needs a prop-sync effect is a design smell: derive the value during render or ask the caller to own it.

## Mechanical rail and render-count receipt

`tools/check-elm-widget-default.sh` enforces the default rather than relying on review:

- every `use_effect(use_reactive((&props...)))` under `meteorite/crates` must be named in `docs/generated/elm-widget-default/legacy-prop-sync-effects.tsv` with a reason; after the #10 table/date/time items were derived per render, the named effects are context publication and wasm-only focus/scroll side effects, not state reconciliation;
- a universal `App` or `Runtime` trait is rejected;
- every component that subscribes to the showcase `Signal<AppModel>` must have a test-only render probe, so a new subscriber cannot make the count under-report silently.

`docs/generated/elm-widget-default/render-count.tsv` is an executable receipt, not a prose claim. `one_state_message_only_reruns_model_signal_subscribers` rebuilds the production showcase tree, dispatches one `TabSelected` and one `ViewportChanged` message, and compares actual component-body executions and DOM edit counts with the checked table. On the measured tree each message reruns six component bodies (the root plus five signal subscribers); only `RuntimeEvidencePanel` changes output, so four unrelated subscriber bodies rerun per message. The browser-mounted cell is not claimed: the maintained Nix shell pins Chromium 149.0.7827.53 while this host provides 157.0.8103.38, so no mounted receipt was produced.

## Environment

- `export PATH="$HOME/.rustup/toolchains/1.96.1-x86_64-unknown-linux-gnu/bin:$PATH"`; cargo `--offline`; never invoke nix.
- Never run `cargo test --workspace`, root `cargo fmt --check` (pre-existing meteorite diffs), or workspace-wide clippy. Package-scoped only.

## Per item

1. Read the item's files and current code first.
2. RED: smallest test that fails for the stated reason; record the exact failure.
3. GREEN: minimal implementation. No neighbor refactors, renames, or reformatting.
4. Verify: focused test, affected package suite, `cargo fmt --check -p <crate>`, and `cargo xtask check application-runtime` when the item touches the shell/application boundary.
5. Tick the box; commit body states red failure, green result and test count, files, risks; push `main` (no force, never amend a pushed commit); print `NEXT: <item>` or `REFACTOR COMPLETE`.

Blocked on a human decision (public API removal, design fork, `.cairn` change): revert edits, append `BLOCKED: <item> — <reason>`, commit only that line, stop.

## Never

- No universal `App`/`Runtime` trait (`docs/application-runtime.md:16` rejects it); no ratcore dependency on ratatui, crossterm, dioxus, or `met-*`.
- Keep `update(&mut Model, msg) -> Transition`; do not convert to clone-returning `(Model, Vec<Effect>)`.
- Do not touch `iced/`; it is already TEA.
- Keep `render(&mut self, ...)` compatibility shells until item 21.
- No stubs, `TODO`s, or commented-out old paths.

## Items

- [x] 1. ratcore `Viewport { columns, rows }`; `App.viewport`; `Message::Resize` reduces the size instead of discarding it (`rat-showcase/src/application.rs:208`); draw receives `app.viewport`. Test: resize applies exactly, no panic at 0x0.
- [x] 2. rat-agenda: compute `day_scroll_offset` into a local, drop the render-time assignment (`src/render.rs:92`). Test: two heights, state unchanged, drawn rows correct.
- [x] 3. rat-tree: move `ensure_cursor_visible` out of `Tree::render` (`src/render.rs:77`) into the action path using the model viewport (`src/state.rs:138`). Test: two heights, `TreeState` unchanged, cursor visible.
- [x] 4. rat-fuzzy: same treatment for `src/render.rs:106-111`. Test: render twice, state unchanged.
- [x] 5. rat-backlinks: replace `scroll_pinned` with `ScrollAnchor { Selection, Offset, Bottom }`; render never writes (`src/lib.rs:52-54,253-262`). Regression test: pinned scroll survives a tall render.
- [x] 6. rat-widgets `ScrollableList`: model keeps `ScrollAnchor`; add `ListView<'_>: Widget` computing the offset locally; `render(&mut self)` becomes a delegating shell (`src/scrollable_list.rs:245-292`). Test: repeated renders at varying heights never change the model.
- [x] 7. rat-diff: replace `FreeScroll` with `ScrollAnchor`; `scroll_to_bottom` sets `Bottom`; `draw(&self)` resolves locally and stops clamping (`rat-widgets/src/scroll.rs:16,74`; `rat-diff/src/lib.rs:322,366-374`). Test: anchor stays `Bottom` across two heights.
- [x] 8. rat-widgets: delete `FreeScroll` and its re-export once no caller remains.
- [x] 9. rat-showcase: `fn draw(frame, &App) -> SurfaceCandidate`; drop `begin_candidate` on persistent state (`main.rs:1933-1942`, `interaction_surface.rs:321`); runtime commits the returned candidate. Test: failed draw leaves the previous surface routable.
- [x] 10. rat-showcase: `Transition.kind: Accepted | Rejected`; failing reducers return the previous model (match rat-outline). Test: rejected transition leaves the model identical.
- [x] 11. rat-showcase: `observe_outcome` applies `transition.effects` (`terminal.rs:212-223`). Test: an outcome that requests work starts that work.
- [x] 12. rat-ratzilla: replace the 8 `state.borrow_mut()` DOM-handler sites in `web_mount.rs` with dispatches through the pure `update`. Every handler now builds a typed `Message` and commits through one `dispatch`; the wasm32 target was installed for the pinned 1.96.1 toolchain so the module compiles.
- [x] 13. met-showcase: one `use_signal(AppModel)` + `dispatch(AppMessage)`; absorb the per-section signals (`main.rs:379-383,458,530,642,676`).
- [x] 14. met-tree: controlled only (`items`, `expanded`, `on_toggle`); delete the internal reducer signal and the `use_effect(use_reactive(props))` reconciliation (`src/tree.rs:45-75`). Test: parent toggle propagates with no effect churn.
- [x] 15. met-command-palette: same for `items` and `open`; effects leave the event closures (`src/palette.rs:141-160`).
- [x] 16. met-widgets: same for `SearchableSelect` (`src/searchable_select.rs:85-105`) and `select`.
- [x] 17. met-table: `snapshot_generation` becomes required; delete `ContentGenerations` and the `Rc<RefCell<_>>` mutated in the component body (`src/grid.rs:135-139,508-521`).
- [x] 18. met-hooks `checked_signal`: replace the write-through `use_effect` with a typed request whose result re-enters as state (`src/use/local/storage.rs:80-97`). Test: decode failure still never overwrites.
- [x] 19. rat-showcase: `subscriptions(&App) -> Vec<Subscription>` diffed by `WorkRegistry` (mirror iced's `Subscription<Message>`); the animation timer becomes a projection, not `TimerSchedule` steps.
- [x] 20. Enforcement: extend the application-runtime check (`cargo xtask check application-runtime`) to reject `&mut` receivers on `fn render|draw|view` under `subwayrat/crates/*/src` and state writes inside render bodies; add a render-does-not-mutate test to every state-taking widget; update `docs/application-runtime.md` and clear the `ScrollableList` debt in `docs/ratatui-reference-widget-impls.md:22`.
- [x] 21. Retract the `render(&mut self, ...)` compatibility shells from items 6-7. Done under the Cairn change `.cairn/changes/retract-scrollable-list-render`: `ScrollableList::render`/`render_themed` are replaced by `render_ref`/`render_themed_ref`, and the boundary gate's exemption is deleted.
- [x] 22. rat-ratzilla: pure `update(&WebShowcaseModel, &WebShowcaseState, Message) -> Transition` with typed `Message` and `TransitionKind`, testable without a DOM. Test: a fixture selection, a stale-generation refusal that returns the previous state, a pointer selection, and an input outcome with its diagnostic.
