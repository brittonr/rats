//! Folio's replacement reader, built on Ratcore/Iced and Folio's pure engine.
//!
//! The first slice owns the shelf and a coarse paged reader: one EPUB is bundled
//! as a sample, any EPUBs placed in `<root>/books/` are scanned, and reading
//! positions are persisted through `folio_engine::library`.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use folio_engine::book::Book;
use folio_engine::bookshelf;
use folio_engine::doc::{Block, Chapter, Locator, TextBlock, TextKind, TextPosition};
use folio_engine::library::{
    self, DarkModeTheme, FontChoice, Library, PageMode, Settings, SortOrder, TapZones,
    TextContrast, Theme,
};
#[cfg(target_os = "android")]
use folio_engine::library::TurnAnimation;
use folio_engine::sync::{SourceKind, SyncFolder};
use folio_engine::xhtml;
use iced::Font;
use iced::advanced::graphics::text::paragraph::Paragraph;
use iced::advanced::text::{
    Alignment as TextAlignment, LineHeight, Paragraph as _, Text as TextSpec,
};
use iced::font::{Family, Style as FontStyle, Weight};
use iced::widget::{column, container, image, rich_text, rule, space, span as rich_span, text};
use iced::{Color, Element, Length, Padding, Pixels, Size, Task};
use std::sync::{Arc, Mutex, OnceLock};

#[cfg(target_os = "android")]
mod android;

mod appearance;
mod hyphenate;
mod listening;
mod pack_client;
mod reader_audio;
#[cfg(any(target_os = "android", test))]
mod reader_motion;
mod reader_progress;
mod reader_view;
mod settings_view;
mod shelf;
mod sync_source;

use appearance::Palette;
use reader_view::{BookFold, Fold, PageFrame, Tabletop};

const BODY_SIZE: f32 = 18.0;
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
    FollowLink(String),
    ToggleBookmark,
    JumpBookmark(Locator),
    RemoveBookmark(usize),
    SetTapZones(TapZones),
    SetFont(FontChoice),
    SourceInput(String),
    AddCatalog,
    SyncSource(String),
    SyncDone(sync_source::SyncReport),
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
    StopListening,
    ReadHere,
    FollowNarration,
    AudioEvent(listening::Event),
    AudioSpeed(f32),
    AudioSleep(u32),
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
    chapter: usize,
    page: usize,
    document: Chapter,
    progress: OnceLock<reader_progress::BookProgress>,
    history: Vec<Locator>,
}

// Same-chapter turns reuse pagination; a neighbor in another chapter owns its
// parsed document and layout so a drag does not evict the current chapter.
struct TurnTarget {
    chapter: usize,
    page: usize,
    document: Option<Chapter>,
    pages: Arc<[Page]>,
}

#[derive(Clone, Copy)]
struct PageSource<'a> {
    book: &'a Book,
    file: &'a str,
    spine: usize,
    blocks: &'a [Block],
}

impl OpenBook {
    fn page_source(&self) -> PageSource<'_> {
        PageSource { book: &self.book, file: &self.file, spine: self.chapter, blocks: &self.document.blocks }
    }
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
    block_count: usize,
}

#[derive(Debug, Default)]
struct PageSegment {
    block: usize,
    /// `None` renders the whole block; `Some` is a byte range in a split text block.
    range: Option<std::ops::Range<usize>>,
    /// Display-only byte offsets, cached for this viewport and text range.
    hyphens: OnceLock<Vec<usize>>,
}

#[derive(Debug, Default)]
struct Page {
    segments: Vec<PageSegment>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct PagePosition {
    block: usize,
    offset: usize,
}

struct PageRangesCache {
    key: PageLayoutKey,
    ranges: Arc<[Page]>,
}

pub struct FolioReader {
    root: PathBuf,
    library: Library,
    open: Option<OpenBook>,
    reader_controls: bool,
    progress_preview: Option<f32>,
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
    fold: Option<Fold>,
    viewport_width: f32,
    viewport_height: f32,
    system_status: String,
    pending_confirmation: Option<(SyncFolder, sync_source::Confirmation)>,
    sync_queue: Vec<SyncFolder>,
    last_auto_sync: Option<std::time::Instant>,
    status: String,
    cover_handles: std::cell::RefCell<HashMap<String, Option<image::Handle>>>,
    page_cache: Mutex<Option<PageRangesCache>>,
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
        Self {
            root,
            library,
            open: None,
            reader_controls: false,
            progress_preview: None,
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
            sync_queue: Vec::new(),
            last_auto_sync: None,
            status,
            cover_handles: Default::default(),
            page_cache: Mutex::new(None),
            listening: listening::Listening::default(),
        }
    }

