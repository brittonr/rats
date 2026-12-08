//! Shared terminal-state oracle, PTY driver, and integrity scenarios.
//!
//! The oracle is a deterministic reference interpreter. It is not a
//! libghostty-vt wrapper; `oracle::ghostty_vt_oracle` fails closed unless the
//! opt-in `ghostty-vt` feature selects the pinned libghostty-vt 0.2.2 backend.

#[cfg(feature = "ghostty-vt")]
pub mod ghostty;
pub mod oracle;
pub mod pty;
