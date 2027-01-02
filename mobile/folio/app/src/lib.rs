//! Folio's replacement reader, built on Ratcore/Iced and Folio's pure engine.
//!
//! The first slice owns the shelf and a coarse paged reader: one EPUB is bundled
//! as a sample, any EPUBs placed in `<root>/books/` are scanned, and reading
//! positions are persisted through `folio_engine::library`.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use folio_engine::book::Book;
use folio_engine::bookshelf;
use folio_engine::doc::{Block, Chapter, Locator, TextBlock, TextPosition};
use folio_engine::library::{
    self, DarkModeTheme, FontChoice, Library, PageMode, Settings, SortOrder, TapZones,
    TextContrast, Theme,
};
#[cfg(target_os = "android")]
use folio_engine::library::TurnAnimation;
use folio_engine::sync::{SourceKind, SyncFolder};
use folio_engine::xhtml;
use iced::Font;
use iced::font::Family;
use iced::widget::{column, container, image, rich_text, rule, span as rich_span};
use iced::{Color, Element, Length, Padding, Size, Task};
use ratcore::back_stack::{BackIntent, next_back};
use ratcore::focus::{FocusScopeId, ModalFrame};
use ratcore::posture_layout::{
    FoldFacts, LayoutMode, PaneRect, Posture, PostureFacts, PostureLayout, PosturePolicy,
    WindowSize, project,
};
use ratcore::scrubber::{Scrubber, ScrubberInput, ScrubberIntent};
use ratcore::task_slots::{GenerationSlot, SlotCompletion, TaskGeneration};
use std::sync::OnceLock;

#[cfg(any(target_os = "android", test))]
mod android;

mod appearance;
mod hyphenate;
mod listening;
pub mod narration;
mod pack_client;
mod reader_art;
mod reader_audio;
#[cfg(any(target_os = "android", test))]
mod reader_motion;
mod reader_pages;
mod reader_progress;
mod reader_text;
mod reader_view;
mod settings_view;
mod shelf;
mod sync_source;

use appearance::Palette;
use reader_pages::{LayoutCache, Spread};
use reader_text::StyledText;
use reader_view::PageFrame;

const BODY_SIZE: f32 = 18.0;
const BLOCK_GAP: f32 = 10.0;
// Modal scopes ordered bottom first. Back closes the last open frame, then the
// reader root, and never closes a surface that is not on the stack.
const CONTENTS_SCOPE: &str = "folio.reader.contents";
const DISPLAY_SCOPE: &str = "folio.reader.display";
const LISTEN_SCOPE: &str = "folio.reader.listen";
const PICK_SCOPE: &str = "folio.reader.pick";
// Android draws edge to edge under the gesture handle. Keep controls above it.
const NAVIGATION_SPACE: f32 = if cfg!(target_os = "android") { 24.0 } else { 0.0 };

#[derive(Debug, Clone)]
pub enum Message {
    Open(String),
    Back,
    CloseBook,
    ToggleReaderControls,
    PreviewProgress(f32),
    FinishProgress(f32),
    CancelProgress,
    Next,
    Previous,
    #[cfg(target_os = "android")]
    SetTurnAnimation(TurnAnimation),
    Theme(Theme),
    Import,
    FontSize(i8),
    ToggleToc,
    Jump(usize),
    JumpSection(usize),
    ToggleSettings,
    #[cfg(target_os = "android")]
    OpenAbout,
    LineSpacing(i8),
    Margin(i8),
    ToggleJustify,
    ToggleBookStyles,
    ToggleImages,
    ToggleSwipe,
    Search(String),
    Sort(SortOrder),
    ToggleUnread,
    FollowLink { spine: usize, href: String },
    ToggleBookmark,
    JumpBookmark(Locator),
    RemoveBookmark(usize),
    SetTapZones(TapZones),
    SetFont(FontChoice),
    SourceInput(String),
    AddCatalog,
    SyncSource(String),
    SyncDone(TaskGeneration, sync_source::SyncReport),
    FilterSource(Option<String>),
    PromptSearch,
    PromptSource,
    TextResult(String, String),
    SetContrast(TextContrast),
    PromptFolder,
    FolderChosen(String, String),
    SetVolumeKeys(bool, bool),
    ToggleKeepAwake,
    SetDarkMode(DarkModeTheme),
    SystemDark(bool),
    SetPageMode(PageMode),
    FoldAngle(Option<f32>),
    Viewport(f32, f32),
    ForgetSource(String),
    PromptTitle,
    PromptAuthor,
    ToggleStatusLine,
    StatusLine(String),
    ConfirmSync,
    CancelSync,
    ToggleHyphenate,
    ToggleIndent,
    AutoSync,
    ToggleAudio,
    ListenHere,
    ListenSentence(Locator),
    PickSentence,
    PauseListening,
    ResumeListening,
    RetryAudioSeek(u64),
    StopListening,
    SkipAudioChapter { forward: bool },
    RestartAudioSentence,
    NextAudioSentence,
    PreviousAudioSentence,
    ReadHere,
    OpenNarration,
    FollowNarration,
    ToggleAudioLink,
    AudioEvent(listening::Event),
    PreviewAudioTime(f32),
    FinishAudioTime(f32),
    AudioSpeed(f32),
    AudioSleep(listening::SleepTimer),
    AudioVoice(String),
    AudioDefault,
    FindVoices,
    FindCatalogVoices,
    VoicesLoaded(u64, pack_client::Voices, Option<String>),
    PromptAudioServer,
    ImportAudio,
    ImportFolderAudio,
    AudioImported { file: String, note: String },
    StartAudioDownload,
    CancelAudioDownload,
    RemoveAudioDownload(String),
    AudioDownload(u64, pack_client::DownloadProgress),
    AudioDownloadDone(u64, Result<pack_client::DownloadProgress, String>),
    AudioRemoved(String, String, Result<u64, String>),
}

fn reader_font_for(choice: FontChoice) -> Font {
    Font {
        family: Family::Name(choice.family()),
        ..Font::DEFAULT
    }
}

fn contrast_color(color: Color, background: Color, contrast: TextContrast) -> Color {
    let light = background.r + background.g + background.b > 1.5;
    match contrast {
        TextContrast::Low => {
            let mix = 0.55;
            Color {
                r: color.r * mix + background.r * (1.0 - mix),
                g: color.g * mix + background.g * (1.0 - mix),
                b: color.b * mix + background.b * (1.0 - mix),
                a: 1.0,
            }
        }
        TextContrast::Normal => color,
        TextContrast::High => {
            let mix = if light { 0.75 } else { 1.25 };
            Color {
                r: (color.r * mix).min(1.0),
                g: (color.g * mix).min(1.0),
                b: (color.b * mix).min(1.0),
                a: 1.0,
            }
        }
        TextContrast::Highest => {
            if light {
                Color::from_rgb(0.02, 0.02, 0.02)
            } else {
                Color::WHITE
            }
        }
    }
}

struct OpenBook {
    file: String,
    book: Book,
    spread: Spread,
    layouts: LayoutCache,
    progress: OnceLock<reader_progress::BookProgress>,
    history: Vec<Locator>,
}

#[derive(Clone, Copy)]
struct PageSource<'a> {
    book: &'a Book,
    illustrations: &'a reader_art::Illustrations,
    file: &'a str,
    spine: usize,
    blocks: &'a [Block],
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct PageLayoutKey {
    width_bits: u32,
    height_bits: u32,
    body_size_bits: u32,
    line_spacing_bits: u32,
    margin_bits: u32,
    font: FontChoice,
    hyphenate: bool,
    justify: bool,
    indent_paragraphs: bool,
    images: bool,
    book_styles: bool,
    step: usize,
}

#[derive(Debug, Default)]
struct PageSegment {
    block: usize,
    /// The page breaker's spacing above this segment, zero at a page start.
    gap_before: f32,
    /// `None` renders the whole block; `Some` is a byte range in a split text block.
    range: Option<std::ops::Range<usize>>,
    /// Display-only byte offsets shared between fitting and painting.
    hyphens: Vec<usize>,
    illustration: Option<Size>,
}

#[derive(Debug, Default)]
struct Page {
    segments: Vec<PageSegment>,
}

impl Page {
    fn start(&self) -> TextPosition {
        self.segments.first().map_or_else(TextPosition::default, |segment| TextPosition {
            block: segment.block,
            offset: segment.range.as_ref().map_or(0, |range| range.start),
        })
    }
}

pub struct FolioReader {
    root: PathBuf,
    library: Library,
    open: Option<OpenBook>,
    reader_controls: bool,
    progress: Scrubber,
    show_toc: bool,
    show_settings: bool,
    theme: Theme,
    query: String,
    sort: SortOrder,
    unread_only: bool,
    source_filter: Option<String>,
    source_input: String,
    sync_status: String,
    syncing: bool,
    system_dark: bool,
    fold_angle: Option<f32>,
    fold: Option<FoldFacts>,
    viewport_width: f32,
    viewport_height: f32,
    system_status: String,
    pending_confirmation: Option<(SyncFolder, sync_source::Confirmation)>,
    catalog: GenerationSlot,
    sync_queue: Vec<SyncFolder>,
    last_auto_sync: Option<std::time::Instant>,
    status: String,
    cover_handles: std::cell::RefCell<HashMap<String, Option<image::Handle>>>,
    listening: listening::Listening,
}

impl FolioReader {
    pub fn new(root: PathBuf) -> Self {
        let mut status = String::new();
        let mut library = match Library::load(&root) {
            Ok(library) => library,
            Err(error) => {
                status = format!("library unavailable: {error}");
                Library::empty(root.clone())
            }
        };
        if let Err(error) = seed_and_scan(&mut library) {
            status = format!("sample book unavailable: {error}");
        }
        let theme = library.settings.theme;
        let mut listening = listening::Listening::default();
        // Host tests model the Android shell so command sequences can be
        // asserted without an emulator. Shipped shells inject their own
        // capability explicitly.
        #[cfg(test)]
        listening.set_playback_capability(listening::PlaybackCapability::Available);
        Self {
            root,
            library,
            open: None,
            reader_controls: false,
            progress: Scrubber::new(),
            show_toc: false,
            show_settings: false,
            theme,
            query: String::new(),
            sort: SortOrder::default(),
            unread_only: false,
            source_filter: None,
            source_input: String::new(),
            sync_status: String::new(),
            syncing: false,
            system_dark: false,
            fold_angle: None,
            fold: None,
            viewport_width: 0.0,
            viewport_height: 0.0,
            system_status: String::new(),
            pending_confirmation: None,
            catalog: GenerationSlot::default(),
            sync_queue: Vec::new(),
            last_auto_sync: None,
            status,
            cover_handles: Default::default(),
            listening,
        }
    }

