//! Reader controls and reflow handling for narration. The service owns playback.

use folio_engine::bookshelf;
use folio_engine::doc::Locator;
use folio_engine::sync::{SourceKind, SyncFolder};
use iced::widget::{column, container, row, rule};
use iced::{Element, Length, Task};
use ratcore::scrubber::{ScrubberInput, ScrubberIntent};
#[cfg(test)]
use ratcore::task_slots::SlotCompletion;
use ratcore::task_slots::{GenerationSlot, TaskGeneration};
use std::sync::{Arc, LazyLock, Mutex};
use std::sync::atomic::{AtomicBool, Ordering};

use super::{FolioReader, Message};
use crate::appearance::{self as ui, Control, Palette, TOUCH, caption, chip, control, heading};
use crate::listening::{Command, DownloadJob, Event, Mode, Play, Playback, SleepTimer, Timeline, chapter_title};
use crate::pack_client::{self, DownloadProgress};
use crate::reader_progress::{self, TrackKind};

#[derive(Default)]
struct AudioPositionState {
    slot: GenerationSlot,
    latest_anchor: Option<Locator>,
}

/// Generation-guarded latest-wins mailbox for process-wide narration position
/// requests.
///
/// A recreated Android activity shares this mailbox so queued events from the
/// audio service can never collide with or clobber a newer position request.
pub(crate) struct AudioPositionMailbox {
    state: Mutex<AudioPositionState>,
}

impl Default for AudioPositionMailbox {
    fn default() -> Self {
        Self::new()
    }
}

impl AudioPositionMailbox {
    /// Creates an empty generation-guarded position mailbox.
    #[must_use]
    pub(crate) fn new() -> Self {
        Self {
            state: Mutex::new(AudioPositionState::default()),
        }
    }

    /// Issues a monotonically increasing generation and records `anchor` as the
    /// latest-wins destination.
    pub(crate) fn request(&self, anchor: Locator) -> TaskGeneration {
        let mut guard = self
            .state
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let generation = guard.slot.issue();
        guard.latest_anchor = Some(anchor);
        generation
    }

    /// Returns the currently pending `(generation, anchor)` if one is live.
    #[cfg(test)]
    pub(crate) fn latest(&self) -> Option<(TaskGeneration, Locator)> {
        let guard = self
            .state
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        Some((guard.slot.current()?, guard.latest_anchor?))
    }

    /// Settles `generation` only if it matches the latest issued request.
    /// Stale completions are reported as [`SlotCompletion::Stale`] and leave
    /// the current pending anchor untouched.
    #[cfg(test)]
    pub(crate) fn complete(&self, generation: TaskGeneration) -> SlotCompletion {
        let mut guard = self
            .state
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let outcome = guard.slot.complete(generation);
        if matches!(outcome, SlotCompletion::Accepted { .. }) {
            guard.latest_anchor = None;
        }
        outcome
    }

    /// Cancels the active position generation, if any.
    #[cfg(test)]
    pub(crate) fn cancel(&self) -> Option<TaskGeneration> {
        let mut guard = self
            .state
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        guard.latest_anchor = None;
        guard.slot.cancel()
    }
}

/// The shell owns process-wide position identity so a recreated activity keeps
/// distinct generations while the service still holds queued events.
static POSITION_MAILBOX: LazyLock<AudioPositionMailbox> =
    LazyLock::new(AudioPositionMailbox::new);

fn request_audio_position(anchor: Locator) -> TaskGeneration {
    POSITION_MAILBOX.request(anchor)
}

#[cfg(target_os = "android")]
mod voice_actor {
    use std::sync::{LazyLock, Mutex, mpsc};

    use crate::Message;

    type Job = Box<dyn FnOnce() -> Message + Send>;

    struct LatestJobActor {
        latest: std::sync::Arc<Mutex<Option<Job>>>,
        notify: mpsc::SyncSender<()>,
    }

    impl LatestJobActor {
        fn spawn() -> Self {
            let latest: std::sync::Arc<Mutex<Option<Job>>> =
                std::sync::Arc::new(Mutex::new(None));
            let worker_latest = latest.clone();
            let (notify, rx) = mpsc::sync_channel::<()>(1);
            if let Err(error) = std::thread::Builder::new()
                .name("folio-voice-discovery".into())
                .spawn(move || {
                    while rx.recv().is_ok() {
                        loop {
                            let next = worker_latest
                                .lock()
                                .unwrap_or_else(|poisoned| poisoned.into_inner())
                                .take();
                            let Some(job) = next else { break };
                            crate::android::audio_result(job());
                        }
                    }
                })
            {
                log::warn!("Could not start voice discovery actor: {error}");
            }
            Self { latest, notify }
        }

        fn submit(&self, job: Job) {
            *self
                .latest
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner()) = Some(job);
            let _ = self.notify.try_send(());
        }
    }

    static ACTOR: LazyLock<LatestJobActor> = LazyLock::new(LatestJobActor::spawn);

    pub(super) fn submit(job: impl FnOnce() -> Message + Send + 'static) {
        ACTOR.submit(Box::new(job));
    }
}

fn megabytes(bytes: u64) -> f64 {
    bytes as f64 / (1024.0 * 1024.0)
}

fn chapter_time(ms: u64) -> String {
    let seconds = ms / 1000;
    format!("{}:{:02}", seconds / 60, seconds % 60)
}

fn seek_time(fraction: f32, duration_ms: u64) -> u64 {
    (f64::from(fraction.clamp(0.0, 1.0)) * duration_ms as f64).round() as u64
}

impl FolioReader {
    pub(super) fn selected_audio_voice(&self) -> &str {
        self.open
            .as_ref()
            .and_then(|open| self.library.settings.audio_choices.get(&open.file))
            .map(String::as_str)
            .filter(|voice| !voice.is_empty())
            .unwrap_or("system")
    }

    fn audio_speed(&self, voice: &str) -> f32 {
        self.library.settings.audio_speeds.get(voice).copied().unwrap_or(1.0)
    }

    fn voice_label<'a>(&'a self, id: &'a str) -> &'a str {
        self.listening.voices.iter().find(|voice| voice.id == id).map_or(
            if id == "system" { "Android voice" } else { id }, |voice| voice.label.as_str(),
        )
    }

    fn narrator(&self) -> (&str, Option<&str>) {
        let event = &self.listening.current;
        if self.playing_this_book() {
            let id = if event.voice.is_empty() { self.selected_audio_voice() } else { &event.voice };
            (self.voice_label(id), event.preparing_voice.as_deref().map(|id| self.voice_label(id)))
        } else {
            (self.voice_label(self.selected_audio_voice()), None)
        }
    }

