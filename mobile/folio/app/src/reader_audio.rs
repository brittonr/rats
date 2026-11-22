//! Reader controls and reflow handling for narration. The service owns playback.

use folio_engine::bookshelf;
use folio_engine::doc::{Locator, TextPosition};
use folio_engine::sync::{SourceKind, SyncFolder};
use iced::widget::{button, column, row, scrollable, text};
use iced::{Color, Element, Length, Task};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use super::{FolioReader, Message, OpenBook};
use crate::listening::{Command, DownloadJob, Event, Mode, Play, Playback};
use crate::pack_client::{self, DownloadProgress};

fn megabytes(bytes: u64) -> f64 {
    bytes as f64 / (1024.0 * 1024.0)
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

    pub(super) fn audio_label(&self) -> &'static str {
        match self.playing_this_book() {
            true if self.listening.current.state == Playback::Loading => "Loading audio…",
            true if self.listening.current.state == Playback::Playing => "Listening",
            true if self.listening.current.state == Playback::Paused => "Audio paused",
            _ => "Audio",
        }
    }

    fn playing_this_book(&self) -> bool {
        self.listening.current.state.active() && self.same_audio_book()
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
            .or_else(|| (switch && active).then(|| self.listening.current.locator()).flatten())
            .or_else(|| {
                let anchor = self.library.entry(&open.file)?.locator?;
                (anchor.spine == open.chapter && self.page_contains(open, anchor.position)).then_some(anchor)
            })
            .or_else(|| self.current_locator());
        let Some(anchor) = anchor else { return };
        let voice = self.selected_audio_voice().to_owned();
        let command = Play {
            file: open.file.clone(),
            spine: anchor.spine,
            block: anchor.position.block,
            offset: anchor.position.offset,
            speed: self.audio_speed(&voice),
            voice,
            server: self.library.settings.audio_server.clone(),
        };
        if !switch || !active {
            self.listening.mode = Mode::Follow;
            if cfg!(target_os = "android") {
                self.listening.current = Event {
                    state: Playback::Loading,
                    file: command.file.clone(),
                    voice: command.voice.clone(),
                    ..Event::default()
                };
                self.listening.panel = false;
            }
            self.listening.command(Command::Play(command));
        } else {
            // The service retains the old engine until the new voice is ready.
            self.listening.notice = format!("Preparing {}…", command.voice);
            self.listening.command(Command::Switch(command));
        }
        self.listening.pick = false;
    }

    pub(super) fn set_audio_speed(&mut self, speed: f32) {
        let voice = self.selected_audio_voice().to_owned();
        let speed = speed.clamp(0.65, 2.0);
        if self.playing_this_book() && self.listening.current.voice == voice {
            self.listening.command(Command::Speed { speed });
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
        if self.playing_this_book() && self.selected_audio_voice() != self.listening.current.voice {
            self.listen_at(None, true);
        } else {
            self.listening.notice = "Voice selected for this book".into();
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
        let spine = open.chapter;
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
            std::thread::spawn(move || crate::android::audio_result(find()));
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
        {
            if let Some(job) = self.listening.download.take() {
                job.cancel.store(true, Ordering::Relaxed);
            }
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
        if !self.open.as_ref().is_some_and(|open| open.file == file) {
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
        if !self.open.as_ref().is_some_and(|open| open.file == file) {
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

    pub(super) fn detach_audio(&mut self) {
        if let Some(open) = &self.open {
            self.listening.browse(&open.file);
        }
    }

    pub(super) fn read_after_listening(&mut self) {
        if !self.same_audio_book() {
            return;
        }
        self.listening.panel = false;
        self.listening.mode = Mode::Handoff;
        if self.listening.current.state == Playback::Paused {
            self.finish_audio_handoff();
        } else {
            self.listening.command(Command::Pause);
        }
    }

    fn finish_audio_handoff(&mut self) {
        if self.same_audio_book()
            && let Some(anchor) = self.listening.current.locator()
        {
            self.show_toc = false;
            self.show_settings = false;
            self.show_locator(anchor);
        }
        self.reload_library();
        self.listening.mode = Mode::Reading;
    }

    pub(super) fn audio_event(&mut self, event: Event) {
        if !event.error.is_empty() {
            self.listening.notice.clone_from(&event.error);
            self.status.clone_from(&event.error);
        } else if self.listening.current.voice != event.voice && event.state == Playback::Playing {
            self.listening.notice.clear();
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
        }
    }

    fn page_contains(&self, open: &OpenBook, anchor: TextPosition) -> bool {
        let target = self.page_of_position(&open.blocks, anchor);
        (open.page..open.page + self.page_step()).contains(&target)
    }

    pub(super) fn display_anchor(&self) -> Option<Locator> {
        let open = self.open.as_ref()?;
        let stored = self.library.entry(&open.file).and_then(|entry| entry.locator);
        stored.filter(|anchor| anchor.spine == open.chapter && self.page_contains(open, anchor.position))
            .or_else(|| self.current_locator())
    }

    pub(super) fn follow_audio(&mut self) {
        if self.listening.mode != Mode::Follow || !self.same_audio_book() {
            return;
        }
        if let Some(mut anchor) = self.listening.current.locator() {
            if let Some(word) = self.listening.current.highlight() {
                anchor.position.offset = word.start;
            }
            self.show_locator(anchor);
        }
    }

    pub(super) fn show_locator(&mut self, anchor: Locator) {
        let Some(open) = self.open.as_ref() else { return };
        if anchor.spine == open.chapter && self.page_contains(open, anchor.position) {
            return;
        }
        if open.chapter != anchor.spine {
            self.load_chapter(anchor.spine, 0);
        }
        let Some(open) = self.open.as_ref().filter(|open| open.chapter == anchor.spine) else {
            return;
        };
        let target = self.page_of_position(&open.blocks, anchor.position);
        let step = self.page_step();
        if let Some(open) = self.open.as_mut() {
            open.page = target / step * step;
        }
    }

    pub(super) fn narration_range(&self, open: &OpenBook, block: usize) -> Option<std::ops::Range<usize>> {
        let event = &self.listening.current;
        if event.file == open.file
            && event.state.active()
            && self.listening.mode != Mode::Reading
            && event.spine == Some(open.chapter)
            && event.block == Some(block)
        {
            event.highlight()
        } else {
            None
        }
    }

    pub(super) fn audio_panel(&self, foreground: Color, muted: Color) -> Element<'_, Message> {
        let active = self.playing_this_book();
        let selected = self.selected_audio_voice();
        let speed = self.audio_speed(selected);
        let transport = match self.listening.current.state {
            Playback::Loading if active => button("Loading…"),
            Playback::Playing if active => button("Pause").on_press(Message::PauseListening),
            Playback::Paused if active && self.listening.mode != Mode::Reading => {
                button("Resume").on_press(Message::ResumeListening)
            }
            _ => button("Listen here").on_press(Message::ListenHere),
        };
        let mut controls = row![transport.padding(6)].spacing(8);
        if active {
            controls = controls
                .push(button("Read here").on_press(Message::ReadHere).padding(6))
                .push(button("Stop").on_press(Message::StopListening).padding(6));
        }
        let mut voices = column![].spacing(6);
        if self.listening.voices.is_empty() {
            voices = voices.push(
                button("Android voice")
                    .on_press(Message::AudioVoice("system".into()))
                    .padding(6),
            );
        }
        for voice in &self.listening.voices {
            let checked = if selected == voice.id { "✓ " } else { "" };
            let mut card = column![
                button(text(format!("{checked}{} · {}", voice.label, voice.status)))
                    .padding(6)
                    .on_press(Message::AudioVoice(voice.id.clone()))
            ]
            .spacing(4);
            if let Some(coverage) = voice.chapter_coverage {
                card = card.push(
                    text(format!("This chapter: {coverage}% narrated"))
                        .color(muted)
                        .size(13),
                );
            }
            if !voice.licence.is_empty() {
                card = card.push(text(&voice.licence).color(muted).size(13));
            }
            if !voice.attribution.is_empty() {
                card = card.push(text(&voice.attribution).color(muted).size(13));
            }
            if voice.bytes > 0 {
                let label = if voice.imported {
                    "Imported pack"
                } else if voice.offline {
                    "Downloaded for offline"
                } else {
                    "On this device"
                };
                card = card.push(
                    text(format!(
                        "{label} · {:.1} MB · {} parts",
                        megabytes(voice.bytes),
                        voice.parts
                    ))
                    .color(muted)
                    .size(13),
                );
            }
            if voice.removable {
                card = card.push(
                    button("Remove downloaded audio")
                        .padding(4)
                        .on_press(Message::RemoveAudioDownload(voice.id.clone())),
                );
            }
            voices = voices.push(card);
        }
        if !self.library.settings.audio_voice.is_empty() && self.library.settings.audio_voice != selected {
            voices = voices.push(
                button("Use default for this book")
                    .padding(6)
                    .on_press(Message::AudioVoice(self.library.settings.audio_voice.clone())),
            );
        }
        let current_file = self.open.as_ref().map(|open| open.file.as_str());
        let job = self.listening.download.as_ref().filter(|job| {
            Some(job.file.as_str()) == current_file && job.voice == selected
        });
        let selected_voice = self
            .listening
            .voices
            .iter()
            .find(|voice| voice.id == selected);
        let imported = selected_voice.is_some_and(|voice| voice.imported);
        let mut offline = column![text("Offline audio").size(18).color(foreground)].spacing(6);
        if selected == "system" {
            offline = offline.push(
                text("The Android voice is generated on this device; no download is needed.")
                    .size(13)
                    .color(muted),
            );
        } else if imported {
            offline = offline.push(
                text("This imported pack is already on this device.")
                    .size(13)
                    .color(muted),
            );
        } else if let Some(job) = job {
            let progress = &job.progress;
            let percent = if progress.bytes_total > 0 {
                progress.bytes_present.saturating_mul(100) / progress.bytes_total
            } else {
                0
            };
            offline = offline.push(
                text(format!(
                    "{} · {:.1} of {:.1} MB · {} of {} parts ({percent}%)",
                    job.voice,
                    megabytes(progress.bytes_present),
                    megabytes(progress.bytes_total),
                    progress.parts_present,
                    progress.parts_total
                ))
                .size(14)
                .color(foreground),
            );
            if !progress.note.is_empty() {
                offline = offline.push(text(&progress.note).size(13).color(muted));
            }
            offline = offline.push(
                button("Cancel download")
                    .on_press(Message::CancelAudioDownload)
                    .padding(6),
            );
        } else if !self.library.settings.audio_server.is_empty() {
            offline = offline.push(
                button("Download for offline")
                    .on_press(Message::StartAudioDownload)
                    .padding(6),
            );
            offline = offline.push(
                text("Downloads every available part for this book's selected server voice. Imported packs are never touched.")
                    .size(13)
                    .color(muted),
            );
        } else {
            offline = offline.push(
                text("Set an audio server to download this voice.")
                    .size(13)
                    .color(muted),
            );
        }
        let mut sources = column![
            button("Set as default").on_press(Message::AudioDefault).padding(6),
            button("Import local audio pack").on_press(Message::ImportAudio).padding(6),
            button("Set audio server").on_press(Message::PromptAudioServer).padding(6),
        ].spacing(10);
        if cfg!(target_os = "android") && self.linked_audio_source(|kind| kind == SourceKind::Folder).is_some() {
            sources = sources.push(button("Import audio from sync folder").on_press(Message::ImportFolderAudio).padding(6));
        }
        if !self.library.settings.audio_server.is_empty() {
            sources = sources.push(button("Find server voices").on_press(Message::FindVoices).padding(6));
        } else if self.linked_audio_source(|kind| kind != SourceKind::Folder).is_some() {
            sources = sources.push(button("Find audio on linked catalog").on_press(Message::FindCatalogVoices).padding(6));
        }
        column![
            row![button("Back").on_press(Message::ToggleAudio).padding(6), text("Listen").size(22).color(foreground)].spacing(10),
            scrollable(column![
                controls,
                button("Tap a sentence to listen").on_press(Message::PickSentence).padding(6),
                row![button("−").on_press(Message::AudioSpeed(speed - 0.1)).padding(6),
                    text(format!("Speed {:.2}×", speed)).color(foreground),
                    button("+").on_press(Message::AudioSpeed(speed + 0.1)).padding(6)].spacing(8),
                row![button("Sleep 15 min").on_press_maybe(active.then_some(Message::AudioSleep(15))).padding(6),
                    button("Sleep 30 min").on_press_maybe(active.then_some(Message::AudioSleep(30))).padding(6),
                    button("Off").on_press_maybe(active.then_some(Message::AudioSleep(0))).padding(6)].spacing(8),
                text(&self.listening.notice).size(14).color(muted),
                text("Voices for this book").size(18).color(foreground),
                voices,
                offline,
                sources,
                text("Folio downloads server audio only when you choose that voice for a book. The Android voice needs no Folio server.")
                    .size(13).color(muted),
            ].spacing(10)).height(Length::Fill),
        ].spacing(12).into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use folio_engine::library::Library;

    #[test]
    fn browsing_does_not_publish_a_page_start_over_narration() {
        let root = std::env::temp_dir().join(format!("folio-listen-handoff-{}", std::process::id()));
        let mut reader = FolioReader::new(root.clone());
        reader.open("sample.epub");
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
        let _ = reader.update(Message::ReadHere);
        reader.audio_event(Event {
            state: Playback::Paused,
            ..reader.listening.current.clone()
        });
        let _ = reader.update(Message::FontSize(4));
        assert_eq!(reader.listening.mode, Mode::Reading);
        assert!(reader.page_contains(reader.open.as_ref().unwrap(), anchor.position));
        assert_eq!(
            Library::load(&root).unwrap().entry("sample.epub").unwrap().locator,
            Some(anchor)
        );
        std::fs::remove_dir_all(&root).unwrap();
    }
}
