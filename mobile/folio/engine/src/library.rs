//! Imported books, reading positions and reader settings, persisted as JSON in the
//! app's private files directory:
//!
//! ```text
//! <root>/books/*.epub     imported books (copied in by the Android shell)
//! <root>/covers/*.png     cover thumbnails
//! <root>/library.json     entries, positions, settings and the sync sources
//! ```

use std::cell::Cell;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

use anyhow::{Context as _, Result};
use serde::{Deserialize, Serialize};

use crate::book::Book;
use crate::doc::Locator;
use crate::sync::SyncFolder;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Entry {
    /// File name inside `books/`; the entry's identity.
    pub file: String,
    pub title: String,
    pub authors: String,
    /// File name inside `covers/`.
    pub cover: Option<String>,
    pub size: u64,
    pub added: u64,
    /// Last time the book was opened (Unix seconds), 0 when never.
    pub opened: u64,
    pub locator: Option<Locator>,
    /// Book-wide progress in `0.0..=1.0`.
    pub progress: f32,
    /// When `locator` last changed, here or on another device (Unix milliseconds,
    /// 0 when unknown). The newer of two positions wins when they sync.
    #[serde(default)]
    pub position_updated: u64,
    /// The book's ISBN, digits only, when it declares one.
    #[serde(default)]
    pub isbn: String,
    /// What the reader called the book, when the book's own title is wrong or
    /// unhelpful; empty when it stands.
    #[serde(default)]
    pub title_override: String,
    /// The same for its authors.
    #[serde(default)]
    pub authors_override: String,
    /// Pages the reader marked, in the order they were made.
    #[serde(default)]
    pub bookmarks: Vec<Bookmark>,
}

/// A page the reader marked, kept by its position in the text.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Bookmark {
    pub locator: Locator,
    /// When it was made (Unix seconds, 0 when unknown).
    #[serde(default)]
    pub added: u64,
}

/// Marks `locator`, unless the page it starts is marked already; true when it
/// was added.
pub fn add_bookmark(bookmarks: &mut Vec<Bookmark>, locator: Locator, added: u64) -> bool {
    let marked = bookmarks.iter().any(|bookmark| bookmarks_share_page(bookmark.locator, locator));
    if marked {
        return false;
    }
    bookmarks.push(Bookmark { locator, added });
    true
}

/// Whether two positions start the same page: the same chapter and paragraph.
fn bookmarks_share_page(a: Locator, b: Locator) -> bool {
    a.spine == b.spine && a.position.block == b.position.block
}

impl Entry {
    /// The title to show: the reader's, when they set one.
    pub fn display_title(&self) -> &str {
        match self.title_override.is_empty() {
            true => &self.title,
            false => &self.title_override,
        }
    }

    /// The author line to show: the reader's, when they set one.
    pub fn display_authors(&self) -> &str {
        match self.authors_override.is_empty() {
            true => &self.authors,
            false => &self.authors_override,
        }
    }

    /// Carries over what the reader owns when the same file is described
    /// again: title and author edits, bookmarks, when it was added and last
    /// opened. The position and cover travel only when the file's size is
    /// unchanged, since different bytes need not support the same locator.
    /// New per-book reader preferences belong in this list too.
    pub fn preserve_reader_fields(&mut self, previous: &Self) {
        self.title_override.clone_from(&previous.title_override);
        self.authors_override.clone_from(&previous.authors_override);
        self.bookmarks.clone_from(&previous.bookmarks);
        if previous.added != 0 {
            self.added = previous.added;
        }
        self.opened = self.opened.max(previous.opened);
        if self.isbn.is_empty() {
            self.isbn.clone_from(&previous.isbn);
        }
        if self.size == previous.size {
            self.locator = previous.locator;
            self.progress = previous.progress;
            self.position_updated = previous.position_updated;
            self.cover.clone_from(&previous.cover);
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum FontChoice {
    /// Literata, Google's e-book serif (bundled).
    Literata,
    /// Noto Serif (Android system font).
    NotoSerif,
    /// Source Sans Pro (Android system font).
    SourceSans,
}

impl FontChoice {
    pub const ALL: [FontChoice; 3] = [FontChoice::Literata, FontChoice::NotoSerif, FontChoice::SourceSans];

    pub fn family(self) -> &'static str {
        match self {
            FontChoice::Literata => "Literata",
            FontChoice::NotoSerif => "Noto Serif",
            FontChoice::SourceSans => "Source Sans Pro",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            FontChoice::Literata => "Literata",
            FontChoice::NotoSerif => "Noto Serif",
            FontChoice::SourceSans => "Source Sans",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Theme {
    Paper,
    Sepia,
    Night,
    /// Pure black for OLED panels.
    Black,
}

impl Theme {
    pub const ALL: [Theme; 4] = [Theme::Paper, Theme::Sepia, Theme::Night, Theme::Black];

    pub fn label(self) -> &'static str {
        match self {
            Theme::Paper => "Paper",
            Theme::Sepia => "Sepia",
            Theme::Night => "Night",
            Theme::Black => "Black",
        }
    }

    /// Light pages, which need dark system bar icons.
    pub fn is_light(self) -> bool {
        matches!(self, Theme::Paper | Theme::Sepia)
    }
}

/// The theme to use while Android's dark mode is on.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum DarkModeTheme {
    /// Dark mode leaves the chosen theme alone.
    Same,
    Night,
    Black,
}

impl DarkModeTheme {
    pub const ALL: [DarkModeTheme; 3] = [DarkModeTheme::Same, DarkModeTheme::Night, DarkModeTheme::Black];

    pub fn label(self) -> &'static str {
        match self {
            DarkModeTheme::Same => "Keep theme",
            DarkModeTheme::Night => "Night",
            DarkModeTheme::Black => "Black",
        }
    }
}

/// How strongly body text stands out from the page, on light and dark themes alike.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum TextContrast {
    /// Text colour moved towards the page.
    Low,
    Normal,
    /// Strokes thickened slightly, colour moved towards black or white.
    High,
    /// Strokes thickened more, in black or white.
    Highest,
}

impl TextContrast {
    pub const ALL: [TextContrast; 4] = [TextContrast::Low, TextContrast::Normal, TextContrast::High, TextContrast::Highest];

