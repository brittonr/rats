//! Reader controls and reflow handling for narration. The service owns playback.

use folio_engine::bookshelf;
use folio_engine::doc::{Locator, TextPosition};
use iced::widget::{button, column, row, scrollable, text};
use iced::{Color, Element, Length, Task};

use super::{FolioReader, Message, OpenBook};
use crate::listening::{Command, Event, Mode, Play, Playback};
use crate::pack_client;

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
        self.update_settings(|settings| settings.audio_server = address);
        self.listening.notice = "Use Find server voices to check this book".into();
    }

    pub(super) fn find_audio_voices(&mut self, remote: bool) -> Task<Message> {
        let Some(open) = self.open.as_ref() else {
            return Task::none();
        };
        let file = self.library.book_path(&open.file);
        let spine = open.chapter;
        let root = self.root.clone();
        let server = if remote {
            self.library.settings.audio_server.clone()
        } else {
            String::new()
        };
        self.listening.discovery = self.listening.discovery.wrapping_add(1);
        let id = self.listening.discovery;
        let find = move || {
            Message::VoicesLoaded(
                id,
                pack_client::voices(&root, &file, &server, spine).unwrap_or_else(|error| pack_client::Voices {
                    choices: Vec::new(),
                    problem: Some(error.to_string()),
                }),
            )
        };
        #[cfg(target_os = "android")]
        {
            std::thread::spawn(move || crate::android::audio_result(find()));
            Task::none()
        }
        #[cfg(not(target_os = "android"))]
        Task::perform(async move { find() }, |message| message)
    }

    pub(super) fn audio_voices_loaded(&mut self, id: u64, voices: pack_client::Voices) {
        if id != self.listening.discovery {
            return;
        }
        self.listening.voices = voices.choices;
        if let Some(problem) = voices.problem {
            self.listening.notice = problem;
        }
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
            voices = voices.push(card);
        }
        if !self.library.settings.audio_voice.is_empty() && self.library.settings.audio_voice != selected {
            voices = voices.push(
                button("Use default for this book")
                    .padding(6)
                    .on_press(Message::AudioVoice(self.library.settings.audio_voice.clone())),
            );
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
                button("Set as default").on_press(Message::AudioDefault).padding(6),
                button("Import local audio pack").on_press(Message::ImportAudio).padding(6),
                button("Set audio server").on_press(Message::PromptAudioServer).padding(6),
                button("Find server voices")
                    .on_press_maybe((!self.library.settings.audio_server.is_empty()).then_some(Message::FindVoices)).padding(6),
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
