//! Android shell integration: mailbox, JNI entrypoints, GPU blitter, and event loop.

#[cfg(target_os = "android")]
mod app;
#[cfg(target_os = "android")]
mod blit;
#[cfg(target_os = "android")]
mod bridge_calls;
#[cfg(target_os = "android")]
mod handler;
#[cfg(target_os = "android")]
mod jni;
mod mailbox;

#[cfg(target_os = "android")]
pub use app::android_main;
#[cfg(target_os = "android")]
pub use jni::*;
#[cfg(target_os = "android")]
pub(crate) use mailbox::{audio_result, wake_reader};
