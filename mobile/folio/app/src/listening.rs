//! Separate the visible reading cursor from the service's audible cursor.

use folio_engine::doc::{Locator, TextPosition};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use std::sync::atomic::AtomicBool;

#[cfg(any(test, target_os = "android"))]
mod bridge;
#[cfg(target_os = "android")]
pub use bridge::{checkpoint, prepare, valid_file};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Playback {
    Loading,
    Playing,
    Paused,
    #[default]
    Stopped,
    Error,
}

impl Playback {
    pub fn active(self) -> bool {
        matches!(self, Self::Loading | Self::Playing | Self::Paused)
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct Event {
    pub state: Playback,
    pub file: String,
    pub voice: String,
    pub spine: Option<usize>,
    pub block: Option<usize>,
    pub start: Option<usize>,
    pub end: Option<usize>,
    pub word_start: Option<usize>,
    pub word_end: Option<usize>,
    pub error: String,
}

impl Event {
    pub fn locator(&self) -> Option<Locator> {
        Some(Locator {
            spine: self.spine?,
            position: TextPosition {
                block: self.block?,
                offset: self.start?,
            },
        })
    }

    pub fn highlight(&self) -> Option<std::ops::Range<usize>> {
        let start = self.start?;
        let end = self.end?;
        match (self.word_start, self.word_end) {
            (Some(a), Some(b)) if start <= a && a < b && b <= end => Some(a..b),
            _ if start < end => Some(start..end),
            _ => None,
        }
    }
}

#[derive(Debug, Serialize)]
#[serde(tag = "cmd", rename_all = "snake_case")]
pub enum Command {
    Play(Play),
    Switch(Play),
    Pause,
    Resume,
    Stop,
    Sleep { minutes: u32 },
    Speed { speed: f32 },
}

#[derive(Debug, Serialize)]
pub struct Play {
    pub file: String,
    pub spine: usize,
    pub block: usize,
    pub offset: usize,
    pub voice: String,
    pub server: String,
    pub speed: f32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Mode {
    #[default]
    Reading,
    Follow,
    Browse,
    Handoff,
}

#[derive(Default)]
pub struct Listening {
    pub current: Event,
    pub mode: Mode,
    pub panel: bool,
    pub pick: bool,
    pub notice: String,
    pub commands: Vec<Command>,
    pub voices: Vec<crate::pack_client::VoiceChoice>,
    pub discovery: u64,
    /// The one explicit offline download this process is running, if any.
    pub download: Option<DownloadJob>,
    pub download_serial: u64,
}

pub struct DownloadJob {
    pub id: u64,
    pub file: String,
    pub voice: String,
    pub cancel: Arc<AtomicBool>,
    pub progress: crate::pack_client::DownloadProgress,
}

impl Listening {
    pub fn protects(&self, file: &str) -> bool {
        self.current.file == file && self.current.state.active() && self.mode != Mode::Reading
    }

    pub fn browse(&mut self, file: &str) {
        self.pick = false;
        if self.protects(file) {
            self.mode = Mode::Browse;
        }
    }

    pub fn command(&mut self, command: Command) {
        if cfg!(target_os = "android") {
            self.commands.push(command);
        } else {
            self.notice = "Playback is available in Folio for Android".into();
        }
    }
}