    pub fn update(&mut self, message: Message) -> Task<Message> {
        // Navigation, reflow, and modal transitions invalidate an in-flight preview.
        if matches!(message, Message::Open(_) | Message::CloseBook | Message::Back | Message::Next
            | Message::Previous | Message::ToggleReaderControls | Message::ToggleSettings
            | Message::ToggleToc | Message::ToggleAudio | Message::FollowNarration
        )
        {
            self.progress.cancel();
            self.listening.scrubber.cancel();
        }
        match message {
            Message::Open(file) => self.open_book(&file),
            Message::Back => {
                match next_back(&self.back_frames()) {
                    BackIntent::CloseSurface { scope } => match scope.as_str() {
                        PICK_SCOPE => self.listening.pick = false,
                        LISTEN_SCOPE => self.listening.panel = false,
                        DISPLAY_SCOPE => self.show_settings = false,
                        CONTENTS_SCOPE => self.show_toc = false,
                        _ => {}
                    },
                    BackIntent::CloseRoot => {
                        if self.reader_controls && !self.is_tabletop() {
                            self.reader_controls = false;
                        } else if let Some(open) = &self.open
                            && let Some(locator) = open.history.last().copied()
                        {
                            if self.place_locator(locator) {
                                self.open.as_mut().expect("book is open").history.pop();
                                self.finish_navigation(locator);
                            }
                        } else {
                            self.open = None;
                        }
                    }
                }
            }
            Message::CloseBook => {
                self.open = None;
                self.reader_controls = false;
            }
            Message::ToggleReaderControls => {
                if self.is_reading() && !self.listening.pick && !self.is_tabletop() {
                    self.reader_controls = !self.reader_controls;
                    if self.reader_controls && let Some(open) = self.open.as_ref() {
                        open.progress_index();
                    }
                }
            }
            Message::PreviewProgress(fraction) => {
                if self.can_scrub_progress() {
                    let _ = self.progress.input(ScrubberInput::Preview(fraction));
                }
            }
            Message::FinishProgress(fraction) => {
                if let Some(ScrubberIntent::Commit { fraction }) =
                    self.progress.input(ScrubberInput::Release(fraction))
                    && self.can_scrub_progress()
                {
                    self.seek_progress(fraction);
                }
            }
            Message::CancelProgress => {
                self.progress.cancel();
                self.listening.scrubber.cancel();
            }
            Message::Next => self.turn(true),
            Message::Previous => self.turn(false),
            #[cfg(target_os = "android")]
            Message::SetTurnAnimation(style) => self.update_settings(|settings| settings.turn_animation = style),
            Message::Theme(theme) => {
                self.theme = theme;
                self.update_settings(|settings| settings.theme = theme);
            }
            Message::ToggleSettings => self.show_settings = !self.show_settings,
            #[cfg(target_os = "android")]
            Message::OpenAbout => unreachable!("the Android runner opens the About activity"),
            Message::LineSpacing(delta) => {
                self.update_settings(|settings| settings.line_spacing += f32::from(delta) * 0.1);
            }
            Message::Margin(delta) => {
                self.update_settings(|settings| settings.margin += f32::from(delta) * 4.0);
            }
            Message::ToggleJustify => {
                self.update_settings(|settings| settings.justify = !settings.justify)
            }
            Message::ToggleBookStyles => {
                self.update_settings(|settings| settings.book_styles = !settings.book_styles);
            }
            Message::ToggleImages => {
                self.update_settings(|settings| settings.images = !settings.images)
            }
            Message::ToggleSwipe => {
                self.update_settings(|settings| settings.swipe = !settings.swipe)
            }
            Message::Search(query) => self.query = query,
            Message::Sort(order) => self.sort = order,
            Message::ToggleUnread => self.unread_only = !self.unread_only,
            Message::FilterSource(tree) => self.source_filter = tree,
            Message::PromptSearch => {
                self.status = "Use the search field to filter the shelf.".to_string()
            }
            Message::PromptSource => {
                self.status = "Enter a bookshelf or calibre address.".to_string()
            }
            Message::SetContrast(contrast) => {
                self.update_settings(|settings| settings.text_contrast = contrast)
            }
            Message::PromptFolder => {
                self.status = "Use the Android folder picker to add a sync folder.".to_string()
            }
            Message::SetVolumeKeys(on, reversed) => {
                self.update_settings(|settings| {
                    settings.volume_keys = on;
                    settings.volume_keys_reversed = reversed;
                });
            }
            Message::ToggleKeepAwake => {
                self.update_settings(|settings| settings.keep_awake = !settings.keep_awake);
            }
            Message::SetDarkMode(choice) => {
                self.update_settings(|settings| settings.dark_mode_theme = choice);
            }
            Message::SystemDark(dark) => self.system_dark = dark,
            Message::FoldAngle(angle) => {
                let angle = angle.filter(|angle| angle.is_finite() && *angle >= 0.0);
                let reflow = self.library.settings.page_mode == PageMode::Auto
                    && self.auto_spread(self.fold_angle) != self.auto_spread(angle);
                let anchor = reflow.then(|| self.display_anchor()).flatten();
                self.fold_angle = angle;
                if reflow { self.refit_page(anchor); }
            }
            Message::SetPageMode(mode) => self.update_settings(|settings| settings.page_mode = mode),
            Message::Viewport(width, height) => {
                self.set_viewport(width, height, None);
            }
            Message::ForgetSource(tree) => {
                self.edit_library(|library| library.sources.retain(|source| source.tree != tree));
                self.sync_queue.retain(|source| source.tree != tree);
                if self.source_filter.as_deref() == Some(tree.as_str()) {
                    self.source_filter = None;
                }
                self.sync_status = "Source removed".to_string();
            }
            Message::PromptTitle => {
                self.status = "Edit the title from a book's details dialog.".to_string()
            }
            Message::PromptAuthor => {
                self.status = "Edit the author from a book's details dialog.".to_string()
            }
            Message::ToggleStatusLine => {
                self.update_settings(|settings| settings.status_line = !settings.status_line);
            }
            Message::StatusLine(value) => self.system_status = value,
            Message::ToggleHyphenate => {
                self.update_settings(|settings| settings.hyphenate = !settings.hyphenate);
            }
            Message::ToggleIndent => {
                self.update_settings(|settings| {
                    settings.indent_paragraphs = !settings.indent_paragraphs
                });
            }
            Message::ConfirmSync => {
                if let Some((source, _)) = self.pending_confirmation.take() {
                    return self.start_sync_with(source, true);
                }
            }
            Message::CancelSync => {
                self.pending_confirmation = None;
                self.sync_status = "Download cancelled".to_string();
                return self.next_queued_sync();
            }
            Message::AutoSync => {
                if self.syncing || self.pending_confirmation.is_some() {
                    return Task::none();
                }
                if self
                    .last_auto_sync
                    .is_some_and(|at| at.elapsed() < std::time::Duration::from_secs(60))
                {
                    return Task::none();
                }
                self.last_auto_sync = Some(std::time::Instant::now());
                self.sync_queue = self.library.sources.clone();
                return self.next_queued_sync();
            }
            Message::FolderChosen(tree, name) => {
                let source = SyncFolder {
                    kind: SourceKind::Folder,
                    tree,
                    name,
                    ..SyncFolder::default()
                };
                return self.start_sync(source);
            }
            Message::TextResult(id, text) => match id.as_str() {
                "search" => self.query = text,
                "source" => self.source_input = text,
                "audio-server" => self.set_audio_server(&text),
                "title" | "author" => {
                    let Some(open) = &self.open else {
                        return Task::none();
                    };
                    let file = open.file.clone();
                    self.edit_library(|library| {
                        if let Some(entry) = library.entry_mut(&file) {
                            if id == "title" {
                                entry.title_override = text;
                            } else {
                                entry.authors_override = text;
                            }
                        }
                    });
                }
                _ => {}
            },
            Message::FollowLink { spine, href } => self.follow_link(spine, &href),
            Message::ToggleBookmark => {
                let Some(open) = &self.open else {
                    return Task::none();
                };
                let Some(locator) = self.current_locator() else {
                    return Task::none();
                };
                let file = open.file.clone();
                self.edit_library(|library| {
                    if let Some(entry) = library.entry_mut(&file) {
                        if let Some(index) = entry.bookmarks.iter().position(|bookmark| {
                            bookmark.locator.spine == locator.spine
                                && bookmark.locator.position.block == locator.position.block
                        }) {
                            entry.bookmarks.remove(index);
                        } else {
                            library::add_bookmark(&mut entry.bookmarks, locator, library::now());
                        }
                    }
                });
            }
            Message::JumpBookmark(locator) => self.jump_contents(locator.spine, |_, _| locator.position),
            Message::SetTapZones(zones) => {
                self.update_settings(|settings| settings.tap_zones = zones);
            }
            Message::SetFont(font) => self.update_settings(|settings| settings.font = font),
            Message::SourceInput(value) => self.source_input = value,
            Message::AddCatalog => match bookshelf::address(&self.source_input) {
                Ok(address) => {
                    // OPDS detection promotes this to calibre when appropriate.
                    return self.start_sync(SyncFolder::bookshelf(address.base, address.label));
                }
                Err(error) => self.sync_status = error,
            },
            Message::SyncSource(tree) => {
                if let Some(source) = self
                    .library
                    .sources
                    .iter()
                    .find(|source| source.tree == tree)
                    .cloned()
                {
                    return self.start_sync(source);
                }
            }
            Message::SyncDone(generation, report) => {
                match self.catalog.complete(generation) {
                    SlotCompletion::Stale { current, .. } => {
                        self.sync_status = current.map_or_else(
                            || format!("Ignored superseded catalog result {}", generation.get()),
                            |current| {
                                format!(
                                    "Ignored superseded catalog result {} (current {})",
                                    generation.get(),
                                    current.get()
                                )
                            },
                        );
                        if current.is_none() {
                            self.syncing = false;
                        }
                        return Task::none();
                    }
                    SlotCompletion::Accepted { .. } => {}
                }
                if let Some(confirmation) = report.confirmation {
                    if let Some(source) = report.source {
                        self.pending_confirmation = Some((source, confirmation));
                        self.syncing = false;
                        self.sync_status = "First sync needs confirmation".to_string();
                    }
                    return Task::none();
                }
                // The worker has already committed its changes. A report is not
                // the newest library: a read, a playback checkpoint or an edit
                // may have committed since it was sent.
                self.reload_library();
                self.rescan();
                self.syncing = false;
                self.sync_status = match report.error {
                    Some(error) => error,
                    None => format!("Fetched {} book(s)", report.fetched),
                };
                return self.next_queued_sync();
            }
            Message::RemoveBookmark(index) => {
                let Some(open) = &self.open else {
                    return Task::none();
                };
                let file = open.file.clone();
                let mark = self.library.entry(&file).and_then(|entry| entry.bookmarks.get(index)).copied();
                self.edit_library(|library| {
                    if let (Some(mark), Some(entry)) = (mark, library.entry_mut(&file)) {
                        entry.bookmarks.retain(|item| *item != mark);
                    }
                });
            }
            Message::Import => {
                self.status = "Use the Android file picker to import an EPUB.".to_string();
            }
            Message::FontSize(delta) => {
                let old_size = self.library.settings.font_size;
                let size = (old_size + f32::from(delta)).clamp(14.0, 28.0);
                self.update_settings(|settings| settings.font_size = size);
            }
            Message::ToggleToc => self.show_toc = self.open.is_some() && !self.show_toc,
            Message::Jump(spine) => self.jump_contents(spine, |_, _| TextPosition::default()),
            Message::JumpSection(index) => {
                let Some(item) = self.open.as_ref().and_then(|open| open.book.toc.get(index)) else {
                    return Task::none();
                };
                self.jump_contents(item.spine, |open, chapter| {
                    let fragment = open.book.toc[index].fragment.as_deref();
                    let block = xhtml::anchor_block(&chapter.anchors, fragment).unwrap_or(0);
                    TextPosition { block, offset: 0 }
                });
            }
            Message::ToggleAudio => {
                self.listening.panel = !self.listening.panel;
                self.listening.pick = false;
                if self.listening.panel {
                    return self.find_audio_voices(false);
                }
            }
            Message::ListenHere => self.listen_at(None, false),
            Message::ListenSentence(locator) => self.listen_at(Some(locator), false),
            Message::PickSentence => {
                self.listening.panel = false;
                self.listening.scrubber.cancel();
                self.listening.pick = true;
                self.reader_controls = false;
            }
            Message::PauseListening => self.listening.command(listening::Command::Pause),
            Message::ResumeListening => self.listening.command(listening::Command::Resume),
            Message::RetryAudioSeek(token) => self.retry_audio_seek(token),
            Message::StopListening => self.listening.command(listening::Command::Stop),
            Message::SkipAudioChapter { forward } => self.skip_audio_chapter(forward),
            Message::RestartAudioSentence => self.restart_audio_sentence(),
            Message::NextAudioSentence => self.next_audio_sentence(),
            Message::PreviousAudioSentence => self.previous_audio_sentence(),
            Message::ReadHere => self.read_after_listening(),
            Message::OpenNarration => self.open_narration(),
            Message::FollowNarration => {
                self.listening.mode = listening::Mode::Follow;
                self.reader_controls = false;
                self.follow_audio();
            }
            Message::ToggleAudioLink => self.toggle_audio_link(),
            Message::AudioEvent(event) => self.audio_event(event),
            Message::PreviewAudioTime(fraction) => self.preview_audio_time(fraction),
            Message::FinishAudioTime(fraction) => self.finish_audio_time(fraction),
            Message::AudioSpeed(speed) => self.set_audio_speed(speed),
            Message::AudioSleep(timer) => self.listening.command(listening::Command::Sleep { timer }),
            Message::AudioVoice(voice) => self.set_audio_voice(voice),
            Message::AudioDefault => {
                let voice = self.selected_audio_voice().to_owned();
                self.update_settings(|settings| settings.audio_voice = voice);
                self.listening.notice = "Default voice saved. Apply it per book to opt in.".into();
            }
            Message::FindVoices => return self.find_audio_voices(true),
            Message::FindCatalogVoices => return self.find_catalog_voices(),
            Message::VoicesLoaded(id, voices, server) => self.audio_voices_loaded(id, voices, server),
            Message::AudioImported { file, note } => {
                if self.open.as_ref().is_some_and(|open| open.file == file) {
                    self.listening.notice = note;
                    return self.find_audio_voices(false);
                }
            }
            Message::StartAudioDownload => return self.start_audio_download(),
            Message::CancelAudioDownload => self.cancel_audio_download(),
            Message::RemoveAudioDownload(voice) => return self.remove_audio_download(voice),
            Message::AudioDownload(id, progress) => self.audio_download_progress(id, progress),
            Message::AudioDownloadDone(id, result) => {
                return self.audio_download_done(id, result);
            }
            Message::AudioRemoved(file, voice, result) => {
                return self.audio_removed(file, voice, result);
            }
            Message::PromptAudioServer | Message::ImportAudio | Message::ImportFolderAudio => {
                self.listening.notice = "Use the Android reader to open the picker".into();
            }
        }
        Task::none()
    }