    pub fn label(self) -> &'static str {
        match self {
            TextContrast::Low => "Low",
            TextContrast::Normal => "Normal",
            TextContrast::High => "High",
            TextContrast::Highest => "Highest",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum PageMode {
    /// Two pages when the window is wide enough or spans a vertical fold.
    Auto,
    Single,
    Spread,
}

impl PageMode {
    pub const ALL: [PageMode; 3] = [PageMode::Auto, PageMode::Single, PageMode::Spread];

    pub fn label(self) -> &'static str {
        match self {
            PageMode::Auto => "Auto",
            PageMode::Single => "One page",
            PageMode::Spread => "Two pages",
        }
    }
}

/// How the next spread replaces the current one.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum TurnAnimation {
    Instant,
    /// The spread slides sideways; a swipe drags it with the finger.
    Slide,
    /// The spreads cross-fade.
    Fade,
}

impl TurnAnimation {
    pub const ALL: [TurnAnimation; 3] = [TurnAnimation::Instant, TurnAnimation::Slide, TurnAnimation::Fade];

    pub fn label(self) -> &'static str {
        match self {
            TurnAnimation::Instant => "Instant",
            TurnAnimation::Slide => "Slide",
            TurnAnimation::Fade => "Fade",
        }
    }
}

/// What taps on the outer edges of the page do.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum TapZones {
    /// Left edge back, right edge forward.
    Edges,
    /// Either edge forward, for one-handed reading.
    BothForward,
    /// Left edge forward, right edge back.
    Reversed,
    /// Taps never turn pages; every tap opens the menu.
    Off,
}

impl TapZones {
    pub const ALL: [TapZones; 4] = [TapZones::Edges, TapZones::BothForward, TapZones::Reversed, TapZones::Off];

    pub fn label(self) -> &'static str {
        match self {
            TapZones::Edges => "Left back, right forward",
            TapZones::BothForward => "Both forward",
            TapZones::Reversed => "Left forward, right back",
            TapZones::Off => "Off",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub font: FontChoice,
    /// Body text size in logical pixels.
    pub font_size: f32,
    /// Line height as a multiple of the font size.
    pub line_spacing: f32,
    /// Horizontal page margin in logical pixels.
    pub margin: f32,
    pub theme: Theme,
    pub justify: bool,
    /// Book-style first-line indents instead of spaced paragraphs.
    pub indent_paragraphs: bool,
    /// Hyphenate body text when the book's language has patterns.
    pub hyphenate: bool,
    pub page_mode: PageMode,
    pub turn_animation: TurnAnimation,
    pub tap_zones: TapZones,
    /// Horizontal swipes turn pages.
    pub swipe: bool,
    /// Volume keys turn pages while a book is open.
    pub volume_keys: bool,
    /// Volume up, not volume down, turns forward.
    pub volume_keys_reversed: bool,
    pub keep_awake: bool,
    pub dark_mode_theme: DarkModeTheme,
    /// Honour the book's own alignment and its style sheets' bold, italic and
    /// monospace; off sets every book Folio's way.
    pub book_styles: bool,
    /// Show images; off skips them, for text-only reading.
    pub images: bool,
    pub text_contrast: TextContrast,
    /// Time and battery level in the running head while reading.
    pub status_line: bool,
    /// Book-server addresses used before, most recent first, for the dialog.
    pub recent_servers: Vec<String>,
    /// A user-selected companion server. Empty means no remote pack requests.
    pub audio_server: String,
    /// Suggested default; a book opts in to it explicitly.
    pub audio_voice: String,
    /// Per-book voice IDs, keyed by the library file name, not a server title.
    pub audio_choices: BTreeMap<String, String>,
    pub audio_speeds: BTreeMap<String, f32>,
    /// Page turns and jumps seek the active narration for this book.
    pub audio_link_text: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            font: FontChoice::Literata,
            font_size: 19.0,
            line_spacing: 1.5,
            margin: 28.0,
            theme: Theme::Paper,
            justify: true,
            indent_paragraphs: true,
            hyphenate: true,
            page_mode: PageMode::Auto,
            turn_animation: TurnAnimation::Instant,
            tap_zones: TapZones::Edges,
            swipe: true,
            volume_keys: true,
            volume_keys_reversed: false,
            keep_awake: true,
            dark_mode_theme: DarkModeTheme::Same,
            book_styles: true,
            images: true,
            text_contrast: TextContrast::Normal,
            status_line: false,
            recent_servers: Vec::new(),
            audio_server: String::new(),
            audio_voice: "system".into(),
            audio_choices: BTreeMap::new(),
            audio_speeds: BTreeMap::new(),
            audio_link_text: true,
        }
    }
}

impl Settings {
    pub const FONT_SIZES: (f32, f32) = (12.0, 40.0);
    pub const LINE_SPACINGS: (f32, f32) = (1.1, 2.2);
    pub const MARGINS: (f32, f32) = (8.0, 80.0);

    /// Remembers `address` as most recently used, once.
    pub fn remember_server(&mut self, address: &str) {
        self.recent_servers.retain(|known| known != address);
        self.recent_servers.insert(0, address.to_string());
        self.recent_servers.truncate(6);
    }