    pub fn update(&mut self, message: Message) -> Task<Message> {
        // Navigation, reflow, and modal transitions invalidate an in-flight preview.
        if matches!(message, Message::Open(_) | Message::CloseBook | Message::Back | Message::Next
            | Message::Previous | Message::ToggleReaderControls | Message::ToggleSettings
            | Message::ToggleToc | Message::ToggleAudio | Message::FollowNarration
        )
        {
            self.progress_preview = None;
        }
        match message {
            Message::Open(file) => self.open_book(&file),
            Message::Back => {
                if self.listening.pick {
                    self.listening.pick = false;
                } else if self.listening.panel {
                    self.listening.panel = false;
                } else if self.show_settings {
                    self.show_settings = false;
                } else if self.show_toc {
                    self.show_toc = false;
                } else if self.reader_controls && self.tabletop().is_none() {
                    self.reader_controls = false;
                } else if let Some(open) = &self.open
                    && let Some(locator) = open.history.last().copied()
                {
                    self.listening.browse(&open.file);
                    let parsed = open
                        .book
                        .chapter(locator.spine, self.library.settings.book_styles)
                        .ok();
                    if let Some(parsed) = parsed {
                        self.invalidate_page_cache();
                        let step = self.page_step();
                        let page = self.page_of_position(&parsed.blocks, locator.position) / step * step;
                        let open = self.open.as_mut().expect("book is open");
                        open.history.pop();
                        open.chapter = locator.spine;
                        open.page = page;
                        open.document = parsed;
                    }
                    self.record_position(None);
                } else {
                    self.open = None;
                }
            }
            Message::CloseBook => {
                self.open = None;
                self.reader_controls = false;
            }
            Message::ToggleReaderControls => {
                if self.is_reading() && !self.listening.pick && self.tabletop().is_none() {
                    self.reader_controls = !self.reader_controls;
                    if self.reader_controls && let Some(open) = self.open.as_ref() {
                        open.progress_index();
                    }
                }
            }
            Message::PreviewProgress(fraction) => {
                if self.can_scrub_progress() && fraction.is_finite() {
                    self.progress_preview = Some(fraction.clamp(0.0, 1.0));
                }
            }
            Message::FinishProgress(fraction) => {
                if self.progress_preview.take().is_some() && self.can_scrub_progress() && fraction.is_finite() {
                    self.seek_progress(fraction.clamp(0.0, 1.0));
                }
            }
            Message::CancelProgress => self.progress_preview = None,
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
            Message::SetPageMode(mode) => {
                let anchor = self.display_anchor();
                let step = self.page_step();
                self.update_settings(|settings| settings.page_mode = mode);
                if step != self.page_step() { self.refit_page(anchor); }
            }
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
            Message::FollowLink(href) => self.follow_link(&href),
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
            Message::JumpBookmark(locator) => self.jump_contents(locator.spine, |_| locator.position),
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
            Message::SyncDone(report) => {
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
                let anchor = self.display_anchor();
                let size = (old_size + f32::from(delta)).clamp(14.0, 28.0);
                self.update_settings(|settings| settings.font_size = size);
                if let Some(anchor) = anchor { self.show_locator(anchor); }
                self.follow_audio();
            }
            Message::ToggleToc => self.show_toc = self.open.is_some() && !self.show_toc,
            Message::Jump(spine) => self.jump_contents(spine, |_| TextPosition::default()),
            Message::JumpSection(index) => {
                let Some(item) = self.open.as_ref().and_then(|open| open.book.toc.get(index)) else {
                    return Task::none();
                };
                self.jump_contents(item.spine, |open| {
                    let fragment = open.book.toc[index].fragment.as_deref();
                    let block = xhtml::anchor_block(&open.document.anchors, fragment).unwrap_or(0);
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
                self.listening.pick = true;
                self.reader_controls = false;
            }
            Message::PauseListening => self.listening.command(listening::Command::Pause),
            Message::ResumeListening => self.listening.command(listening::Command::Resume),
            Message::StopListening => self.listening.command(listening::Command::Stop),
            Message::ReadHere => self.read_after_listening(),
            Message::FollowNarration => {
                self.listening.mode = listening::Mode::Follow;
                self.reader_controls = false;
                self.follow_audio();
            }
            Message::AudioEvent(event) => self.audio_event(event),
            Message::AudioSpeed(speed) => self.set_audio_speed(speed),
            Message::AudioSleep(minutes) => {
                self.listening.command(listening::Command::Sleep { minutes });
                self.listening.notice = if minutes > 0 { format!("Sleep in {minutes} min") } else { "Sleep timer off".into() };
            }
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
            Some(book) if self.tabletop().is_some() => self.reading_page(book, colors),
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

    fn set_viewport(&mut self, width: f32, height: f32, fold: Option<Fold>) -> bool {
        let fold = fold.filter(|fold| fold.fits(width, height - NAVIGATION_SPACE));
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

    fn tabletop(&self) -> Option<Tabletop> {
        if let Some(Fold::Tabletop(fold)) = self.fold { Some(fold) } else { None }
    }

    fn book_fold(&self) -> Option<BookFold> {
        if let Some(Fold::Book(fold)) = self.fold { Some(fold) } else { None }
    }

    fn refit_page(&mut self, anchor: Option<Locator>) {
        self.progress_preview = None;
        if let Some(anchor) = anchor { self.place_locator(anchor); }
        self.follow_audio();
    }

    fn page_column<'a>(
        &'a self,
        source: PageSource<'a>,
        page: Option<&Page>,
        body_size: f32,
        foreground: Color,
        colors: Palette,
        width: f32,
    ) -> Element<'a, Message> {
        let Some(page) = page else {
            return space().width(Length::Fill).height(Length::Fill).into();
        };
        let mut blocks = column![].spacing(10);
        let interactive = self.is_reading();
        for segment in &page.segments {
            let Some(block) = source.blocks.get(segment.block) else {
                continue;
            };
            let range = segment.range.clone().unwrap_or(0..block_text_len(block));
            blocks = blocks.push(block_view(block, source.book, range, foreground, body_size,
                &self.library.settings, PageInk {
                    highlight: self.narration_range(source.file, source.spine, segment.block),
                    pick: (interactive && self.listening.pick).then_some((source.spine, segment.block)),
                    links: interactive && (!self.reader_controls || self.tabletop().is_some()),
                    width,
                    colors,
                    hyphens: &segment.hyphens,
                }));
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
        let open = self.open.as_ref()?;
        let position = self.page_position(&open.document.blocks, open.page);
        Some(Locator {
            spine: open.chapter,
            position: TextPosition {
                block: position.block,
                offset: position.offset,
            },
        })
    }

    fn jump_contents(&mut self, spine: usize, target: impl FnOnce(&OpenBook) -> TextPosition) {
        if self.jump_to(spine, target) {
            self.show_toc = false;
            self.reader_controls = false;
        }
    }

    fn can_scrub_progress(&self) -> bool {
        (self.reader_controls || self.tabletop().is_some()) && self.is_reading() && !self.listening.pick
    }

    fn seek_progress(&mut self, fraction: f32) {
        let Some((spine, weight)) = self.open.as_ref().and_then(|open| open.progress_index().target(fraction)) else {
            return;
        };
        self.jump_to(spine, |open| open.document.position_at_weight(weight));
    }

    fn jump_to(&mut self, spine: usize, target: impl FnOnce(&OpenBook) -> TextPosition) -> bool {
        let Some(open) = self.open.as_ref().filter(|open| spine < open.book.spine.len()) else { return false };
        if open.chapter != spine {
            self.load_chapter(spine, 0);
        }
        let Some(open) = self.open.as_ref().filter(|open| open.chapter == spine) else { return false };
        let position = target(open);
        let step = self.page_step();
        let page = self.page_of_position(&open.document.blocks, position) / step * step;
        self.detach_audio();
        self.open.as_mut().expect("book is open").page = page;
        // A destination can be mid-page. Keep the selected EPUB position, not the page's first line.
        self.record_position(Some(position));
        true
    }

    fn follow_link(&mut self, href: &str) {
        if href.contains("://") || href.starts_with("mailto:") {
            return;
        }
        let Some(open) = &self.open else { return };
        let from = open.chapter;
        let base = xhtml::parent_dir(&open.book.spine[from].path).to_string();
        let spine = xhtml::resolve_path(&base, href)
            .and_then(|path| open.book.spine_index(&path))
            .unwrap_or(from);
        let fragment = href.split_once('#').map(|(_, fragment)| fragment);
        let Ok(chapter) = open.book.chapter(spine, self.library.settings.book_styles) else {
            return;
        };
        let block = xhtml::anchor_block(&chapter.anchors, fragment).unwrap_or(0);
        let history = self.page_position(&open.document.blocks, open.page);
        self.listening.browse(&open.file);
        self.invalidate_page_cache();
        let page = self.page_of_block(&chapter.blocks, block);
        let open = self.open.as_mut().expect("book is open");
        open.history.push(Locator {
            spine: from,
            position: TextPosition {
                block: history.block,
                offset: history.offset,
            },
        });
        open.chapter = spine;
        open.page = page;
        open.document = chapter;
        self.record_position(None);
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
        #[cfg(target_os = "android")]
        {
            sync_source::start_background(root, source, confirmed);
            Task::none()
        }
        #[cfg(not(target_os = "android"))]
        {
            Task::perform(
                async move { sync_source::sync_catalog(&root, source, confirmed) },
                Message::SyncDone,
            )
        }
    }

    fn update_settings(&mut self, change: impl FnOnce(&mut Settings)) {
        let old_styles = self.library.settings.book_styles;
        self.edit_library(|library| {
            change(&mut library.settings);
            library.settings = std::mem::take(&mut library.settings).sanitized();
        });
        if old_styles != self.library.settings.book_styles
            && let Some(open) = &self.open
        {
            let (chapter, page) = (open.chapter, open.page);
            self.load_chapter(chapter, page);
        }
        self.follow_audio();
    }

    fn edit_library(&mut self, change: impl FnOnce(&mut Library)) -> bool {
        match Library::edit(&self.root, |latest| {
            change(latest);
            Ok(())
        }) {
            Ok((latest, ())) => {
                self.library = latest;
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
            Ok(latest) => self.library = latest,
            Err(error) => self.status = format!("Cannot refresh library: {error}"),
        }
    }

    fn open_book(&mut self, file: &str) {
        self.reload_library();
        self.listening.panel = false;
        self.listening.pick = false;
        self.listening.voices.clear();
        self.listening.discovery = self.listening.discovery.wrapping_add(1);
        self.invalidate_page_cache();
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
                let position = entry.locator.map_or(
                    TextPosition {
                        block: 0,
                        offset: 0,
                    },
                    |locator| locator.position,
                );
                match book.chapter(chapter, self.library.settings.book_styles) {
                    Ok(parsed) => {
                        let ranges = self.page_ranges(&parsed.blocks);
                        let step = self.page_step();
                        let mut page = ranges
                            .iter()
                            .position(|page| {
                                page.segments.iter().any(|segment| {
                                    segment.block == position.block
                                        && segment.range.as_ref().is_none_or(|range| {
                                            position.offset >= range.start
                                                && position.offset < range.end
                                        })
                                })
                            })
                            .unwrap_or(ranges.len().saturating_sub(1));
                        page -= page % step;
                        self.show_toc = false;
                        self.show_settings = false;
                        self.reader_controls = false;
                        self.open = Some(OpenBook {
                            file: file.to_string(),
                            book,
                            chapter,
                            page,
                            document: parsed,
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

    fn plan_turn(&self, forward: bool) -> anyhow::Result<Option<TurnTarget>> {
        let Some(open) = &self.open else { return Ok(None); };
        let step = self.page_step();
        let pages = self.page_ranges(&open.document.blocks);
        let page = if forward {
            (open.page + step < pages.len()).then_some(open.page + step)
        } else {
            open.page.checked_sub(step)
        };
        if let Some(page) = page {
            return Ok(Some(TurnTarget { chapter: open.chapter, page, document: None, pages }));
        }
        let chapter = if forward {
            (open.chapter + 1 < open.book.spine.len()).then_some(open.chapter + 1)
        } else {
            open.chapter.checked_sub(1)
        };
        let Some(chapter) = chapter else { return Ok(None); };
        let document = open.book.chapter(chapter, self.library.settings.book_styles)?;
        let pages: Arc<[Page]> = self.compute_page_ranges(&document.blocks).into();
        let page = if forward { 0 } else { pages.len().saturating_sub(step) };
        Ok(Some(TurnTarget { chapter, page, document: Some(document), pages }))
    }

    fn turn(&mut self, forward: bool) {
        match self.plan_turn(forward) {
            Ok(Some(target)) => self.commit_turn(target),
            Ok(None) => {}
            Err(error) => self.status = format!("cannot read chapter: {error}"),
        }
    }

    fn commit_turn(&mut self, target: TurnTarget) {
        self.detach_audio();
        self.progress_preview = None;
        if let Some(document) = target.document {
            let key = self.page_layout_key(&document.blocks);
            if let Ok(mut cache) = self.page_cache.lock() {
                *cache = Some(PageRangesCache { key, ranges: target.pages });
            }
            self.open.as_mut().expect("turn from an open book").document = document;
        }
        let open = self.open.as_mut().expect("turn from an open book");
        open.chapter = target.chapter;
        open.page = target.page;
        self.record_position(None);
    }

    fn load_chapter(&mut self, chapter: usize, page: usize) {
        self.invalidate_page_cache();
        let styled = self.library.settings.book_styles;
        let step = self.page_step();
        let parsed = {
            let Some(open) = &mut self.open else {
                return;
            };
            open.book.chapter(chapter, styled)
        };
        match parsed {
            Ok(parsed) => {
                let pages = self.page_ranges(&parsed.blocks).len();
                let open = self.open.as_mut().expect("book is open");
                open.chapter = chapter;
                open.page = if page == usize::MAX {
                    pages.saturating_sub(step)
                } else {
                    page.min(pages.saturating_sub(1))
                };
                open.document = parsed;
            }
            Err(error) => self.status = format!("cannot read chapter: {error}"),
        }
    }

    fn record_position(&mut self, position: Option<TextPosition>) {
        let Some(open) = &self.open else {
            return;
        };
        if self.listening.protects(&open.file) {
            return;
        }
        let position = position.unwrap_or_else(|| {
            let PagePosition { block, offset } = self.page_position(&open.document.blocks, open.page);
            TextPosition { block, offset }
        });
        let locator = Locator { spine: open.chapter, position };
        let progress = open.progress_index().fraction(open.chapter, open.document.weight_before(position));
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

    fn page_layout_key(&self, blocks: &[Block]) -> PageLayoutKey {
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
            block_count: blocks.len(),
        }
    }

    fn invalidate_page_cache(&self) {
        if let Ok(mut cache) = self.page_cache.lock() {
            *cache = None;
        }
    }

    fn page_ranges(&self, blocks: &[Block]) -> Arc<[Page]> {
        let key = self.page_layout_key(blocks);
        if let Ok(cache) = self.page_cache.lock()
            && let Some(cache) = cache.as_ref()
            && cache.key == key
        {
            return cache.ranges.clone();
        }

        let ranges: Arc<[Page]> = self.compute_page_ranges(blocks).into();
        if let Ok(mut cache) = self.page_cache.lock() {
            *cache = Some(PageRangesCache {
                key,
                ranges: ranges.clone(),
            });
        }
        ranges
    }

    fn column_width(&self) -> f32 {
        self.text_width(self.page_frame(self.page_step()))
    }

    fn text_width(&self, frame: PageFrame) -> f32 {
        (frame.leaf - self.library.settings.margin.round() * 2.0).max(0.0)
    }

    fn compute_page_ranges(&self, blocks: &[Block]) -> Vec<Page> {
        let column_width = self.column_width().max(80.0);
        let available_height = self.page_area_height().max(100.0);
        let body_size = self.library.settings.font_size.clamp(14.0, 28.0);
        let mut pages = Vec::new();
        let mut current = Page::default();
        let mut used = 0.0;

        for (index, block) in blocks.iter().enumerate() {
            let len = block_text_len(block);
            let mut start = 0;
            loop {
                let first = start == 0;
                let range = start..len;
                let height =
                    self.block_height_range(block, range.clone(), first, column_width, body_size);
                let is_text = matches!(block, Block::Text(_));
                if start >= len || used + height <= available_height {
                    let range = if first && start == 0 {
                        None
                    } else if len == 0 {
                        None
                    } else {
                        Some(range)
                    };
                    current.segments.push(PageSegment {
                        block: index,
                        range,
                        ..PageSegment::default()
                    });
                    used += height;
                    break;
                }

                if !is_text {
                    if current.segments.is_empty() {
                        current.segments.push(PageSegment {
                            block: index,
                            range: Some(range),
                            ..PageSegment::default()
                        });
                        used += height;
                        break;
                    }
                    pages.push(current);
                    current = Page::default();
                    used = 0.0;
                    continue;
                }

                let remaining = (available_height - used).max(0.0);
                if remaining > 0.0
                    && let Some((end, next)) =
                        self.split_text_block(block, start, column_width, body_size, remaining)
                {
                    let segment_height =
                        self.block_height_range(block, start..end, first, column_width, body_size);
                    if segment_height <= remaining {
                        current.segments.push(PageSegment {
                            block: index,
                            range: Some(start..end),
                            ..PageSegment::default()
                        });
                        used += segment_height;
                        if end >= len {
                            break;
                        }
                        pages.push(current);
                        current = Page::default();
                        used = 0.0;
                        start = next;
                        if start >= len {
                            break;
                        }
                        continue;
                    }
                }

                if !current.segments.is_empty() {
                    pages.push(current);
                    current = Page::default();
                    used = 0.0;
                    continue;
                }

                current.segments.push(PageSegment {
                    block: index,
                    range: Some(range),
                    ..PageSegment::default()
                });
                used += height;
                break;
            }
        }

        if !current.segments.is_empty() {
            pages.push(current);
        }
        if pages.is_empty() {
            pages.push(Page::default());
        }
        pages
    }

    fn page_of_block(&self, blocks: &[Block], block: usize) -> usize {
        let ranges = self.page_ranges(blocks);
        ranges
            .iter()
            .position(|page| page.segments.iter().any(|segment| segment.block == block))
            .unwrap_or(ranges.len().saturating_sub(1))
    }

    fn page_of_position(&self, blocks: &[Block], position: TextPosition) -> usize {
        let ranges = self.page_ranges(blocks);
        ranges
            .iter()
            .position(|page| {
                page.segments.iter().any(|segment| {
                    segment.block == position.block
                        && segment.range.as_ref().is_none_or(|range| {
                            position.offset >= range.start && position.offset < range.end
                        })
                })
            })
            .unwrap_or_else(|| self.page_of_block(blocks, position.block))
    }

    fn page_position(&self, blocks: &[Block], page: usize) -> PagePosition {
        self.page_ranges(blocks)
            .get(page)
            .and_then(|page| page.segments.first())
            .map_or(PagePosition::default(), |segment| PagePosition {
                block: segment.block,
                offset: segment.range.as_ref().map_or(0, |range| range.start),
            })
    }

    fn block_height_range(
        &self,
        block: &Block,
        range: std::ops::Range<usize>,
        first: bool,
        width: f32,
        body_size: f32,
    ) -> f32 {
        match block {
            Block::Text(text_block) => {
                let scale = body_size / BODY_SIZE;
                let size = match text_block.kind {
                    TextKind::Heading(1) => 27.0 * scale,
                    TextKind::Heading(2) => 23.0 * scale,
                    TextKind::Heading(_) => 20.0 * scale,
                    TextKind::Preformatted => 15.0 * scale,
                    TextKind::Body => body_size,
                };
                let indent = f32::from(text_block.indent) * 12.0;
                let content =
                    measurement_content(text_block, &range, first, &self.library.settings);
                let paragraph = Paragraph::with_text(TextSpec {
                    content: content.as_str(),
                    bounds: Size::new((width - indent).max(40.0), f32::INFINITY),
                    size: Pixels::from(size),
                    line_height: LineHeight::Relative(self.library.settings.line_spacing),
                    font: reader_font_for(self.library.settings.font),
                    align_x: TextAlignment::Default,
                    align_y: iced::alignment::Vertical::Top,
                    shaping: Default::default(),
                    wrapping: Default::default(),
                });
                // Shaped paragraphs and the rendered rich text can differ by a
                // line at large type sizes. Keep half a line of slack so a page
                // never ends with a clipped line.
                let line_height = size * self.library.settings.line_spacing;
                paragraph.min_bounds().height.max(size) + line_height * 0.5 + 10.0
            }
            Block::Image(_) if !self.library.settings.images => 0.0,
            Block::Image(_) => 440.0,
            Block::Rule => 12.0,
        }
    }

    fn split_text_block(
        &self,
        block: &Block,
        start: usize,
        width: f32,
        body_size: f32,
        remaining: f32,
    ) -> Option<(usize, usize)> {
        let Block::Text(text_block) = block else {
            return None;
        };
        let text = text_block.text.as_str();
        let len = text.len();
        if start >= len {
            return None;
        }
        let first = start == 0;
        let boundaries: Vec<usize> = text
            .char_indices()
            .map(|(index, _)| index)
            .filter(|index| *index >= start)
            .chain(std::iter::once(len))
            .collect();
        if boundaries.len() < 2 {
            return None;
        }
        let last = boundaries.len() - 1;
        let mut low = 0;
        let mut high = last;
        while low < high {
            let middle = (low + high + 1) / 2;
            let end = boundaries[middle];
            let height = self.block_height_range(block, start..end, first, width, body_size);
            if height <= remaining {
                low = middle;
            } else {
                high = middle - 1;
            }
        }
        let mut end = boundaries[low];
        if end <= start {
            end = boundaries.get(1).copied().unwrap_or(len);
        }
        if end < len && !matches!(text_block.kind, TextKind::Preformatted) {
            if let Some(whitespace) = text[start..end].rfind(char::is_whitespace) {
                let candidate = start + whitespace;
                if candidate > start {
                    end = candidate;
                }
            }
        }
        let mut next = end;
        if !matches!(text_block.kind, TextKind::Preformatted) {
            while next < len {
                let character = text[next..].chars().next().expect("valid text boundary");
                if character.is_whitespace() {
                    next += character.len_utf8();
                } else {
                    break;
                }
            }
        }
        if next <= start {
            return None;
        }
        Some((end, next))
    }

    fn auto_spread(&self, angle: Option<f32>) -> bool {
        if let Some(fold) = self.book_fold() {
            return fold.allows_spread(self.view_size().width);
        }
        self.viewport_width >= 700.0
            && (self.tabletop().is_some() || angle.is_none_or(|angle| (160.0..=200.0).contains(&angle)))
    }

    fn page_step(&self) -> usize {
        let spread = match self.library.settings.page_mode {
            PageMode::Single => false,
            PageMode::Spread => self.book_fold().is_none_or(|fold| fold.allows_spread(self.view_size().width)),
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

fn block_text_len(block: &Block) -> usize {
    match block {
        Block::Text(text) => text.text.len(),
        Block::Image(_) | Block::Rule => 0,
    }
}

fn measurement_content(
    text: &TextBlock,
    range: &std::ops::Range<usize>,
    first: bool,
    settings: &Settings,
) -> String {
    let mut content = text.text[range.clone()].to_string();
    if first && settings.indent_paragraphs && matches!(text.kind, TextKind::Body) {
        content = format!("\u{2003}\u{2003}{content}");
    }
    if first && let Some(marker) = &text.marker {
        content = format!("{marker} {content}");
    }
    content
}

struct PageInk<'a> {
    highlight: Option<std::ops::Range<usize>>,
    pick: Option<(usize, usize)>,
    links: bool,
    width: f32,
    colors: Palette,
    hyphens: &'a OnceLock<Vec<usize>>,
}

#[derive(Clone, Debug)]
enum PageHit {
    Link(String),
    Sentence(Locator),
}

fn block_view<'a>(
    block: &'a Block,
    book: &'a Book,
    range: std::ops::Range<usize>,
    foreground: Color,
    body_size: f32,
    settings: &'a Settings,
    ink: PageInk<'_>,
) -> Element<'a, Message> {
    match block {
        Block::Text(text) => text_block_view(
            text,
            book,
            range,
            foreground,
            body_size,
            settings,
            ink,
        ),
        Block::Image(block) if !settings.images => space().height(Length::Fixed(0.0)).into(),
        Block::Image(block) => match book.resource(&block.path) {
            Ok(bytes) => image(image::Handle::from_bytes(bytes))
                .width(Length::Fill)
                .height(Length::Fixed(440.0))
                .content_fit(iced::ContentFit::Contain)
                .into(),
            Err(_) => text(format!("[image: {}]", block.alt))
                .size(14)
                .color(foreground)
                .into(),
        },
        Block::Rule => rule::horizontal(1).style(move |_| ink.colors.divider()).into(),
    }
}

fn text_block_view<'a>(
    text_block: &'a TextBlock,
    book: &'a Book,
    range: std::ops::Range<usize>,
    foreground: Color,
    body_size: f32,
    settings: &'a Settings,
    ink: PageInk<'_>,
) -> Element<'a, Message> {
    let TextBlock {
        text: value,
        spans,
        links,
        kind,
        indent,
        marker,
        ..
    } = text_block;
    let first = range.start == 0;
    let scale = body_size / BODY_SIZE;
    let size = match kind {
        TextKind::Heading(1) => 27.0 * scale,
        TextKind::Heading(2) => 23.0 * scale,
        TextKind::Heading(_) => 20.0 * scale,
        TextKind::Preformatted => 15.0 * scale,
        TextKind::Body => body_size,
    };
    let padding = Padding::from([0, u16::from(*indent) * 12]);
    let indent_text = settings.indent_paragraphs && matches!(kind, TextKind::Body);
    let content: Element<'a, Message> = {
        let selected = ink.highlight.filter(|selection| selection.start < selection.end
            && value.is_char_boundary(selection.start) && value.is_char_boundary(selection.end));
        let sentences = ink.pick.map_or_else(Vec::new, |_| folio_engine::audio::sentence_ranges(value));
        let mut runs: Vec<iced::advanced::text::Span<'a, PageHit, Font>> =
            Vec::with_capacity(spans.len());
        let mut start = 0;
        let unstyled = folio_engine::doc::Span { len: value.len(), style: Default::default() };
        let spans = if spans.is_empty() { std::slice::from_ref(&unstyled) } else { spans.as_slice() };
        for style in spans {
            let end = (start + style.len).min(value.len());
            let slice_start = start.max(range.start);
            let slice_end = end.min(range.end);
            if slice_start >= slice_end {
                start = end;
                continue;
            }
            let mut font = reader_font_for(settings.font);
            if style.style.bold {
                font.weight = Weight::Bold;
            }
            if style.style.italic {
                font.style = FontStyle::Italic;
            }
            if style.style.mono {
                font = Font::MONOSPACE;
            }
            let color = if style.style.link {
                ink.colors.accent
            } else {
                foreground
            };
            let href = if ink.links {
                links.iter().find(|(link_start, link_end, _)| *link_start < slice_end && *link_end > slice_start)
                    .map(|(_, _, href)| href)
            } else {
                None
            };
            let mut at = slice_start;
            while at < slice_end {
                let sentence = sentences.get(sentences.partition_point(|range| range.end <= at));
                let mut until = slice_end;
                for boundary in selected.iter().chain(sentence).flat_map(|range| [range.start, range.end]) {
                    if boundary > at { until = until.min(boundary); }
                }
                let mut part = std::borrow::Cow::Borrowed(&value[at..until]);
                if first && runs.is_empty() {
                    let indent = if indent_text { "\u{2003}\u{2003}" } else { "" };
                    if let Some(marker) = marker {
                        part = format!("{marker} {indent}{part}").into();
                    } else if indent_text {
                        part = format!("{indent}{part}").into();
                    }
                }
                let mut run = rich_span(part).font(font).color(color);
                let hit = if let (Some((spine, block)), Some(sentence)) = (ink.pick, sentence)
                    && sentence.contains(&at)
                {
                    Some(PageHit::Sentence(Locator { spine, position: TextPosition { block, offset: sentence.start } }))
                } else {
                    href.map(|href| PageHit::Link(href.clone()))
                };
                if let Some(hit) = hit { run = run.link(hit); }
                if selected.as_ref().is_some_and(|range| range.contains(&at)) {
                    run = run.background(ink.colors.selected);
                }
                runs.push(run);
                at = until;
            }
            start = end;
        }
        let alignment = if settings.justify && matches!(kind, TextKind::Body) {
            TextAlignment::Justified
        } else {
            TextAlignment::Default
        };
        let width = (ink.width - padding.left - padding.right).max(0.0);
        if settings.hyphenate && width > 0.0 && !matches!(kind, TextKind::Preformatted) {
            let placements = ink.hyphens.get_or_init(|| {
                let Some(dictionary) = hyphenate::dictionary(book.language.as_deref().unwrap_or("en")) else {
                    return Vec::new();
                };
                hyphenate::line_hyphens(&dictionary, &value[range.clone()], &runs, TextSpec {
                    content: (),
                    bounds: Size::new(width, f32::INFINITY),
                    size: Pixels::from(size),
                    line_height: LineHeight::Relative(settings.line_spacing),
                    font: reader_font_for(settings.font),
                    align_x: alignment,
                    align_y: iced::alignment::Vertical::Top,
                    shaping: iced::advanced::text::Shaping::Advanced,
                    wrapping: Default::default(),
                })
            });
            hyphenate::insert_marks(&mut runs, placements, "-");
        }
        rich_text(runs)
            .size(size)
            .font(reader_font_for(settings.font))
            .line_height(LineHeight::Relative(settings.line_spacing))
            .align_x(alignment)
            .on_link_click(|hit| match hit {
                PageHit::Link(href) => Message::FollowLink(href),
                PageHit::Sentence(anchor) => Message::ListenSentence(anchor),
            })
            .width(Length::Fill)
            .color(foreground)
            .into()
    };
    container(content)
        .padding(padding)
        .width(Length::Fill)
        .into()
}

#[cfg(test)]
mod tests {
    use super::*;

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
        assert_eq!(open.chapter, 0);
        assert!(!open.document.blocks.is_empty());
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
        assert_eq!(reader.open.as_ref().unwrap().chapter, 0);

        let pages = reader
            .page_ranges(&reader.open.as_ref().unwrap().document.blocks)
            .len();
        for _ in 1..pages {
            let _ = reader.update(Message::Next);
            assert_eq!(
                reader.open.as_ref().unwrap().chapter,
                0,
                "the page turns stay within the chapter"
            );
        }
        let _ = reader.update(Message::Next);
        assert_eq!(reader.open.as_ref().unwrap().chapter, 1);
        let saved = reader.library.entry("sample.epub").unwrap().locator;
        assert_eq!(saved.map(|locator| locator.spine), Some(1));

        let _ = reader.update(Message::Next);
        assert_eq!(
            reader.open.as_ref().unwrap().chapter,
            1,
            "the last chapter holds"
        );
        let _ = reader.update(Message::Previous);
        assert_eq!(reader.open.as_ref().unwrap().chapter, 0);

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
        let pages = reader.page_ranges(&open.document.blocks);
        assert!(reader.plan_turn(false).unwrap().is_none());
        let target = reader.plan_turn(true).unwrap().unwrap();
        assert_eq!(target.chapter, 1);
        assert!(Arc::ptr_eq(&reader.page_ranges(&open.document.blocks), &pages));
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
        assert_eq!(reader.open.as_ref().unwrap().chapter, 1);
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
        open.document.anchors.insert("nested".into(), 3);
        let start = reader.current_locator().unwrap();
        assert_eq!(reader.current_section(reader.open.as_ref().unwrap()), Some(0));

        let _ = reader.update(Message::ToggleReaderControls);
        let _ = reader.update(Message::ToggleToc);
        let _ = reader.update(Message::JumpSection(1));

        let entry = Library::load(&root).unwrap().entry("sample.epub").unwrap().clone();
        let target = Locator { spine: 0, position: TextPosition { block: 3, offset: 0 } };
        assert_eq!(entry.locator, Some(target));
        assert_eq!(reader.current_locator(), Some(start), "both sections are on the same page");
        assert_eq!(reader.current_section(reader.open.as_ref().unwrap()), Some(1));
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
        assert_eq!((open.chapter, locator.spine, locator.position.block), (1, 1, 2));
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
        let _ = reader.update(Message::FollowLink("chapter2.xhtml".to_string()));
        assert_eq!(reader.open.as_ref().unwrap().chapter, 1);
        let locator = reader.current_locator();
        let saved = std::fs::read(root.join("library.json")).unwrap();
        let _ = reader.update(Message::ToggleReaderControls);
        assert!(reader.reader_controls);
        let _ = reader.update(Message::Back);
        assert!(!reader.reader_controls);
        assert_eq!(reader.current_locator(), locator);
        assert_eq!(std::fs::read(root.join("library.json")).unwrap(), saved);
        let _ = reader.update(Message::Back);
        assert_eq!(reader.open.as_ref().unwrap().chapter, 0);
        let _ = std::fs::remove_dir_all(root);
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
        let blocks = &reader.open.as_ref().unwrap().document.blocks;
        let pages = reader.page_ranges(blocks);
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
        let position = reader.page_position(blocks, continued);
        assert!(position.offset > 0);
        assert_eq!(
            reader.page_of_position(
                blocks,
                TextPosition {
                    block: position.block,
                    offset: position.offset,
                }
            ),
            continued
        );
        reader.open.as_mut().unwrap().page = continued;
        reader.record_position(None);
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
    fn spreads_turn_by_a_spread_and_auto_uses_wide_viewports() {
        let root = root("spreads");
        let mut reader = FolioReader::new(root.clone());
        let _ = reader.update(Message::SetPageMode(PageMode::Spread));
        reader.open("sample.epub");
        assert_eq!(reader.open.as_ref().unwrap().page, 0);
        let _ = reader.update(Message::Next);
        assert_eq!(reader.open.as_ref().unwrap().page, 2);
        let mut guard = 0;
        while reader.open.as_ref().unwrap().chapter == 0 && guard < 5 {
            let _ = reader.update(Message::Next);
            guard += 1;
        }
        assert_eq!(reader.open.as_ref().unwrap().chapter, 1);
        let _ = reader.update(Message::SetPageMode(PageMode::Auto));
        let _ = reader.update(Message::Viewport(1000.0, 800.0));
        assert_eq!(reader.page_step(), 2);
        let _ = reader.update(Message::Viewport(400.0, 800.0));
        assert_eq!(reader.page_step(), 1);
        let _ = std::fs::remove_dir_all(root);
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
        let pages = reader.page_ranges(&open.document.blocks);
        let fold = Tabletop { top: 421.0, bottom: 429.0 };
        let _ = reader.update(Message::PreviewProgress(0.9));
        assert!(reader.set_viewport(882.0, 850.0, Some(Fold::Tabletop(fold))));
        let open = reader.open.as_ref().unwrap();
        assert!(!Arc::ptr_eq(&pages, &reader.page_ranges(&open.document.blocks)));
        assert_eq!(reader.display_anchor(), Some(saved));
        assert!(reader.can_scrub_progress());
        assert!(!reader.page_band().contains(&fold.top));
        assert!(!reader.in_reader_footer(fold.top));
        assert!(reader.in_reader_footer(fold.bottom));
        assert!(reader.blank_page_tap(441.0).is_none());
        assert!(matches!(reader.blank_page_tap(860.0), Some(Message::Next)));

        let _ = reader.update(Message::PreviewProgress(0.95));
        // A resized window with too little space beneath the hinge falls back.
        assert!(reader.set_viewport(882.0, 610.0, Some(Fold::Tabletop(fold))));
        assert!(reader.tabletop().is_none() && reader.progress_preview.is_none());
        let _ = reader.update(Message::FinishProgress(0.95));
        reader.set_viewport(441.0, 990.0, None);
        assert_eq!(reader.display_anchor(), Some(saved));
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
        assert_eq!(reader.open.as_ref().unwrap().chapter, 0);
        let before = reader.library.settings.font_size;
        let _ = reader.update(Message::FontSize(2));
        assert_eq!(reader.library.settings.font_size, before + 2.0);
        let reloaded = Library::load(&root).unwrap();
        assert_eq!(reloaded.settings.theme, Theme::Paper);
        assert_eq!(reloaded.settings.font_size, before + 2.0);
        let _ = std::fs::remove_dir_all(root);
    }
}