    pub(super) fn audio_label(&self) -> &'static str {
        match self.playing_this_book() {
            true if self.listening.current.state == Playback::Loading => "Loading…",
            true if self.listening.current.state == Playback::Playing => "Playing",
            true if self.listening.current.state == Playback::Paused => "Paused",
            _ => "Listen",
        }
    }

    fn playing_this_book(&self) -> bool {
        self.listening.current.state.active() && self.same_audio_book()
    }

    pub(super) fn audio_timeline(&self) -> Option<Timeline> {
        let event = &self.listening.current;
        let timeline = event.timeline?;
        (self.listening.panel && !self.show_settings && self.same_audio_book()
            && self.listening.pending_position.is_none() && timeline.duration_ms > 0
            && event.state.active()).then_some(timeline)
    }

    pub(super) fn preview_audio_time(&mut self, fraction: f32) {
        if self.audio_timeline().is_some() {
            let _ = self.listening.scrubber.input(ScrubberInput::Preview(fraction));
        }
    }

    pub(super) fn finish_audio_time(&mut self, fraction: f32) {
        let Some(ScrubberIntent::Commit { fraction }) =
            self.listening.scrubber.input(ScrubberInput::Release(fraction))
        else {
            return;
        };
        if let Some(timeline) = self.audio_timeline() {
            self.listening.command(Command::SeekChapterTime {
                token: timeline.token, position_ms: seek_time(fraction, timeline.duration_ms),
            });
        }
    }

    fn retry_seek_token(&self) -> Option<u64> {
        let event = &self.listening.current;
        if event.state == Playback::Paused && self.same_audio_book()
            && self.listening.pending_position.is_none_or(|(request, _)| event.position_request == request.get())
        {
            event.retry_seek_token
        } else {
            None
        }
    }

    pub(super) fn retry_audio_seek(&mut self, token: u64) {
        if self.retry_seek_token() == Some(token) {
            self.listening.scrubber.cancel();
            self.listening.command(Command::RetrySeek { token });
        }
    }

    fn narrated_chapter(&self) -> Option<String> {
        if !self.playing_this_book() {
            return None;
        }
        let book = &self.open.as_ref()?.book;
        let spine = self.listening.current.spine?;
        let count = book.spine.len();
        if spine >= count {
            return None;
        }
        let number = spine + 1;
        Some(match chapter_title(book, spine) {
            Some(title) => format!("Chapter {number} of {count} · {title}"),
            None => format!("Chapter {number} of {count}"),
        })
    }

    fn can_skip_audio_chapter(&self, forward: bool) -> bool {
        let event = &self.listening.current;
        self.playing_this_book() && if forward { event.can_skip_next } else { event.can_skip_previous }
    }

    pub(super) fn skip_audio_chapter(&mut self, forward: bool) {
        if self.can_skip_audio_chapter(forward) {
            self.listening.command(Command::SkipChapter { forward });
        }
    }

    pub(super) fn restart_audio_sentence(&mut self) {
        if self.playing_this_book() && self.listening.current.can_restart_sentence {
            self.listening.command(Command::RestartSentence);
        }
    }

    pub(super) fn next_audio_sentence(&mut self) {
        if self.playing_this_book() && self.listening.current.can_advance_sentence {
            self.listening.command(Command::NextSentence);
        }
    }

    pub(super) fn previous_audio_sentence(&mut self) {
        if self.playing_this_book() && self.listening.current.can_go_back_sentence {
            self.listening.command(Command::PreviousSentence);
        }
    }

    fn same_audio_book(&self) -> bool {
        self.open
            .as_ref()
            .is_some_and(|open| self.listening.current.file == open.file)
    }

    pub(super) fn listen_at(&mut self, tapped: Option<Locator>, switch: bool) {
        let Some(open) = self.open.as_ref() else { return };
        let active = self.playing_this_book();
        let anchor = tapped
            .or_else(|| (switch && active).then(|| self.listening.target()).flatten())
            .or_else(|| self.display_anchor());
        let Some(anchor) = anchor else { return };
        let voice = self.selected_audio_voice().to_owned();
        let mut command = Play {
            file: open.file.clone(),
            cover: self.library.entry(&open.file).and_then(|entry| entry.cover.clone()),
            spine: anchor.spine,
            block: anchor.position.block,
            offset: anchor.position.offset,
            speed: self.audio_speed(&voice),
            voice,
            server: self.library.settings.audio_server.clone(),
            position_request: 0,
        };
        if !switch || !active {
            self.listening.mode = Mode::Follow;
            if cfg!(any(target_os = "android", test)) {
                command.position_request = self
                    .listening
                    .request_position(anchor, request_audio_position(anchor).get());
                self.listening.current = Event {
                    state: Playback::Loading,
                    file: command.file.clone(),
                    voice: command.voice.clone(),
                    position_request: command.position_request,
                    ..Event::default()
                };
                self.listening.panel = false;
                self.listening.scrubber.cancel();
                self.reader_controls = false;
            }
            self.listening.command(Command::Play(command));
        } else {
            // The service retains the old engine until the new voice is ready.
            self.listening.command(Command::Switch(command));
        }
        self.listening.pick = false;
    }

    pub(super) fn set_audio_speed(&mut self, speed: f32) {
        let voice = self.selected_audio_voice().to_owned();
        let speed = speed.clamp(0.65, 2.0);
        if self.playing_this_book() {
            self.listening.command(Command::Speed {
                file: self.listening.current.file.clone(), voice: voice.clone(), speed,
            });
        }
        self.update_settings(|settings| {
            settings.audio_speeds.insert(voice, speed);
        });
    }

    pub(super) fn set_audio_voice(&mut self, voice: String) {
        if voice != "system" && !folio_engine::audio::valid_id(&voice) {
            return;
        }
        let Some(open) = self.open.as_ref() else { return };
        let file = open.file.clone();
        self.update_settings(|settings| {
            settings.audio_choices.insert(file, voice);
        });
        if self.playing_this_book() {
            // Selecting the audible voice can cancel a switch still in flight.
            self.listen_at(None, true);
        }
    }

    pub(super) fn set_audio_server(&mut self, input: &str) {
        let input = input.trim();
        let address = if input.is_empty() {
            String::new()
        } else {
            match bookshelf::address(input) {
                Ok(address) => address.base.trim_end_matches("/folio/audio").to_owned(),
                Err(error) => {
                    self.listening.notice = error;
                    return;
                }
            }
        };
        self.listening.discovery = self.listening.discovery.wrapping_add(1);
        self.update_settings(|settings| settings.audio_server = address);
        self.listening.notice = "Use Find server voices to check this book".into();
    }

    pub(super) fn find_audio_voices(&mut self, remote: bool) -> Task<Message> {
        let server = if remote {
            self.library.settings.audio_server.clone()
        } else {
            String::new()
        };
        self.load_audio_voices(server, false)
    }

    pub(super) fn linked_audio_source(&self, filter: impl Fn(SourceKind) -> bool) -> Option<(&SyncFolder, &str)> {
        let file = &self.open.as_ref()?.file;
        self.library.sources.iter().filter(|source| filter(source.kind)).find_map(|source| {
            source.files.iter().find_map(|(path, record)| {
                (record.local == *file && !record.removed && !record.unreadable).then_some((source, path.as_str()))
            })
        })
    }

    pub(super) fn find_catalog_voices(&mut self) -> Task<Message> {
        if !self.library.settings.audio_server.is_empty() {
            return Task::none();
        }
        let Some((source, _)) = self.linked_audio_source(|kind| kind != SourceKind::Folder) else {
            return Task::none();
        };
        self.load_audio_voices(source.tree.clone(), true)
    }

    fn load_audio_voices(&mut self, server: String, connect: bool) -> Task<Message> {
        let Some(open) = self.open.as_ref() else {
            return Task::none();
        };
        let file = self.library.book_path(&open.file);
        let spine = self.display_anchor().expect("book is open").spine;
        let root = self.root.clone();
        self.listening.discovery = self.listening.discovery.wrapping_add(1);
        let id = self.listening.discovery;
        let find = move || {
            let voices = pack_client::voices(&root, &file, &server, spine).unwrap_or_else(|error| pack_client::Voices {
                choices: Vec::new(),
                problem: Some(error.to_string()),
            });
            let connected = (connect && voices.problem.is_none()).then_some(server);
            Message::VoicesLoaded(id, voices, connected)
        };
        #[cfg(target_os = "android")]
        {
            voice_actor::submit(find);
            Task::none()
        }
        #[cfg(not(target_os = "android"))]
        Task::perform(async move { find() }, |message| message)
    }

    pub(super) fn audio_voices_loaded(&mut self, id: u64, voices: pack_client::Voices, server: Option<String>) {
        if id != self.listening.discovery || self.open.is_none() {
            return;
        }
        if let Some(server) = &server
            && (!self.library.settings.audio_server.is_empty()
                || self.linked_audio_source(|kind| kind != SourceKind::Folder).is_none_or(|(source, _)| &source.tree != server))
        {
            return;
        }
        self.listening.voices = voices.choices;
        if let Some(problem) = voices.problem {
            self.listening.notice = problem;
        } else if let Some(server) = server {
            self.update_settings(|settings| settings.audio_server = server);
            self.listening.notice = "Connected to the catalog's audio server. Choose a voice for this book.".into();
        }
    }

    pub(super) fn start_audio_download(&mut self) -> Task<Message> {
        let Some(open) = self.open.as_ref() else {
            return Task::none();
        };
        let voice = self.selected_audio_voice().to_owned();
        if voice == "system" {
            self.listening.notice = "The Android voice already runs on this device.".into();
            return Task::none();
        }
        if !folio_engine::audio::valid_id(&voice) {
            return Task::none();
        }
        let server = self.library.settings.audio_server.clone();
        if server.is_empty() {
            self.listening.notice = "Set an audio server before downloading a voice.".into();
            return Task::none();
        }
        let file = open.file.clone();
        let chapter_count = open.book.spine.len();
        let book = self.library.book_path(&file);
        if let Some(previous) = self.listening.download.take() {
            previous.cancel.store(true, Ordering::Relaxed);
        }
        let id = self.listening.download_serial.wrapping_add(1);
        self.listening.download_serial = id;
        let cancel = Arc::new(AtomicBool::new(false));
        self.listening.download = Some(DownloadJob {
            id,
            file: file.clone(),
            voice: voice.clone(),
            cancel: cancel.clone(),
            progress: DownloadProgress {
                note: "Checking the audio pack…".into(),
                ..DownloadProgress::default()
            },
        });
        self.listening.notice = format!("Downloading {voice} for offline listening…");
        let root = self.root.clone();
        #[cfg(target_os = "android")]
        {
            let worker_cancel = cancel.clone();
            std::thread::spawn(move || {
                let result = pack_client::download(
                    &root,
                    &book,
                    &server,
                    &voice,
                    chapter_count,
                    &worker_cancel,
                    |progress| crate::android::audio_result(Message::AudioDownload(id, progress)),
                );
                crate::android::audio_result(Message::AudioDownloadDone(
                    id,
                    result.map_err(|error| error.to_string()),
                ));
            });
            Task::none()
        }
        #[cfg(not(target_os = "android"))]
        {
            let host_cancel = cancel.clone();
            Task::perform(
                async move {
                    let result = pack_client::download(
                        &root,
                        &book,
                        &server,
                        &voice,
                        chapter_count,
                        &host_cancel,
                        |_| {},
                    );
                    (id, result.map_err(|error| error.to_string()))
                },
                |(id, result)| Message::AudioDownloadDone(id, result),
            )
        }
    }

    pub(super) fn cancel_audio_download(&mut self) {
        if let Some(job) = &self.listening.download {
            job.cancel.store(true, Ordering::Relaxed);
            self.listening.notice = "Stopping offline download…".into();
        }
    }

    pub(super) fn remove_audio_download(&mut self, voice: String) -> Task<Message> {
        let Some(open) = self.open.as_ref() else {
            return Task::none();
        };
        if voice == "system" || !folio_engine::audio::valid_id(&voice) {
            return Task::none();
        }
        let file = open.file.clone();
        if self
            .listening
            .download
            .as_ref()
            .is_some_and(|job| job.file == file && job.voice == voice)
            && let Some(job) = self.listening.download.take()
        {
            job.cancel.store(true, Ordering::Relaxed);
        }
        self.listening.notice = format!("Removing downloaded audio for {voice}…");
        let root = self.root.clone();
        let book = self.library.book_path(&file);
        #[cfg(target_os = "android")]
        {
            let file_for_result = file.clone();
            let voice_for_result = voice.clone();
            std::thread::spawn(move || {
                let result = pack_client::remove(&root, &book, &voice);
                crate::android::audio_result(Message::AudioRemoved(
                    file_for_result,
                    voice_for_result,
                    result.map_err(|error| error.to_string()),
                ));
            });
            Task::none()
        }
        #[cfg(not(target_os = "android"))]
        Task::perform(
            async move {
                let result = pack_client::remove(&root, &book, &voice);
                (file, voice, result.map_err(|error| error.to_string()))
            },
            |(file, voice, result)| Message::AudioRemoved(file, voice, result),
        )
    }

    pub(super) fn audio_download_progress(&mut self, id: u64, progress: DownloadProgress) {
        if let Some(job) = self.listening.download.as_mut()
            && job.id == id
        {
            job.progress = progress;
        }
    }

    pub(super) fn audio_download_done(
        &mut self,
        id: u64,
        result: Result<DownloadProgress, String>,
    ) -> Task<Message> {
        let Some(job) = self.listening.download.as_ref().filter(|job| job.id == id) else {
            return Task::none();
        };
        let (file, voice) = (job.file.clone(), job.voice.clone());
        self.listening.download = None;
        if self.open.as_ref().is_none_or(|open| open.file != file) {
            return Task::none();
        }
        let note = match result {
            Err(error) => format!("Offline download failed: {error}"),
            Ok(progress) if progress.complete => format!(
                "Downloaded {voice} for offline listening ({:.1} MB).",
                megabytes(progress.bytes_present)
            ),
            Ok(progress) if !progress.note.is_empty() => progress.note,
            Ok(progress) => format!(
                "Saved {:.1} MB of offline audio; tap Download again to continue.",
                megabytes(progress.bytes_present)
            ),
        };
        if self.selected_audio_voice() == voice {
            self.listening.notice = note;
        }
        self.find_audio_voices(false)
    }

    pub(super) fn audio_removed(
        &mut self,
        file: String,
        voice: String,
        result: Result<u64, String>,
    ) -> Task<Message> {
        if self.open.as_ref().is_none_or(|open| open.file != file) {
            return Task::none();
        }
        let note = match result {
            Ok(bytes) => format!(
                "Removed downloaded audio for {voice} ({:.1} MB).",
                megabytes(bytes)
            ),
            Err(error) => format!("Could not remove downloaded audio: {error}"),
        };
        if self.selected_audio_voice() == voice {
            self.listening.notice = note;
        }
        self.find_audio_voices(false)
    }

    /// Returns whether the audio service, not the reader, owns the checkpoint.
    pub(super) fn navigate_audio(&mut self, anchor: Locator) -> bool {
        self.listening.pick = false;
        if !self.playing_this_book() {
            return false;
        }
        if !self.library.settings.audio_link_text {
            if self.listening.mode == Mode::Reading {
                return false;
            }
            self.listening.mode = Mode::Browse;
            return true;
        }
        if self.listening.mode != Mode::Reading {
            self.listening.mode = Mode::Follow;
        }
        if self.listening.target() != Some(anchor) {
            let position_request = self
                .listening
                .request_position(anchor, request_audio_position(anchor).get());
            let open = self.open.as_ref().expect("this book is playing");
            self.listening.command(Command::Seek {
                file: open.file.clone(), spine: anchor.spine,
                block: anchor.position.block, offset: anchor.position.offset, position_request,
            });
        }
        true
    }

    pub(super) fn toggle_audio_link(&mut self) {
        let enabled = !self.library.settings.audio_link_text;
        self.update_settings(|settings| settings.audio_link_text = enabled);
        if self.library.settings.audio_link_text && self.listening.mode == Mode::Browse
            && let Some(anchor) = self.display_anchor()
        {
            self.navigate_audio(anchor);
        }
    }

    pub(super) fn open_narration(&mut self) {
        let event = &self.listening.current;
        if !event.state.active() || event.file.is_empty() {
            return;
        }
        if !self.same_audio_book() {
            let file = event.file.clone();
            self.open_book(&file);
            if !self.same_audio_book() {
                return;
            }
        }
        self.listening.mode = Mode::Follow;
        self.listening.panel = false;
        self.listening.scrubber.cancel();
        self.listening.pick = false;
        self.show_toc = false;
        self.show_settings = false;
        self.reader_controls = false;
        self.progress.cancel();
        self.follow_audio();
    }

    pub(super) fn read_after_listening(&mut self) {
        if !self.playing_this_book() {
            return;
        }
        self.listening.panel = false;
        self.listening.scrubber.cancel();
        self.reader_controls = false;
        self.listening.mode = Mode::Handoff;
        let event = &self.listening.current;
        let already_settled = event.state == Playback::Paused && !event.seeking
            && event.retry_seek_token.is_none() && self.listening.pending_position.is_none();
        // A transport command can be in flight even if the last event was paused.
        self.listening.command(Command::ReadHere { file: event.file.clone() });
        if already_settled {
            self.finish_audio_handoff();
        }
    }

    fn finish_audio_handoff(&mut self) {
        if self.same_audio_book()
            && let Some(anchor) = self.listening.current.visible_locator()
        {
            self.show_toc = false;
            self.show_settings = false;
            self.show_locator(anchor);
        }
        self.reload_library();
        self.listening.cancel_position();
        self.listening.mode = Mode::Reading;
    }

    pub(super) fn audio_event(&mut self, event: Event) {
        let requested = self.listening.pending_position.map(|(_, anchor)| anchor);
        let requested = requested.filter(|_| self.same_audio_book());
        if !self.listening.accept(&event) {
            return;
        }
        // The token survives part rollover, not a new chapter, voice or seek.
        if event.timeline.map(|time| time.token) != self.listening.current.timeline.map(|time| time.token) {
            self.listening.scrubber.cancel();
        }
        if !event.error.is_empty() {
            self.listening.notice.clone_from(&event.error);
            self.status.clone_from(&event.error);
        }
        if event.state.active()
            && (event.file != self.listening.current.file
                || (event.state == Playback::Playing
                    && self.listening.current.state == Playback::Paused
                    && self.listening.mode == Mode::Reading))
        {
            // A recreated Activity is able to attach to the existing service.
            self.listening.mode = Mode::Follow;
        }
        self.listening.current = event;
        if self.listening.mode == Mode::Handoff
            && !self.listening.current.seeking
            && matches!(
                self.listening.current.state,
                Playback::Paused | Playback::Stopped | Playback::Error
            )
        {
            self.finish_audio_handoff();
        } else if self.listening.current.state.active() {
            self.follow_audio();
        } else {
            self.reload_library();
            self.listening.mode = Mode::Reading;
            // A failed seek must not discard the reader's explicit destination.
            if self.listening.current.state == Playback::Error
                && let Some(anchor) = requested
                && self.open.as_ref().is_some_and(|open| open.spread.contains(anchor))
            {
                self.finish_navigation(anchor);
            }
        }
    }

    pub(super) fn display_anchor(&self) -> Option<Locator> {
        let open = self.open.as_ref()?;
        let audible = if self.playing_this_book()
            && (self.listening.mode == Mode::Follow
                || self.listening.mode == Mode::Reading && self.library.settings.audio_link_text)
        {
            self.listening.target()
        } else { None };
        audible.or_else(|| self.library.entry(&open.file).and_then(|entry| entry.locator))
            .filter(|anchor| open.spread.contains(*anchor))
            .or_else(|| self.current_locator())
    }

    pub(super) fn follow_audio(&mut self) {
        if self.listening.mode != Mode::Follow || !self.same_audio_book() {
            return;
        }
        if let Some(anchor) = self.listening.target() {
            self.show_locator(anchor);
        }
    }

    pub(super) fn show_locator(&mut self, anchor: Locator) {
        if self.open.as_ref().is_some_and(|open| !open.spread.contains(anchor)) {
            self.place_locator(anchor);
        }
    }

    pub(super) fn narration_range(&self, file: &str, spine: usize, block: usize) -> Option<std::ops::Range<usize>> {
        let event = &self.listening.current;
        if event.file == file
            && event.state.active()
            && self.listening.mode != Mode::Reading
            && self.listening.pending_position.is_none()
            && event.spine == Some(spine)
            && event.block == Some(block)
        {
            event.highlight()
        } else {
            None
        }
    }

    pub(super) fn audio_panel(&self, colors: Palette) -> Element<'_, Message> {
        let active = self.playing_this_book();
        let selected = self.selected_audio_voice();
        let speed = self.audio_speed(selected);
        let event = &self.listening.current;
        let retry = self.retry_seek_token();
        let timeline = self.audio_timeline();
        let (label, action) = if let Some(token) = retry {
            ("Retry seek", Message::RetryAudioSeek(token))
        } else {
            match event.state {
                Playback::Loading | Playback::Playing if active => ("Pause", Message::PauseListening),
                Playback::Paused if active && (self.listening.mode != Mode::Reading || event.continuation_interrupted) => {
                    ("Resume", Message::ResumeListening)
                }
                _ => ("Listen here", Message::ListenHere),
            }
        };
        let voice = self.listening.voices.iter().find(|voice| voice.id == selected);
        let (narrator, preparing) = self.narrator();
        let mut transport = row![control(colors, Control::Primary, label).on_press(action)].spacing(8);
        if active {
            transport = transport
                .push(control(colors, Control::Outline, "Restart sentence")
                    .on_press_maybe(event.can_restart_sentence.then_some(Message::RestartAudioSentence)))
                .push(control(colors, Control::Outline, "Read here").on_press(Message::ReadHere))
                .push(control(colors, Control::Quiet, "Stop").on_press(Message::StopListening));
        }
        let mut deck = column![
            caption(narrator, colors),
            heading(self.current_title(), 23.0, colors),
            transport.wrap(),
        ].spacing(8);
        if let Some(chapter) = self.narrated_chapter() {
            deck = deck.push(container(caption(chapter, colors).wrapping(iced::widget::text::Wrapping::WordOrGlyph))
                .max_height(40).width(Length::Fill).clip(true));
        }
        if active {
            deck = deck.push(row![
                control(colors, Control::Outline, "Previous sentence")
                    .on_press_maybe(event.can_go_back_sentence.then_some(Message::PreviousAudioSentence)),
                control(colors, Control::Outline, "Next sentence")
                    .on_press_maybe(event.can_advance_sentence.then_some(Message::NextAudioSentence)),
            ].spacing(8).wrap());
            let skip = |label, forward| control(colors, Control::Outline, label).on_press_maybe(
                self.can_skip_audio_chapter(forward).then_some(Message::SkipAudioChapter { forward }),
            );
            deck = deck.push(row![skip("Previous chapter", false), skip("Next chapter", true)].spacing(8).wrap());
        }
        deck = deck.push(control(colors, Control::Quiet, "Tap a sentence to listen").on_press(Message::PickSentence));
        if active {
            if retry.is_some() {
                deck = deck.push(caption(if timeline.is_some() {
                    "Audio was interrupted. Retry the seek or choose another time."
                } else {
                    "Audio was interrupted. Retry the seek or choose another passage."
                }, colors));
            } else if event.continuation_interrupted {
                deck = deck.push(caption("Audio was interrupted. Resume to retry.", colors));
            } else if event.state == Playback::Loading || event.seeking {
                deck = deck.push(caption("Preparing audio…", colors));
            } else if event.paused_at_chapter_end {
                deck = deck.push(caption("Paused at chapter end", colors));
            }
            if let Some(voice) = preparing {
                let notice = if event.paused_at_chapter_end {
                    format!("Switching to {voice} on resume")
                } else if event.seeking || retry.is_some() {
                    format!("Switching to {voice} after the seek")
                } else {
                    format!("Preparing {voice}…")
                };
                deck = deck.push(caption(notice, colors));
            } else if !event.switch_error.is_empty() {
                deck = deck.push(caption(format!("Could not switch voice: {}", event.switch_error), colors));
            }
        }
        if !self.listening.notice.is_empty() {
            deck = deck.push(caption(self.listening.notice.as_str(), colors));
        }
        let deck = container(deck).padding(16).width(Length::Fill).style(move |_| colors.card(14.0));
        let sleep_option = |label, timer| {
            let selected = active && self.listening.current.sleep_timer == timer;
            let kind = if selected { Control::Selected } else { Control::Outline };
            control(colors, kind, label).on_press_maybe(active.then_some(Message::AudioSleep(timer)))
        };
        let mut timing = column![
            heading("Playback", 18.0, colors),
            chip(colors, "Sync text and audio", self.library.settings.audio_link_text, Message::ToggleAudioLink),
            caption(if self.library.settings.audio_link_text {
                "Page turns and jumps move narration to the new passage."
            } else {
                "Browse without moving narration. Follow audio returns to the spoken passage."
            }, colors),
            row![
                control(colors, Control::Outline, "−").on_press(Message::AudioSpeed(speed - 0.1)).width(TOUCH).padding(0),
                container(caption(format!("Speed {speed:.2}×"), colors)).center_x(108),
                control(colors, Control::Outline, "+").on_press(Message::AudioSpeed(speed + 0.1)).width(TOUCH).padding(0),
            ].spacing(6).align_y(iced::alignment::Vertical::Center),
        ].spacing(8);
        if active && !event.voice.is_empty() && event.voice != selected {
            timing = timing.push(caption(format!("Speed applies to {}", self.voice_label(selected)), colors));
        }
        let timing = timing.push(caption("Sleep timer", colors)).push(row![
            sleep_option("15 min", SleepTimer::Min15), sleep_option("30 min", SleepTimer::Min30),
            sleep_option("End of chapter", SleepTimer::ChapterEnd), sleep_option("Off", SleepTimer::Off),
        ].spacing(8).wrap());
        let mut voices = column![heading("Voices for this book", 18.0, colors)].spacing(8);
        if self.listening.voices.is_empty() {
            voices = voices.push(chip(colors, "Android voice", selected == "system", Message::AudioVoice("system".into())));
        }
        for voice in &self.listening.voices {
            let checked = selected == voice.id;
            let title = if checked { format!("✓ {}", voice.label) } else { voice.label.clone() };
            let mut card = column![chip(colors, title, checked, Message::AudioVoice(voice.id.clone())),
                caption(voice.status.as_str(), colors),
            ].spacing(6);
            if let Some(coverage) = voice.chapter_coverage {
                card = card.push(caption(format!("This chapter: {coverage}% narrated"), colors));
            }
            for value in [&voice.licence, &voice.attribution] {
                if !value.is_empty() { card = card.push(caption(value.as_str(), colors)); }
            }
            if voice.bytes > 0 {
                let label = if voice.imported { "Imported pack" } else if voice.offline { "Downloaded for offline" } else { "On this device" };
                card = card.push(caption(format!("{label} · {:.1} MB · {} parts", megabytes(voice.bytes), voice.parts), colors));
            }
            if voice.removable {
                card = card.push(control(colors, Control::Quiet, "Remove downloaded audio")
                    .on_press(Message::RemoveAudioDownload(voice.id.clone())));
            }
            voices = voices.push(container(card).padding(12).width(Length::Fill).style(move |_| colors.card(12.0)));
        }
        if !self.library.settings.audio_voice.is_empty() && self.library.settings.audio_voice != selected {
            voices = voices.push(control(colors, Control::Outline, "Use default for this book")
                .on_press(Message::AudioVoice(self.library.settings.audio_voice.clone())));
        }
        let current_file = self.open.as_ref().map(|book| book.file.as_str());
        let job = self.listening.download.as_ref().filter(|job| Some(job.file.as_str()) == current_file && job.voice == selected);
        let mut offline = column![heading("Offline audio", 18.0, colors)].spacing(8);
        if selected == "system" {
            offline = offline.push(caption("The Android voice is generated on this device; no Folio download is needed.", colors));
        } else if voice.is_some_and(|voice| voice.imported) {
            offline = offline.push(caption("This imported pack is already on this device.", colors));
        } else if let Some(job) = job {
            let download = &job.progress;
            let fraction = download.bytes_present as f32 / download.bytes_total.max(1) as f32;
            offline = offline.push(ui::progress(fraction, colors)).push(caption(format!(
                "{:.1} of {:.1} MB · {} of {} parts", megabytes(download.bytes_present),
                megabytes(download.bytes_total), download.parts_present, download.parts_total,
            ), colors));
            if !download.note.is_empty() { offline = offline.push(caption(download.note.as_str(), colors)); }
            offline = offline.push(control(colors, Control::Outline, "Cancel download").on_press(Message::CancelAudioDownload));
        } else if !self.library.settings.audio_server.is_empty() {
            offline = offline.push(control(colors, Control::Primary, "Download for offline").on_press(Message::StartAudioDownload))
                .push(caption("Saves the available parts of this voice without changing any imported packs.", colors));
        } else {
            offline = offline.push(caption("Set an audio server to download this voice.", colors));
        }
        let mut sources = row![
            control(colors, Control::Outline, "Import local audio pack").on_press(Message::ImportAudio),
            control(colors, Control::Outline, "Set audio server").on_press(Message::PromptAudioServer),
            control(colors, Control::Quiet, "Set as default").on_press(Message::AudioDefault),
        ].spacing(8);
        if cfg!(target_os = "android") && self.linked_audio_source(|kind| kind == SourceKind::Folder).is_some() {
            sources = sources.push(control(colors, Control::Outline, "Import audio from sync folder").on_press(Message::ImportFolderAudio));
        }
        if !self.library.settings.audio_server.is_empty() {
            sources = sources.push(control(colors, Control::Outline, "Find server voices").on_press(Message::FindVoices));
        } else if self.linked_audio_source(|kind| kind != SourceKind::Folder).is_some() {
            sources = sources.push(control(colors, Control::Outline, "Find audio on linked catalog").on_press(Message::FindCatalogVoices));
        }
        let divider = || rule::horizontal(1).style(move |_| colors.divider());
        let mut panel = column![ui::panel_header("Listen", "Done", Message::ToggleAudio, colors), divider()];
        // Keep the timeline outside the scroller so it stays available even on the tabletop deck.
        if let Some(time) = timeline {
            let preview = self.listening.scrubber.preview();
            let elapsed = preview.map_or(time.position_ms, |fraction| seek_time(fraction, time.duration_ms));
            let label = if preview.is_some() { "Jump to" } else { "Chapter time" };
            let rail = reader_progress::track(
                TrackKind::Chapter,
                time.position_ms.min(time.duration_ms) as f32 / time.duration_ms as f32,
                &self.listening.scrubber,
                colors,
            );
            panel = panel.push(container(column![
                row![caption(label, colors).width(Length::Fill),
                    caption(format!("{} / {}", chapter_time(elapsed), chapter_time(time.duration_ms)), colors)
                        .color(colors.accent),
                ],
                // Keep the end thumbs clear of Android's Back gesture strips.
                container(rail).padding([0, 24]),
            ]).padding([8, 16])).push(divider());
        }
        panel.push(ui::scroll(container(column![
            deck, timing, divider(), voices, divider(), offline, sources.wrap(),
            caption("Folio downloads server audio only when you choose that voice for a book.", colors),
        ].spacing(16)).padding(16), colors)).height(Length::Fill).width(Length::Fill).into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use folio_engine::doc::TextPosition;
    use folio_engine::library::Library;

    #[test]
    fn listen_names_the_service_narrator_until_a_paused_switch_settles() {
        let root = crate::tests::root("paused-narrator-switch");
        let mut reader = FolioReader::new(root.clone());
        reader.set_viewport(425.0, 720.0, None);
        reader.open("sample.epub");
        reader.listening.voices = vec![pack_client::VoiceChoice {
            id: "juniper".into(), label: "Fixture · Juniper".into(), ..Default::default()
        }];
        let paused: Event = serde_json::from_str(r#"{
            "state":"paused", "file":"sample.epub", "voice":"system", "spine":0, "block":1, "start":0
        }"#).unwrap();
        reader.audio_event(paused.clone());
        let anchor = reader.display_anchor();
        reader.set_audio_voice("juniper".into());
        assert_eq!(reader.selected_audio_voice(), "juniper");
        assert_eq!(reader.narrator(), ("Android voice", None), "selection does not commit the switch");

        let preparing: Event = serde_json::from_str(r#"{
            "state":"paused", "file":"sample.epub", "voice":"system", "preparing_voice":"juniper",
            "spine":0, "block":1, "start":0
        }"#).unwrap();
        reader.audio_event(preparing.clone());
        assert_eq!(reader.narrator(), ("Android voice", Some("Fixture · Juniper")));
        reader.audio_event(Event { file: "other.epub".into(), ..preparing.clone() });
        assert_eq!(reader.narrator(), ("Fixture · Juniper", None), "another book's preparation is not shown here");

        reader.audio_event(preparing);
        reader.audio_event(paused.clone());
        assert_eq!(reader.narrator(), ("Android voice", None), "cancellation retains the narrator");
        reader.audio_event(Event { voice: "juniper".into(), ..paused });
        assert_eq!(reader.narrator(), ("Fixture · Juniper", None));
        assert_eq!(reader.audio_label(), "Paused");
        assert_eq!(reader.display_anchor(), anchor);
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn chapter_time_drag_commits_once_and_discards_a_replaced_timeline() {
        let root = crate::tests::root("chapter-time");
        let mut reader = FolioReader::new(root.clone());
        reader.set_viewport(425.0, 720.0, None);
        reader.open("sample.epub");
        reader.listening.panel = true;
        let time = Timeline { token: 14, position_ms: 800, duration_ms: 40_000 };
        let playing = Event {
            state: Playback::Playing, file: "sample.epub".into(), voice: "lantern".into(),
            spine: Some(0), block: Some(1), start: Some(0), end: Some(15), timeline: Some(time),
            ..Default::default()
        };
        reader.audio_event(playing.clone());
        let saved = std::fs::read(root.join("library.json")).unwrap();
        let anchor = reader.display_anchor();

        let _ = reader.update(Message::PreviewAudioTime(0.25));
        let buffering = Timeline { position_ms: 2_000, ..time };
        reader.audio_event(Event { state: Playback::Loading, timeline: Some(buffering), ..playing.clone() });
        assert_eq!(reader.audio_timeline(), Some(buffering), "loading a part must not hide the track");
        assert_eq!(reader.listening.scrubber.preview(), Some(0.25));
        assert_eq!(reader.display_anchor(), anchor);
        assert!(reader.listening.commands.is_empty());
        let _ = reader.update(Message::FinishAudioTime(0.75));
        let _ = reader.update(Message::FinishAudioTime(0.75));
        assert!(matches!(reader.listening.commands.as_slice(),
            [Command::SeekChapterTime { token: 14, position_ms: 30_000 }]));
        // Neither preview nor release moves the reader before the service confirms the target.
        assert_eq!(reader.display_anchor(), anchor);
        assert_eq!(std::fs::read(root.join("library.json")).unwrap(), saved);

        reader.listening.commands.clear();
        let _ = reader.update(Message::PreviewAudioTime(0.5));
        let paused = Event { state: Playback::Paused, ..playing };
        reader.audio_event(Event { timeline: Some(Timeline { token: 15, ..time }), spine: Some(1), ..paused.clone() });
        let _ = reader.update(Message::FinishAudioTime(0.25));
        assert!(reader.listening.commands.is_empty(), "a stale drag must not move the new chapter");
        let _ = reader.update(Message::PreviewAudioTime(0.5));
        let _ = reader.update(Message::CancelProgress);
        let _ = reader.update(Message::FinishAudioTime(1.0));
        assert!(reader.listening.commands.is_empty());

        reader.audio_event(Event { voice: "system".into(), timeline: None, ..paused });
        let _ = reader.update(Message::PreviewAudioTime(1.0));
        let _ = reader.update(Message::FinishAudioTime(1.0));
        assert!(reader.listening.commands.is_empty(), "Android voice has no chapter timeline");
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn linked_page_scrub_previews_then_commits_once_to_page_and_narration() {
        let root = crate::tests::root("linked-page-scrub");
        let mut reader = FolioReader::new(root.clone());
        reader.set_viewport(425.0, 720.0, None);
        reader.open("sample.epub");
        reader.seek_progress(0.3);
        let page = reader.current_locator().unwrap();
        let saved = std::fs::read(root.join("library.json")).unwrap();
        reader.audio_event(Event {
            state: Playback::Paused,
            file: "sample.epub".into(),
            voice: "system".into(),
            spine: Some(page.spine),
            block: Some(page.position.block),
            start: Some(page.position.offset),
            ..Event::default()
        });
        let _ = reader.update(Message::ToggleReaderControls);
        assert_eq!(reader.display_anchor(), Some(page));
        assert!(reader.listening.commands.is_empty());

        let _ = reader.update(Message::PreviewProgress(0.7));
        assert_eq!(reader.progress.preview(), Some(0.7));
        let _ = reader.update(Message::PreviewProgress(0.5));
        assert_eq!(reader.progress.preview(), Some(0.5));
        assert_eq!(reader.current_locator(), Some(page), "the page stays at 30%");
        assert_eq!(reader.display_anchor(), Some(page), "narration stays at 30%");
        assert!(reader.listening.commands.is_empty(), "dragging must not seek narration");
        assert_eq!(std::fs::read(root.join("library.json")).unwrap(), saved);

        let _ = reader.update(Message::FinishProgress(0.5));
        let committed = reader.display_anchor().unwrap();
        assert_ne!(committed, page);
        let open = reader.open.as_ref().unwrap();
        assert!((open.progress_at(committed) - 0.5).abs() < 0.02);
        let [Command::Seek { spine, block, offset, .. }] = reader.listening.commands.as_slice()
        else {
            panic!("release must seek the narration exactly once");
        };
        assert_eq!(
            (*spine, *block, *offset),
            (committed.spine, committed.position.block, committed.position.offset)
        );
        let _ = reader.update(Message::FinishProgress(0.5));
        assert_eq!(reader.listening.commands.len(), 1, "a second release commits nothing");

        let _ = reader.update(Message::PreviewProgress(0.9));
        let _ = reader.update(Message::CancelProgress);
        let _ = reader.update(Message::FinishProgress(0.9));
        assert_eq!(reader.display_anchor(), Some(committed));
        assert_eq!(reader.listening.commands.len(), 1, "cancel commits no target");
        assert_eq!(std::fs::read(root.join("library.json")).unwrap(), saved);
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn retry_seek_is_bound_to_the_failed_load_and_book() {
        let root = crate::tests::root("retry-seek");
        let mut reader = FolioReader::new(root.clone());
        reader.set_viewport(425.0, 720.0, None);
        reader.open("sample.epub");
        reader.listening.panel = true;
        let timeline = Timeline { token: 14, position_ms: 2_000, duration_ms: 40_000 };
        let failed = Event {
            state: Playback::Paused, file: "sample.epub".into(), voice: "lantern".into(),
            spine: Some(0), block: Some(1), start: Some(0), timeline: Some(timeline), retry_seek_token: Some(22),
            ..Default::default()
        };
        reader.audio_event(failed.clone());
        let checkpoint = std::fs::read(root.join("library.json")).unwrap();
        let anchor = reader.display_anchor();
        assert_eq!(reader.audio_timeline(), Some(timeline), "failure must still allow another scrub");

        reader.audio_event(Event { retry_seek_token: Some(23), ..failed.clone() });
        let _ = reader.update(Message::RetryAudioSeek(22));
        assert!(reader.listening.commands.is_empty(), "an old button cannot retry a newer failed seek");
        let _ = reader.update(Message::RetryAudioSeek(23));
        assert!(matches!(reader.listening.commands.as_slice(), [Command::RetrySeek { token: 23 }]));
        assert_eq!(reader.display_anchor(), anchor);
        assert_eq!(std::fs::read(root.join("library.json")).unwrap(), checkpoint);

        reader.listening.commands.clear();
        reader.audio_event(Event { retry_seek_token: None, ..failed.clone() });
        let _ = reader.update(Message::RetryAudioSeek(23));
        assert!(reader.listening.commands.is_empty(), "a settled seek cannot be retried");
        reader.audio_event(Event { file: "other.epub".into(), ..failed });
        let _ = reader.update(Message::RetryAudioSeek(22));
        assert!(reader.listening.commands.is_empty(), "another book cannot use the retry control");
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn interrupted_linked_jump_keeps_the_selected_text_until_audio_is_ready() {
        let root = crate::tests::root("linked-retry");
        let mut reader = FolioReader::new(root.clone());
        reader.set_viewport(425.0, 720.0, None);
        reader.open("sample.epub");
        let spoken = Event {
            state: Playback::Paused, file: "sample.epub".into(), voice: "lantern".into(),
            spine: Some(0), block: Some(1), start: Some(0), ..Default::default()
        };
        reader.audio_event(spoken.clone());
        let checkpoint = std::fs::read(root.join("library.json")).unwrap();
        let _ = reader.update(Message::Jump(1));
        let target = reader.display_anchor().unwrap();
        assert_eq!(target.spine, 1);
        let [Command::Seek { position_request, .. }] = reader.listening.commands.as_slice()
        else { panic!("the chapter jump must request a linked audio seek") };
        let request = *position_request;
        reader.listening.commands.clear();
        reader.audio_event(Event { position_request: request, seeking: true, ..spoken.clone() });
        assert_eq!(reader.display_anchor(), Some(target), "Pause during the load must not move the text back");
        reader.audio_event(Event { position_request: request, retry_seek_token: Some(40), ..spoken.clone() });
        assert_eq!(reader.display_anchor(), Some(target));
        assert_eq!(std::fs::read(root.join("library.json")).unwrap(), checkpoint);
        let _ = reader.update(Message::RetryAudioSeek(40));
        assert!(matches!(reader.listening.commands.as_slice(), [Command::RetrySeek { token: 40 }]));

        let confirmed = Event { position_request: request, spine: Some(1), start: Some(2), ..spoken };
        reader.audio_event(confirmed.clone());
        assert_eq!(reader.display_anchor(), confirmed.locator());
        assert!(reader.listening.pending_position.is_none());
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn read_here_returns_to_the_confirmed_cue_after_an_abandoned_seek() {
        let root = crate::tests::root("read-handoff-seek");
        let mut reader = FolioReader::new(root.clone());
        reader.set_viewport(425.0, 720.0, None);
        reader.open("sample.epub");
        let chapter = reader.open.as_ref().unwrap().book.chapter(0, true).unwrap();
        let sentence = folio_engine::audio::sentences(&chapter).into_iter().find(|line| line.start > 0).unwrap();
        let confirmed = Locator { spine: 0, position: TextPosition { block: sentence.block, offset: sentence.start } };
        reader.edit_library(|library| library.record_position("sample.epub", confirmed, 0.25));
        let previous = Event {
            state: Playback::Paused, file: "sample.epub".into(), voice: "lantern".into(),
            spine: Some(0), block: Some(sentence.block), start: Some(sentence.start), ..Default::default()
        };
        reader.audio_event(previous.clone());
        let saved = std::fs::read(root.join("library.json")).unwrap();
        let _ = reader.update(Message::Jump(1));
        let (position_request, target) = reader.listening.pending_position.unwrap();
        let in_flight = Event { position_request: position_request.get(), seeking: true, ..previous };
        reader.audio_event(in_flight.clone());
        let _ = reader.update(Message::ReadHere);
        reader.audio_event(in_flight.clone());
        assert_eq!(reader.listening.mode, Mode::Handoff, "a pending pause event is not the handoff");
        assert!(reader.open.as_ref().unwrap().spread.contains(target));

        reader.audio_event(Event { state: Playback::Stopped, seeking: false, ..in_flight });
        assert_eq!(reader.listening.mode, Mode::Reading);
        assert_eq!(reader.display_anchor(), Some(confirmed));
        assert_eq!(std::fs::read(root.join("library.json")).unwrap(), saved);
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn opening_narration_from_the_shelf_uses_the_live_passage_without_a_seek() {
        let root = crate::tests::root("open-narration");
        let mut reader = FolioReader::new(root.clone());
        reader.set_viewport(425.0, 720.0, None);
        let saved = std::fs::read(root.join("library.json")).unwrap();
        let paused = Event {
            state: Playback::Paused, file: "sample.epub".into(), voice: "system".into(),
            spine: Some(1), block: Some(1), start: Some(2), end: Some(16), ..Default::default()
        };
        reader.audio_event(paused.clone());
        assert!(reader.open.is_none());
        let _ = reader.update(Message::OpenNarration);
        assert_eq!(reader.display_anchor(), paused.locator());
        assert_eq!(reader.listening.current.state, Playback::Paused);
        assert!(reader.listening.commands.is_empty());
        assert_eq!(std::fs::read(root.join("library.json")).unwrap(), saved);

        let _ = reader.update(Message::CloseBook);
        reader.audio_event(Event { state: Playback::Stopped, ..paused });
        let _ = reader.update(Message::OpenNarration);
        assert!(reader.open.is_none(), "a stopped session cannot reopen its old book");
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn linked_scrub_ignores_superseded_audio_and_follows_the_confirmed_cue() {
        let root = crate::tests::root("linked-scrub");
        let mut reader = FolioReader::new(root.clone());
        reader.set_viewport(425.0, 720.0, None);
        reader.open("sample.epub");
        let spoken = Event {
            state: Playback::Paused, file: "sample.epub".into(), voice: "system".into(),
            spine: Some(0), block: Some(1), start: Some(0), end: Some(15), ..Default::default()
        };
        reader.audio_event(spoken.clone());
        let before = reader.display_anchor();
        let saved = std::fs::read(root.join("library.json")).unwrap();
        let _ = reader.update(Message::ToggleReaderControls);
        let _ = reader.update(Message::PreviewProgress(0.99));
        assert_eq!(reader.display_anchor(), before);
        assert!(reader.listening.commands.is_empty());
        let _ = reader.update(Message::FinishProgress(0.99));
        let target = reader.display_anchor().unwrap();
        assert_eq!(target.spine, 1);
        let [Command::Seek { spine, block, offset, position_request, .. }] = reader.listening.commands.as_slice()
        else { panic!("released scrub must seek once") };
        assert_eq!((*spine, *block, *offset), (1, target.position.block, target.position.offset));
        let id = *position_request;
        reader.audio_event(spoken.clone());
        assert_eq!(reader.display_anchor(), Some(target), "late cue must not pull text back");
        assert_eq!(std::fs::read(root.join("library.json")).unwrap(), saved, "UI must not race the audio checkpoint");

        let confirmed = Event {
            position_request: id, spine: Some(1), block: Some(1), start: Some(2), end: Some(16), ..spoken
        };
        reader.audio_event(confirmed.clone());
        assert_eq!(reader.display_anchor(), confirmed.locator());
        assert_eq!(reader.narration_range("sample.epub", 1, 1), Some(2..16));

        // Advancing audio is not a reader gesture and must never send a seek back.
        reader.listening.commands.clear();
        let progressed = Event { state: Playback::Playing, spine: Some(0), ..confirmed };
        reader.audio_event(progressed.clone());
        assert_eq!(reader.display_anchor(), progressed.locator());
        assert!(reader.listening.commands.is_empty());
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn browsing_does_not_publish_a_page_start_over_narration() {
        let root = std::env::temp_dir().join(format!("folio-listen-handoff-{}", std::process::id()));
        let mut reader = FolioReader::new(root.clone());
        reader.open("sample.epub");
        let _ = reader.update(Message::ToggleAudioLink);
        let open = reader.open.as_ref().unwrap();
        let chapter = open.book.chapter(0, true).unwrap();
        let sentence = folio_engine::audio::sentences(&chapter)
            .into_iter()
            .find(|sentence| sentence.start > 0)
            .unwrap();
        let anchor = Locator {
            spine: 0,
            position: TextPosition {
                block: sentence.block,
                offset: sentence.start,
            },
        };
        reader.edit_library(|library| library.record_position("sample.epub", anchor, 0.25));
        reader.audio_event(Event {
            state: Playback::Playing,
            file: "sample.epub".into(),
            voice: "system".into(),
            spine: Some(anchor.spine),
            block: Some(anchor.position.block),
            start: Some(anchor.position.offset),
            end: Some(sentence.end),
            ..Event::default()
        });
        let _ = reader.update(Message::Next);
        assert_eq!(reader.listening.mode, Mode::Browse);
        assert_eq!(
            Library::load(&root).unwrap().entry("sample.epub").unwrap().locator,
            Some(anchor)
        );
        let before = std::fs::read(root.join("library.json")).unwrap();
        let _ = reader.update(Message::ToggleReaderControls);
        let _ = reader.update(Message::PreviewProgress(0.5));
        let _ = reader.update(Message::FinishProgress(1.0));
        assert_eq!(reader.current_locator().unwrap().spine, 1);
        assert!(reader.listening.commands.is_empty());
        assert_eq!(std::fs::read(root.join("library.json")).unwrap(), before);
        assert_eq!(reader.listening.current.locator(), Some(anchor));
        let _ = reader.update(Message::ReadHere);
        reader.audio_event(Event {
            state: Playback::Paused,
            ..reader.listening.current.clone()
        });
        let _ = reader.update(Message::FontSize(4));
        assert_eq!(reader.listening.mode, Mode::Reading);
        assert!(reader.open.as_ref().unwrap().spread.contains(anchor));
        assert_eq!(
            Library::load(&root).unwrap().entry("sample.epub").unwrap().locator,
            Some(anchor)
        );
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn audio_position_mailbox_enforces_latest_wins_and_rejects_stale_generations() {
        let mailbox = AudioPositionMailbox::new();
        assert_eq!(mailbox.latest(), None);

        let first_anchor = Locator {
            spine: 0,
            position: TextPosition {
                block: 1,
                offset: 10,
            },
        };
        let second_anchor = Locator {
            spine: 2,
            position: TextPosition {
                block: 4,
                offset: 20,
            },
        };

        let gen1 = mailbox.request(first_anchor);
        assert_eq!(mailbox.latest(), Some((gen1, first_anchor)));

        // Issuing a second request supersedes the first (latest-wins).
        let gen2 = mailbox.request(second_anchor);
        assert!(gen2.get() > gen1.get());
        assert_eq!(mailbox.latest(), Some((gen2, second_anchor)));

        // Stale completion for gen1 is rejected and does NOT clear gen2.
        assert_eq!(
            mailbox.complete(gen1),
            SlotCompletion::Stale {
                generation: gen1,
                current: Some(gen2),
            }
        );
        assert_eq!(mailbox.latest(), Some((gen2, second_anchor)));

        // Current completion for gen2 is accepted and clears the slot.
        assert_eq!(
            mailbox.complete(gen2),
            SlotCompletion::Accepted { generation: gen2 }
        );
        assert_eq!(mailbox.latest(), None);

        // Cancelling clears a live request and rejects subsequent stale completion.
        let gen3 = mailbox.request(first_anchor);
        assert_eq!(mailbox.cancel(), Some(gen3));
        assert_eq!(mailbox.latest(), None);
        assert_eq!(
            mailbox.complete(gen3),
            SlotCompletion::Stale {
                generation: gen3,
                current: None,
            }
        );
    }

    #[test]
    fn audio_position_mailbox_issues_unique_generations_across_threads() {
        let mailbox = Arc::new(AudioPositionMailbox::new());
        let anchor = Locator {
            spine: 0,
            position: TextPosition {
                block: 0,
                offset: 0,
            },
        };
        let mut issued: Vec<u64> = std::thread::scope(|scope| {
            let handles: Vec<_> = (0..4)
                .map(|_| {
                    let mailbox = mailbox.clone();
                    scope.spawn(move || {
                        (0..32)
                            .map(|_| mailbox.request(anchor).get())
                            .collect::<Vec<_>>()
                    })
                })
                .collect();
            handles
                .into_iter()
                .flat_map(|handle| handle.join().unwrap())
                .collect()
        });
        issued.sort_unstable();
        issued.dedup();
        assert_eq!(issued.len(), 128);
    }
}