    /// Clamps values that may come from an older or hand-edited file.
    pub fn sanitized(mut self) -> Self {
        let clamp = |value: f32, (low, high): (f32, f32), default: f32| {
            if value.is_finite() { value.clamp(low, high) } else { default }
        };
        let defaults = Settings::default();
        self.font_size = clamp(self.font_size, Self::FONT_SIZES, defaults.font_size);
        self.line_spacing = clamp(self.line_spacing, Self::LINE_SPACINGS, defaults.line_spacing);
        self.margin = clamp(self.margin, Self::MARGINS, defaults.margin);
        for speed in self.audio_speeds.values_mut() {
            *speed = clamp(*speed, (0.65, 2.0), 1.0);
        }
        self
    }

    /// The theme in effect, given whether Android's dark mode is on.
    pub fn theme_for(&self, dark_mode: bool) -> Theme {
        match (dark_mode, self.dark_mode_theme) {
            (true, DarkModeTheme::Night) => Theme::Night,
            (true, DarkModeTheme::Black) => Theme::Black,
            _ => self.theme,
        }
    }
}

#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
struct Stored {
    entries: Vec<Entry>,
    settings: Settings,
    /// Every place books come from: a storage folder, book servers.
    sources: Vec<SyncFolder>,
    /// The one sync source of earlier versions; moved into `sources` when loading.
    #[serde(skip_serializing)]
    sync: Option<SyncFolder>,
}

pub struct Library {
    root: PathBuf,
    pub entries: Vec<Entry>,
    pub settings: Settings,
    /// Every place books and positions sync with: folders and book servers.
    pub sources: Vec<SyncFolder>,
}

/// Serialises read-modify-write edits to library indexes in this process.
static EDIT_LOCK: Mutex<()> = Mutex::new(());

thread_local! {
    /// Whether this thread is inside [`Library::edit`], so a nested edit is
    /// refused instead of deadlocking on the process lock.
    static EDITING: Cell<bool> = const { Cell::new(false) };
}

struct EditSession;

impl EditSession {
    fn begin() -> Result<Self> {
        EDITING.with(|editing| match editing.replace(true) {
            true => Err(anyhow::anyhow!("a library edit is already in progress on this thread")),
            false => Ok(Self),
        })
    }
}

impl Drop for EditSession {
    fn drop(&mut self) {
        EDITING.with(|editing| editing.set(false));
    }
}

