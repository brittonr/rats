# Folio Rats Adoption Specification Delta

## Purpose

Makes Folio a real Rats consumer and extracts renderer-neutral primitives proven by Folio and a second in-repo consumer, without moving any Folio authority into Rats.

## ADDED Requirements

### Requirement: Folio depends on Rats

r[folio_adoption.dependency] `folio-reader` MUST depend on `ratcore` and `iced-widgets` by path, MUST remain a standalone Cargo workspace, and its Iced requirement MUST equal the root workspace's exact Iced pin.

#### Scenario: A divergent Folio Iced pin fails

r[folio_adoption.dependency.scenario]
- GIVEN `mobile/folio/app/Cargo.toml` names an Iced revision different from the root `Cargo.toml`
- WHEN the Iced boundary rail runs
- THEN it MUST fail naming both manifests and revisions.

### Requirement: Folio authority stays in Folio

r[folio_adoption.authority] EPUB parsing, text layout, narration, audio playback, Calibre and Bookshelf sync, SAF and folder I/O, and `library.json` persistence MUST remain in Folio; Ratcore and `iced-widgets` MUST NOT depend on `folio-engine` or name a Folio type, and shared primitives MUST receive values and return projections and typed intents that Folio commits.

#### Scenario: A Folio type in Ratcore is rejected

r[folio_adoption.authority.scenario]
- GIVEN a probe that imports `folio_engine::doc::Locator` into a Ratcore module
- WHEN `cargo xtask check downstream-authority` runs
- THEN it MUST fail naming the file and the downstream type.

### Requirement: Fold and hinge layout primitive

r[folio_adoption.posture_layout] Ratcore MUST provide a posture layout model that validates window size, optional fold bounds, fold orientation, and posture facts and returns single, spread, or tabletop projections with hinge-avoiding pane rectangles, and MUST reject fold bounds outside the window with a stable diagnostic.

#### Scenario: Tabletop keeps content above the hinge

r[folio_adoption.posture_layout.scenario]
- GIVEN a landscape window with a horizontal fold and a half-opened posture
- WHEN the layout is projected
- THEN content panes MUST lie above the fold, controls MUST lie below it, no pane MUST intersect the fold, and the same input MUST project identically in Folio and the `iced-showcase` fixture.

### Requirement: Back stack over modal frames

r[folio_adoption.back_stack] Ratcore MUST project a back stack from `ratcore::focus` `ModalFrame` entries that answers which surface a Back input closes as a typed caller-committed intent, and MUST NOT keep a second copy of open-surface state.

#### Scenario: Back closes the top surface only

r[folio_adoption.back_stack.scenario]
- GIVEN the reader with Contents open over it and Display open over Contents
- WHEN Back is pressed three times with each intent committed
- THEN Display, then Contents, then the reader MUST close in that order and the saved reading position MUST be unchanged.

### Requirement: Generation-guarded task slots

r[folio_adoption.task_slots] Ratcore MUST provide the generation-guarded task-slot contract now defined by `rat-showcase`'s `WorkRegistry`, both `rat-showcase` and Folio MUST consume it, and a completion for a non-current generation MUST be rejected as a typed stale outcome.

#### Scenario: A superseded catalog request is ignored

r[folio_adoption.task_slots.scenario]
- GIVEN a catalog fetch at generation 1 superseded by a fetch at generation 2
- WHEN `rats-sim` delivers generation 1's completion after generation 2's
- THEN the shelf MUST reflect only generation 2 and the trace MUST record a stale outcome for generation 1.

### Requirement: Contrast-checked reading themes

r[folio_adoption.reading_themes] Folio's Paper, Sepia, Night, and Black themes MUST be expressed as Ratcore theme tokens and MUST pass `ratcore::theme_tokens` contrast validation at every Folio text-contrast level.

#### Scenario: A low-contrast theme fails the build

r[folio_adoption.reading_themes.scenario]
- GIVEN a Sepia token change that drops body-text contrast below the validator threshold
- WHEN Folio's host tests run
- THEN a test MUST fail naming the theme, contrast level, token pair, and measured ratio.

### Requirement: Progress scrubber semantics

r[folio_adoption.scrubber] Ratcore MUST provide a scrubber model in which dragging produces preview positions without committing, release produces one typed commit intent, cancellation produces none, and a caller-declared secondary commit target (for Folio, narration when text and audio sync is on) receives only the release.

#### Scenario: Dragging never moves the page

r[folio_adoption.scrubber.scenario]
- GIVEN a book at 30% with text and audio sync on
- WHEN the user drags to 70%, back to 50%, and releases
- THEN the page and narration MUST stay at 30% during the drag and exactly one commit to 50% MUST be issued to each target on release.

### Requirement: Folio behavior is preserved

r[folio_adoption.behavior_parity] Each Folio cutover to a shared primitive MUST keep `mobile/folio/app` host tests passing and MUST NOT change the saved EPUB locator when layout, posture, panels, or theme change.

#### Scenario: Folding does not move the saved passage

r[folio_adoption.behavior_parity.scenario]
- GIVEN an open book with a saved locator
- WHEN posture changes flat → half-opened → flat and Contents opens and closes
- THEN the saved locator MUST be byte-identical before and after.
