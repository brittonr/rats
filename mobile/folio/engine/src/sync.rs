//! Keeping the library in step with a sync source: a folder the user picked in
//! Android's system picker (a Storage Access Framework tree), or a bookshelf
//! server ([`crate::bookshelf`]). Which books to fetch is decided the same way
//! for both; for a folder, reading positions merge across devices through a
//! small JSON file in that folder.
//!
//! Pure logic. The shell lists the folder ([`Listing`]), carries out a [`Plan`]
//! (copies books, writes the positions file) and reports back ([`Applied`]).
//! Folio never deletes a book because it is missing from the source: a storage
//! app may list an unreachable folder as empty.

use std::collections::{BTreeMap, HashMap, HashSet};

use serde::{Deserialize, Serialize};

use crate::doc::Locator;
use crate::library::Entry;

/// The positions file, in the folder's top level.
pub const POSITIONS_FILE: &str = "folio-positions.json";
const POSITIONS_VERSION: u32 = 1;

/// Longest local file name, as the shell's own imports allow.
const MAX_NAME: usize = 120;

/// Where books and reading positions come from.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum SourceKind {
    /// A Storage Access Framework folder.
    #[default]
    Folder,
    /// A bookshelf server: an OPDS catalog plus its reader's positions.
    Bookshelf,
    /// A calibre content server: its OPDS catalog. It keeps reading positions
    /// in its own library, but offers no way to exchange them, so only books.
    Calibre,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SyncFolder {
    pub kind: SourceKind,
    /// The `content://` tree URI the shell holds a persisted permission for, or
    /// the catalog server's address.
    pub tree: String,
    /// Folder (and storage app) or catalog server name for the settings panel.
    pub name: String,
    /// The catalog's acquisition feed, as detected when connecting (a server's
    /// own address in its book links may not be one this device can reach).
    pub feed: String,
    /// Where a server exchanges reading positions, when it does: a bookshelf's
    /// own API, or a calibre positions service in front of it.
    pub positions: String,
    /// Path inside the folder (a catalog's download key) → the copy fetched from it.
    pub files: BTreeMap<String, SyncedFile>,
    /// End of the last sync that finished without errors (Unix seconds, 0: never).
    pub last_sync: u64,
    /// How the last attempt went, kept across restarts for the settings panel.
    #[serde(default)]
    pub last_outcome: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SyncedFile {
    /// File name in `books/`.
    pub local: String,
    pub size: u64,
    /// The storage app's last-modified time of the fetched version (Unix ms).
    pub modified: i64,
    /// Removed from the library here: not fetched again.
    pub removed: bool,
    /// Not a readable EPUB: fetched again only once it changes.
    pub unreadable: bool,
    /// Why it was skipped, for the settings panel.
    #[serde(default)]
    pub reason: String,
    /// The bookshelf's id for the book (its reading positions are keyed by it).
    pub book_id: String,
    /// The bookshelf's reader page for the book, which carries its saved position.
    pub reader: String,
    /// The position Folio last sent the bookshelf, or took from it.
    pub pushed: Option<Pushed>,
}

/// A reading position exchanged with a bookshelf.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Pushed {
    /// The CFI as the bookshelf holds it.
    pub cfi: String,
    /// The library entry's `position_updated` it stood for (Unix ms).
    pub updated: u64,
}

impl SyncFolder {
    pub fn new(tree: String, name: String) -> Self {
        Self { tree, name, ..Self::default() }
    }

    pub fn bookshelf(base: String, name: String) -> Self {
        Self { kind: SourceKind::Bookshelf, tree: base, name, ..Self::default() }
    }

    pub fn calibre(base: String, name: String) -> Self {
        Self { kind: SourceKind::Calibre, tree: base, name, ..Self::default() }
    }

    /// Whether the source keeps reading positions that a sync can exchange.
    pub fn shares_positions(&self) -> bool {
        self.kind == SourceKind::Bookshelf || !self.positions.is_empty()
    }

    /// Books this source skipped as unreadable: download key and record.
    pub fn skipped(&self) -> impl Iterator<Item = (&str, &SyncedFile)> {
        self.files.iter().filter(|(_, file)| file.unreadable && !file.removed).map(|(key, file)| (key.as_str(), file))
    }

    /// Tries every skipped book again on the next sync.
    pub fn retry_skipped(&mut self) -> usize {
        let mut retried = 0;
        for file in self.files.values_mut().filter(|file| file.unreadable) {
            file.unreadable = false;
            file.reason.clear();
            retried += 1;
        }
        retried
    }