impl Library {
    /// Loads `library.json` under `root`, creating the directory layout when missing.
    /// A corrupt index is set aside rather than overwritten, and the library starts empty.
    pub fn load(root: &Path) -> Result<Self> {
        std::fs::create_dir_all(root.join("books"))
            .with_context(|| format!("cannot create {}", root.display()))?;
        std::fs::create_dir_all(root.join("covers"))?;
        let index = root.join("library.json");
        let stored = match std::fs::read(&index) {
            Ok(bytes) => match serde_json::from_slice::<Stored>(&bytes) {
                Ok(stored) => stored,
                Err(error) => {
                    log::warn!("library index unreadable ({error}); keeping it as library.json.bad");
                    let _ = std::fs::rename(&index, root.join("library.json.bad"));
                    Stored::default()
                }
            },
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Stored::default(),
            Err(error) => return Err(error).context("cannot read library index"),
        };
        // A library written by an earlier version holds one source in `sync`.
        let mut sources = stored.sources;
        if let Some(legacy) = stored.sync
            && !sources.iter().any(|source| source.tree == legacy.tree)
        {
            sources.push(legacy);
        }
        // Titles and authors are shown as they are; a library written by an
        // earlier version, or by calibre, may hold untidy ones.
        let entries = stored.entries.into_iter().map(|mut entry| {
            entry.title = tidy_title(&entry.title, &entry.file);
            entry.authors = tidy_authors(&entry.authors);
            entry
        }).collect();
        Ok(Self { root: root.to_path_buf(), entries, settings: stored.settings.sanitized(), sources })
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    /// An empty library that only lives in memory, for when storage is unusable.
    pub fn empty(root: PathBuf) -> Self {
        Self { root, entries: Vec::new(), settings: Settings::default(), sources: Vec::new() }
    }

    /// Runs `change` against the latest on-disk index under the process-wide
    /// edit lock, then commits it atomically with [`Library::save`].
    ///
    /// Fetch, parse EPUBs and compute positions before calling: `change` runs
    /// while the lock is held and must only update fields. A nested
    /// [`Library::edit`] on the same thread is refused rather than deadlocked.
    pub fn edit<R>(root: &Path, change: impl FnOnce(&mut Self) -> Result<R>) -> Result<(Self, R)> {
        let _session = EditSession::begin()?;
        let _lock = EDIT_LOCK.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        let mut library = Self::load(root)?;
        let result = change(&mut library)?;
        library.save()?;
        Ok((library, result))
    }

    pub fn books_dir(&self) -> PathBuf {
        self.root.join("books")
    }

    pub fn covers_dir(&self) -> PathBuf {
        self.root.join("covers")
    }

    pub fn book_path(&self, file: &str) -> PathBuf {
        self.books_dir().join(file)
    }

    /// Writes the whole index atomically (temporary file + rename).
    ///
    /// Fixtures and code that owns the whole index may use this; production
    /// read-modify-write paths go through [`Library::edit`], which loads the
    /// latest index under the process lock before committing.
    pub fn save(&self) -> Result<()> {
        let stored = Stored {
            entries: self.entries.clone(),
            settings: self.settings.clone(),
            sources: self.sources.clone(),
            sync: None,
        };
        let bytes = serde_json::to_vec_pretty(&stored)?;
        let temporary = self.root.join("library.json.tmp");
        std::fs::write(&temporary, bytes)?;
        std::fs::rename(&temporary, self.root.join("library.json"))?;
        Ok(())
    }

    /// Reconciles the index with `books/`: drops entries whose file disappeared or
    /// changed size, and returns the files that still need metadata.
    pub fn scan(&mut self) -> Result<Vec<(String, u64)>> {
        let mut found = self.book_files()?;
        let covers = self.covers_dir();
        self.entries.retain(|entry| {
            let keep = found.iter().any(|(file, size)| *file == entry.file && *size == entry.size);
            if !keep && let Some(cover) = &entry.cover {
                let _ = std::fs::remove_file(covers.join(cover));
            }
            keep
        });
        found.retain(|(file, _)| !self.entries.iter().any(|entry| entry.file == *file));
        found.sort();
        Ok(found)
    }

    /// The source with `tree`, if it is one of them.
    pub fn source(&self, tree: &str) -> Option<&SyncFolder> {
        self.sources.iter().find(|source| source.tree == tree)
    }

    /// The source whose copies include `local`, if one does.
    pub fn source_of(&self, local: &str) -> Option<&SyncFolder> {
        self.sources.iter().find(|source| source.files.values().any(|file| file.local == local))
    }

    /// Where `tree` is in `sources`, for code that borrows entries alongside it.
    pub fn source_index(&self, tree: &str) -> Option<usize> {
        self.sources.iter().position(|source| source.tree == tree)
    }

    pub fn source_mut(&mut self, tree: &str) -> Option<&mut SyncFolder> {
        self.sources.iter_mut().find(|source| source.tree == tree)
    }

    /// The EPUB files in `books/` with their sizes, described or not.
    pub fn book_files(&self) -> Result<Vec<(String, u64)>> {
        let mut found = Vec::new();
        for item in std::fs::read_dir(self.books_dir())? {
            let item = item?;
            let name = item.file_name().to_string_lossy().into_owned();
            let is_epub = Path::new(&name)
                .extension()
                .is_some_and(|extension| extension.eq_ignore_ascii_case("epub"));
            if is_epub && item.file_type()?.is_file() {
                found.push((name, item.metadata()?.len()));
            }
        }
        Ok(found)
    }

    /// Builds an entry for a newly found book. Runs off the UI thread.
    pub fn describe(books_dir: &Path, file: &str, size: u64) -> Result<(Entry, Book)> {
        let book = Book::open(&books_dir.join(file))?;
        let entry = Entry {
            file: file.to_string(),
            title: book.title.clone(),
            authors: book.author_line(),
            cover: None,
            size,
            added: now(),
            opened: 0,
            locator: None,
            progress: 0.0,
            position_updated: 0,
            isbn: book.isbn.clone().unwrap_or_default(),
            title_override: String::new(),
            authors_override: String::new(),
            bookmarks: Vec::new(),
        };
        Ok((entry, book))
    }

    pub fn insert(&mut self, entry: Entry) {
        self.entries.retain(|existing| existing.file != entry.file);
        self.entries.push(entry);
    }

    /// Inserts a freshly described entry, keeping the reader's edits,
    /// bookmarks and, for an unchanged file, its position and cover. Use this
    /// instead of [`Library::insert`] for a file that may already be known.
    pub fn insert_described(&mut self, mut entry: Entry) {
        if let Some(index) = self.entries.iter().position(|existing| existing.file == entry.file) {
            let previous = self.entries.remove(index);
            entry.preserve_reader_fields(&previous);
        }
        self.entries.push(entry);
    }

    pub fn entry(&self, file: &str) -> Option<&Entry> {
        self.entries.iter().find(|entry| entry.file == file)
    }

    pub fn entry_mut(&mut self, file: &str) -> Option<&mut Entry> {
        self.entries.iter_mut().find(|entry| entry.file == file)
    }

    /// Records a reading position read here; `opened` marks the book as most recent.
    pub fn record_position(&mut self, file: &str, locator: Locator, progress: f32) {
        if let Some(entry) = self.entry_mut(file) {
            entry.locator = Some(locator);
            entry.progress = progress.clamp(0.0, 1.0);
            entry.opened = now();
            entry.position_updated = now_ms();
        }
    }

    /// Records a position stamped `updated` (Unix milliseconds), ignoring one
    /// older than the entry already holds: a delayed sync or checkpoint cannot
    /// move a book backwards over a newer read here or elsewhere. Returns
    /// whether it was recorded.
    pub fn record_position_at(
        &mut self,
        file: &str,
        locator: Locator,
        progress: f32,
        updated: u64,
    ) -> bool {
        let Some(entry) = self.entry_mut(file) else { return false };
        if updated < entry.position_updated {
            return false;
        }
        entry.locator = Some(locator);
        entry.progress = progress.clamp(0.0, 1.0);
        entry.position_updated = updated;
        entry.opened = entry.opened.max(updated / 1000);
        true
    }

    /// Deletes the book file, its cover and its entry. A book that came from the
    /// sync folder is not fetched again.
    pub fn remove(&mut self, file: &str) -> Result<()> {
        if let Some(index) = self.entries.iter().position(|entry| entry.file == file) {
            let entry = self.entries.remove(index);
            if let Some(cover) = entry.cover {
                let _ = std::fs::remove_file(self.covers_dir().join(cover));
            }
        }
        for source in &mut self.sources {
            source.forget_local(file);
        }
        match std::fs::remove_file(self.book_path(file)) {
            Err(error) if error.kind() != std::io::ErrorKind::NotFound => Err(error.into()),
            _ => Ok(()),
        }
    }

    /// Most recently read first, then most recently added, then title.
    pub fn sorted(&self) -> Vec<&Entry> {
        self.sorted_by(SortOrder::Recent)
    }

    /// The books in the order the shelf shows them.
    pub fn sorted_by(&self, order: SortOrder) -> Vec<&Entry> {
        let mut entries: Vec<&Entry> = self.entries.iter().collect();
        match order {
            SortOrder::Recent => entries.sort_by(|a, b| {
                b.opened
                    .cmp(&a.opened)
                    .then(b.added.cmp(&a.added))
                    .then_with(|| normalize(a.display_title()).cmp(&normalize(b.display_title())))
            }),
            SortOrder::Title => {
                entries.sort_by_cached_key(|entry| {
                    (normalize(entry.display_title()), normalize(entry.display_authors()), entry.file.clone())
                })
            }
            SortOrder::Author => {
                entries.sort_by_cached_key(|entry| {
                    (normalize(entry.display_authors()), normalize(entry.display_title()), entry.file.clone())
                })
            }
        }
        entries
    }
}

/// A title fit to show: one line, without a calibre metadata tail
/// (`Title -- Author -- Year -- Publisher -- ISBN -- hash`), and "Untitled"
/// for a bare hash or file name.
pub fn tidy_title(title: &str, file: &str) -> String {
    let title = title.split(" -- ").next().unwrap_or_default();
    let title = title.split_whitespace().collect::<Vec<_>>().join(" ");
    let title = title.trim_end_matches(".epub");
    let looks_like_junk = !title.contains(' ')
        && title.len() >= 16
        && title.chars().all(|ch| ch.is_ascii_alphanumeric() || "_-".contains(ch));
    if title.is_empty() || looks_like_junk {
        let stem = file.rsplit('/').next().unwrap_or(file).trim_end_matches(".epub");
        let stem = stem.split_whitespace().collect::<Vec<_>>().join(" ");
        return match stem.is_empty() {
            true => "Untitled".into(),
            false => tidy_loose(&stem),
        };
    }
    tidy_loose(title)
}

/// An author line fit to show; "Unknown" hides it.
pub fn tidy_authors(authors: &str) -> String {
    let authors = authors.split_whitespace().collect::<Vec<_>>().join(" ");
    let authors = authors.trim_end_matches('.').trim();
    match authors.eq_ignore_ascii_case("unknown") {
        true => String::new(),
        false => authors.to_string(),
    }
}

/// Underscores and dashes become spaces, so a file name reads as words.
fn tidy_loose(text: &str) -> String {
    text.replace(['_', '-'], " ").split_whitespace().collect::<Vec<_>>().join(" ")
}

/// How the shelf orders its books.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SortOrder {
    /// Most recently read first (the default).
    #[default]
    Recent,
    /// By title.
    Title,
    /// By author, then title.
    Author,
}

