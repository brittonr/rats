# Elm Architecture refactor ledger

One item per commit. Take the lowest-numbered unchecked item, do only that, stop.

## Invariants

1. One authoritative model per app.
2. `update` is pure: `(model, msg) -> model + effect values`. No clock, fs, net, or env reads.
3. `view` takes `&Model` and never writes the model, anything reachable from it, or a cache that changes later output.
4. Effects are values; a runtime executes them; results return as messages.
5. External facts (time, viewport, storage) enter through messages.
6. No second copy of a value another owner holds, and no effect that exists only to reconcile two copies.

## Environment

- `export PATH="$HOME/.rustup/toolchains/1.96.1-x86_64-unknown-linux-gnu/bin:$PATH"`; cargo `--offline`; never invoke nix.
- Never run `cargo test --workspace`, root `cargo fmt --check` (pre-existing meteorite diffs), or workspace-wide clippy. Package-scoped only.

## Per item

1. Read the item's files and current code first.
2. RED: smallest test that fails for the stated reason; record the exact failure.
3. GREEN: minimal implementation. No neighbor refactors, renames, or reformatting.
4. Verify: focused test, affected package suite, `cargo fmt --check -p <crate>`, and `bash subwayrat/check-application-runtime-boundaries.sh` when the item touches the shell/application boundary.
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
- [ ] 9. rat-showcase: `fn draw(frame, &App) -> SurfaceCandidate`; drop `begin_candidate` on persistent state (`main.rs:1933-1942`, `interaction_surface.rs:321`); runtime commits the returned candidate. Test: failed draw leaves the previous surface routable.
BLOCKED: 9 — `draw(&App)` cannot hold while `App` owns stateful-widget state: six draw sites pass `&mut app.{sheet_state, rat_tree_state, outline_state, agenda_state, calendar_state, time_state}` (`main.rs:2361,2556,2697,2820,2843,2864`), ratatui mandates `&mut Self::State` (`ratatui-core-0.1.2/src/widgets/stateful_widget.rs:124-134`), and `ScrollableList::render` stays `&mut self` as the shell item 21 retracts — but item 21 is itself blocked on a Cairn change, so the immutable signature cannot be reached from inside this item. Decide: move those widget states into renderer-owned storage passed beside `&App`, or land the returned-candidate half with `&mut App` and amend the item's signature.
- [x] 10. rat-showcase: `Transition.kind: Accepted | Rejected`; failing reducers return the previous model (match rat-outline). Test: rejected transition leaves the model identical.
- [x] 11. rat-showcase: `observe_outcome` applies `transition.effects` (`terminal.rs:212-223`). Test: an outcome that requests work starts that work.
- [ ] 12. rat-ratzilla: port the rat-starter loop (`update(&Model, Message) -> Transition`); replace the 8 `state.borrow_mut()` DOM-handler sites in `web_mount.rs`. Test: DOM event -> message -> updated model.
BLOCKED: 12 — `web_mount.rs` is `#[cfg(target_arch = "wasm32")]` (`lib.rs:6-7`) with wasm-only dependencies (`Cargo.toml:27`), so the seven `self.state.borrow_mut()` handler sites (`web_mount.rs:846,879,914,959,993,1007,1012`) cannot be compiled or tested on this host. The pinned 1.96.1 toolchain ships no wasm32 std (its `lib/rustlib` has only x86_64-linux and the two Android targets), `~/.rustup/downloads` is empty so it cannot be installed offline, `-Z build-std` fails on the uncached `dlmalloc` that `--offline` refuses to fetch, and the only wasm32 std in `/nix/store` is 1.88.0, mismatched with 1.96.1. The item's test is a DOM-event path that needs that glue. Unblock by giving the pinned toolchain the wasm32 target (or authorising `tools/check-workspace.sh subwayrat-web`/nix for this crate), or split the pure `update(&Model, Message) -> Transition` port into its own item so the DOM wiring can follow with the target present.
- [x] 13. met-showcase: one `use_signal(AppModel)` + `dispatch(AppMessage)`; absorb the per-section signals (`main.rs:379-383,458,530,642,676`).
- [x] 14. met-tree: controlled only (`items`, `expanded`, `on_toggle`); delete the internal reducer signal and the `use_effect(use_reactive(props))` reconciliation (`src/tree.rs:45-75`). Test: parent toggle propagates with no effect churn.
- [x] 15. met-command-palette: same for `items` and `open`; effects leave the event closures (`src/palette.rs:141-160`).
- [x] 16. met-widgets: same for `SearchableSelect` (`src/searchable_select.rs:85-105`) and `select`.
- [x] 17. met-table: `snapshot_generation` becomes required; delete `ContentGenerations` and the `Rc<RefCell<_>>` mutated in the component body (`src/grid.rs:135-139,508-521`).
- [x] 18. met-hooks `checked_signal`: replace the write-through `use_effect` with a typed request whose result re-enters as state (`src/use/local/storage.rs:80-97`). Test: decode failure still never overwrites.
- [x] 19. rat-showcase: `subscriptions(&App) -> Vec<Subscription>` diffed by `WorkRegistry` (mirror iced's `Subscription<Message>`); the animation timer becomes a projection, not `TimerSchedule` steps.
- [x] 20. Enforcement: extend `subwayrat/check-application-runtime-boundaries.sh` to reject `&mut` receivers on `fn render|draw|view` under `subwayrat/crates/*/src` and state writes inside render bodies; add a render-does-not-mutate test to every state-taking widget; update `docs/application-runtime.md` and clear the `ScrollableList` debt in `docs/ratatui-reference-widget-impls.md:22`.
- [ ] 21. Retract the `render(&mut self, ...)` compatibility shells from items 6-7. Requires a `.cairn` change; BLOCK rather than doing it inline.
BLOCKED: 21 — The remaining shells are `ScrollableList::render` and `render_themed` (`&mut self`, `subwayrat/crates/rat-widgets/src/scrollable_list.rs:249,274`), plus the one allowance left in `subwayrat/check-application-runtime-boundaries.sh`. Removing them is a public API removal that this repo's Cairn workflow owns: `.cairn/changes/` holds no change package for it (the directory is empty) and the item itself says to block rather than author the package inline. Unblock by creating the Cairn change (the `cairn` CLI is on PATH: `cairn change create retract-scrollable-list-render`) with proposal/design/specs/tasks covering the `render`/`render_themed` removal and its `ListView` migration, then re-running this item with that change present.