    /// Path inside the folder of local file `local`, when it came from there.
    pub fn path_of(&self, local: &str) -> Option<&str> {
        self.files.iter().find(|(_, file)| file.local == local).map(|(path, _)| path.as_str())
    }

    /// `local` was removed from the library: it is not fetched again.
    pub fn forget_local(&mut self, local: &str) {
        for file in self.files.values_mut().filter(|file| file.local == local) {
            file.removed = true;
        }
    }

    /// `local` turned out not to be a readable EPUB, for `reason`.
    pub fn mark_unreadable(&mut self, local: &str, reason: &str) {
        for file in self.files.values_mut().filter(|file| file.local == local) {
            file.unreadable = true;
            file.reason = reason.to_string();
        }
    }
}

/// One EPUB in the folder, as the shell listed it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RemoteBook {
    /// Path inside the folder, `/`-separated (for example `Austen/Emma.epub`).
    pub path: String,
    /// The storage app's document ID, for fetching.
    pub document: String,
    pub size: u64,
    /// Last-modified time (Unix ms; 0 when the storage app does not say).
    pub modified: i64,
}

/// A small file read from the folder.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct RemoteText {
    pub document: String,
    pub text: String,
}

/// What the shell found in the folder.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Listing {
    /// Why the folder could not be listed; nothing else is set then.
    pub error: Option<String>,
    pub books: Vec<RemoteBook>,
    /// The positions file, when the folder has one.
    pub positions: Option<RemoteText>,
}

/// The shared positions file: where each book of the folder was last read.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct PositionsFile {
    /// Format version.
    pub folio: u32,
    /// Path inside the folder → position.
    pub books: BTreeMap<String, SyncedPosition>,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct SyncedPosition {
    pub locator: Locator,
    pub progress: f32,
    /// When it was read there (Unix ms).
    pub updated: u64,
}

impl SyncedPosition {
    /// Moves `entry` to this position, read elsewhere; the book counts as read then.
    pub fn apply_to(&self, entry: &mut Entry) {
        entry.locator = Some(self.locator);
        entry.progress = self.progress.clamp(0., 1.);
        entry.position_updated = self.updated;
        entry.opened = entry.opened.max(self.updated / 1000);
    }
}

/// A book to copy into `books/`.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Download {
    pub document: String,
    /// File name in `books/`.
    pub local: String,
    #[serde(skip)]
    pub path: String,
    #[serde(skip)]
    pub size: u64,
    #[serde(skip)]
    pub modified: i64,
    /// Replaces an older copy of the same book already in the library.
    #[serde(skip)]
    pub replaces: bool,
}

/// The positions file to write.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct PositionsWrite {
    /// The existing file's document ID; empty to create the file.
    pub document: String,
    pub text: String,
    /// Length of the file being replaced, for storage apps that cannot truncate.
    pub previous_length: usize,
}

/// What to do in one sync. Serialises to what the shell carries out.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct Plan {
    pub downloads: Vec<Download>,
    pub positions: Option<PositionsWrite>,
    /// Positions read more recently on another device: local file → position.
    #[serde(skip)]
    pub incoming: Vec<(String, SyncedPosition)>,
    /// Books already in the library under the same name and size: path → record.
    #[serde(skip)]
    pub adopted: Vec<(String, SyncedFile)>,
    /// The positions file could not be parsed; positions are left alone.
    #[serde(skip)]
    pub positions_unreadable: bool,
}

impl Plan {
    /// Whether the shell has anything to copy or write.
    pub fn has_work(&self) -> bool {
        !self.downloads.is_empty() || self.positions.is_some()
    }
}

/// The shell's report on a plan.
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(default)]
pub struct Applied {
    /// Why the plan could not be carried out at all.
    pub error: Option<String>,
    pub downloads: Vec<Fetched>,
    pub positions_written: bool,
    pub positions_error: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(default)]
pub struct Fetched {
    pub local: String,
    pub ok: bool,
    pub error: Option<String>,
}