    pub fn view(&self) -> Element<'_, Message> {
        let colors = Palette::for_theme(self.effective_theme());
        let content = match &self.open {
            Some(book) if self.is_tabletop() => self.reading_page(book, colors),
            Some(book) if self.show_settings => self.display_preview(book, colors),
            Some(_) if self.listening.panel => self.panel_frame(self.audio_panel(colors), colors),
            Some(book) if self.show_toc => self.contents_preview(book, colors),
            Some(book) => self.reading_page(book, colors),
            None if self.show_settings => self.panel_frame(self.settings_view(colors), colors),
            None => self.shelf_view(colors),
        };
        container(content)
            .center_x(Length::Fill)
            .height(Length::Fill)
            .padding(Padding { bottom: NAVIGATION_SPACE, ..Padding::ZERO })
            .style(move |_| colors.background())
            .into()
    }

    fn view_size(&self) -> Size {
        let width = if self.viewport_width > 0.0 { self.viewport_width } else { 800.0 };
        let height = if self.viewport_height > 0.0 { self.viewport_height } else { 600.0 };
        Size::new(width, (height - NAVIGATION_SPACE).max(0.0))
    }

    fn set_viewport(&mut self, width: f32, height: f32, fold: Option<FoldFacts>) -> bool {
        let fold = fold.filter(|fold| {
            WindowSize::new(width, (height - NAVIGATION_SPACE).max(0.0)).is_ok_and(|window| {
                project(
                    PostureFacts::new(window, Some(*fold), Posture::HalfOpened, false),
                    PosturePolicy::default(),
                )
                .is_ok()
            })
        });
        if (self.viewport_width, self.viewport_height, self.fold) == (width, height, fold) {
            return false;
        }
        let anchor = self.display_anchor();
        self.viewport_width = width;
        self.viewport_height = height;
        self.fold = fold;
        self.refit_page(anchor);
        true
    }

    fn posture_layout(&self, spread: bool) -> PostureLayout {
        let size = self.view_size();
        let window = WindowSize::new(size.width.max(1.0), size.height.max(1.0))
            .expect("the fallback window is positive");
        let posture = if self.fold.is_some() { Posture::HalfOpened } else { Posture::Flat };
        project(
            PostureFacts::new(window, self.fold, posture, spread),
            PosturePolicy::default(),
        )
        .unwrap_or_else(|_| {
            project(
                PostureFacts::flat(window, spread),
                PosturePolicy::default(),
            )
            .expect("flat posture facts are valid")
        })
    }

    fn is_tabletop(&self) -> bool {
        self.posture_layout(false).mode == LayoutMode::Tabletop
    }

    fn tabletop_content(&self) -> Option<PaneRect> {
        let layout = self.posture_layout(self.page_step() > 1);
        (layout.mode == LayoutMode::Tabletop).then_some(layout.content)
    }

    fn tabletop_hinge(&self) -> Option<PaneRect> {
        let layout = self.posture_layout(self.page_step() > 1);
        (layout.mode == LayoutMode::Tabletop).then_some(layout.hinge).flatten()
    }

    fn tabletop_controls(&self) -> Option<PaneRect> {
        let layout = self.posture_layout(self.page_step() > 1);
        (layout.mode == LayoutMode::Tabletop).then_some(layout.controls).flatten()
    }

    fn has_vertical_hinge(&self) -> bool {
        let layout = self.posture_layout(false);
        layout.mode != LayoutMode::Tabletop && layout.hinge.is_some()
    }

    fn back_frames(&self) -> Vec<ModalFrame> {
        let mut frames = Vec::new();
        for (open, scope) in [
            (self.show_toc, CONTENTS_SCOPE),
            (self.show_settings, DISPLAY_SCOPE),
            (self.listening.panel, LISTEN_SCOPE),
            (self.listening.pick, PICK_SCOPE),
        ] {
            if open {
                frames.push(ModalFrame {
                    scope: FocusScopeId::new(scope),
                    saved_focus: None,
                });
            }
        }
        frames
    }

    fn refit_page(&mut self, anchor: Option<Locator>) {
        self.progress.cancel();
        self.listening.scrubber.cancel();
        if let Some(anchor) = anchor { self.place_locator(anchor); }
        self.follow_audio();
    }

    fn page_column<'a>(
        &'a self,
        source: PageSource<'a>,
        page: &Page,
        foreground: Color,
        colors: Palette,
        width: f32,
    ) -> Element<'a, Message> {
        let mut blocks = column![];
        let interactive = self.is_reading();
        for segment in &page.segments {
            let Some(block) = source.blocks.get(segment.block) else {
                continue;
            };
            let view = match block {
                Block::Text(text) => text_block_view(text, segment.range.clone().unwrap_or(0..text.text.len()),
                    foreground, &self.library.settings, PageInk {
                        highlight: self.narration_range(source.file, source.spine, segment.block),
                        pick: (interactive && self.listening.pick).then_some((source.spine, segment.block)),
                        links_from: (interactive && (!self.reader_controls || self.is_tabletop()))
                            .then_some(source.spine),
                        width,
                        colors,
                        gap_before: segment.gap_before,
                        hyphens: &segment.hyphens,
                    }),
                Block::Image(block) => source.illustrations.view(source.book, block, segment.illustration, foreground),
                Block::Rule => rule::horizontal(1).style(move |_| colors.divider()).into(),
            };
            if segment.gap_before > 0.0 && !matches!(block, Block::Text(_)) {
                blocks = blocks.push(iced::widget::space().height(segment.gap_before));
            }
            blocks = blocks.push(view);
        }
        container(appearance::scroll(blocks, colors))
            .padding(Padding::from([
                0,
                self.library.settings.margin.round() as u16,
            ]))
            .width(Length::Fill)
            .height(Length::Fill)
            .into()
    }

    fn visible_entries(&self) -> Vec<&folio_engine::library::Entry> {
        let mut entries: Vec<_> = self
            .library
            .entries
            .iter()
            .filter(|entry| self.query.trim().is_empty() || library::matches(entry, &self.query))
            .filter(|entry| !self.unread_only || entry.progress <= 0.0)
            .filter(|entry| {
                self.source_filter.as_ref().is_none_or(|tree| {
                    self.library.sources.iter().any(|source| {
                        source.tree == *tree
                            && source.files.values().any(|file| file.local == entry.file)
                    })
                })
            })
            .collect();
        match self.sort {
            SortOrder::Recent => entries.sort_by(|a, b| b.opened.cmp(&a.opened)),
            SortOrder::Title => entries.sort_by_key(|entry| entry.display_title().to_lowercase()),
            SortOrder::Author => entries.sort_by_key(|entry| {
                (
                    entry.display_authors().to_lowercase(),
                    entry.display_title().to_lowercase(),
                )
            }),
        }
        entries
    }

    fn visible_works(&self) -> Vec<(&folio_engine::library::Entry, usize)> {
        let mut works: std::collections::HashMap<String, (&folio_engine::library::Entry, usize)> =
            std::collections::HashMap::new();
        for entry in self.visible_entries() {
            let key = library::work_key(entry);
            match works.get_mut(&key) {
                Some((chosen, copies)) => {
                    *copies += 1;
                    if entry.opened > chosen.opened {
                        *chosen = entry;
                    }
                }
                None => {
                    works.insert(key, (entry, 1));
                }
            }
        }
        let mut works: Vec<_> = works.into_values().collect();
        match self.sort {
            // Unopened books all have opened == 0. Break ties before the
            // next redraw so the same card stays under the reader's finger.
            SortOrder::Recent => works.sort_by(|a, b| {
                b.0.opened.cmp(&a.0.opened).then_with(|| b.0.added.cmp(&a.0.added))
                    .then_with(|| a.0.file.cmp(&b.0.file))
            }),
            SortOrder::Title => works.sort_by_cached_key(|work| (work.0.display_title().to_lowercase(), work.0.file.as_str())),
            SortOrder::Author => works.sort_by_cached_key(|work| {
                (
                    work.0.display_authors().to_lowercase(),
                    work.0.display_title().to_lowercase(),
                    work.0.file.as_str(),
                )
            }),
        }
        works
    }

    fn current_locator(&self) -> Option<Locator> {
        self.open.as_ref().map(|open| open.spread.first.locator())
    }

    fn jump_contents(&mut self, spine: usize, target: impl FnOnce(&OpenBook, &Chapter) -> TextPosition) {
        if self.jump_to(spine, target) {
            self.show_toc = false;
            self.reader_controls = false;
        }
    }

    fn can_scrub_progress(&self) -> bool {
        (self.reader_controls || self.is_tabletop()) && self.is_reading() && !self.listening.pick
    }

    fn seek_progress(&mut self, fraction: f32) {
        let Some((spine, weight)) = self.open.as_ref().and_then(|open| open.progress_index().target(fraction)) else {
            return;
        };
        self.jump_to(spine, |_, chapter| chapter.position_at_weight(weight));
    }

    fn jump_to(&mut self, spine: usize, target: impl FnOnce(&OpenBook, &Chapter) -> TextPosition) -> bool {
        let Some(open) = self.open.as_ref().filter(|open| spine < open.book.spine.len()) else { return false };
        let layout = match self.chapter_layout(&open.book, &open.layouts, spine) {
            Ok(layout) => layout,
            Err(error) => {
                self.status = format!("cannot read chapter: {error}");
                return false;
            }
        };
        let locator = Locator { spine, position: target(open, &layout.document) };
        if !open.spread.contains(locator) {
            let spread = self.spread_from(&open.book, &open.layouts, layout.leaf_at(locator.position));
            self.open.as_mut().expect("book is open").spread = spread;
        }
        // A destination can be mid-page. Keep the selected EPUB position, not the page's first line.
        self.finish_navigation(locator);
        true
    }

    fn follow_link(&mut self, from: usize, href: &str) {
        if href.contains("://") || href.starts_with("mailto:") {
            return;
        }
        let Some(open) = self.open.as_ref().filter(|open| open.spread.layout(from).is_some()) else { return };
        let base = xhtml::parent_dir(&open.book.spine[from].path);
        let spine = xhtml::resolve_path(base, href)
            .and_then(|path| open.book.spine_index(&path))
            .unwrap_or(from);
        let fragment = href.split_once('#').map(|(_, fragment)| fragment);
        let history = self.display_anchor().unwrap_or_else(|| open.spread.first.locator());
        if self.jump_to(spine, |_, chapter| TextPosition {
            block: xhtml::anchor_block(&chapter.anchors, fragment).unwrap_or(0), offset: 0,
        }) {
            self.open.as_mut().expect("book is open").history.push(history);
        }
    }

    fn next_queued_sync(&mut self) -> Task<Message> {
        if let Some(source) = self.sync_queue.pop() {
            self.start_sync_with(source, false)
        } else {
            self.syncing = false;
            Task::none()
        }
    }

    fn start_sync(&mut self, source: SyncFolder) -> Task<Message> {
        if !self.edit_library(|library| {
            if library.source(&source.tree).is_none() {
                library.sources.push(source.clone());
            }
        }) {
            return Task::none();
        }
        let source = self.library.source(&source.tree).cloned().unwrap_or(source);
        self.start_sync_with(source, false)
    }

    fn start_sync_with(&mut self, source: SyncFolder, confirmed: bool) -> Task<Message> {
        self.syncing = true;
        self.sync_status = format!("Syncing {}…", source.name);
        let root = self.root.clone();
        let generation = self.catalog.issue();
        #[cfg(target_os = "android")]
        {
            sync_source::start_background(root, source, confirmed, generation);
            Task::none()
        }
        #[cfg(not(target_os = "android"))]
        {
            Task::perform(
                async move {
                    (
                        generation,
                        sync_source::sync_catalog(&root, source, confirmed),
                    )
                },
                |(generation, report)| Message::SyncDone(generation, report),
            )
        }
    }

    fn update_settings(&mut self, change: impl FnOnce(&mut Settings)) {
        self.edit_library(|library| {
            change(&mut library.settings);
            library.settings = std::mem::take(&mut library.settings).sanitized();
        });
    }

    fn edit_library(&mut self, change: impl FnOnce(&mut Library)) -> bool {
        match Library::edit(&self.root, |latest| {
            change(latest);
            Ok(())
        }) {
            Ok((latest, ())) => {
                self.library = latest;
                self.reflow_changed_settings();
                true
            }
            Err(error) => {
                self.status = format!("Cannot save library: {error}");
                false
            }
        }
    }

    fn reload_library(&mut self) {
        match Library::load(&self.root) {
            Ok(latest) => {
                self.library = latest;
                self.reflow_changed_settings();
            }
            Err(error) => self.status = format!("Cannot refresh library: {error}"),
        }
    }

    fn reflow_changed_settings(&mut self) {
        if self.open.as_ref().is_some_and(|open| open.spread.first.layout.key != self.page_layout_key()) {
            // The old spread still owns the old pagination, so it can find
            // the saved passage even after the settings have changed.
            self.refit_page(self.display_anchor());
        }
    }

    fn open_book(&mut self, file: &str) {
        self.reload_library();
        self.listening.panel = false;
        self.listening.pick = false;
        self.listening.voices.clear();
        self.listening.discovery = self.listening.discovery.wrapping_add(1);
        let Some(entry) = self.library.entry(file).cloned() else {
            return;
        };
        let path = self.library.book_path(file);
        match Book::open(&path) {
            Ok(book) => {
                let chapter = entry
                    .locator
                    .map(|locator| locator.spine.min(book.spine.len().saturating_sub(1)))
                    .unwrap_or(0);
                let position = entry.locator.unwrap_or_default().position;
                let layouts = LayoutCache::default();
                match self.chapter_layout(&book, &layouts, chapter) {
                    Ok(layout) => {
                        let spread = self.spread_from(&book, &layouts, layout.leaf_at(position));
                        self.show_toc = false;
                        self.show_settings = false;
                        self.reader_controls = false;
                        self.open = Some(OpenBook {
                            file: file.to_string(),
                            book,
                            spread,
                            layouts,
                            progress: OnceLock::new(),
                            history: Vec::new(),
                        });
                    }
                    Err(error) => self.status = format!("cannot read chapter: {error}"),
                }
            }
            Err(error) => self.status = format!("cannot open book: {error}"),
        }
        self.follow_audio();
    }

    fn turn(&mut self, forward: bool) {
        match self.plan_turn(forward) {
            Ok(Some(target)) => self.commit_turn(target),
            Ok(None) => {}
            Err(error) => self.status = format!("cannot read chapter: {error}"),
        }
    }

    fn commit_turn(&mut self, spread: Spread) {
        let locator = spread.first.locator();
        self.progress.cancel();
        self.open.as_mut().expect("turn from an open book").spread = spread;
        self.finish_navigation(locator);
    }

    fn finish_navigation(&mut self, locator: Locator) {
        if self.navigate_audio(locator) {
            return;
        }
        let Some(open) = &self.open else { return };
        let progress = open.progress_at(locator);
        // The borrow ends before the mutable library call.
        let file = open.file.clone();
        self.edit_library(|library| library.record_position(&file, locator, progress));
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    pub fn is_reading(&self) -> bool {
        self.open.is_some() && !self.show_toc && !self.show_settings && !self.listening.panel
    }

    pub fn swipe_enabled(&self) -> bool {
        self.library.settings.swipe
    }

    fn page_layout_key(&self) -> PageLayoutKey {
        let body_size = self.library.settings.font_size.clamp(14.0, 28.0);
        PageLayoutKey {
            width_bits: self.column_width().to_bits(),
            height_bits: self.page_area_height().to_bits(),
            body_size_bits: body_size.to_bits(),
            line_spacing_bits: self.library.settings.line_spacing.to_bits(),
            margin_bits: self.library.settings.margin.to_bits(),
            font: self.library.settings.font,
            hyphenate: self.library.settings.hyphenate,
            justify: self.library.settings.justify,
            indent_paragraphs: self.library.settings.indent_paragraphs,
            images: self.library.settings.images,
            book_styles: self.library.settings.book_styles,
            step: self.page_step(),
        }
    }

    fn column_width(&self) -> f32 {
        self.text_width(self.page_frame(self.page_step()))
    }

    fn text_width(&self, frame: PageFrame) -> f32 {
        (frame.leaf - self.library.settings.margin.round() * 2.0).max(0.0)
    }

    fn auto_spread(&self, angle: Option<f32>) -> bool {
        if self.has_vertical_hinge() {
            return self.posture_layout(true).mode == LayoutMode::Spread;
        }
        self.viewport_width >= 700.0
            && (self.is_tabletop() || angle.is_none_or(|angle| (160.0..=200.0).contains(&angle)))
    }

    fn page_step(&self) -> usize {
        let spread = match self.library.settings.page_mode {
            PageMode::Single => false,
            PageMode::Spread => self.posture_layout(true).pages().count() > 1,
            PageMode::Auto => self.auto_spread(self.fold_angle),
        };
        if spread { 2 } else { 1 }
    }

    fn effective_theme(&self) -> Theme {
        if self.system_dark {
            match self.library.settings.dark_mode_theme {
                DarkModeTheme::Same => self.theme,
                DarkModeTheme::Night => Theme::Night,
                DarkModeTheme::Black => Theme::Black,
            }
        } else {
            self.theme
        }
    }

    pub fn can_go_back(&self) -> bool {
        self.open.is_some() || self.show_toc || self.show_settings
    }

    pub fn keep_awake_enabled(&self) -> bool {
        self.is_reading() && self.library.settings.keep_awake
    }

    pub fn volume_keys(&self) -> bool {
        self.is_reading() && self.library.settings.volume_keys
            && self.listening.current.state != listening::Playback::Playing
    }

    pub fn volume_reversed(&self) -> bool {
        self.library.settings.volume_keys_reversed
    }

    pub fn tap_zones(&self) -> TapZones {
        self.library.settings.tap_zones
    }

    pub fn status_line_enabled(&self) -> bool {
        self.is_reading() && self.library.settings.status_line
    }

    pub fn open_settings(&mut self) {
        self.show_settings = true;
    }

    pub fn query(&self) -> &str {
        &self.query
    }

    pub fn source_input(&self) -> &str {
        &self.source_input
    }

    pub fn current_title(&self) -> String {
        self.open
            .as_ref()
            .and_then(|open| self.library.entry(&open.file))
            .map_or_else(String::new, |entry| entry.display_title().to_string())
    }

    pub fn current_author(&self) -> String {
        self.open
            .as_ref()
            .and_then(|open| self.library.entry(&open.file))
            .map_or_else(String::new, |entry| entry.display_authors().to_string())
    }

    pub fn sync_address(&mut self, address: &str) -> Task<Message> {
        self.source_input = address.to_string();
        match bookshelf::address(address) {
            Ok(address) => {
                let source = SyncFolder {
                    tree: address.base,
                    name: address.label,
                    ..SyncFolder::default()
                };
                self.start_sync(source)
            }
            Err(error) => {
                self.sync_status = error;
                Task::none()
            }
        }
    }

    /// Opens a book in the library by file name. Used by the desktop boot hook
    /// and by the state tests; the shelf calls the same path through a message.
    pub fn open(&mut self, file: &str) {
        self.open_book(file);
    }

    /// Reconciles the shelf with `books/` after an import. The open book is
    /// left alone unless the caller opens the newly found file.
    pub fn rescan(&mut self) {
        self.cover_handles.get_mut().clear();
        if let Err(error) = seed_and_scan(&mut self.library) {
            self.status = format!("cannot refresh the shelf: {error}");
        }
        self.reflow_changed_settings();
    }
}

