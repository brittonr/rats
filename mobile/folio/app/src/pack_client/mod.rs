//! Opt-in audio pack discovery, validation and caching. No EPUB bytes leave the app.

#[cfg_attr(test, allow(dead_code))]
mod actor;
pub mod offline;
mod playback;
mod request;
mod types;

/// A per-book budget for explicitly downloaded audio. Streaming cache may grow
/// past this over time, but "Download for offline" stops at the budget instead
/// of filling the phone.
pub const MAX_OFFLINE_BYTES: u64 = 512 * 1024 * 1024;
pub const MAX_OFFLINE_PARTS: usize = 2048;

#[cfg(target_os = "android")]
pub(crate) use request::RequestLane;
pub(crate) use request::Ticket;

#[cfg(target_os = "android")]
pub use playback::import;
#[cfg(any(target_os = "android", test))]
pub use playback::{Need, Start, prepare};
pub use offline::{DownloadProgress, download, remove};
#[cfg(any(target_os = "android", test))]
pub(crate) use types::playback_transport_interrupted;
pub use types::{VoiceChoice, Voices, voices};

#[cfg(test)]
mod tests;
