# Changelog

All notable changes to Ratcore are recorded here. The public-API baseline in
`public-api.tsv` is bound to this file's bytes; after any change run
`cargo xtask bless public-api` and record the change below.

## [Unreleased]

- Establish the `0.1.0` public-API baseline for the crates.io readiness rail.
- Record the package include list, MSRV, keywords, categories, license, and
  publication dossier.
- Expose leader-key shifted-character normalization for shared catalog dispatch.
- Add the shared scrubber drag model and caller-authored token contrast
  validation used by Folio's reading themes.
- Add the closed mounted-family PTY receipt schema, validation, and canonical
  field/scenario helpers used by the Core 10 PTY receipts.
- Add the closed Iced mounted-family receipt schema, validation, and canonical
  scenario helpers used by the Core 10 offscreen receipts.
- Add the `timeline_strip::TimelineStrip` public API for bounded timeline strip
  selection and navigation.

## [0.1.0] - 2026-12-07

- Initial `0.1.0` release candidate: renderer-neutral action, adapter,
  animation, arrangement, attention, calendar, catalog, chrome, docking,
  filter, headless, hierarchy, interaction, leader-key, palette, posture,
  prompt, query, search, task-slot, theme-token, tree, vault, viewport, and
  workspace-shell models shared by Subwayrat and Meteorite.