fn seed_and_scan(library: &mut Library) -> anyhow::Result<()> {
    use std::io::Write as _;

    let books = library.books_dir();
    std::fs::create_dir_all(&books)?;
    // An imported or synced book can already use the sample's file name.
    match std::fs::File::create_new(books.join("sample.epub")) {
        Ok(mut file) => file.write_all(include_bytes!("../assets/sample.epub"))?,
        Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {}
        Err(error) => return Err(error.into()),
    }
    // Extract EPUBs and write thumbnails outside the library transaction.
    let mut described = Vec::new();
    let mut covers = Vec::new();
    for (file, size) in library.book_files()? {
        match library.entry(&file).filter(|entry| entry.size == size) {
            Some(entry) if entry.cover.is_none() => {
                if let Ok(book) = Book::open(&books.join(&file))
                    && let Some(cover) = write_cover(library, &file, &book)
                {
                    covers.push((file, size, cover));
                }
            }
            Some(_) => {}
            None => match Library::describe(&books, &file, size) {
                Ok((mut entry, book)) => {
                    entry.cover = write_cover(library, &file, &book);
                    described.push(entry);
                }
                Err(error) => log::warn!("cannot describe {file}: {error}"),
            },
        }
    }
    let (latest, ()) = Library::edit(library.root(), |latest| {
        let files = latest.book_files()?;
        latest.entries.retain(|entry| files.iter().any(|(file, _)| *file == entry.file));
        for entry in described {
            if !files.iter().any(|(file, size)| *file == entry.file && *size == entry.size) {
                continue;
            }
            if latest.entry(&entry.file).is_some_and(|old| old.size == entry.size) {
                continue;
            }
            latest.insert_described(entry);
        }
        for (file, size, cover) in covers {
            if let Some(entry) = latest.entry_mut(&file)
                && entry.size == size && entry.cover.is_none()
            {
                entry.cover = Some(cover);
            }
        }
        Ok(())
    })?;
    *library = latest;
    Ok(())
}