/// Decides what to fetch and how positions merge. `on_disk` holds the files in
/// `books/` with their sizes, including ones not described yet (just fetched or
/// imported). `reading` is the book open in the reader: its copy is not replaced
/// and its position not overwritten while it is open; it is pushed after the
/// book closes.
pub fn plan(
    folder: &SyncFolder,
    entries: &[Entry],
    on_disk: &HashMap<String, u64>,
    listing: &Listing,
    reading: Option<&str>,
) -> Plan {
    let (downloads, adopted) = downloads(folder, entries, on_disk, listing, reading);
    let mut plan = Plan { downloads, adopted, ..Plan::default() };

    let remote = match &listing.positions {
        None => PositionsFile::default(),
        Some(file) => match serde_json::from_str::<PositionsFile>(&file.text) {
            Ok(remote) => remote,
            Err(error) => {
                log::warn!("{POSITIONS_FILE} unreadable: {error}");
                plan.positions_unreadable = true;
                return plan;
            }
        },
    };
    let mut merged = remote.clone();
    merged.folio = POSITIONS_VERSION;
    let linked = folder
        .files
        .iter()
        .filter(|(_, file)| !file.removed)
        .map(|(path, file)| (path.clone(), file.local.clone()))
        .chain(plan.adopted.iter().map(|(path, file)| (path.clone(), file.local.clone())))
        .chain(plan.downloads.iter().filter(|download| !download.replaces).map(|d| (d.path.clone(), d.local.clone())))
        .collect::<BTreeMap<String, String>>();
    for (path, local) in &linked {
        let open = reading == Some(local.as_str());
        let here = entries.iter().find(|entry| entry.file == *local).and_then(|entry| {
            entry.locator.map(|locator| SyncedPosition { locator, progress: entry.progress, updated: entry.position_updated })
        });
        match (here, remote.books.get(path).copied()) {
            (Some(here), Some(there)) if there.updated > here.updated => {
                if !open {
                    plan.incoming.push((local.clone(), there));
                }
            }
            (Some(here), Some(there)) if here.updated > there.updated => {
                merged.books.insert(path.clone(), here);
            }
            (Some(here), None) => {
                merged.books.insert(path.clone(), here);
            }
            (None, Some(there)) if !open => plan.incoming.push((local.clone(), there)),
            _ => {}
        }
    }
    let changed = merged != remote && !(listing.positions.is_none() && merged.books.is_empty());
    if changed && let Ok(text) = serde_json::to_string_pretty(&merged) {
        plan.positions = Some(PositionsWrite {
            document: listing.positions.as_ref().map(|file| file.document.clone()).unwrap_or_default(),
            previous_length: listing.positions.as_ref().map_or(0, |file| file.text.len()),
            text,
        });
    }
    plan
}

/// Which listed books to fetch, and which books already here (same name and size)
/// to link to the source instead: `(downloads, adopted)`. See [`plan`].
pub fn downloads(
    folder: &SyncFolder,
    entries: &[Entry],
    on_disk: &HashMap<String, u64>,
    listing: &Listing,
    reading: Option<&str>,
) -> (Vec<Download>, Vec<(String, SyncedFile)>) {
    let (mut downloads, mut adopted) = (Vec::new(), Vec::new());
    let mut taken: HashSet<String> = entries.iter().map(|entry| entry.file.clone()).collect();
    taken.extend(folder.files.values().map(|file| file.local.clone()));
    taken.extend(on_disk.keys().cloned());
    let present = |local: &str| on_disk.contains_key(local);

    let mut books: Vec<&RemoteBook> = listing.books.iter().collect();
    books.sort_by(|a, b| a.path.cmp(&b.path));
    for book in books {
        match folder.files.get(&book.path) {
            Some(file) if file.removed => {}
            Some(file) => {
                let changed = file.size != book.size || file.modified != book.modified;
                let wanted = if file.unreadable { changed } else { changed || !present(&file.local) };
                if wanted && reading != Some(file.local.as_str()) {
                    downloads.push(Download {
                        document: book.document.clone(),
                        local: file.local.clone(),
                        path: book.path.clone(),
                        size: book.size,
                        modified: book.modified,
                        replaces: present(&file.local),
                    });
                }
            }
            None => {
                let name = local_name(&book.path);
                // A copy imported by hand under the same name and size is the same book.
                let claimed = folder.files.values().any(|file| file.local == name)
                    || adopted.iter().any(|(_, file): &(String, SyncedFile)| file.local == name);
                if !claimed && on_disk.get(&name) == Some(&book.size) {
                    let record = SyncedFile { local: name, size: book.size, modified: book.modified, ..SyncedFile::default() };
                    adopted.push((book.path.clone(), record));
                    continue;
                }
                let local = unique_name(&name, &taken);
                taken.insert(local.clone());
                downloads.push(Download {
                    document: book.document.clone(),
                    local,
                    path: book.path.clone(),
                    size: book.size,
                    modified: book.modified,
                    replaces: false,
                });
            }
        }
    }
    (downloads, adopted)
}

