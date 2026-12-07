//! Shared terminal-state oracle, PTY driver, and integrity scenarios.
//!
//! The oracle is a deterministic reference interpreter. It is not a
//! libghostty-vt wrapper; `oracle::ghostty_vt_oracle` fails closed and names
//! the exact dependency that would supply that backend.

pub mod oracle;
pub mod pty;