fn write_cover(library: &Library, file: &str, book: &Book) -> Option<String> {
    let bytes = book.cover_image()?;
    let name = format!("{file}.cover");
    std::fs::write(library.covers_dir().join(&name), bytes).ok()?;
    Some(name)
}

struct PageInk<'a> {
    highlight: Option<std::ops::Range<usize>>,
    pick: Option<(usize, usize)>,
    links_from: Option<usize>,
    width: f32,
    colors: Palette,
    gap_before: f32,
    hyphens: &'a [usize],
}

#[derive(Clone, Debug)]
enum PageHit {
    Link { spine: usize, index: usize },
    Sentence(Locator),
}

fn text_block_view<'a>(
    text_block: &'a TextBlock,
    range: std::ops::Range<usize>,
    foreground: Color,
    settings: &'a Settings,
    ink: PageInk<'_>,
) -> Element<'a, Message> {
    let layout = StyledText::new(text_block, settings, ink.width);
    let alignment = iced::alignment::Horizontal::from(layout.spec.align_x);
    // Position the whole rich-text widget, not just its glyphs. Iced measures
    // link hits and span highlights from the widget's origin.
    let content_width = if alignment == iced::alignment::Horizontal::Left { Length::Fill } else { Length::Shrink };
    let value = &text_block.text;
    let content: Element<'a, Message> = {
        let selected = ink.highlight.filter(|selection| selection.start < selection.end
            && value.is_char_boundary(selection.start) && value.is_char_boundary(selection.end));
        let sentences = ink.pick.map_or_else(Vec::new, |_| folio_engine::audio::sentence_ranges(value));
        let links = if ink.links_from.is_some() { text_block.links.as_slice() } else { &[] };
        // The parser records a link when its anchor closes, in order of end byte.
        let mut first_link = links.partition_point(|(_, end, _)| *end <= range.start);
        let mut runs: Vec<iced::advanced::text::Span<'a, PageHit, Font>> = Vec::new();
        for (slice, style) in layout.runs(range) {
            let font = layout.font(style);
            let color = if style.link { ink.colors.accent } else { foreground };
            let mut at = slice.start;
            while at < slice.end {
                let sentence = sentences.get(sentences.partition_point(|range| range.end <= at));
                let mut until = slice.end;
                for boundary in selected.iter().chain(sentence).flat_map(|range| [range.start, range.end]) {
                    if boundary > at { until = until.min(boundary); }
                }
                let mut link = None;
                if let Some(spine) = ink.links_from.filter(|_| style.link) {
                    while links.get(first_link).is_some_and(|(_, end, _)| *end <= at) {
                        first_link += 1;
                    }
                    // Identical styling can cover several adjacent anchors.
                    for (offset, (start, end, _)) in links[first_link..].iter().enumerate() {
                        if *start <= at {
                            until = until.min(*end);
                            link = Some(PageHit::Link { spine, index: first_link + offset });
                            break;
                        }
                        until = until.min(*start);
                    }
                }
                let mut run = rich_span(layout.run_text(at..until)).font(font).color(color);
                let hit = if let (Some((spine, block)), Some(sentence)) = (ink.pick, sentence)
                    && sentence.contains(&at)
                {
                    Some(PageHit::Sentence(Locator { spine, position: TextPosition { block, offset: sentence.start } }))
                } else {
                    link
                };
                if let Some(hit) = hit { run = run.link(hit); }
                if selected.as_ref().is_some_and(|range| range.contains(&at)) {
                    run = run.background(ink.colors.selected);
                }
                runs.push(run);
                at = until;
            }
        }
        hyphenate::insert_marks(&mut runs, ink.hyphens, "-");
        rich_text(runs)
            .size(layout.spec.size)
            .font(layout.spec.font)
            .line_height(layout.spec.line_height)
            .align_x(layout.spec.align_x)
            .wrapping(layout.spec.wrapping)
            .on_link_click(move |hit| match hit {
                PageHit::Link { spine, index } => Message::FollowLink { spine, href: text_block.links[index].2.clone() },
                PageHit::Sentence(anchor) => Message::ListenSentence(anchor),
            })
            .width(content_width)
            .color(foreground)
            .into()
    };
    container(content)
        .padding(Padding { top: ink.gap_before, ..layout.padding })
        .width(Length::Fill)
        .align_x(alignment)
        .into()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;

    pub(super) fn root(name: &str) -> PathBuf {
        let path = std::env::temp_dir().join(format!("folio-reader-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&path);
        path
    }

    #[test]
    fn seeds_the_sample_and_opens_it() {
        let root = root("sample");
        let mut reader = FolioReader::new(root.clone());
        assert_eq!(reader.library.entries.len(), 1);
        assert_eq!(
            reader.library.entries[0].display_title(),
            "The Rats Reader Sample"
        );
        assert!(root.join("library.json").exists());

        reader.open("sample.epub");
        let open = reader.open.as_ref().expect("sample opens");
        assert_eq!(open.spread.first.spine(), 0);
        assert!(!open.spread.first.layout.document.blocks.is_empty());
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn seeding_does_not_overwrite_a_book_named_sample() {
        let root = root("keep-sample");
        let books = root.join("books");
        std::fs::create_dir_all(&books).unwrap();
        let book = books.join("sample.epub");
        std::fs::write(&book, b"existing imported book bytes").unwrap();
        let _reader = FolioReader::new(root.clone());
        assert_eq!(std::fs::read(book).unwrap(), b"existing imported book bytes");
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn next_crosses_into_the_next_chapter_and_persists_the_position() {
        let root = root("turns");
        let mut reader = FolioReader::new(root.clone());
        reader.open("sample.epub");
        assert_eq!(reader.current_locator().unwrap().spine, 0);

        let pages = reader.open.as_ref().unwrap().spread.first.layout.pages.len();
        for _ in 1..pages {
            let _ = reader.update(Message::Next);
            assert_eq!(
                reader.current_locator().unwrap().spine,
                0,
                "the page turns stay within the chapter"
            );
        }
        let _ = reader.update(Message::Next);
        assert_eq!(reader.current_locator().unwrap().spine, 1);
        let saved = reader.library.entry("sample.epub").unwrap().locator;
        assert_eq!(saved.map(|locator| locator.spine), Some(1));

        let _ = reader.update(Message::Next);
        assert_eq!(
            reader.current_locator().unwrap().spine,
            1,
            "the last chapter holds"
        );
        let _ = reader.update(Message::Previous);
        assert_eq!(reader.current_locator().unwrap().spine, 0);

        let reloaded = Library::load(&root).unwrap();
        assert_eq!(
            reloaded
                .entry("sample.epub")
                .unwrap()
                .locator
                .map(|locator| locator.spine),
            Some(0)
        );
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn previewing_a_chapter_turn_does_not_repaginate_or_save_the_current_spread() {
        let root = root("turn-preview");
        let mut reader = FolioReader::new(root.clone());
        let _ = reader.update(Message::Viewport(400.0, 2100.0));
        reader.open("sample.epub");
        let old = reader.current_locator();
        let before = std::fs::read(root.join("library.json")).unwrap();
        let open = reader.open.as_ref().unwrap();
        let layout = open.spread.first.layout.clone();
        assert!(reader.plan_turn(false).unwrap().is_none());
        let target = reader.plan_turn(true).unwrap().unwrap();
        assert_eq!(target.first.spine(), 1);
        assert!(Arc::ptr_eq(&open.spread.first.layout, &layout));
        assert_eq!(reader.current_locator(), old);
        let _ = reader.update(Message::Previous);
        assert_eq!(std::fs::read(root.join("library.json")).unwrap(), before);
        reader.commit_turn(target);
        assert_eq!(Library::load(&root).unwrap().entry("sample.epub").unwrap().locator, reader.current_locator());
        assert_eq!(reader.current_locator().unwrap().spine, 1);
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn contents_jump_opens_the_requested_chapter() {
        let root = root("contents");
        let mut reader = FolioReader::new(root.clone());
        reader.open("sample.epub");
        let _ = reader.update(Message::ToggleToc);
        assert!(reader.show_toc);
        let _ = reader.update(Message::JumpSection(1));
        assert!(!reader.show_toc);
        assert_eq!(reader.current_locator().unwrap().spine, 1);
        assert_eq!(
            reader
                .library
                .entry("sample.epub")
                .unwrap()
                .locator
                .map(|l| l.spine),
            Some(1)
        );
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn contents_saves_a_nested_section_on_the_same_page() {
        let root = root("nested-contents");
        let mut reader = FolioReader::new(root.clone());
        let _ = reader.update(Message::Viewport(520.0, 1600.0));
        reader.open("sample.epub");
        let open = reader.open.as_mut().unwrap();
        open.book.toc.insert(1, folio_engine::book::TocItem {
            label: "Nested section".into(),
            depth: 1,
            spine: 0,
            fragment: Some("nested".into()),
        });
        let entries = open.layouts.chapters.get_mut();
        entries.fill(None);
        let layout = Arc::get_mut(&mut open.spread.first.layout).unwrap();
        Arc::make_mut(&mut layout.document).anchors.insert("nested".into(), 3);
        entries[0] = Some(open.spread.first.layout.clone());
        let start = reader.current_locator().unwrap();
        assert_eq!(reader.current_section(reader.open.as_ref().unwrap(), start), Some(0));

        let _ = reader.update(Message::ToggleReaderControls);
        let _ = reader.update(Message::ToggleToc);
        let _ = reader.update(Message::JumpSection(1));

        let entry = Library::load(&root).unwrap().entry("sample.epub").unwrap().clone();
        let target = Locator { spine: 0, position: TextPosition { block: 3, offset: 0 } };
        assert_eq!(entry.locator, Some(target));
        assert_eq!(reader.current_locator(), Some(start), "both sections are on the same page");
        assert_eq!(reader.display_anchor(), Some(target));
        assert_eq!(reader.current_section(reader.open.as_ref().unwrap(), target), Some(1));
        assert!(!reader.show_toc && !reader.reader_controls);

        let _ = reader.update(Message::ToggleToc);
        let _ = reader.update(Message::Back);
        let saved = Library::load(&root).unwrap();
        let saved = saved.entry("sample.epub").unwrap();
        assert_eq!((saved.locator, saved.position_updated), (entry.locator, entry.position_updated));
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn progress_drag_saves_only_the_released_locator() {
        let root = root("progress-drag");
        let mut reader = FolioReader::new(root.clone());
        reader.open("sample.epub");
        let before = std::fs::read(root.join("library.json")).unwrap();
        let start = reader.current_locator();
        let _ = reader.update(Message::ToggleReaderControls);
        let _ = reader.update(Message::PreviewProgress(0.99));
        assert_eq!(reader.current_locator(), start);
        assert_eq!(std::fs::read(root.join("library.json")).unwrap(), before);
        let _ = reader.update(Message::CancelProgress);
        let _ = reader.update(Message::FinishProgress(0.99));
        assert_eq!(std::fs::read(root.join("library.json")).unwrap(), before);

        let _ = reader.update(Message::PreviewProgress(0.0));
        let _ = reader.update(Message::FinishProgress(1.0));
        let open = reader.open.as_ref().unwrap();
        let saved = Library::load(&root).unwrap();
        let entry = saved.entry("sample.epub").unwrap();
        let locator = entry.locator.unwrap();
        assert_eq!((open.spread.first.spine(), locator.spine, locator.position.block), (1, 1, 2));
        assert!(locator.position.offset > 0 && entry.progress > 0.99);
        assert!(reader.reader_controls);
        let _ = reader.update(Message::Viewport(420.0, 780.0));
        assert_eq!(reader.display_anchor(), Some(locator));
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn internal_links_jump_and_back_returns() {
        let root = root("links");
        let mut reader = FolioReader::new(root.clone());
        reader.open("sample.epub");
        let _ = reader.update(Message::FollowLink { spine: 0, href: "chapter2.xhtml".into() });
        assert_eq!(reader.current_locator().unwrap().spine, 1);
        let locator = reader.current_locator();
        let saved = std::fs::read(root.join("library.json")).unwrap();
        let _ = reader.update(Message::ToggleReaderControls);
        assert!(reader.reader_controls);
        let _ = reader.update(Message::Back);
        assert!(!reader.reader_controls);
        assert_eq!(reader.current_locator(), locator);
        assert_eq!(std::fs::read(root.join("library.json")).unwrap(), saved);
        let _ = reader.update(Message::Back);
        assert_eq!(reader.current_locator().unwrap().spine, 0);
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn three_backs_close_display_then_contents_and_keep_the_saved_locator() {
        let root = root("three-back");
        let mut reader = FolioReader::new(root.clone());
        reader.set_viewport(520.0, 900.0, None);
        reader.open("sample.epub");
        let locator = reader.current_locator().expect("open book locator");
        let saved = std::fs::read(root.join("library.json")).unwrap();

        let _ = reader.update(Message::ToggleToc);
        let _ = reader.update(Message::ToggleSettings);
        assert!(reader.show_toc && reader.show_settings);

        let _ = reader.update(Message::Back);
        assert!(!reader.show_settings && reader.show_toc, "Back closes Display first");
        let _ = reader.update(Message::Back);
        assert!(!reader.show_toc, "Back closes Contents second");
        assert!(reader.open.is_some());
        assert_eq!(reader.current_locator(), Some(locator));
        assert_eq!(std::fs::read(root.join("library.json")).unwrap(), saved);

        let _ = reader.update(Message::Back);
        assert!(reader.open.is_none(), "the third Back closes the reader root");
        assert_eq!(std::fs::read(root.join("library.json")).unwrap(), saved);
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn a_late_catalog_completion_does_not_replace_the_current_result() {
        let root = root("catalog-generations");
        let mut reader = FolioReader::new(root.clone());
        let report = |fetched| sync_source::SyncReport {
            source: None,
            entries: Vec::new(),
            fetched,
            error: None,
            confirmation: None,
        };
        let late = reader.catalog.issue();
        let current = reader.catalog.issue();

        let _ = reader.update(Message::SyncDone(late, report(9)));
        assert!(
            reader.sync_status.contains("Ignored superseded catalog result"),
            "a late report must not overwrite the shelf: {}",
            reader.sync_status
        );
        let _ = reader.update(Message::SyncDone(current, report(2)));
        assert_eq!(reader.sync_status, "Fetched 2 book(s)");
        assert!(!reader.syncing);
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn page_taps_respect_edge_settings_and_sentence_picker() {
        let root = root("page-taps");
        let mut reader = FolioReader::new(root.clone());
        reader.open("sample.epub");
        let width = reader.view_size().width;
        let actions = |reader: &FolioReader| {
            [0.1, 0.5, 0.9].map(|fraction| reader.blank_page_tap(fraction * width))
        };
        use Message::{Next, Previous, ToggleReaderControls as Controls};
        for (zones, expected) in [
            (TapZones::Edges, [Previous, Controls, Next]),
            (TapZones::BothForward, [Next, Controls, Next]),
            (TapZones::Reversed, [Next, Controls, Previous]),
            (TapZones::Off, [Controls, Controls, Controls]),
        ] {
            reader.library.settings.tap_zones = zones;
            let kinds = actions(&reader).map(|action| action.map(|message| std::mem::discriminant(&message)));
            assert_eq!(kinds, expected.map(|message| Some(std::mem::discriminant(&message))));
        }
        reader.library.settings.tap_zones = TapZones::Edges;
        let _ = reader.update(Controls);
        assert!(actions(&reader).into_iter().all(|action| matches!(action, Some(Controls))));
        let _ = reader.update(Message::PickSentence);
        let _ = reader.update(Controls);
        assert!(!reader.reader_controls);
        assert!(actions(&reader).into_iter().all(|action| action.is_none()));
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn narrow_high_type_splits_long_paragraphs_across_pages() {
        let root = root("split-pages");
        let mut reader = FolioReader::new(root.clone());
        reader.open("sample.epub");
        let _ = reader.update(Message::Viewport(300.0, 400.0));
        let _ = reader.update(Message::FontSize(10));
        let layout = &reader.open.as_ref().unwrap().spread.first.layout;
        let pages = &layout.pages;
        assert!(
            pages
                .iter()
                .any(|page| page.segments.iter().any(|segment| segment.range.is_some())),
            "a 300x400 viewport at maximum type must split at least one block"
        );
        let continued = pages
            .iter()
            .position(|page| {
                page.segments
                    .iter()
                    .any(|segment| segment.range.as_ref().is_some_and(|range| range.start > 0))
            })
            .expect("a split page exists");
        let position = pages[continued].start();
        assert!(position.offset > 0);
        reader.place_locator(Locator { spine: 0, position });
        assert_eq!(reader.open.as_ref().unwrap().spread.first.cursor(), (0, continued));
        reader.finish_navigation(reader.current_locator().unwrap());
        let saved = reader
            .library
            .entry("sample.epub")
            .unwrap()
            .locator
            .expect("split position was saved");
        assert_eq!(saved.position.block, position.block);
        assert_eq!(saved.position.offset, position.offset);
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn headings_keep_the_opening_lines_of_the_section() {
        let root = root("heading-break");
        let mut reader = FolioReader::new(root.clone());
        reader.library.settings.font_size = 28.0;
        let chapter = xhtml::parse_chapter(concat!("<html><body>",
            "<p>First light.<br/>A quiet shore.<br/>The tide turns.</p>",
            "<h2>Harbour notes</h2><p>Light the lamp.<br/>Trace the rocks.<br/>Watch the tide.</p>",
            "</body></html>"), "/harbour.xhtml", true, |_| None);
        let reserves = reader.view_size().height - reader.page_area_height();
        // Both a heading alone and a heading with only one body line used to
        // fit here. Both should move, without changing the section's offset.
        for height in [214.0, 255.0] {
            reader.set_viewport(420.0, height + reserves, None);
            let pages = reader.compute_page_ranges(&chapter.blocks, Some("en"), |_| None);
            assert_eq!(pages[0].segments.iter().map(|segment| segment.block).collect::<Vec<_>>(), [0]);
            assert_eq!(pages[1].start(), TextPosition { block: 1, offset: 0 });
            assert_eq!(pages[1].segments[1].block, 2);
            assert!(pages[1].segments[1].range.is_none(), "all three body lines fit on the next page");
        }
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn a_short_page_keeps_a_heading_with_one_line_if_two_cannot_fit() {
        let root = root("short-heading-break");
        let mut reader = FolioReader::new(root.clone());
        reader.library.settings.font_size = 28.0;
        let reserves = reader.view_size().height - reader.page_area_height();
        reader.set_viewport(420.0, 122.0 + reserves, None);
        let chapter = xhtml::parse_chapter(concat!("<html><body><p>First light.</p>",
            "<h2>Harbour notes</h2><p>Light the lamp.<br/>Trace the rocks.</p></body></html>"),
            "/harbour.xhtml", true, |_| None);
        let pages = reader.compute_page_ranges(&chapter.blocks, Some("en"), |_| None);
        assert_eq!(pages[0].segments.len(), 1);
        assert_eq!(pages[1].start(), TextPosition { block: 1, offset: 0 });
        let opening = &pages[1].segments[1];
        let continuation = pages[2].start();
        assert_eq!(opening.block, 2);
        assert_eq!(continuation.block, 2);
        let range = opening.range.as_ref().expect("only the first body line fits with the heading");
        assert_eq!(*range, 0..continuation.offset);
        let Block::Text(body) = &chapter.blocks[2] else { panic!("expected body text") };
        assert_eq!(body.text[..range.end].trim_end(), "Light the lamp.");
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn page_break_moves_a_one_line_paragraph_start_but_not_a_complete_paragraph() {
        let root = root("paragraph-break");
        let mut reader = FolioReader::new(root.clone());
        reader.library.settings.font_size = 28.0;
        let reserves = reader.view_size().height - reader.page_area_height();
        reader.set_viewport(420.0, 194.0 + reserves, None);
        for (body, page) in [("Light the lamp.", 0), ("Light the lamp.<br/>Trace the rocks.", 1)] {
            let chapter = xhtml::parse_chapter(&format!("<html><body>\
                <p>First light.<br/>A quiet shore.<br/>The tide turns.</p><p>{body}</p></body></html>"),
                "/harbour.xhtml", true, |_| None);
            let pages = reader.compute_page_ranges(&chapter.blocks, None, |_| None);
            assert_eq!(pages[0].segments.len(), 2 - page, "{body}");
            let opening = pages[page].segments.last().unwrap();
            assert_eq!(opening.block, 1);
            assert!(opening.range.is_none(), "the paragraph fits whole");
        }
        std::fs::remove_dir_all(root).unwrap();
    }

    fn tap_text(
        view: &mut Element<'_, Message>,
        tree: &mut iced::advanced::widget::Tree,
        renderer: &iced::Renderer,
        node: &iced::advanced::layout::Node,
        point: iced::Point,
    ) -> Vec<Message> {
        use iced::advanced::{Shell, clipboard, layout::Layout};
        use iced::{Event, mouse};

        let mut messages = Vec::new();
        let mut shell = Shell::new(&mut messages);
        let cursor = mouse::Cursor::Available(point);
        for event in [mouse::Event::ButtonPressed(mouse::Button::Left), mouse::Event::ButtonReleased(mouse::Button::Left)] {
            view.as_widget_mut().update(tree, &Event::Mouse(event), Layout::new(node), cursor,
                renderer, &mut clipboard::Null, &mut shell, &node.bounds());
        }
        messages
    }

    #[test]
    fn publisher_aligned_links_hit_the_visible_text() {
        use iced::Point;
        use iced::advanced::{layout::Limits, widget::Tree};

        let source = concat!("<html><body>",
            "<p style=\"text-align:center\"><a href=\"#pier\">At the pier<br/>before dawn</a></p>",
            "<p align=\"right\"><a href=\"#keeper\">The keeper</a></p>",
            "</body></html>");
        let settings = Settings { indent_paragraphs: false, ..Settings::default() };
        let width = 500.0;
        let line_height = settings.font_size * settings.line_spacing;
        let colors = Palette::for_theme(Theme::Paper);
        let renderer = iced::Renderer::new(appearance::SANS, iced::Pixels(16.0));
        let limits = Limits::new(Size::ZERO, Size::new(width, f32::INFINITY));
        for book_styles in [true, false] {
            let chapter = xhtml::parse_chapter(source, "/atlas.xhtml", book_styles, |_| None);
            for (index, (href, aligned_x)) in [("#pier", width / 2.0), ("#keeper", width - 25.0)].into_iter().enumerate() {
                let Block::Text(text) = &chapter.blocks[index] else { panic!("expected linked text") };
                let mut view = text_block_view(text, 0..text.text.len(), colors.ink, &settings, PageInk {
                    highlight: None, pick: None, links_from: Some(0), width, colors, gap_before: 0.0, hyphens: &[],
                });
                let mut tree = Tree::new(view.as_widget());
                let node = view.as_widget_mut().layout(&mut tree, &renderer, &limits);
                let mut click = |x, y| tap_text(&mut view, &mut tree, &renderer, &node, Point::new(x, y));
                let (link, blank) = if book_styles { (aligned_x, 25.0) } else { (25.0, aligned_x) };
                let lines = if index == 0 { 2 } else { 1 };
                for line in 0..lines {
                    let y = (line as f32 + 0.5) * line_height;
                    assert!(matches!(&click(link, y)[..], [Message::FollowLink { spine: 0, href: hit }] if hit == href),
                        "{href}: the visible text should activate the link, book_styles={book_styles}, line={line}");
                    assert!(click(blank, y).is_empty(), "blank margin must not activate {href}");
                }
            }
        }
    }

    #[test]
    fn adjacent_epub_links_keep_separate_destinations_in_page_fragments() {
        use iced::advanced::graphics::text::paragraph::Paragraph;
        use iced::advanced::text::{Paragraph as _, Span};
        use iced::advanced::{layout::Limits, widget::Tree};

        let chapter = xhtml::parse_chapter(concat!("<html><body><p>",
            "<a href=\"#north\">North pier</a><a href=\"#south\"> South pier</a></p></body></html>"),
            "/atlas.xhtml", true, |_| None);
        let Block::Text(text) = &chapter.blocks[0] else { panic!("expected text") };
        let settings = Settings::default();
        let colors = Palette::for_theme(Theme::Paper);
        let width = 420.0;
        let renderer = iced::Renderer::new(appearance::SANS, iced::Pixels(16.0));
        let limits = Limits::new(Size::ZERO, Size::new(width, f32::INFINITY));
        for start in [0, "North ".len()] {
            let style = StyledText::new(text, &settings, width);
            let spans = [Span::<()>::new(&text.text[start.."North pier".len()]), Span::new(" South pier")];
            let paragraph = Paragraph::with_spans(style.spec.with_content(spans.as_slice()));
            let mut view = text_block_view(text, start..text.text.len(), colors.ink, &settings, PageInk {
                highlight: None, pick: None, links_from: Some(2), width, colors, gap_before: 0.0, hyphens: &[],
            });
            let mut tree = Tree::new(view.as_widget());
            let node = view.as_widget_mut().layout(&mut tree, &renderer, &limits);
            for (index, href) in ["#north", "#south"].into_iter().enumerate() {
                let hit = paragraph.span_bounds(index)[0].center();
                let messages = tap_text(&mut view, &mut tree, &renderer, &node, hit);
                assert!(matches!(&messages[..], [Message::FollowLink { spine: 2, href: actual }] if actual == href),
                    "tap on {href} emitted {messages:?} (fragment starts at {start})");
            }
        }
    }

    #[test]
    fn book_indents_start_only_inside_a_prose_run() {
        let chapter = xhtml::parse_chapter(concat!("<html><body><h2>The inlet</h2>",
            "<p>At dawn.</p><p>By the pier.</p><ol start=\"3\"><li>Light the lamp.</li></ol>",
            "<hr/><p>Watch the tide.</p></body></html>"), "/inlet.xhtml", true, |_| None);
        let settings = Settings { indent_paragraphs: true, ..Settings::default() };
        let expected = [(1, "At dawn."), (2, "\u{2003}By the pier."), (3, "3. Light the lamp."), (5, "Watch the tide.")];
        for (index, first_line) in expected {
            let Block::Text(text) = &chapter.blocks[index] else { panic!("expected text") };
            let layout = StyledText::new(text, &settings, 360.0);
            assert_eq!(layout.run_text(0..text.text.len()), first_line, "block {index}");
        }
        let Block::Text(text) = &chapter.blocks[2] else { panic!("expected prose") };
        let range = "By ".len()..text.text.len();
        assert_eq!(StyledText::new(text, &settings, 360.0).run_text(range), "the pier.");
    }

    #[test]
    fn indented_paragraphs_fit_without_an_extra_gap() {
        let root = root("indent-spacing");
        let mut reader = FolioReader::new(root.clone());
        reader.library.settings.font_size = 28.0;
        let reserves = reader.view_size().height - reader.page_area_height();
        // Two 42 px lines fit, but not with the extra inter-paragraph gap.
        reader.set_viewport(420.0, 89.0 + reserves, None);
        let chapter = xhtml::parse_chapter("<html><body><p>At dawn.</p><p>By the pier.</p></body></html>",
            "/inlet.xhtml", true, |_| None);
        for (indent, leaves) in [(true, 1), (false, 2)] {
            reader.library.settings.indent_paragraphs = indent;
            let pages = reader.compute_page_ranges(&chapter.blocks, None, |_| None);
            assert_eq!(pages.len(), leaves, "with Indent={indent}");
            assert_eq!(pages[leaves - 1].segments.last().unwrap().block, 1);
        }
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn styled_page_fragments_fit_the_rendered_widget_and_keep_the_epub_bytes() {
        use iced::advanced::{layout::Limits, widget::Tree};

        let root = root("styled-breaks");
        let mut reader = FolioReader::new(root.clone());
        reader.set_viewport(360.0, 410.0, None);
        reader.library.settings.font_size = 28.0;
        let paragraph = concat!("<b>Wide lamps</b> and <i>quiet rooms</i>. Café and e\u{301}lan. ",
            "<code>MWMWMWMWMWMWMWMWMWMWMWMWMWMWMWMWMWMWMWMWMWMWMWMW</code> ",
            "<a href=\"#anchor\">Extraordinary lanterns</a> stay bright.<br/>Next line. ").repeat(12);
        let chapter = xhtml::parse_chapter(&format!("<html><body><ol><li>{paragraph}</li></ol></body></html>"),
            "/styled.xhtml", true, |_| None);
        let pages = reader.compute_page_ranges(&chapter.blocks, Some("en"), |_| None);
        let width = reader.column_width();
        let colors = Palette::for_theme(Theme::Paper);
        let renderer = iced::Renderer::new(appearance::SANS, iced::Pixels(16.0));
        let limits = Limits::new(Size::ZERO, Size::new(width, f32::INFINITY));
        let mut reconstructed: Vec<String> = chapter.blocks.iter().map(|_| String::new()).collect();
        assert!(pages.len() > 1);
        for page in &pages {
            let mut height = 0.0;
            for segment in &page.segments {
                let Block::Text(text) = &chapter.blocks[segment.block] else { panic!("not text") };
                let range = segment.range.clone().unwrap_or(0..text.text.len());
                let emitted = &mut reconstructed[segment.block];
                assert_eq!(emitted.len(), range.start, "page breaks must not skip or repeat EPUB bytes");
                emitted.push_str(&text.text[range.clone()]);
                let highlight = text.text.find("Wide lamps").map(|at| at..at + "Wide lamps".len());
                let mut view = text_block_view(text, range, colors.ink, &reader.library.settings, PageInk {
                    highlight, pick: Some((0, segment.block)), links_from: Some(0), width, colors,
                    gap_before: segment.gap_before, hyphens: &segment.hyphens,
                });
                let mut tree = Tree::new(view.as_widget());
                let bounds = view.as_widget_mut().layout(&mut tree, &renderer, &limits).bounds();
                height += bounds.height;
            }
            assert!(height <= reader.page_area_height() + 0.01, "styled text exceeds the page: {height}");
        }
        for (actual, block) in reconstructed.iter().zip(&chapter.blocks) {
            let Block::Text(text) = block else { panic!("not text") };
            assert_eq!(actual, &text.text);
        }
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn tabletop_illustrations_fit_the_leaf_without_reserving_full_pages_for_ornaments() {
        let root = root("art-fit");
        let mut reader = FolioReader::new(root.clone());
        reader.set_viewport(882.0, 850.0, Some(FoldFacts::tabletop(420.0, 430.0).expect("tabletop fold")));
        let art = |path: &str| Block::Image(folio_engine::doc::ImageBlock { path: path.into(), alt: String::new() });
        let blocks = [Block::Rule, art("ornament"), art("map"), art("frontispiece"), art("missing"), Block::Rule];
        let pages = reader.compute_page_ranges(&blocks, None, |path| match path {
            "ornament" => Some(Size::new(80.0, 18.0)),
            "map" => Some(Size::new(1800.0, 450.0)),
            "frontispiece" => Some(Size::new(600.0, 1800.0)),
            _ => None,
        });
        assert_eq!(pages.len(), 3);
        let first = &pages[0].segments;
        assert_eq!(first[1].illustration, Some(Size::new(80.0, 18.0)));
        let map = first[2].illustration.unwrap();
        assert!((map.width - reader.column_width()).abs() < 0.01);
        assert!((map.width / map.height - 4.0).abs() < 0.01);
        let plate = &pages[1].segments[0];
        assert_eq!(plate.block, 3);
        let plate = plate.illustration.unwrap();
        assert!((plate.height - reader.page_area_height()).abs() < 0.01);
        assert!((plate.height / plate.width - 3.0).abs() < 0.01);
        assert_eq!(pages[2].segments[0].block, 4);
        assert_eq!(pages[2].segments[0].illustration, None, "missing art has a compact text fallback");

        reader.library.settings.images = false;
        let hidden = reader.compute_page_ranges(&blocks, None, |_| panic!("hidden art should not be read"));
        assert_eq!(hidden.len(), 1);
        assert_eq!(hidden[0].segments.iter().map(|segment| segment.block).collect::<Vec<_>>(), [0, 5]);
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn spreads_turn_by_a_spread_and_auto_uses_wide_viewports() {
        let root = root("spreads");
        let mut reader = FolioReader::new(root.clone());
        let _ = reader.update(Message::SetPageMode(PageMode::Spread));
        reader.open("sample.epub");
        let first = |reader: &FolioReader| reader.open.as_ref().unwrap().spread.first.cursor();
        assert_eq!(first(&reader), (0, 0));
        let _ = reader.update(Message::Next);
        assert_eq!(first(&reader), (0, 2));
        let _ = reader.update(Message::SetPageMode(PageMode::Auto));
        let _ = reader.update(Message::Viewport(1000.0, 800.0));
        assert_eq!(reader.page_step(), 2);
        let _ = reader.update(Message::Viewport(400.0, 800.0));
        assert_eq!(reader.page_step(), 1);
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn chapter_boundary_spread_turns_start_after_the_facing_page_and_return_exactly() {
        let root = root("boundary-spread");
        let mut reader = FolioReader::new(root.clone());
        reader.set_viewport(740.0, 360.0, None);
        let _ = reader.update(Message::FontSize(10));
        reader.open("sample.epub");
        let first = &reader.open.as_ref().unwrap().spread.first.layout;
        let last = first.pages.len() - 1;
        let boundary = Locator { spine: 0, position: first.pages[last].start() };
        assert!(reader.place_locator(boundary));
        let cursors = |reader: &FolioReader| {
            let spread = &reader.open.as_ref().unwrap().spread;
            (spread.first.cursor(), spread.second.as_ref().map(|leaf| leaf.cursor()))
        };
        assert_eq!(cursors(&reader), ((0, last), Some((1, 0))));
        let before = std::fs::read(root.join("library.json")).unwrap();
        let preview = reader.plan_turn(true).unwrap().unwrap();
        assert_eq!(preview.first.cursor(), (1, 1));
        assert_eq!(std::fs::read(root.join("library.json")).unwrap(), before);
        reader.commit_turn(preview);
        let advanced = cursors(&reader);
        reader.open("sample.epub");
        assert_eq!(cursors(&reader), advanced, "reopen must not round down within chapter two");
        let _ = reader.update(Message::Previous);
        assert_eq!(cursors(&reader), ((0, last), Some((1, 0))));
        assert_eq!(reader.library.entry("sample.epub").unwrap().locator, Some(boundary));

        let page_two = reader.open.as_ref().unwrap().spread.first.layout.pages[1].start();
        assert!(reader.place_locator(Locator { spine: 0, position: page_two }));
        let shifted = cursors(&reader);
        let _ = reader.update(Message::Previous);
        assert_eq!(cursors(&reader), ((0, 0), None));
        assert!(reader.plan_turn(false).unwrap().is_none());
        let _ = reader.update(Message::Next);
        assert_eq!(cursors(&reader), shifted, "a partial first spread must not skip or repeat a page");
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn a_saved_passage_on_the_facing_chapter_survives_reflow() {
        let root = root("facing-anchor");
        let mut reader = FolioReader::new(root.clone());
        reader.set_viewport(900.0, 1900.0, None);
        reader.open("sample.epub");
        let spread = &reader.open.as_ref().unwrap().spread;
        assert_eq!(spread.second.as_ref().unwrap().spine(), 1);
        let before = spread.first.locator();
        let target = Locator { spine: 1, position: TextPosition { block: 1, offset: 15 } };
        let _ = reader.update(Message::JumpBookmark(target));
        assert_eq!(reader.current_locator(), Some(before), "the passage is already visible");
        assert_eq!(reader.display_anchor(), Some(target));
        let saved = std::fs::read(root.join("library.json")).unwrap();
        assert!(reader.plan_turn(true).unwrap().is_none());
        reader.set_viewport(425.0, 900.0, None);
        assert_eq!(reader.display_anchor(), Some(target));
        assert_eq!(reader.current_locator().unwrap().spine, 1);
        assert_eq!(std::fs::read(root.join("library.json")).unwrap(), saved);
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn auto_spread_follows_hinge_angle() {
        let root = root("fold-angle");
        let mut reader = FolioReader::new(root.clone());
        reader.open("sample.epub");
        let _ = reader.update(Message::Viewport(1000.0, 800.0));
        assert_eq!(reader.page_step(), 2, "wide hosts fall back to a spread");
        let _ = reader.update(Message::FoldAngle(Some(0.0)));
        assert_eq!(reader.page_step(), 1, "a folded phone stays single-page");
        let _ = reader.update(Message::FoldAngle(Some(90.0)));
        assert_eq!(reader.page_step(), 1, "a half-open hinge stays single-page");
        let _ = reader.update(Message::FoldAngle(Some(180.0)));
        assert_eq!(reader.page_step(), 2, "a flat wide hinge allows a spread");
        let _ = reader.update(Message::FoldAngle(None));
        assert_eq!(
            reader.page_step(),
            2,
            "missing hinge data uses the width fallback"
        );
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn tabletop_refits_the_exact_saved_passage_and_keeps_the_deck_out_of_page_input() {
        let root = root("tabletop-refit");
        let mut reader = FolioReader::new(root.clone());
        reader.set_viewport(882.0, 850.0, None);
        reader.open("sample.epub");
        reader.seek_progress(0.44);
        let saved = reader.library.entry("sample.epub").unwrap().locator.unwrap();
        assert!(saved.position.offset > 0);
        let before = std::fs::read(root.join("library.json")).unwrap();
        let open = reader.open.as_ref().unwrap();
        let layout = open.spread.first.layout.clone();
        let fold = FoldFacts::tabletop(421.0, 429.0).expect("tabletop fold");
        let _ = reader.update(Message::PreviewProgress(0.9));
        assert!(reader.set_viewport(882.0, 850.0, Some(fold)));
        let open = reader.open.as_ref().unwrap();
        assert!(!Arc::ptr_eq(&layout, &open.spread.first.layout));
        assert_eq!(reader.display_anchor(), Some(saved));
        assert!(reader.can_scrub_progress());
        assert!(!reader.page_band().contains(&fold.bounds.start));
        assert!(!reader.in_reader_footer(fold.bounds.start));
        assert!(reader.in_reader_footer(fold.bounds.end));
        assert!(reader.blank_page_tap(441.0).is_none());
        assert!(matches!(reader.blank_page_tap(860.0), Some(Message::Next)));

        let _ = reader.update(Message::PreviewProgress(0.95));
        // A resized window with too little space beneath the hinge falls back.
        assert!(reader.set_viewport(882.0, 610.0, Some(fold)));
        assert!(!reader.is_tabletop() && reader.progress.preview().is_none());
        let _ = reader.update(Message::FinishProgress(0.95));
        reader.set_viewport(441.0, 990.0, None);
        assert_eq!(reader.display_anchor(), Some(saved));
        assert_eq!(std::fs::read(root.join("library.json")).unwrap(), before);
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn folding_and_contents_leave_the_saved_locator_byte_identical() {
        let root = root("behavior-parity");
        let mut reader = FolioReader::new(root.clone());
        reader.set_viewport(882.0, 850.0, None);
        reader.open("sample.epub");
        reader.seek_progress(0.44);
        let saved = reader.library.entry("sample.epub").unwrap().locator.unwrap();
        let before = std::fs::read(root.join("library.json")).unwrap();
        let fold = FoldFacts::tabletop(421.0, 429.0).expect("tabletop fold");

        // Flat -> half-opened: repagination keeps the exact saved passage.
        assert!(reader.set_viewport(882.0, 850.0, Some(fold)));
        assert!(reader.is_tabletop());
        assert_eq!(reader.display_anchor(), Some(saved));
        assert_eq!(std::fs::read(root.join("library.json")).unwrap(), before);

        // Half-opened -> flat.
        assert!(reader.set_viewport(882.0, 850.0, None));
        assert!(!reader.is_tabletop());
        assert_eq!(reader.display_anchor(), Some(saved));
        assert_eq!(std::fs::read(root.join("library.json")).unwrap(), before);

        // Contents opens and closes without persisting a different passage.
        let _ = reader.update(Message::ToggleToc);
        assert!(reader.show_toc);
        assert_eq!(reader.display_anchor(), Some(saved));
        assert_eq!(std::fs::read(root.join("library.json")).unwrap(), before);
        let _ = reader.update(Message::Back);
        assert!(!reader.show_toc);
        assert_eq!(reader.display_anchor(), Some(saved));
        assert_eq!(
            reader.library.entry("sample.epub").unwrap().locator,
            Some(saved)
        );
        assert_eq!(std::fs::read(root.join("library.json")).unwrap(), before);
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn details_overrides_are_saved() {
        let root = root("details");
        let mut reader = FolioReader::new(root.clone());
        reader.open("sample.epub");
        let _ = reader.update(Message::TextResult("title".into(), "Edited Sample".into()));
        let _ = reader.update(Message::TextResult("author".into(), "Edited Author".into()));
        assert_eq!(reader.current_title(), "Edited Sample");
        assert_eq!(reader.current_author(), "Edited Author");
        let reloaded = Library::load(&root).unwrap();
        assert_eq!(reloaded.entries[0].display_title(), "Edited Sample");
        assert_eq!(reloaded.entries[0].display_authors(), "Edited Author");
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn bookmarks_mark_jump_and_remove() {
        let root = root("bookmarks");
        let mut reader = FolioReader::new(root.clone());
        reader.open("sample.epub");
        let _ = reader.update(Message::JumpSection(1));
        let _ = reader.update(Message::ToggleBookmark);
        assert_eq!(
            reader.library.entry("sample.epub").unwrap().bookmarks.len(),
            1
        );
        let mark = reader.library.entry("sample.epub").unwrap().bookmarks[0].locator;
        let _ = reader.update(Message::JumpSection(0));
        let _ = reader.update(Message::JumpBookmark(mark));
        assert_eq!(reader.current_locator(), Some(mark));
        assert_eq!(reader.library.entry("sample.epub").unwrap().locator, Some(mark));
        let _ = reader.update(Message::RemoveBookmark(0));
        assert!(
            reader
                .library
                .entry("sample.epub")
                .unwrap()
                .bookmarks
                .is_empty()
        );
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn shelf_search_and_sort_follow_the_library() {
        let root = root("shelf");
        let mut reader = FolioReader::new(root.clone());
        std::fs::copy(
            reader.library.book_path("sample.epub"),
            reader.library.book_path("second.epub"),
        )
        .unwrap();
        reader.rescan();
        assert_eq!(reader.visible_entries().len(), 2);
        let _ = reader.update(Message::Search("nothing-matches".to_string()));
        assert!(reader.visible_entries().is_empty());
        let _ = reader.update(Message::Search("Rats".to_string()));
        assert_eq!(reader.visible_entries().len(), 2);
        let _ = reader.update(Message::Sort(SortOrder::Title));
        assert_eq!(reader.visible_entries().len(), 2);
        assert_eq!(reader.visible_works().len(), 1);
        assert_eq!(reader.visible_works()[0].1, 2);
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn reading_settings_persist() {
        let root = root("settings");
        let mut reader = FolioReader::new(root.clone());
        reader.open("sample.epub");
        let spacing = reader.library.settings.line_spacing;
        let margin = reader.library.settings.margin;
        let justify = reader.library.settings.justify;
        let _ = reader.update(Message::SetFont(FontChoice::SourceSans));
        let _ = reader.update(Message::SetContrast(TextContrast::High));
        let _ = reader.update(Message::SetVolumeKeys(true, true));
        let _ = reader.update(Message::SetDarkMode(DarkModeTheme::Black));
        let _ = reader.update(Message::ToggleHyphenate);
        let _ = reader.update(Message::ToggleIndent);
        let _ = reader.update(Message::ToggleKeepAwake);
        let _ = reader.update(Message::LineSpacing(2));
        let _ = reader.update(Message::Margin(2));
        let _ = reader.update(Message::ToggleJustify);
        assert!((reader.library.settings.line_spacing - (spacing + 0.2)).abs() < 0.001);
        assert!((reader.library.settings.margin - (margin + 8.0)).abs() < 0.001);
        assert_eq!(reader.library.settings.justify, !justify);
        assert_eq!(reader.library.settings.font, FontChoice::SourceSans);
        assert_eq!(reader.library.settings.text_contrast, TextContrast::High);
        assert!(reader.library.settings.volume_keys);
        assert!(reader.library.settings.volume_keys_reversed);
        assert_eq!(
            reader.library.settings.dark_mode_theme,
            DarkModeTheme::Black
        );
        let reloaded = Library::load(&root).unwrap();
        assert!((reloaded.settings.line_spacing - (spacing + 0.2)).abs() < 0.001);
        assert!((reloaded.settings.margin - (margin + 8.0)).abs() < 0.001);
        assert_eq!(reloaded.settings.justify, !justify);
        assert_eq!(reloaded.settings.font, FontChoice::SourceSans);
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn themes_do_not_disturb_the_open_book() {
        let root = root("themes");
        let mut reader = FolioReader::new(root.clone());
        reader.open("sample.epub");
        let _ = reader.update(Message::Theme(Theme::Paper));
        assert_eq!(reader.theme, Theme::Paper);
        assert_eq!(reader.current_locator().unwrap().spine, 0);
        let before = reader.library.settings.font_size;
        let _ = reader.update(Message::FontSize(2));
        assert_eq!(reader.library.settings.font_size, before + 2.0);
        let reloaded = Library::load(&root).unwrap();
        assert_eq!(reloaded.settings.theme, Theme::Paper);
        assert_eq!(reloaded.settings.font_size, before + 2.0);
        let _ = std::fs::remove_dir_all(root);
    }
}