/// A safe `books/` file name for a book at `path` inside the folder, matching the
/// shell's own imports: no path separators or reserved characters, `.epub` last.
pub fn local_name(path: &str) -> String {
    let base = path.rsplit('/').next().unwrap_or(path);
    let mut name: String = base
        .chars()
        .map(|ch| if ch.is_control() || "\\/:*?\"<>|".contains(ch) { '_' } else { ch })
        .collect::<String>()
        .trim()
        .to_string();
    if name.is_empty() || name.starts_with('.') {
        name = format!("book{name}");
    }
    if !name.to_ascii_lowercase().ends_with(".epub") {
        name.push_str(".epub");
    }
    if name.len() > MAX_NAME {
        let mut end = MAX_NAME - ".epub".len();
        while !name.is_char_boundary(end) {
            end -= 1;
        }
        name = format!("{}.epub", &name[..end]);
    }
    name
}

/// `name`, or `name (2).epub`, `name (3).epub`… if it is taken.
fn unique_name(name: &str, taken: &HashSet<String>) -> String {
    if !taken.contains(name) {
        return name.to_string();
    }
    let stem = &name[..name.len() - ".epub".len()];
    (2..).map(|counter| format!("{stem} ({counter}).epub")).find(|candidate| !taken.contains(candidate)).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_skipped_book_records_why_and_can_be_retried() {
        let mut folder = SyncFolder::new("content://tree".into(), "Books".into());
        folder.files.insert(
            "Shelf/sample.epub".into(),
            SyncedFile { local: "sample.epub".into(), ..SyncedFile::default() },
        );
        folder.mark_unreadable("sample.epub", "not a readable EPUB (bad zip)");
        let skipped: Vec<_> = folder.skipped().map(|(key, file)| (key.to_string(), file.reason.clone())).collect();
        assert_eq!(skipped, vec![("Shelf/sample.epub".to_string(), "not a readable EPUB (bad zip)".to_string())]);
        assert_eq!(folder.retry_skipped(), 1);
        assert_eq!(folder.skipped().count(), 0);
        assert_eq!(folder.files["Shelf/sample.epub"].reason, "");
    }

    use super::*;
    use crate::doc::TextPosition;

    /// `books/` holding exactly the described books.
    fn disk(entries: &[Entry]) -> HashMap<String, u64> {
        entries.iter().map(|entry| (entry.file.clone(), entry.size)).collect()
    }

    fn entry(file: &str, size: u64, position: Option<(usize, u64)>) -> Entry {
        Entry {
            file: file.to_string(),
            title: file.to_string(),
            authors: String::new(),
            cover: None,
            size,
            added: 1,
            opened: 1,
            locator: position.map(|(spine, _)| Locator { spine, position: TextPosition { block: 3, offset: 7 } }),
            progress: position.map_or(0., |(spine, _)| spine as f32 / 10.),
            position_updated: position.map_or(0, |(_, updated)| updated),
            isbn: String::new(),
            title_override: String::new(),
            authors_override: String::new(),
            bookmarks: Vec::new(),
        }
    }

    fn remote(path: &str, size: u64, modified: i64) -> RemoteBook {
        RemoteBook { path: path.to_string(), document: format!("doc:{path}"), size, modified }
    }

    fn synced(local: &str, size: u64, modified: i64) -> SyncedFile {
        SyncedFile { local: local.to_string(), size, modified, ..SyncedFile::default() }
    }

    fn folder(files: &[(&str, SyncedFile)]) -> SyncFolder {
        let mut folder = SyncFolder::new("content://tree".into(), "Books".into());
        folder.files = files.iter().map(|(path, file)| (path.to_string(), file.clone())).collect();
        folder
    }

    fn positions(books: &[(&str, usize, u64)]) -> RemoteText {
        let file = PositionsFile {
            folio: POSITIONS_VERSION,
            books: books
                .iter()
                .map(|&(path, spine, updated)| {
                    let locator = Locator { spine, position: TextPosition { block: 1, offset: 0 } };
                    (path.to_string(), SyncedPosition { locator, progress: 0.5, updated })
                })
                .collect(),
        };
        RemoteText { document: "doc:positions".into(), text: serde_json::to_string(&file).unwrap() }
    }

    fn written(plan: &Plan) -> PositionsFile {
        serde_json::from_str(&plan.positions.as_ref().expect("a positions write").text).unwrap()
    }

    #[test]
    fn new_books_are_fetched_under_free_names_and_nothing_is_deleted() {
        let entries = [entry("Emma.epub", 10, None), entry("Kept.epub", 5, None)];
        let listing = Listing {
            books: vec![remote("Austen/Emma.epub", 99, 1), remote("Shelley/Frankenstein.epub", 20, 1)],
            ..Listing::default()
        };
        let plan = plan(&folder(&[]), &entries, &disk(&entries), &listing, None);
        let fetched: Vec<(&str, &str)> = plan.downloads.iter().map(|d| (d.path.as_str(), d.local.as_str())).collect();
        // A different book already called Emma.epub keeps its name.
        assert_eq!(fetched, [("Austen/Emma.epub", "Emma (2).epub"), ("Shelley/Frankenstein.epub", "Frankenstein.epub")]);
        assert!(plan.downloads.iter().all(|download| !download.replaces));
        // An empty listing (for example an unreachable folder) fetches and removes nothing.
        let linked = folder(&[("Austen/Emma.epub", synced("Emma.epub", 10, 1))]);
        let empty = super::plan(&linked, &entries, &disk(&entries), &Listing::default(), None);
        assert!(empty.downloads.is_empty() && empty.positions.is_none());
    }

    #[test]
    fn only_changed_or_missing_copies_are_fetched_again() {
        let entries = [entry("Emma.epub", 10, None), entry("Dracula.epub", 30, None)];
        let mut gone = synced("Gone.epub", 4, 1);
        gone.removed = true;
        let mut broken = synced("Broken.epub", 8, 1);
        broken.unreadable = true;
        let folder = folder(&[
            ("Emma.epub", synced("Emma.epub", 10, 1)),
            ("Dracula.epub", synced("Dracula.epub", 30, 1)),
            ("Lost.epub", synced("Lost.epub", 6, 1)),
            ("Gone.epub", gone),
            ("Broken.epub", broken),
        ]);
        let listing = Listing {
            books: vec![
                remote("Emma.epub", 10, 1),
                remote("Dracula.epub", 31, 2),
                remote("Lost.epub", 6, 1),
                remote("Gone.epub", 4, 1),
                remote("Broken.epub", 8, 1),
            ],
            ..Listing::default()
        };
        let plan = plan(&folder, &entries, &disk(&entries), &listing, None);
        let fetched: Vec<(&str, bool)> = plan.downloads.iter().map(|d| (d.local.as_str(), d.replaces)).collect();
        // Changed: replaced in place. Lost locally: fetched again. Unchanged, removed
        // here, or unreadable and unchanged: left alone.
        assert_eq!(fetched, [("Dracula.epub", true), ("Lost.epub", false)]);

        let mut changed = listing.clone();
        changed.books[4].modified = 2;
        let again = super::plan(&folder, &entries, &disk(&entries), &changed, Some("Dracula.epub"));
        let fetched: Vec<&str> = again.downloads.iter().map(|d| d.local.as_str()).collect();
        // The book open in the reader is not replaced under it; a fixed file is retried.
        assert_eq!(fetched, ["Broken.epub", "Lost.epub"]);

        // Fetched but not described yet: on disk, not in the library. Not fetched twice.
        let mut fetching = disk(&entries);
        fetching.insert("Lost.epub".into(), 6);
        let pending = super::plan(&folder, &entries, &fetching, &listing, None);
        assert_eq!(pending.downloads.iter().map(|d| d.local.as_str()).collect::<Vec<_>>(), ["Dracula.epub"]);
    }

    #[test]
    fn a_copy_already_here_is_adopted_instead_of_fetched_twice() {
        let entries = [entry("Emma.epub", 10, Some((2, 50)))];
        let listing = Listing { books: vec![remote("Austen/Emma.epub", 10, 7)], ..Listing::default() };
        let plan = plan(&folder(&[]), &entries, &disk(&entries), &listing, None);
        assert!(plan.downloads.is_empty());
        assert_eq!(plan.adopted, [("Austen/Emma.epub".to_string(), synced("Emma.epub", 10, 7))]);
        // Its position starts the shared file.
        assert_eq!(written(&plan).books["Austen/Emma.epub"].updated, 50);
        assert!(plan.positions.as_ref().unwrap().document.is_empty(), "the file is created");
    }

    #[test]
    fn positions_merge_newest_first_and_keep_other_devices_books() {
        let entries = [entry("A.epub", 1, Some((1, 100))), entry("B.epub", 1, Some((2, 300))), entry("C.epub", 1, None)];
        let folder = folder(&[
            ("A.epub", synced("A.epub", 1, 1)),
            ("B.epub", synced("B.epub", 1, 1)),
            ("C.epub", synced("C.epub", 1, 1)),
        ]);
        let listing = Listing {
            books: vec![remote("A.epub", 1, 1), remote("B.epub", 1, 1), remote("C.epub", 1, 1)],
            positions: Some(positions(&[("A.epub", 5, 200), ("B.epub", 6, 250), ("C.epub", 7, 90), ("Elsewhere.epub", 8, 10)])),
            ..Listing::default()
        };
        let plan = plan(&folder, &entries, &disk(&entries), &listing, None);
        let incoming: Vec<(&str, usize)> = plan.incoming.iter().map(|(local, p)| (local.as_str(), p.locator.spine)).collect();
        // A was read further on the other device; C was never opened here.
        assert_eq!(incoming, [("A.epub", 5), ("C.epub", 7)]);
        let file = written(&plan);
        assert_eq!(file.books["B.epub"].locator.spine, 2, "the newer local position is written");
        assert_eq!(file.books["A.epub"].locator.spine, 5, "the newer remote position stays");
        assert_eq!(file.books["Elsewhere.epub"].locator.spine, 8, "books this device does not have are kept");
        assert_eq!(plan.positions.as_ref().unwrap().document, "doc:positions");

        // Nothing newer here: the file is left as it is.
        let quiet = [entry("A.epub", 1, Some((5, 200))), entry("B.epub", 1, Some((6, 250))), entry("C.epub", 1, Some((7, 90)))];
        let unchanged = super::plan(&folder, &quiet, &disk(&quiet), &listing, None);
        assert!(unchanged.incoming.is_empty() && unchanged.positions.is_none());
    }

    #[test]
    fn the_open_book_keeps_its_position_and_a_broken_file_is_not_overwritten() {
        let entries = [entry("A.epub", 1, Some((1, 100)))];
        let folder = folder(&[("A.epub", synced("A.epub", 1, 1))]);
        let mut listing = Listing {
            books: vec![remote("A.epub", 1, 1)],
            positions: Some(positions(&[("A.epub", 9, 500)])),
            ..Listing::default()
        };
        let reading = plan(&folder, &entries, &disk(&entries), &listing, Some("A.epub"));
        assert!(reading.incoming.is_empty(), "the reader's position is not replaced under it");
        assert!(reading.positions.is_none());

        listing.positions = Some(RemoteText { document: "doc:positions".into(), text: "{\"folio\": 1, \"books\": {".into() });
        let broken = plan(&folder, &entries, &disk(&entries), &listing, None);
        assert!(broken.positions_unreadable && broken.positions.is_none());
    }

    #[test]
    fn new_books_take_positions_read_on_another_device() {
        let listing = Listing {
            books: vec![remote("Shelley/Frankenstein.epub", 20, 1)],
            positions: Some(positions(&[("Shelley/Frankenstein.epub", 4, 900)])),
            ..Listing::default()
        };
        let plan = plan(&folder(&[]), &[], &HashMap::new(), &listing, None);
        assert_eq!(plan.downloads[0].local, "Frankenstein.epub");
        assert_eq!(plan.incoming.len(), 1);
        assert_eq!((plan.incoming[0].0.as_str(), plan.incoming[0].1.updated), ("Frankenstein.epub", 900));
        assert!(plan.positions.is_none(), "nothing new to tell the other devices");

        let mut book = entry("Frankenstein.epub", 20, None);
        plan.incoming[0].1.apply_to(&mut book);
        assert_eq!((book.locator.map(|locator| locator.spine), book.position_updated, book.opened), (Some(4), 900, 1));
        assert_eq!(book.progress, 0.5);
    }

    #[test]
    fn local_names_are_safe_and_unique() {
        assert_eq!(local_name("Austen/Emma.epub"), "Emma.epub");
        assert_eq!(local_name("a/b:c?.EPUB"), "b_c_.EPUB");
        assert_eq!(local_name(".hidden.epub"), "book.hidden.epub");
        assert_eq!(local_name("notes"), "notes.epub");
        let long = format!("{}.epub", "é".repeat(100));
        let name = local_name(&long);
        assert!(name.len() <= MAX_NAME && name.ends_with(".epub") && name.starts_with('é'));
        let taken: HashSet<String> = ["Emma.epub".to_string(), "Emma (2).epub".to_string()].into_iter().collect();
        assert_eq!(unique_name("Emma.epub", &taken), "Emma (3).epub");
    }
}
