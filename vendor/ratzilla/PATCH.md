# Vendored `ratzilla` 0.3.1 (one local patch)

This directory is an unmodified copy of the `ratzilla` 0.3.1 crate published on
crates.io except for the `DomBackend` lockstep fix described below. It is wired
in with `[patch.crates-io]` in the workspace `Cargo.toml`.

## Provenance

| Fact | Value |
| --- | --- |
| Crate | `ratzilla` 0.3.1 |
| Registry | crates.io |
| `.crate` sha256 | `d53309a50b2cfb9828d1ea653b77fc6d2fe08137b05e65aa070ab87630e35b49` |
| Upstream repository | https://github.com/ratatui/ratzilla |
| Upstream VCS revision | `5d1bff3a9d503ab875008bb10d7fa9103053c9b` (from `.cargo_vcs_info.json`) |
| Declared licence | `MIT OR Apache-2.0` (`Cargo.toml`; the packaged crate ships no `LICENSE` files) |

Refresh procedure: download the `ratzilla` 0.3.1 `.crate`, verify the sha256
above, unpack it here, and re-apply the patch hunk. When upstream releases a
fix, drop this directory and the `[patch.crates-io]` entry instead of
re-vendoring.

## Patch: keep the DOM grid and the terminal buffer in lockstep

File: `src/backend/dom.rs`.

Upstream 0.3.1 has two independent size sources:

- `Backend::size` returned the window estimate from `get_size()` (e.g.
  203x55 cells).
- `DomBackend::draw` re-measured the grid parent on the first draw after every
  resize event and reallocated `self.cells` for that measurement (e.g.
  93x28 = 2604 cells).

`ratatui::Terminal::draw` resizes its buffer from `Backend::size` *before*
calling `Backend::draw`, so the buffer stayed at 203x55 while the grid held
2604 cells. The first content coordinate in row 28 indexed
`self.cells[2604]` and panicked:

```
index out of bounds: the len is 2604 but the index is 2604
  at ratzilla-0.3.1/src/backend/dom.rs:321
```

The patch moves the measurement into `Backend::size` (called by
`Terminal::draw` before it resizes its buffer) and makes `draw` reuse that
measurement:

- `size` and `cell_size` became `Rc<RefCell<_>>` so `Backend::size(&self)` can
  cache a fresh measurement.
- New `DomBackend::sync_size` re-measures the cell size and the grid parent
  only while the backend is uninitialized, and returns the cached `Size`
  otherwise.
- `Backend::size` returns `sync_size()` instead of the window estimate.
- `Backend::draw` no longer re-measures; it rebuilds the grid and populates
  `cells` from the size that `size()` already returned to the terminal.
- `populate`, `window_size`, the cursor paths, `CellSized`, and mouse
  configuration read the shared fields.

Invariant after the patch: every draw pass has
`terminal buffer area == DomBackend::size() == self.size` and
`self.cells.len() == width * height`.

Upstream report text (not filed from this session; GitHub writes are out of
scope): "DomBackend reports a window-derived `size()` while allocating its
grid from the parent-derived measurement in `draw`, panicking with an
out-of-range cell index whenever the two differ."