impl SortOrder {
    pub fn label(self) -> &'static str {
        match self {
            SortOrder::Recent => "Recent",
            SortOrder::Title => "Title",
            SortOrder::Author => "Author",
        }
    }
}

/// The work a book is, for grouping editions of it: its title and first author,
/// lowercased with punctuation, subtitles and a leading article dropped.
pub fn work_key(entry: &Entry) -> String {
    let title = normalize(entry.display_title().split([':', '(', '[']).next().unwrap_or_default());
    let title = title.split(" - ").next().unwrap_or_default().to_string();
    let title = ["the ", "a ", "an "].iter().find_map(|article| title.strip_prefix(article)).unwrap_or(&title);
    // The first author's surname, so "Jane Austen" and "Austen, Jane" agree.
    let first = entry.display_authors().split([',', ';', '&']).next().unwrap_or_default();
    let first = first.split(" and ").next().unwrap_or_default();
    let authors = normalize(first);
    let authors = authors.split_whitespace().last().unwrap_or_default();
    format!("{}|{authors}", title.trim())
}

/// Letters, digits and single spaces, lowercased.
fn normalize(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut space = false;
    for ch in text.chars() {
        if ch.is_alphanumeric() {
            out.extend(ch.to_lowercase());
            space = false;
        } else if !space && !out.is_empty() {
            out.push(' ');
            space = true;
        }
    }
    out
}

/// Whether two copies are the same work: the same title and author, and ISBNs
/// that agree where both declare one (two retellings keep their own cards).
pub fn same_work(a: &Entry, b: &Entry) -> bool {
    work_key(a) == work_key(b)
        && (a.isbn.is_empty() || b.isbn.is_empty() || a.isbn.eq_ignore_ascii_case(&b.isbn))
}

/// Whether `entry` matches a search: every word of it appears in the title or authors.
pub fn matches(entry: &Entry, query: &str) -> bool {
    let haystack = normalize(&format!("{} {}", entry.display_title(), entry.display_authors()));
    query.split_whitespace().all(|word| haystack.contains(&normalize(word)))
}

pub fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |elapsed| elapsed.as_secs())
}

