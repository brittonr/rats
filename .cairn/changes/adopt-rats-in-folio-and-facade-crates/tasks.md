## Phase 1: Dependency and authority rails

- [x] [serial] r[folio_adoption.dependency] Add `ratcore` and `iced-widgets` path dependencies to `mobile/folio/app/Cargo.toml`, refresh Folio's `Cargo.lock`, and extend the Iced boundary check to compare Folio's pin with the root pin.
- [x] [parallel] r[folio_adoption.dependency.scenario] Negative probe with a different Folio Iced revision fails naming both manifests.
- [x] [serial] r[folio_adoption.authority] Extend `cargo xtask check downstream-authority` to scan Ratcore and `iced-widgets` for `folio_engine`/`folio_reader` names and dependencies.
- [x] [parallel] r[folio_adoption.authority.scenario] Probe importing `folio_engine::doc::Locator` into Ratcore fails with file and type.

## Phase 2: Extract primitives (one per commit, Ratcore + iced-widgets adapter + iced-showcase fixture + Folio cutover)

- [x] [serial] r[folio_adoption.posture_layout] Add the posture layout model and Iced adapter; cut over Folio's spread/tabletop pane selection in `reader_pages.rs`/`reader_view.rs`.
- [x] [parallel] r[folio_adoption.posture_layout.scenario] RED: tabletop case with a pane crossing the fold; GREEN: projection keeps panes clear of the fold and matches between Folio and the `iced-showcase` fixture; out-of-window fold is rejected.
- [x] [serial] r[folio_adoption.back_stack] Add the back-stack projection over `ModalFrame`; cut over Folio's Back handling for reader, Contents, and Display.
- [x] [parallel] r[folio_adoption.back_stack.scenario] Three-Back sequence closes Display, Contents, reader in order with the saved locator unchanged.
- [x] [serial] r[folio_adoption.task_slots] Promote the `WorkRegistry` generation contract into Ratcore; migrate `rat-showcase` and Folio catalog/seek requests to it.
- [x] [parallel] r[folio_adoption.task_slots.scenario] `rats-sim` run delivering a superseded completion late records a stale outcome and leaves generation 2's shelf.
- [ ] [serial] r[folio_adoption.reading_themes] Express Paper, Sepia, Night, and Black as theme tokens in `appearance.rs` validated by `ratcore::theme_tokens`.
- [ ] [parallel] r[folio_adoption.reading_themes.scenario] RED: lowered Sepia contrast fails naming theme, level, pair, ratio; GREEN: shipped tokens pass at every level.
- [ ] [serial] r[folio_adoption.scrubber] Add the scrubber model and Iced adapter; cut over `reader_progress.rs` and the Listen scrubber.
- [ ] [parallel] r[folio_adoption.scrubber.scenario] Drag 30%→70%→50% then release commits once to page and narration; cancel commits nothing.
- [ ] [serial] r[folio_adoption.behavior_parity] After each cutover run `cd mobile/folio/app && cargo test --locked` and a Pixel 9 Pro Fold posture check via `tools/build-mobile-folio-reader-android.sh`.
- [ ] [parallel] r[folio_adoption.behavior_parity.scenario] Host test asserts byte-identical saved locator across posture changes and a Contents open/close.

## Phase 3: Facades and graduation

- [ ] [serial] r[facade_crates.set] Add `subwayrat/crates/subwayrat` and `iced/crates/rats-iced`, curate `meteorite/crates/meteorite`, add explicit root members, and add inventory rows with role `facade`.
- [ ] [parallel] r[facade_crates.set.scenario] An unlisted re-export-only package fails the inventory rail.
- [ ] [serial] r[facade_crates.reexport_only] Add the facade content rule to `cargo xtask hygiene`.
- [ ] [parallel] r[facade_crates.reexport_only.scenario] Probe `pub struct App;` in the `subwayrat` facade fails naming the item.
- [ ] [serial] r[facade_crates.graduation] Document the ladder in `docs/package-inventory.md` (new) and enforce monotone transitions, criteria, and facade minimum in `rats-verify`.
- [ ] [parallel] r[facade_crates.graduation.scenario] Under-evidenced `rat-table` promotion fails listing each unmet criterion; facade above member minimum fails.

## Phase 4: Closeout

- [ ] [serial] r[folio_adoption.authority] Update `mobile/folio/README.md`, `docs/mobile-applications.md`, and `docs/headless-component-contracts.md`. Verify: `cargo test -p ratcore -p iced-widgets -p rat-showcase`, `cargo fmt --check -p ratcore -p iced-widgets -p subwayrat -p rats-iced -p meteorite`, `cd mobile/folio/app && cargo test --locked`, `cargo xtask check iced-showcase hygiene downstream-authority mobile-folio`, and the Cairn gates.
