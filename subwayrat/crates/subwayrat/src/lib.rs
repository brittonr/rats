//! Curated facade over the Subwayrat terminal widget crates.
//!
//! Every child re-export is a `public-library` member of this stack. The
//! facade defines no types, functions, traits, or macros.

pub use rat_agenda;
pub use rat_backlinks;
pub use rat_branches;
pub use rat_canvas;
pub use rat_capture;
pub use rat_chrome;
pub use rat_datepicker;
pub use rat_diff;
pub use rat_editor;
pub use rat_fuzzy;
pub use rat_glyph;
pub use rat_image;
#[cfg(not(target_arch = "wasm32"))]
pub use rat_inline;
pub use rat_keymap;
pub use rat_layers;
pub use rat_leaderkey;
pub use rat_markdown;
pub use rat_nodegraph;
pub use rat_outline;
pub use rat_ratzilla;
pub use rat_scrolltile;
pub use rat_selection;
pub use rat_spinner;
pub use rat_splat;
pub use rat_spreadsheet;
pub use rat_streaming;
pub use rat_table;
pub use rat_tags;
pub use rat_tree;
pub use rat_widgets;

#[cfg(feature = "typst")]
pub use rat_typst;
