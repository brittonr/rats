//! Folio's pure EPUB engine, extracted from `~/git/epub-gpui/rust` (Apache-2.0).
//!
//! - [`book`], [`xhtml`], [`css`], [`doc`]: EPUB container and XHTML -> reflowable blocks.
//! - [`audio`]: listen mode: sentence segmentation and timed-narration manifests.
//! - [`cfi`]: reading positions as EPUB CFIs, the format a bookshelf browser reader saves.
//! - [`library`]: imported books, reading positions, bookmarks, and settings on disk.
//! - [`sync`]: what to fetch from a folder and how positions merge (pure logic).
//! - [`bookshelf`], [`calibre`], [`catalog`], [`headless`]: OPDS sync and the position-only
//!   path used when the UI is closed.
//!
//! The GPUI UI and Android JNI bridge from Folio are intentionally not part of this crate.
#![cfg_attr(test, allow(clippy::expect_used, clippy::unwrap_used, clippy::panic))]

pub mod audio;
pub mod book;
pub mod bookshelf;
pub mod calibre;
pub mod catalog;
pub mod cfi;
pub mod css;
pub mod doc;
pub mod headless;
pub mod library;
pub mod sync;
pub mod xhtml;