pub fn now_ms() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |elapsed| elapsed.as_millis() as u64)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::book::tests::{temp_dir, write_sample_epub};
    use crate::doc::TextPosition;
    use crate::sync::{SourceKind, SyncedFile};

    #[test]
    fn scans_describes_persists_and_forgets_books() {
        let root = temp_dir("library");
        let mut library = Library::load(&root).unwrap();
        assert!(library.scan().unwrap().is_empty());

        let sample = write_sample_epub(&root);
        std::fs::rename(&sample, library.book_path("sample.epub")).unwrap();
        std::fs::write(library.book_path("notes.txt"), "not a book").unwrap();
        let found = library.scan().unwrap();
        assert_eq!(found.len(), 1, "only .epub files are books");
        let (file, size) = &found[0];
        let (entry, _book) = Library::describe(&library.books_dir(), file, *size).unwrap();
        assert_eq!((entry.title.as_str(), entry.authors.as_str()), ("A Test Book", "Ada Lovelace"));
        library.insert(entry);
        let locator = Locator { spine: 1, position: TextPosition { block: 2, offset: 7 } };
        library.record_position("sample.epub", locator, 1.5);
        library.settings.font_size = 500.0;
        library.save().unwrap();

        let mut reloaded = Library::load(&root).unwrap();
        assert!(reloaded.scan().unwrap().is_empty(), "known books are not described again");
        let entry = reloaded.entry("sample.epub").unwrap();
        assert_eq!((entry.locator, entry.progress), (Some(locator), 1.0));
        assert_eq!(reloaded.settings.font_size, Settings::FONT_SIZES.1, "settings are clamped on load");

        // Replacing the file with different content invalidates the entry.
        std::fs::write(reloaded.book_path("sample.epub"), "truncated").unwrap();
        assert_eq!(reloaded.scan().unwrap().len(), 1);
        assert!(reloaded.entry("sample.epub").is_none());

        // A book from the sync folder that is removed here is not fetched again.
        let mut folder = SyncFolder::new("content://tree".into(), "Books".into());
        folder.files.insert("Shelf/sample.epub".into(), SyncedFile { local: "sample.epub".into(), ..SyncedFile::default() });
        reloaded.sources = vec![folder];
        reloaded.remove("sample.epub").unwrap();
        assert!(!reloaded.book_path("sample.epub").exists());
        reloaded.save().unwrap();
        let synced = Library::load(&root).unwrap().sources.into_iter().next().expect("the sync folder is kept");
        assert!(synced.files["Shelf/sample.epub"].removed);
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn titles_and_authors_are_tidied_for_display() {
        assert_eq!(tidy_title("Pride  and\nPrejudice", "x.epub"), "Pride and Prejudice");
        assert_eq!(tidy_title("A Title -- Author -- 2025 -- Publisher -- 978 -- hash", "x.epub"), "A Title");
        assert_eq!(tidy_title("4M6V0NiA6t6ovigkMxTWBruf94IkPa5mmnheLehI", "Readable Name.epub"), "Readable Name");
        // A file-name-shaped title falls back to the file name, read as words.
        assert_eq!(tidy_title("D_-wwwroot-cleverpdf-110723v110", "clever pdf book.epub"), "clever pdf book");
        assert_eq!(tidy_title("D_-wwwroot-cleverpdf-110723v110", "D_-wwwroot.epub"), "D wwwroot");
        assert_eq!(tidy_title("", "Some Book.epub"), "Some Book");
        assert_eq!(tidy_title("", ""), "Untitled");
        assert_eq!(tidy_authors("  Jane   Austen "), "Jane Austen");
        assert_eq!(tidy_authors("Unknown"), "");
        assert_eq!(tidy_authors("unknown."), "");
    }

    #[test]
    fn a_page_is_marked_once_and_a_mark_is_kept_by_its_position() {
        let locator = |spine: usize, block: usize| Locator {
            spine,
            position: TextPosition { block, offset: 0 },
        };
        let mut marks = Vec::new();
        assert!(add_bookmark(&mut marks, locator(2, 5), 100));
        // The same paragraph again, from a different offset, is the same page.
        let same_page = Locator { spine: 2, position: TextPosition { block: 5, offset: 420 } };
        assert!(!add_bookmark(&mut marks, same_page, 200));
        assert!(add_bookmark(&mut marks, locator(2, 6), 300));
        assert_eq!(marks.iter().map(|mark| mark.added).collect::<Vec<_>>(), vec![100, 300]);
        let round_trip: Vec<Bookmark> = serde_json::from_str(&serde_json::to_string(&marks).unwrap()).unwrap();
        assert_eq!(round_trip, marks);
    }

    #[test]
    fn edits_stand_in_for_a_books_own_title_and_authors() {
        let mut book = Entry {
            file: "x.epub".into(),
            title: "4M6V0NiA6t6ovigkMxTWBruf94IkPa5mmnheLehI".into(),
            authors: String::new(),
            cover: None,
            size: 0,
            added: 0,
            opened: 0,
            locator: None,
            progress: 0.0,
            position_updated: 0,
            isbn: String::new(),
            title_override: String::new(),
            authors_override: String::new(),
            bookmarks: Vec::new(),
        };
        assert_eq!(book.display_title(), "4M6V0NiA6t6ovigkMxTWBruf94IkPa5mmnheLehI");
        book.title_override = "The Master Switch".into();
        book.authors_override = "Tim Wu".into();
        assert_eq!((book.display_title(), book.display_authors()), ("The Master Switch", "Tim Wu"));
        // An edit also decides what the card groups and searches with.
        assert_eq!(work_key(&book), "master switch|wu", "a leading article is dropped");
        assert!(matches(&book, "master wu"));
    }

    #[test]
    fn the_shelf_orders_by_recency_title_or_author() {
        let book = |file: &str, title: &str, authors: &str, opened: u64| Entry {
            file: file.into(),
            title: title.into(),
            authors: authors.into(),
            cover: None,
            size: 0,
            added: 0,
            opened,
            locator: None,
            progress: 0.0,
            position_updated: 0,
            isbn: String::new(),
            title_override: String::new(),
            authors_override: String::new(),
            bookmarks: Vec::new(),
        };
        let mut library = Library::empty(std::env::temp_dir());
        library.entries = vec![
            book("b.epub", "The Zebra", "Ada Author", 5),
            book("a.epub", "An Apple", "Zoe Writer", 9),
            book("c.epub", "Middle", "Ada Author", 0),
        ];
        let files = |order| library.sorted_by(order).into_iter().map(|entry| entry.file.clone()).collect::<Vec<_>>();
        assert_eq!(files(SortOrder::Recent), vec!["a.epub", "b.epub", "c.epub"]);
        assert_eq!(files(SortOrder::Title), vec!["a.epub", "c.epub", "b.epub"]);
        assert_eq!(files(SortOrder::Author), vec!["c.epub", "b.epub", "a.epub"], "Ada before Zoe, then by title");
    }

    #[test]
    fn editions_of_one_work_share_a_key_and_searches_match_any_word() {
        let book = |title: &str, authors: &str| Entry {
            file: String::new(),
            title: title.into(),
            authors: authors.into(),
            cover: None,
            size: 0,
            added: 0,
            opened: 0,
            locator: None,
            progress: 0.0,
            position_updated: 0,
            isbn: String::new(),
            title_override: String::new(),
            authors_override: String::new(),
            bookmarks: Vec::new(),
        };
        let first = book("Pride and Prejudice", "Jane Austen");
        assert_eq!(work_key(&first), work_key(&book("Pride and Prejudice: A Novel", "Jane Austen")));
        assert_eq!(work_key(&first), work_key(&book("The Pride and Prejudice", "Austen, Jane")));
        assert_ne!(work_key(&first), work_key(&book("Pride and Prejudice", "Seth Grahame-Smith")));
        assert_ne!(work_key(&first), work_key(&book("Emma", "Jane Austen")));
        // An ISBN separates two retellings that share a title and surname.
        let mut other = book("Pride and Prejudice", "Jane Austen");
        other.isbn = "9780141439518".into();
        let mut annotated = book("Pride and Prejudice", "Jane Austen");
        annotated.isbn = "9780451523542".into();
        assert!(same_work(&first, &annotated), "a copy without an ISBN joins either");
        assert!(!same_work(&other, &annotated), "two ISBNs disagree");
        assert!(same_work(&other, &other));
        assert!(matches(&first, "austen pride"));
        assert!(matches(&first, "PREJUDICE"));
        assert!(!matches(&first, "austen emma"));
    }

    #[test]
    fn a_single_source_of_the_older_format_becomes_the_first_of_several() {
        let root = temp_dir("legacy-source");
        let legacy = serde_json::json!({
            "entries": [],
            "settings": {},
            "sync": { "kind": "Bookshelf", "tree": "http://shelf:39300", "name": "shelf:39300", "files": {}, "last_sync": 7 }
        });
        std::fs::write(root.join("library.json"), legacy.to_string()).unwrap();
        let mut library = Library::load(&root).unwrap();
        assert_eq!(library.sources.len(), 1);
        assert_eq!(library.sources[0].tree, "http://shelf:39300");

        // Saving writes the list, and a second source joins it.
        library.sources.push(SyncFolder::calibre("http://books:6767".into(), "books:6767".into()));
        library.save().unwrap();
        let reloaded = Library::load(&root).unwrap();
        assert_eq!(
            reloaded.sources.iter().map(|source| (source.kind, source.tree.as_str())).collect::<Vec<_>>(),
            vec![(SourceKind::Bookshelf, "http://shelf:39300"), (SourceKind::Calibre, "http://books:6767")]
        );
        assert_eq!(reloaded.sources[0].last_sync, 7);
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn corrupt_index_is_kept_aside() {
        let root = temp_dir("corrupt");
        std::fs::write(root.join("library.json"), "{ not json").unwrap();
        let library = Library::load(&root).unwrap();
        assert!(library.entries.is_empty());
        assert!(root.join("library.json.bad").exists());
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn index_from_before_page_turn_settings_keeps_books_and_choices() {
        // The shape the first release wrote: no page-turn fields yet.
        let root = temp_dir("older-index");
        std::fs::write(
            root.join("library.json"),
            r#"{"entries":[{"file":"moby.epub","title":"Moby Dick","authors":"Herman Melville","cover":null,
                "size":814023,"added":1,"opened":2,"locator":{"spine":9,"position":{"block":4,"offset":17}},
                "progress":0.31}],
               "settings":{"font":"NotoSerif","font_size":21.0,"line_spacing":1.5,"margin":28.0,"theme":"Black",
                "justify":true,"indent_paragraphs":true,"hyphenate":true,"page_mode":"Auto",
                "volume_keys":false,"keep_awake":true}}"#,
        )
        .unwrap();
        let library = Library::load(&root).unwrap();
        assert!(!root.join("library.json.bad").exists(), "an older index is not treated as corrupt");
        let entry = library.entry("moby.epub").unwrap();
        assert_eq!(entry.locator.map(|locator| locator.position.offset), Some(17));
        let settings = &library.settings;
        assert_eq!((settings.font, settings.font_size, settings.theme), (FontChoice::NotoSerif, 21.0, Theme::Black));
        assert!(!settings.volume_keys, "an existing choice survives");
        assert_eq!(
            (settings.turn_animation, settings.tap_zones, settings.swipe, settings.volume_keys_reversed),
            (TurnAnimation::Instant, TapZones::Edges, true, false),
            "new settings start at the old behaviour"
        );
        assert_eq!(
            (settings.dark_mode_theme, settings.book_styles, settings.images, settings.text_contrast, settings.status_line),
            (DarkModeTheme::Same, true, true, TextContrast::Normal, false),
            "rendering settings start at the old behaviour"
        );
        assert_eq!((entry.position_updated, library.sources.is_empty()), (0, true));
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn edits_commit_the_latest_index_and_older_checkpoints_do_not_win() {
        let root = temp_dir("edit");
        let mut library = Library::load(&root).unwrap();
        let sample = write_sample_epub(&root);
        std::fs::rename(&sample, library.book_path("sample.epub")).unwrap();
        let (entry, _) = Library::describe(&library.books_dir(), "sample.epub", std::fs::metadata(library.book_path("sample.epub")).unwrap().len()).unwrap();
        library.insert(entry);
        let old_locator = Locator { spine: 1, position: TextPosition { block: 2, offset: 3 } };
        assert!(library.record_position_at("sample.epub", old_locator, 0.2, 1_000));
        library.settings.theme = Theme::Sepia;
        library.entry_mut("sample.epub").unwrap().title_override = "Before".into();
        library.save().unwrap();

        // A sync or checkpoint starts from this snapshot and reports later.
        let stale = Library::load(&root).unwrap();
        let stale_entry = stale.entry("sample.epub").unwrap().clone();

        // Meanwhile the reader moves on and edits unrelated fields.
        let newer_locator = Locator { spine: 4, position: TextPosition { block: 8, offset: 11 } };
        let bookmark = Bookmark { locator: newer_locator, added: 7 };
        let (_, ()) = Library::edit(&root, |latest| {
            latest.settings.theme = Theme::Black;
            latest.settings.font_size = 31.0;
            let entry = latest.entry_mut("sample.epub").unwrap();
            entry.title_override = "After".into();
            entry.bookmarks.push(bookmark);
            assert!(latest.record_position_at("sample.epub", newer_locator, 0.9, 5_000));
            Ok(())
        })
        .unwrap();

        // The delayed snapshot is applied field by field through an edit: the
        // latest index is loaded first, its settings and marks are untouched,
        // and the older checkpoint is refused.
        let (latest, recorded) = Library::edit(&root, |latest| {
            assert_eq!(latest.settings.theme, Theme::Black, "the latest index is loaded");
            assert_eq!(latest.settings.font_size, 31.0);
            Ok(latest.record_position_at(
                "sample.epub",
                stale_entry.locator.unwrap(),
                stale_entry.progress,
                stale_entry.position_updated,
            ))
        })
        .unwrap();
        assert!(!recorded, "an older checkpoint does not win");
        assert_eq!((latest.settings.theme, latest.settings.font_size), (Theme::Black, 31.0));
        let entry = latest.entry("sample.epub").unwrap();
        assert_eq!(entry.title_override, "After");
        assert_eq!(entry.bookmarks, vec![bookmark]);
        assert_eq!((entry.locator, entry.progress, entry.position_updated), (Some(newer_locator), 0.9, 5_000));

        // Re-entering edit on the same thread is refused, not deadlocked.
        let nested = Library::edit(&root, |_| Library::edit(&root, |_| Ok(())));
        assert!(nested.is_err_and(|error| error.to_string().contains("already in progress")));
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn describing_again_keeps_reader_edits_marks_and_an_unchanged_position() {
        let mut library = Library::empty(std::env::temp_dir());
        let locator = Locator { spine: 2, position: TextPosition { block: 5, offset: 9 } };
        let first = Entry {
            file: "book.epub".into(),
            title: "Old Title".into(),
            authors: "Old Author".into(),
            cover: Some("book.png".into()),
            size: 120,
            added: 10,
            opened: 20,
            locator: Some(locator),
            progress: 0.4,
            position_updated: 100,
            isbn: "9780000000000".into(),
            title_override: "My Title".into(),
            authors_override: "My Author".into(),
            bookmarks: vec![Bookmark { locator, added: 3 }],
        };
        library.insert(first.clone());

        // The same bytes described again: fresh metadata wins, the reader's
        // edits and marks stay, and the position and cover still describe it.
        let mut fresh = Entry { title: "New Title".into(), authors: "New Author".into(), added: 30, opened: 0, isbn: String::new(), cover: None, ..first.clone() };
        library.insert_described(fresh.clone());
        let entry = library.entry("book.epub").unwrap();
        assert_eq!((entry.title.as_str(), entry.authors.as_str()), ("New Title", "New Author"));
        assert_eq!((entry.title_override.as_str(), entry.authors_override.as_str()), ("My Title", "My Author"));
        assert_eq!(entry.bookmarks, first.bookmarks);
        assert_eq!((entry.locator, entry.progress, entry.position_updated), (Some(locator), 0.4, 100));
        assert_eq!((entry.cover.as_deref(), entry.added, entry.opened), (Some("book.png"), 10, 20));
        assert_eq!(entry.isbn, "9780000000000", "an older ISBN is kept when the new description has none");

        // Different bytes: metadata, edits and marks survive, but the locator
        // and cover may no longer be right.
        fresh.size = 240;
        fresh.title = "Replaced".into();
        fresh.added = 40;
        fresh.locator = None;
        fresh.progress = 0.0;
        fresh.position_updated = 0;
        library.insert_described(fresh);
        let entry = library.entry("book.epub").unwrap();
        assert_eq!(entry.title, "Replaced");
        assert_eq!((entry.title_override.as_str(), entry.bookmarks.len()), ("My Title", 1));
        assert_eq!((entry.locator, entry.progress, entry.position_updated), (None, 0.0, 0));
        assert_eq!(entry.cover, None);
        assert_eq!(entry.added, 10, "the book keeps when it first arrived");
    }

    #[test]
    fn a_position_older_than_the_entry_is_not_taken() {
        let mut library = Library::empty(std::env::temp_dir());
        let old = Locator { spine: 1, position: TextPosition { block: 1, offset: 1 } };
        let new = Locator { spine: 9, position: TextPosition { block: 9, offset: 9 } };
        library.entries.push(Entry {
            file: "book.epub".into(),
            title: "Book".into(),
            authors: String::new(),
            cover: None,
            size: 1,
            added: 0,
            opened: 0,
            locator: None,
            progress: 0.0,
            position_updated: 0,
            isbn: String::new(),
            title_override: String::new(),
            authors_override: String::new(),
            bookmarks: Vec::new(),
        });
        assert!(library.record_position_at("book.epub", old, 0.3, 200));
        assert!(!library.record_position_at("book.epub", new, 0.9, 100), "older loses");
        assert_eq!(library.entry("book.epub").unwrap().locator, Some(old));
        assert!(library.record_position_at("book.epub", new, 0.9, 300), "newer wins");
        assert!(!library.record_position_at("missing.epub", new, 0.9, 400), "an absent book is not created");
    }

    #[test]
    fn dark_mode_switches_only_to_the_chosen_dark_theme() {
        let mut settings = Settings { theme: Theme::Sepia, ..Settings::default() };
        assert_eq!((settings.theme_for(false), settings.theme_for(true)), (Theme::Sepia, Theme::Sepia));
        settings.dark_mode_theme = DarkModeTheme::Black;
        assert_eq!((settings.theme_for(false), settings.theme_for(true)), (Theme::Sepia, Theme::Black));
    }
}
