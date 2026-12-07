//! Separate the visible reading cursor from the service's audible cursor.

use folio_engine::book::Book;
use folio_engine::doc::{Locator, TextPosition};
use ratcore::task_slots::TaskGeneration;
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use std::sync::atomic::AtomicBool;

#[cfg(any(test, target_os = "android"))]
mod bridge;
#[cfg(target_os = "android")]
pub use bridge::{checkpoint, prepare, valid_file};

/// Chapter skips address spine items, not fragments within an item.
pub(crate) fn chapter_title(book: &Book, spine: usize) -> Option<&str> {
    let (mut title, mut ambiguous) = (None, false);
    for entry in book.toc.iter().filter(|entry| entry.spine == spine) {
        let label = entry.label.trim();
        if label.is_empty() {
            continue;
        }
        if entry.fragment.is_none() {
            return Some(label);
        }
        ambiguous |= title.replace(label).is_some();
    }
    title.filter(|_| !ambiguous)
}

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

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum SleepTimer {
    #[default]
    Off,
    Min15,
    Min30,
    ChapterEnd,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
pub struct Timeline {
    pub token: u64,
    pub position_ms: u64,
    pub duration_ms: u64,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct Event {
    pub state: Playback,
    pub position_request: u64,
    pub file: String,
    pub voice: String,
    pub preparing_voice: Option<String>,
    pub switch_error: String,
    pub spine: Option<usize>,
    pub block: Option<usize>,
    pub start: Option<usize>,
    pub end: Option<usize>,
    pub word_start: Option<usize>,
    pub word_end: Option<usize>,
    pub timeline: Option<Timeline>,
    pub sleep_timer: SleepTimer,
    pub paused_at_chapter_end: bool,
    pub can_skip_previous: bool,
    pub can_skip_next: bool,
    pub can_restart_sentence: bool,
    pub can_advance_sentence: bool,
    pub can_go_back_sentence: bool,
    pub seeking: bool,
    pub retry_seek_token: Option<u64>,
    pub continuation_interrupted: bool,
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

    pub fn visible_locator(&self) -> Option<Locator> {
        let mut anchor = self.locator()?;
        if let Some(range) = self.highlight() {
            anchor.position.offset = range.start;
        }
        Some(anchor)
    }
}

#[derive(Debug, Serialize)]
#[serde(tag = "cmd", rename_all = "snake_case")]
pub enum Command {
    Play(Play),
    Switch(Play),
    Seek { file: String, spine: usize, block: usize, offset: usize, position_request: u64 },
    SeekChapterTime { token: u64, position_ms: u64 },
    RetrySeek { token: u64 },
    SkipChapter { forward: bool },
    RestartSentence,
    NextSentence,
    PreviousSentence,
    Pause,
    ReadHere { file: String },
    Resume,
    Stop,
    Sleep { timer: SleepTimer },
    Speed { file: String, voice: String, speed: f32 },
}

#[derive(Debug, Serialize)]
pub struct Play {
    pub file: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cover: Option<String>,
    pub spine: usize,
    pub block: usize,
    pub offset: usize,
    pub voice: String,
    pub server: String,
    pub speed: f32,
    pub position_request: u64,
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
    pub pending_position: Option<(TaskGeneration, Locator)>,
    pub mode: Mode,
    pub panel: bool,
    pub time_preview: Option<f32>,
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
    /// Records a position request identity supplied by the application shell.
    ///
    /// The shell owns the process-wide generation source so a recreated
    /// activity keeps distinct identities while the service still has queued
    /// events. A zero identity is not a generation and clears the pending slot.
    pub fn request_position(&mut self, target: Locator, request: u64) -> u64 {
        self.pending_position = TaskGeneration::from_wire(request).map(|request| (request, target));
        request
    }

    pub fn target(&self) -> Option<Locator> {
        self.pending_position.map(|(_, target)| target).or_else(|| self.current.visible_locator())
    }

    pub fn accept(&mut self, event: &Event) -> bool {
        if let Some((request, _)) = self.pending_position
            && event.position_request != request.get()
            && !(event.position_request == 0 && event.state == Playback::Error && event.file.is_empty())
        {
            return false;
        }
        // Keep an explicit text destination visible through a recoverable seek.
        // The service's event still describes the last confirmed narration cue.
        let waiting = event.state == Playback::Loading
            || (event.state == Playback::Paused && (event.seeking || event.retry_seek_token.is_some()));
        if !waiting {
            self.pending_position = None;
        }
        true
    }

    /// Cancels the pending position request and its generation.
    pub fn cancel_position(&mut self) {
        self.pending_position = None;
    }

    pub fn command(&mut self, command: Command) {
        if cfg!(any(target_os = "android", test)) {
            self.commands.push(command);
        } else {
            self.notice = "Playback is available in Folio for Android".into();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_shell_supplies_position_identity_and_a_zero_identity_is_empty() {
        let target = Locator { spine: 2, position: TextPosition { block: 3, offset: 4 } };
        let mut listening = Listening::default();
        assert_eq!(listening.request_position(target, 41), 41);
        assert_eq!(
            listening.pending_position,
            Some((TaskGeneration::from_wire(41).expect("positive generation"), target))
        );
        listening.cancel_position();
        assert!(listening.pending_position.is_none());
        assert_eq!(listening.request_position(target, 0), 0);
        assert!(listening.pending_position.is_none());
    }
}
