//! Catalog source sync for the Iced shell.
//!
//! The pure engine decides what to fetch; this module performs the network and
//! file operations for OPDS catalogs and Android Storage Access Framework folders.

#[cfg(target_os = "android")]
use jni::JavaVM;
#[cfg(target_os = "android")]
use jni::objects::{JObject, JString, JValue};
use std::collections::{HashMap, HashSet};
use std::path::Path;
#[cfg(any(target_os = "android", test))]
use std::path::PathBuf;
#[cfg(any(target_os = "android", test))]
use std::sync::{Arc, Mutex, mpsc};
#[cfg(target_os = "android")]
use std::sync::LazyLock;
#[cfg(target_os = "android")]
use winit::platform::android::activity::AndroidApp;

use folio_engine::book::Book;
use folio_engine::bookshelf::{self, Decision};
use folio_engine::calibre;
use folio_engine::catalog::{self, Served};
use folio_engine::cfi;
use folio_engine::doc::Locator;
use folio_engine::library::{Entry, Library};
use folio_engine::sync::{
    self, Download, Listing, Pushed, RemoteBook, SourceKind, SyncFolder, SyncedFile,
};
use quick_xml::events::Event;
use quick_xml::{Reader, XmlVersion};
#[cfg(any(target_os = "android", test))]
use ratcore::task_slots::TaskGeneration;

#[cfg(any(target_os = "android", test))]
#[derive(Default)]
struct SyncMailboxInner {
    pending_report: Option<(TaskGeneration, SyncReport)>,
    folder_chosen: Option<(String, String)>,
    #[cfg(target_os = "android")]
    android_app: Option<AndroidApp>,
}

/// Consolidated latest-wins mailbox for background catalog/folder sync results
/// and Android folder-picker replies.
#[cfg(any(target_os = "android", test))]
pub(crate) struct SyncMailbox {
    inner: Mutex<SyncMailboxInner>,
}

#[cfg(any(target_os = "android", test))]
impl SyncMailbox {
    pub(crate) const fn new() -> Self {
        Self {
            inner: Mutex::new(SyncMailboxInner {
                pending_report: None,
                folder_chosen: None,
                #[cfg(target_os = "android")]
                android_app: None,
            }),
        }
    }

    pub(crate) fn queue_folder_chosen(&self, tree: String, name: String) {
        let mut guard = self
            .inner
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        guard.folder_chosen = Some((tree, name));
    }

    pub(crate) fn take_folder_chosen(&self) -> Option<(String, String)> {
        self.inner
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .folder_chosen
            .take()
    }

    /// Publishes a sync report using latest-wins monotonic generation semantics
    /// so an older worker pass can never clobber a newer completed report.
    pub(crate) fn publish_report(&self, generation: TaskGeneration, report: SyncReport) {
        let mut guard = self
            .inner
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let newer = guard
            .pending_report
            .as_ref()
            .is_none_or(|(existing, _)| generation.get() >= existing.get());
        if newer {
            guard.pending_report = Some((generation, report));
        }
    }

    pub(crate) fn take_report(&self) -> Option<(TaskGeneration, SyncReport)> {
        self.inner
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .pending_report
            .take()
    }

    #[cfg(target_os = "android")]
    pub(crate) fn set_android_app(&self, app: AndroidApp) {
        let mut guard = self
            .inner
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        if guard.android_app.is_none() {
            guard.android_app = Some(app);
        }
    }

    #[cfg(target_os = "android")]
    pub(crate) fn android_app(&self) -> Option<AndroidApp> {
        self.inner
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .android_app
            .clone()
    }
}

/// One queued background sync job.
#[cfg(any(target_os = "android", test))]
pub(crate) struct SyncJob {
    pub root: PathBuf,
    pub source: SyncFolder,
    pub confirmed: bool,
    pub generation: TaskGeneration,
}

/// Single-worker bounded latest-wins actor for background sync passes.
///
/// Replaces unbounded `std::thread::spawn` calls with strictly bounded
/// concurrency (at most one sync pass runs at a time) while coalescing rapid
/// sync requests onto the latest queued job.
#[cfg(any(target_os = "android", test))]
pub(crate) struct SyncSourceActor {
    latest_job: Arc<Mutex<Option<SyncJob>>>,
    signal: mpsc::SyncSender<()>,
}

#[cfg(any(target_os = "android", test))]
impl SyncSourceActor {
    pub(crate) fn spawn_with_runner<F>(name: &str, mut runner: F) -> Self
    where
        F: FnMut(SyncJob) + Send + 'static,
    {
        let latest_job: Arc<Mutex<Option<SyncJob>>> = Arc::new(Mutex::new(None));
        let worker_job = latest_job.clone();
        let (signal, rx) = mpsc::sync_channel::<()>(1);
        if let Err(error) = std::thread::Builder::new()
            .name(name.into())
            .spawn(move || {
                while rx.recv().is_ok() {
                    loop {
                        let next = worker_job
                            .lock()
                            .unwrap_or_else(|poisoned| poisoned.into_inner())
                            .take();
                        let Some(job) = next else { break };
                        runner(job);
                    }
                }
            })
        {
            log::warn!("Could not start sync source actor: {error}");
        }
        Self { latest_job, signal }
    }

    pub(crate) fn submit(&self, job: SyncJob) {
        *self
            .latest_job
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner()) = Some(job);
        let _ = self.signal.try_send(());
    }
}

#[cfg(target_os = "android")]
static MAILBOX: SyncMailbox = SyncMailbox::new();

#[cfg(target_os = "android")]
static SYNC_ACTOR: LazyLock<SyncSourceActor> = LazyLock::new(|| {
    SyncSourceActor::spawn_with_runner("folio-sync-source", |job| {
        // Dispatch by transport: older builds also used Folder as the initial
        // kind for HTTP catalog records that had not been probed yet.
        let report = if job.source.tree.starts_with("content://") {
            match MAILBOX.android_app() {
                Some(app) => sync_folder(&job.root, job.source, app, job.confirmed),
                None => SyncReport {
                    source: Some(job.source),
                    entries: Vec::new(),
                    fetched: 0,
                    error: Some("Android folder bridge is unavailable".into()),
                    confirmation: None,
                },
            }
        } else {
            sync_catalog(&job.root, job.source, job.confirmed)
        };
        log::debug!("sync: background done error={:?}", report.error);
        MAILBOX.publish_report(job.generation, report);
        crate::android::wake_reader();
    })
});

#[cfg(target_os = "android")]
pub fn queue_folder_chosen(tree: String, name: String) {
    MAILBOX.queue_folder_chosen(tree, name);
}

#[derive(Debug, Clone)]
pub struct SyncReport {
    /// The source's record after the commit, when it is still in the library.
    /// `None` when it was removed while the sync was running.
    pub source: Option<SyncFolder>,
    /// The committed index, for display only. The UI reloads the latest index
    /// on receipt; it must never write this snapshot back.
    pub entries: Vec<Entry>,
    pub fetched: usize,
    pub error: Option<String>,
    pub confirmation: Option<Confirmation>,
}

#[derive(Debug, Clone)]
pub struct Confirmation {
    pub books: usize,
    pub bytes: u64,
}

/// A source position mapped to a locator in the local copy, ready to commit.
struct TakenPosition {
    tree: String,
    path: String,
    local: String,
    /// The local file's size when the server CFI was mapped; a different
    /// size means the copy was replaced and the locator cannot be trusted.
    size: u64,
    locator: Locator,
    progress: f32,
    updated: u64,
}

/// A position the source stored, to remember on its file record.
struct StoredPush {
    tree: String,
    path: String,
    local: String,
    pushed: Pushed,
}

/// What one sync changes in the index, gathered outside the edit lock.
struct SyncCommit {
    source: SyncFolder,
    /// Whether the source was in the index when the sync started: when it is
    /// gone now, the reader removed it and the sync does not add it back.
    had_source: bool,
    /// Only the file records this pass fetched or adopted.
    upserts: Vec<(String, SyncedFile)>,
    described: Vec<Entry>,
    /// Entry files the pre-sync listing did not match; confirmed by stat below.
    stale: Vec<String>,
    takes: Vec<TakenPosition>,
    pushes: Vec<StoredPush>,
}

/// Applies a sync's intended source-file, entry and position changes in one
/// edit against the latest index. Network work and EPUB parsing have finished.
fn commit_sync(root: &Path, commit: SyncCommit) -> Result<Library, String> {
    let SyncCommit { source, had_source, upserts, described, stale, takes, pushes } = commit;
    let (library, covers) = Library::edit(root, move |library| {
        let mut covers = Vec::new();
        // A book the reader removed while the pass ran is not described again,
        // even when the source copy arrived after the removal.
        let removed: HashSet<String> = library
            .sources
            .iter()
            .flat_map(|source| source.files.values())
            .filter(|file| file.removed)
            .map(|file| file.local.clone())
            .collect();
        for file in stale {
            let Some(entry) = library.entry(&file).cloned() else { continue };
            // A file added or replaced after the listing keeps its entry.
            let current = std::fs::metadata(library.book_path(&file)).ok().map(|metadata| metadata.len());
            if current == Some(entry.size) {
                continue;
            }
            // A fresh description carries the reader's edits and marks over;
            // only a file with no description loses its entry.
            let re_described = current.is_some_and(|size| {
                described.iter().any(|candidate| candidate.file == file && candidate.size == size)
            });
            if let Some(cover) = entry.cover {
                covers.push(cover);
            }
            if !re_described {
                library.entries.retain(|candidate| candidate.file != file);
            }
        }
        for entry in described {
            if removed.contains(&entry.file) {
                continue;
            }
            let present =
                std::fs::metadata(library.book_path(&entry.file)).is_ok_and(|metadata| metadata.len() == entry.size);
            let known = library.entry(&entry.file).is_some_and(|existing| existing.size == entry.size);
            if present && !known {
                library.insert_described(entry);
            }
        }
        apply_source(library, source, had_source, upserts);
        for take in takes {
            let current = library
                .source(&take.tree)
                .and_then(|source| source.files.get(&take.path))
                .is_some_and(|file| !file.removed && file.local == take.local)
                && library.entry(&take.local).is_some_and(|entry| entry.size == take.size);
            if current {
                library.record_position_at(&take.local, take.locator, take.progress, take.updated);
            }
        }
        for push in pushes {
            if let Some(source) = library.source_mut(&push.tree)
                && let Some(file) = source.files.get_mut(&push.path)
                && !file.removed
                && file.local == push.local
                && file.pushed.as_ref().is_none_or(|previous| push.pushed.updated >= previous.updated)
            {
                file.pushed = Some(push.pushed);
            }
        }
        Ok(covers)
    })
    .map_err(|error| error.to_string())?;
    for cover in covers {
        let _ = std::fs::remove_file(library.covers_dir().join(cover));
    }
    Ok(library)
}

/// Updates the source's own fields and the file records this pass touched;
/// every other file, and the latest source name, stay as the reader left them.
fn apply_source(library: &mut Library, source: SyncFolder, had_source: bool, mut upserts: Vec<(String, SyncedFile)>) {
    // A book deleted by the reader between the download and this commit is
    // remembered as removed, so the next pass does not fetch it again.
    let missing: HashSet<String> = upserts
        .iter()
        .filter(|(_, record)| !record.unreadable && !record.local.is_empty())
        .map(|(_, record)| record.local.clone())
        .filter(|local| std::fs::metadata(library.book_path(local)).is_err())
        .collect();
    for (_, record) in &mut upserts {
        if missing.contains(&record.local) {
            record.removed = true;
        }
    }
    let Some(index) = library.source_index(&source.tree) else {
        if !had_source {
            let mut source = source;
            for (path, record) in upserts {
                source.files.insert(path, record);
            }
            library.sources.push(source);
        }
        return;
    };
    let known = &mut library.sources[index];
    known.kind = source.kind;
    if !source.feed.is_empty() {
        known.feed = source.feed;
    }
    if !source.positions.is_empty() {
        known.positions = source.positions;
    }
    if known.name.is_empty() {
        known.name = source.name;
    }
    known.last_sync = source.last_sync;
    known.last_outcome = source.last_outcome;
    for (path, record) in upserts {
        match known.files.get_mut(&path) {
            Some(existing) => {
                if existing.removed {
                    continue;
                }
                *existing = merged_record(existing, record);
            }
            None => {
                known.files.insert(path, record);
            }
        }
    }
}

/// A record from this pass, keeping what a concurrent exchange already knows.
fn merged_record(existing: &SyncedFile, mut incoming: SyncedFile) -> SyncedFile {
    if incoming.local.is_empty() {
        incoming.local.clone_from(&existing.local);
    }
    if incoming.book_id.is_empty() {
        incoming.book_id.clone_from(&existing.book_id);
    }
    if incoming.reader.is_empty() {
        incoming.reader.clone_from(&existing.reader);
    }
    let same_copy =
        incoming.local == existing.local && incoming.size == existing.size && incoming.modified == existing.modified;
    if same_copy
        && let Some(previous) = &existing.pushed
        && incoming.pushed.as_ref().is_none_or(|next| previous.updated > next.updated)
    {
        incoming.pushed = Some(previous.clone());
    }
    incoming
}

/// Lists `books/` now and describes files the snapshot does not know at that
/// size. EPUB parsing happens here, outside the edit lock.
fn pending_books(snapshot: &Library) -> Result<(Vec<Entry>, Vec<String>), String> {
    let files = snapshot.book_files().map_err(|error| error.to_string())?;
    let on_disk: HashMap<&str, u64> = files.iter().map(|(file, size)| (file.as_str(), *size)).collect();
    let stale = snapshot
        .entries
        .iter()
        .filter(|entry| on_disk.get(entry.file.as_str()) != Some(&entry.size))
        .map(|entry| entry.file.clone())
        .collect();
    let described = files
        .iter()
        .filter(|(file, size)| snapshot.entry(file).is_none_or(|entry| entry.size != *size))
        .filter_map(|(file, size)| Library::describe(&snapshot.books_dir(), file, *size).ok().map(|(entry, _)| entry))
        .collect();
    Ok((described, stale))
}

#[cfg(target_os = "android")]
pub fn set_android_app(app: AndroidApp) {
    MAILBOX.set_android_app(app);
}

#[cfg(target_os = "android")]
pub fn take_folder_chosen() -> Option<(String, String)> {
    MAILBOX.take_folder_chosen()
}

/// Runs sync on the bounded latest-wins background actor and wakes the reader on completion.
#[cfg(target_os = "android")]
pub fn start_background(
    root: std::path::PathBuf,
    source: SyncFolder,
    confirmed: bool,
    generation: ratcore::task_slots::TaskGeneration,
) {
    log::debug!("sync: background start");
    SYNC_ACTOR.submit(SyncJob {
        root,
        source,
        confirmed,
        generation,
    });
}

#[cfg(target_os = "android")]
fn folder_list(app: &AndroidApp, tree: &str) -> Result<String, String> {
    let vm =
        unsafe { JavaVM::from_raw(app.vm_as_ptr().cast()) }.map_err(|error| error.to_string())?;
    let activity = unsafe { JObject::from_raw(app.activity_as_ptr().cast()) };
    let mut env = vm
        .attach_current_thread()
        .map_err(|error| error.to_string())?;
    let tree = env.new_string(tree).map_err(|error| error.to_string())?;
    env.call_method(
        &activity,
        "listFolder",
        "(Ljava/lang/String;)Ljava/lang/String;",
        &[JValue::Object(&tree)],
    )
    .map_err(|error| error.to_string())?
    .l()
    .map_err(|error| error.to_string())
    .and_then(|object| {
        let string = JString::from(object);
        env.get_string(&string)
            .map(Into::into)
            .map_err(|error| error.to_string())
    })
}

#[cfg(target_os = "android")]
fn folder_apply(app: &AndroidApp, tree: &str, plan: &str) -> Result<String, String> {
    let vm =
        unsafe { JavaVM::from_raw(app.vm_as_ptr().cast()) }.map_err(|error| error.to_string())?;
    let activity = unsafe { JObject::from_raw(app.activity_as_ptr().cast()) };
    let mut env = vm
        .attach_current_thread()
        .map_err(|error| error.to_string())?;
    let tree = env.new_string(tree).map_err(|error| error.to_string())?;
    let plan = env.new_string(plan).map_err(|error| error.to_string())?;
    env.call_method(
        &activity,
        "applyFolder",
        "(Ljava/lang/String;Ljava/lang/String;)Ljava/lang/String;",
        &[JValue::Object(&tree), JValue::Object(&plan)],
    )
    .map_err(|error| error.to_string())?
    .l()
    .map_err(|error| error.to_string())
    .and_then(|object| {
        let string = JString::from(object);
        env.get_string(&string)
            .map(Into::into)
            .map_err(|error| error.to_string())
    })
}

#[cfg(target_os = "android")]
fn sync_folder(
    root: &Path,
    mut source: SyncFolder,
    app: AndroidApp,
    confirmed: bool,
) -> SyncReport {
    let library = match Library::load(root) {
        Ok(library) => library,
        Err(error) => {
            return SyncReport {
                source: None,
                entries: Vec::new(),
                fetched: 0,
                error: Some(format!("library unavailable: {error}")),
                confirmation: None,
            };
        }
    };
    if let Some(existing) = library
        .sources
        .iter()
        .find(|known| known.tree == source.tree)
    {
        source = existing.clone();
    }
    let had_source = library.source(&source.tree).is_some();
    let tree = source.tree.clone();
    let listing_json = match folder_list(&app, &source.tree) {
        Ok(json) => json,
        Err(error) => return report_error(root, &library, source, had_source, error),
    };
    let listing: Listing = match serde_json::from_str(&listing_json) {
        Ok(listing) => listing,
        Err(error) => {
            return report_error(root, &library, source, had_source, format!("folder listing: {error}"));
        }
    };
    if let Some(error) = listing.error.clone() {
        return report_error(root, &library, source, had_source, error);
    }
    let on_disk: HashMap<String, u64> = match library.book_files() {
        Ok(files) => files.into_iter().collect(),
        Err(error) => return report_error(root, &library, source, had_source, error.to_string()),
    };
    let plan = sync::plan(&source, &library.entries, &on_disk, &listing, None);
    if !confirmed && let Some(confirmation) = needs_confirmation(&source, &plan.downloads) {
        return SyncReport {
            source: Some(source),
            entries: library.entries.clone(),
            fetched: 0,
            error: None,
            confirmation: Some(confirmation),
        };
    }
    let plan_json = match serde_json::to_string(&plan) {
        Ok(json) => json,
        Err(error) => return report_error(root, &library, source, had_source, error.to_string()),
    };
    let applied_json = match folder_apply(&app, &source.tree, &plan_json) {
        Ok(json) => json,
        Err(error) => return report_error(root, &library, source, had_source, error),
    };
    let applied: sync::Applied = match serde_json::from_str(&applied_json) {
        Ok(applied) => applied,
        Err(error) => return report_error(root, &library, source, had_source, format!("folder apply: {error}")),
    };
    if let Some(error) = applied.error.clone() {
        return report_error(root, &library, source, had_source, error);
    }
    let remote: HashMap<&str, &RemoteBook> = listing
        .books
        .iter()
        .map(|book| (book.path.as_str(), book))
        .collect();
    let mut upserts = Vec::new();
    for (path, record) in plan.adopted {
        upserts.push((path.clone(), record.clone()));
        source.files.insert(path, record);
    }
    let mut fetched = 0;
    let mut failed = 0;
    for download in &plan.downloads {
        let outcome = applied
            .downloads
            .iter()
            .find(|outcome| outcome.local == download.local);
        let record = remote.get(download.path.as_str()).copied();
        let record = if outcome.is_some_and(|outcome| outcome.ok) {
            fetched += 1;
            SyncedFile {
                local: download.local.clone(),
                size: record.map_or(download.size, |book| book.size),
                modified: record.map_or(download.modified, |book| book.modified),
                ..SyncedFile::default()
            }
        } else {
            failed += 1;
            SyncedFile {
                local: download.local.clone(),
                unreadable: true,
                reason: outcome
                    .and_then(|outcome| outcome.error.clone())
                    .unwrap_or_else(|| "folder copy failed".into()),
                ..SyncedFile::default()
            }
        };
        upserts.push((download.path.clone(), record.clone()));
        source.files.insert(download.path.clone(), record);
    }
    source.last_sync = folio_engine::library::now();
    source.last_outcome = if failed == 0 {
        format!("Fetched {fetched} book(s)")
    } else {
        format!("Fetched {fetched}; {failed} failed")
    };

    let (described, stale) = match pending_books(&library) {
        Ok(pending) => pending,
        Err(error) => return report_error(root, &library, source, had_source, error),
    };
    let commit = SyncCommit {
        source,
        had_source,
        upserts,
        described,
        stale,
        takes: Vec::new(),
        pushes: Vec::new(),
    };
    match commit_sync(root, commit) {
        Ok(library) => {
            let source = library.source(&tree).cloned();
            SyncReport { source, entries: library.entries, fetched, error: None, confirmation: None }
        }
        Err(error) => {
            let source = library.source(&tree).cloned();
            SyncReport {
                source,
                entries: library.entries,
                fetched,
                error: Some(format!("the library cannot be written ({error})")),
                confirmation: None,
            }
        }
    }
}

#[cfg(target_os = "android")]
pub fn take_report() -> Option<(ratcore::task_slots::TaskGeneration, SyncReport)> {
    MAILBOX.take_report()
}

/// Synchronizes one Bookshelf or calibre catalog into the library. Fetches,
/// downloads and EPUB parsing finish before one [`Library::edit`] applies the
/// source, file and position changes; the report's `entries` are that committed
/// index for display, not something to write back.
pub fn sync_catalog(root: &Path, mut source: SyncFolder, confirmed: bool) -> SyncReport {
    log::debug!("sync: catalog start {}", source.tree);
    let library = match Library::load(root) {
        Ok(library) => library,
        Err(error) => {
            return SyncReport {
                source: None,
                entries: Vec::new(),
                fetched: 0,
                error: Some(format!("library unavailable: {error}")),
                confirmation: None,
            };
        }
    };
    if let Some(existing) = library
        .sources
        .iter()
        .find(|known| known.tree == source.tree)
    {
        source = existing.clone();
    }
    source.tree = source.tree.trim_end_matches('/').to_string();
    let had_source = library.source(&source.tree).is_some();
    let tree = source.tree.clone();

    if source.feed.is_empty() {
        log::debug!("sync: detecting {}", source.tree);
        if let Err(error) = detect(&mut source) {
            return report_error(root, &library, source, had_source, error);
        }
    }

    log::debug!("sync: feed {}", source.feed);
    let mut books = Vec::new();
    let mut feed = source.feed.clone();
    let mut seen = std::collections::HashSet::new();
    for _ in 0..100 {
        if !seen.insert(feed.clone()) {
            break;
        }
        log::debug!("sync: fetch feed {feed}");
        let xml = match get_text(&feed) {
            Ok(xml) => xml,
            Err(error) => {
                return report_error(root, &library, source, had_source, error);
            }
        };
        match bookshelf::parse_feed(&xml, &feed) {
            Ok(mut page) => books.append(&mut page),
            Err(error) => return report_error(root, &library, source, had_source, error),
        }
        match next_link(&xml, &feed) {
            Some(next) => feed = next,
            None => break,
        }
    }
    if books.is_empty() {
        return report_error(root, &library, source, had_source, "the catalog lists no EPUBs".into());
    }

    let mut metadata = HashMap::new();
    for book in &books {
        metadata.insert(book.key.clone(), (book.id.clone(), book.reader.clone()));
    }
    let listing = Listing {
        books: books
            .into_iter()
            .map(|book| RemoteBook {
                path: book.key,
                document: book.url,
                size: book.size,
                modified: book.modified,
            })
            .collect(),
        ..Listing::default()
    };
    let on_disk: HashMap<String, u64> = match library.book_files() {
        Ok(files) => files.into_iter().collect(),
        Err(error) => return report_error(root, &library, source, had_source, error.to_string()),
    };
    let plan = sync::plan(&source, &library.entries, &on_disk, &listing, None);
    if !confirmed && let Some(confirmation) = needs_confirmation(&source, &plan.downloads) {
        return SyncReport {
            source: Some(source),
            entries: library.entries.clone(),
            fetched: 0,
            error: None,
            confirmation: Some(confirmation),
        };
    }
    let adopted_count = plan.adopted.len();
    let mut upserts = Vec::new();
    for (path, record) in plan.adopted {
        upserts.push((path.clone(), record.clone()));
        source.files.insert(path, record);
    }
    let mut fetched = 0;
    let mut failed = 0;
    log::debug!(
        "sync: downloads={} adopted={}",
        plan.downloads.len(),
        adopted_count
    );
    for download in plan.downloads {
        log::debug!("sync: download {}", download.document);
        let record = match fetch_download(&library, &metadata, &download) {
            Ok(record) => {
                fetched += 1;
                record
            }
            Err(error) => {
                failed += 1;
                SyncedFile {
                    local: download.local,
                    unreadable: true,
                    reason: error,
                    ..SyncedFile::default()
                }
            }
        };
        upserts.push((download.path.clone(), record.clone()));
        source.files.insert(download.path, record);
    }

    source.last_sync = folio_engine::library::now();
    source.last_outcome = if failed == 0 {
        format!("Fetched {fetched} book(s)")
    } else {
        format!("Fetched {fetched}; {failed} failed")
    };

    let (described, stale) = match pending_books(&library) {
        Ok(pending) => pending,
        Err(error) => return report_error(root, &library, source, had_source, error),
    };
    // Positions are decided from the files just fetched, but every network
    // exchange and EPUB mapping finishes before the edit below.
    let mut planner = match Library::load(root) {
        Ok(planner) => planner,
        Err(error) => return report_error(root, &library, source, had_source, error.to_string()),
    };
    for entry in &described {
        planner.insert(entry.clone());
    }
    let (mut takes, mut pushes) = exchange_bookshelf_positions(&source, &planner);
    let (calibre_takes, calibre_pushes) = exchange_calibre_positions(&source, &planner);
    takes.extend(calibre_takes);
    pushes.extend(calibre_pushes);

    let commit = SyncCommit { source, had_source, upserts, described, stale, takes, pushes };
    match commit_sync(root, commit) {
        Ok(library) => {
            let source = library.source(&tree).cloned();
            SyncReport { source, entries: library.entries, fetched, error: None, confirmation: None }
        }
        Err(error) => {
            let latest = Library::load(root).unwrap_or(library);
            let source = latest.source(&tree).cloned();
            SyncReport {
                source,
                entries: latest.entries,
                fetched,
                error: Some(format!("the library cannot be written ({error})")),
                confirmation: None,
            }
        }
    }
}

fn needs_confirmation(source: &SyncFolder, downloads: &[Download]) -> Option<Confirmation> {
    if source.last_sync != 0 {
        return None;
    }
    let books = downloads.len();
    let bytes: u64 = downloads.iter().map(|download| download.size).sum();
    (books >= 20 || bytes >= 64 * 1024 * 1024).then_some(Confirmation { books, bytes })
}

fn detect(source: &mut SyncFolder) -> Result<(), String> {
    let base = source.tree.trim_end_matches('/');
    let root = format!("{base}/opds");
    let xml = get_text(&root)?;
    match catalog::detect(&xml, base)? {
        Served::Bookshelf(feed) => {
            source.kind = SourceKind::Bookshelf;
            source.feed = feed;
        }
        Served::Calibre(feed) => {
            source.kind = SourceKind::Calibre;
            source.feed = feed;
            let health = format!("{base}/folio/health");
            if source.positions.is_empty() && get(&health).is_ok() {
                source.positions = format!("{base}/folio");
            }
        }
    }
    Ok(())
}

fn fetch_download(
    library: &Library,
    metadata: &HashMap<String, (String, String)>,
    download: &Download,
) -> Result<SyncedFile, String> {
    let bytes = get(&download.document)?;
    let path = library.books_dir().join(&download.local);
    let temporary = library
        .books_dir()
        .join(format!(".{}.sync", download.local));
    if let Err(error) = std::fs::write(&temporary, &bytes) {
        return Err(error.to_string());
    }
    if let Err(error) = std::fs::rename(&temporary, &path) {
        let _ = std::fs::remove_file(&temporary);
        return Err(error.to_string());
    }
    let (book_id, reader) = metadata.get(&download.path).cloned().unwrap_or_default();
    Ok(SyncedFile {
        local: download.local.clone(),
        size: download.size,
        modified: download.modified,
        book_id,
        reader,
        ..SyncedFile::default()
    })
}

/// Reads a bookshelf's reader pages and sends newer local positions. Network
/// and EPUB mapping happen here; the returned changes are committed later.
fn exchange_bookshelf_positions(source: &SyncFolder, library: &Library) -> (Vec<TakenPosition>, Vec<StoredPush>) {
    if source.kind != SourceKind::Bookshelf {
        return (Vec::new(), Vec::new());
    }
    let records: Vec<(String, String, String, String, Option<Pushed>)> = source
        .files
        .iter()
        .filter(|(_, file)| !file.reader.is_empty() && !file.removed)
        .map(|(path, file)| {
            (
                path.clone(),
                file.local.clone(),
                file.reader.clone(),
                file.book_id.clone(),
                file.pushed.clone(),
            )
        })
        .collect();
    let mut takes = Vec::new();
    let mut pushes = Vec::new();
    for (path, local, reader, book_id, pushed) in records {
        let Some(entry) = library.entry(&local) else { continue };
        let Ok(book) = Book::open(&library.books_dir().join(&local)) else {
            continue;
        };
        let Ok(page) = get_text(&reader) else {
            continue;
        };
        let Ok(Some(remote)) = bookshelf::saved_position(&page) else {
            continue;
        };
        let decision = bookshelf::decide(
            entry.locator.map(|_| entry.position_updated),
            Some(&remote),
            pushed.as_ref(),
            false,
        );
        match decision {
            Decision::Apply(saved) => {
                let Some(locator) =
                    cfi::locator_for(&book, saved.cfi.as_deref(), saved.href.as_deref())
                else {
                    continue;
                };
                takes.push(TakenPosition {
                    tree: source.tree.clone(),
                    path: path.clone(),
                    local: local.clone(),
                    size: entry.size,
                    locator,
                    progress: cfi::progress(&book, locator),
                    updated: saved.updated,
                });
                pushes.push(StoredPush {
                    tree: source.tree.clone(),
                    path,
                    local,
                    pushed: Pushed {
                        cfi: saved.cfi.unwrap_or_default(),
                        updated: saved.updated,
                    },
                });
            }
            Decision::Push => {
                let Some(locator) = entry.locator else {
                    continue;
                };
                let Ok((cfi, href)) = cfi::cfi_for(&book, locator) else {
                    continue;
                };
                let updated = entry.position_updated;
                let push =
                    bookshelf::Push::bookshelf(&source.tree, &path, &book_id, &cfi, &href, updated);
                if post_json(&push.url, &push.body).is_ok() {
                    pushes.push(StoredPush {
                        tree: source.tree.clone(),
                        path,
                        local,
                        pushed: Pushed { cfi, updated },
                    });
                }
            }
            Decision::Keep => {}
        }
    }
    (takes, pushes)
}

/// Reads a calibre positions service and sends newer local positions, with the
/// same split: network and EPUB mapping first, changes committed later.
fn exchange_calibre_positions(source: &SyncFolder, library: &Library) -> (Vec<TakenPosition>, Vec<StoredPush>) {
    if source.kind != SourceKind::Calibre || source.positions.is_empty() {
        return (Vec::new(), Vec::new());
    }
    let Ok(text) = get_text(&format!(
        "{}/positions",
        source.positions.trim_end_matches('/')
    )) else {
        return (Vec::new(), Vec::new());
    };
    let Ok(remote) = calibre::parse_positions(&text) else {
        return (Vec::new(), Vec::new());
    };
    let records: Vec<(String, String, String, Option<Pushed>)> = source
        .files
        .iter()
        .filter(|(_, file)| !file.book_id.is_empty() && !file.removed)
        .map(|(path, file)| {
            (
                path.clone(),
                file.local.clone(),
                file.book_id.clone(),
                file.pushed.clone(),
            )
        })
        .collect();
    let mut takes = Vec::new();
    let mut pushes = Vec::new();
    for (path, local, book_id, pushed) in records {
        let Some(entry) = library.entry(&local) else { continue };
        let Ok(book) = Book::open(&library.books_dir().join(&local)) else {
            continue;
        };
        let remote_position = remote.get(&book_id);
        let decision = bookshelf::decide(
            entry.locator.map(|_| entry.position_updated),
            remote_position,
            pushed.as_ref(),
            false,
        );
        match decision {
            Decision::Apply(saved) => {
                let Some(locator) = cfi::locator_for(&book, saved.cfi.as_deref(), None) else {
                    continue;
                };
                takes.push(TakenPosition {
                    tree: source.tree.clone(),
                    path: path.clone(),
                    local: local.clone(),
                    size: entry.size,
                    locator,
                    progress: cfi::progress(&book, locator),
                    updated: saved.updated,
                });
                pushes.push(StoredPush {
                    tree: source.tree.clone(),
                    path,
                    local,
                    pushed: Pushed {
                        cfi: saved.cfi.unwrap_or_default(),
                        updated: saved.updated,
                    },
                });
            }
            Decision::Push => {
                let Some(locator) = entry.locator else {
                    continue;
                };
                let Ok((cfi, _href)) = cfi::cfi_for(&book, locator) else {
                    continue;
                };
                let updated = entry.position_updated;
                let push = bookshelf::Push::calibre(
                    &source.positions,
                    &path,
                    &book_id,
                    &cfi,
                    entry.progress,
                    updated,
                );
                if post_json(&push.url, &push.body).is_ok() {
                    pushes.push(StoredPush {
                        tree: source.tree.clone(),
                        path,
                        local,
                        pushed: Pushed { cfi, updated },
                    });
                }
            }
            Decision::Keep => {}
        }
    }
    (takes, pushes)
}

fn post_json(url: &str, body: &str) -> Result<(), String> {
    let response = ureq::post(url)
        .header("User-Agent", "Folio/0.1 (Iced)")
        .header("Content-Type", "application/json")
        .send(body)
        .map_err(|error| error.to_string())?;
    if !response.status().is_success() {
        return Err(format!("{url} returned {}", response.status()));
    }
    Ok(())
}

/// Records only the source's outcome, against the latest index; a source
/// removed while the pass ran is not added back.
fn report_error(root: &Path, fallback: &Library, mut source: SyncFolder, had_source: bool, error: String) -> SyncReport {
    source.last_outcome.clone_from(&error);
    let tree = source.tree.clone();
    let committed = Library::edit(root, |library| {
        match library.source_index(&tree) {
            Some(index) => {
                let known = &mut library.sources[index];
                known.kind = source.kind;
                if !source.feed.is_empty() {
                    known.feed.clone_from(&source.feed);
                }
                if !source.positions.is_empty() {
                    known.positions.clone_from(&source.positions);
                }
                known.last_outcome.clone_from(&source.last_outcome);
            }
            None if !had_source && !tree.is_empty() => library.sources.push(source.clone()),
            None => {}
        }
        Ok(())
    });
    let (entries, kept) = match committed {
        Ok((library, ())) => {
            let kept = library.source(&tree).cloned();
            (library.entries, kept)
        }
        Err(write_error) => {
            log::warn!("sync: cannot record outcome: {write_error}");
            (fallback.entries.clone(), fallback.source(&tree).cloned())
        }
    };
    SyncReport { source: kept, entries, fetched: 0, error: Some(error), confirmation: None }
}

fn get_text(url: &str) -> Result<String, String> {
    let bytes = get(url)?;
    String::from_utf8(bytes).map_err(|error| error.to_string())
}

fn get(url: &str) -> Result<Vec<u8>, String> {
    log::debug!("sync: GET {url}");
    let mut response = ureq::get(url)
        .header("User-Agent", "Folio/0.1 (Iced)")
        .call()
        .map_err(|error| error.to_string())?;
    let bytes = response
        .body_mut()
        .read_to_vec()
        .map_err(|error| error.to_string())?;
    if bytes.is_empty() {
        return Err(format!("{url} returned an empty response"));
    }
    Ok(bytes)
}

/// The next page of an OPDS feed, if it has one.
fn next_link(xml: &str, base: &str) -> Option<String> {
    let mut reader = Reader::from_str(xml);
    loop {
        match reader.read_event() {
            Ok(Event::Start(element)) | Ok(Event::Empty(element)) => {
                if element.local_name().into_inner() != "link" {
                    continue;
                }
                let mut rel = String::new();
                let mut href = String::new();
                for attribute in element.attributes().with_checks(false).flatten() {
                    let value = attribute
                        .normalized_value(XmlVersion::Implicit1_0)
                        .ok()?
                        .into_owned();
                    match attribute.key.local_name().as_ref() {
                        "rel" => rel = value,
                        "href" => href = value,
                        _ => {}
                    }
                }
                if rel == "next" && !href.is_empty() {
                    return Some(resolve(base, &href));
                }
            }
            Ok(Event::Eof) | Err(_) => return None,
            _ => {}
        }
    }
}

fn resolve(base: &str, href: &str) -> String {
    if href.contains("://") {
        return href.to_string();
    }
    if href.starts_with('/')
        && let Some(scheme) = base.find("://")
    {
        let rest = &base[scheme + 3..];
        let host_end = rest.find('/').unwrap_or(rest.len());
        return format!("{}{}", &base[..scheme + 3 + host_end], href);
    }
    let base = base.split(['?', '#']).next().unwrap_or(base);
    let dir = base.rsplit_once('/').map_or(base, |(dir, _)| dir);
    format!("{dir}/{href}")
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{Read, Write};
    use std::net::TcpListener;
    use std::path::PathBuf;
    use std::thread;

    fn serve(epub: Vec<u8>, reader: Option<String>) -> String {
        let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
        let address = format!("http://{}", listener.local_addr().expect("address"));
        thread::spawn(move || {
            for stream in listener.incoming().take(4) {
                let Ok(mut stream) = stream else { continue };
                let mut request = [0u8; 2048];
                let read = stream.read(&mut request).unwrap_or(0);
                let first = String::from_utf8_lossy(&request[..read]);
                let path = first
                    .lines()
                    .next()
                    .and_then(|line| line.split_whitespace().nth(1))
                    .unwrap_or("/");
                let body: Vec<u8> = match path {
                    "/opds" => b"<?xml version=\"1.0\"?><feed xmlns=\"http://www.w3.org/2005/Atom\"><id>urn:bookshelf:root</id></feed>".to_vec(),
                    "/opds/books" => format!(
                        "<?xml version=\"1.0\"?><feed xmlns=\"http://www.w3.org/2005/Atom\"><id>urn:bookshelf:books</id><entry><title>Sample</title><id>urn:bookshelf:book:one</id><link rel=\"http://opds-spec.org/acquisition\" href=\"/download/one/Sample.epub\" type=\"application/epub+zip\" length=\"{}\"/></entry></feed>",
                        epub.len()
                    ).into_bytes(),
                    "/download/one/Sample.epub" => epub.clone(),
                    "/read/one/Sample.epub" => reader.as_deref().unwrap_or("").as_bytes().to_vec(),
                    _ => b"not found".to_vec(),
                };
                let status = if path == "/download/one/Sample.epub"
                    || path == "/read/one/Sample.epub"
                    || path.starts_with("/opds")
                {
                    "200 OK"
                } else {
                    "404 Not Found"
                };
                let _ = write!(
                    stream,
                    "HTTP/1.1 {status}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                    body.len()
                );
                let _ = stream.write_all(&body);
            }
        });
        address
    }

    fn temp_root(name: &str) -> PathBuf {
        let root = std::env::temp_dir().join(format!("folio-sync-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        root
    }

    #[test]
    fn large_first_syncs_need_confirmation() {
        let download = Download {
            document: "http://example/book.epub".into(),
            local: "book.epub".into(),
            path: "book.epub".into(),
            size: 4 * 1024 * 1024,
            modified: 0,
            replaces: false,
        };
        let downloads = vec![download; 20];
        let mut source = SyncFolder::default();
        assert!(needs_confirmation(&source, &downloads).is_some());
        source.last_sync = 1;
        assert!(needs_confirmation(&source, &downloads).is_none());
        let small = downloads[..2].to_vec();
        assert!(needs_confirmation(&SyncFolder::default(), &small).is_none());
    }

    #[test]
    fn downloads_a_bookshelf_catalog_into_the_library() {
        let root = temp_root("bookshelf");
        let base = serve(include_bytes!("../assets/sample.epub").to_vec(), None);
        let source = SyncFolder {
            tree: base.clone(),
            name: "test shelf".into(),
            ..SyncFolder::default()
        };
        let report = sync_catalog(&root, source, false);
        assert_eq!(report.error, None);
        assert_eq!(report.fetched, 1);
        let library = Library::load(&root).expect("library");
        assert_eq!(library.sources.len(), 1);
        assert_eq!(library.sources[0].kind, SourceKind::Bookshelf);
        assert_eq!(library.entries.len(), 1);
        assert_eq!(library.entries[0].display_title(), "The Rats Reader Sample");
        assert!(root.join("books").join("Sample.epub").exists());
        let _ = std::fs::remove_dir_all(root);
    }

    fn serve_positions(body: String) -> String {
        let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
        let address = format!("http://{}", listener.local_addr().expect("address"));
        thread::spawn(move || {
            for stream in listener.incoming().take(1) {
                let Ok(mut stream) = stream else { continue };
                let mut request = [0u8; 2048];
                let _ = stream.read(&mut request);
                let _ = write!(
                    stream,
                    "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                    body.len()
                );
                let _ = stream.write_all(body.as_bytes());
            }
        });
        address
    }

    #[test]
    fn a_delayed_sync_does_not_resurrect_a_removed_source() {
        use folio_engine::doc::{Locator, TextPosition};
        let root = temp_root("removed-source");
        let books = root.join("books");
        std::fs::create_dir_all(&books).unwrap();
        let sample = books.join("Sample.epub");
        std::fs::write(&sample, include_bytes!("../assets/sample.epub")).unwrap();
        let size = std::fs::metadata(&sample).unwrap().len();
        let mut library = Library::load(&root).unwrap();
        let (entry, _) = Library::describe(&books, "Sample.epub", size).unwrap();
        library.insert(entry);
        let mut source = SyncFolder::bookshelf("http://shelf:39300".into(), "shelf".into());
        source.files.insert(
            "Sample.epub".into(),
            SyncedFile {
                local: "Sample.epub".into(),
                size,
                book_id: "one".into(),
                reader: "http://shelf/read/one".into(),
                ..SyncedFile::default()
            },
        );
        library.sources.push(source.clone());
        library.save().unwrap();
        let tree = source.tree.clone();
        let stale_source = source;

        // The reader removes the source while the sync is still running.
        let (_, ()) = Library::edit(&root, |latest| {
            latest.sources.clear();
            Ok(())
        })
        .unwrap();

        let locator = Locator {
            spine: 2,
            position: TextPosition {
                block: 3,
                offset: 4,
            },
        };
        commit_sync(
            &root,
            SyncCommit {
                source: stale_source,
                had_source: true,
                upserts: vec![(
                    "Sample.epub".into(),
                    SyncedFile {
                        local: "Sample.epub".into(),
                        size,
                        ..SyncedFile::default()
                    },
                )],
                described: Vec::new(),
                stale: Vec::new(),
                takes: vec![TakenPosition {
                    tree: tree.clone(),
                    path: "Sample.epub".into(),
                    local: "Sample.epub".into(),
                    size,
                    locator,
                    progress: 0.5,
                    updated: 9_000,
                }],
                pushes: vec![StoredPush {
                    tree,
                    path: "Sample.epub".into(),
                    local: "Sample.epub".into(),
                    pushed: Pushed {
                        cfi: "epubcfi(x)".into(),
                        updated: 9_000,
                    },
                }],
            },
        )
        .unwrap();

        let loaded = Library::load(&root).unwrap();
        assert!(loaded.sources.is_empty(), "the removed source is not added back");
        assert_eq!(
            loaded.entry("Sample.epub").unwrap().locator,
            None,
            "a position from the removed source is not taken"
        );
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn a_delayed_sync_keeps_reader_edits_and_the_newer_position() {
        use folio_engine::doc::{Locator, TextPosition};
        use folio_engine::library::Bookmark;
        let root = temp_root("stale-sync");
        let books = root.join("books");
        std::fs::create_dir_all(&books).unwrap();
        let sample = books.join("Sample.epub");
        std::fs::write(&sample, include_bytes!("../assets/sample.epub")).unwrap();
        let size = std::fs::metadata(&sample).unwrap().len();
        let mut library = Library::load(&root).unwrap();
        let (mut entry, _) = Library::describe(&books, "Sample.epub", size).unwrap();
        let old = Locator {
            spine: 0,
            position: TextPosition {
                block: 1,
                offset: 0,
            },
        };
        entry.locator = Some(old);
        entry.progress = 0.1;
        entry.position_updated = 1_000;
        entry.title_override = "Before".into();
        library.insert(entry);
        let mut source = SyncFolder::bookshelf("http://shelf:39300".into(), "shelf".into());
        source.files.insert(
            "Sample.epub".into(),
            SyncedFile {
                local: "Sample.epub".into(),
                size,
                book_id: "one".into(),
                reader: "http://shelf/read/one".into(),
                ..SyncedFile::default()
            },
        );
        library.sources.push(source.clone());
        library.save().unwrap();
        let tree = source.tree.clone();

        // The sync starts holding this entry and source.
        let stale_source = library.source(&tree).unwrap().clone();

        // While it runs the reader moves on, edits unrelated fields and marks a
        // page, and a position exchange records a newer pushed position.
        let newer = Locator {
            spine: 2,
            position: TextPosition {
                block: 3,
                offset: 4,
            },
        };
        let bookmark = Bookmark {
            locator: newer,
            added: 8,
        };
        let (_, ()) = Library::edit(&root, |latest| {
            latest.settings.font_size = 33.0;
            let entry = latest.entry_mut("Sample.epub").unwrap();
            entry.title_override = "After".into();
            entry.bookmarks.push(bookmark);
            latest.record_position_at("Sample.epub", newer, 0.7, 5_000);
            let file = latest
                .source_mut(&tree)
                .unwrap()
                .files
                .get_mut("Sample.epub")
                .unwrap();
            file.pushed = Some(Pushed {
                cfi: "epubcfi(new)".into(),
                updated: 5_000,
            });
            Ok(())
        })
        .unwrap();

        // The delayed pass commits its snapshot: an unchanged file record, an
        // older take and an older pushed record must all lose to the latest.
        let mut stale_source = stale_source;
        stale_source.last_outcome = "Fetched 0 book(s)".into();
        let older = Locator {
            spine: 1,
            position: TextPosition {
                block: 2,
                offset: 0,
            },
        };
        commit_sync(
            &root,
            SyncCommit {
                source: stale_source,
                had_source: true,
                upserts: vec![(
                    "Sample.epub".into(),
                    SyncedFile {
                        local: "Sample.epub".into(),
                        size,
                        book_id: "one".into(),
                        reader: "http://shelf/read/one".into(),
                        ..SyncedFile::default()
                    },
                )],
                described: Vec::new(),
                stale: Vec::new(),
                takes: vec![TakenPosition {
                    tree: tree.clone(),
                    path: "Sample.epub".into(),
                    local: "Sample.epub".into(),
                    size,
                    locator: older,
                    progress: 0.05,
                    updated: 1_000,
                }],
                pushes: vec![StoredPush {
                    tree: tree.clone(),
                    path: "Sample.epub".into(),
                    local: "Sample.epub".into(),
                    pushed: Pushed {
                        cfi: "epubcfi(old)".into(),
                        updated: 1_000,
                    },
                }],
            },
        )
        .unwrap();

        let loaded = Library::load(&root).unwrap();
        assert_eq!(loaded.settings.font_size, 33.0);
        let entry = loaded.entry("Sample.epub").unwrap();
        assert_eq!(entry.title_override, "After");
        assert_eq!(entry.bookmarks, vec![bookmark]);
        assert_eq!(
            (entry.locator, entry.progress, entry.position_updated),
            (Some(newer), 0.7, 5_000)
        );
        let file = loaded.source(&tree).unwrap().files.get("Sample.epub").unwrap();
        assert_eq!(
            file.pushed,
            Some(Pushed {
                cfi: "epubcfi(new)".into(),
                updated: 5_000
            })
        );
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn calibre_positions_are_applied() {
        use folio_engine::doc::{Locator, TextPosition};
        let root = temp_root("calibre-positions");
        let books = root.join("books");
        std::fs::create_dir_all(&books).unwrap();
        let sample = books.join("Sample.epub");
        std::fs::write(&sample, include_bytes!("../assets/sample.epub")).unwrap();
        let book = Book::open(&sample).unwrap();
        let locator = Locator {
            spine: 0,
            position: TextPosition {
                block: 1,
                offset: 0,
            },
        };
        let (cfi, _) = cfi::cfi_for(&book, locator).unwrap();
        let base = serve_positions(format!(
            "{{\"books\":{{\"44\":{{\"cfi\":\"{cfi}\",\"epoch\":1762000000}}}}}}"
        ));
        let mut library = Library::load(&root).unwrap();
        let (entry, _) = Library::describe(
            &books,
            "Sample.epub",
            std::fs::metadata(&sample).unwrap().len(),
        )
        .unwrap();
        library.insert(entry);
        let mut source = SyncFolder {
            kind: SourceKind::Calibre,
            tree: base.clone(),
            name: "calibre".into(),
            positions: base,
            ..SyncFolder::default()
        };
        source.files.insert(
            "44/Sample.epub".into(),
            SyncedFile {
                local: "Sample.epub".into(),
                book_id: "44".into(),
                ..SyncedFile::default()
            },
        );
        library.sources.push(source);
        library.save().unwrap();
        let source = library.sources[0].clone();
        let (takes, pushes) = exchange_calibre_positions(&source, &library);
        assert_eq!(takes.len(), 1);
        commit_sync(
            &root,
            SyncCommit {
                source,
                had_source: true,
                upserts: Vec::new(),
                described: Vec::new(),
                stale: Vec::new(),
                takes,
                pushes,
            },
        )
        .unwrap();
        let loaded = Library::load(&root).unwrap();
        assert!(loaded.entries[0].locator.is_some());
        assert!((loaded.entries[0].position_updated as i64 - 1_762_000_000_000).abs() < 1);
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn bookshelf_positions_are_applied() {
        use folio_engine::doc::{Locator, TextPosition};
        use std::path::PathBuf;
        let root = temp_root("positions");
        let sample_root = PathBuf::from("/tmp").join(format!("folio-cfi-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&sample_root);
        std::fs::create_dir_all(&sample_root).unwrap();
        let sample = sample_root.join("Sample.epub");
        std::fs::write(&sample, include_bytes!("../assets/sample.epub")).unwrap();
        let book = Book::open(&sample).unwrap();
        let locator = Locator {
            spine: 0,
            position: TextPosition {
                block: 1,
                offset: 0,
            },
        };
        let (cfi, href) = cfi::cfi_for(&book, locator).unwrap();
        let payload = serde_json::json!({
            "saved": {
                "cfi": cfi,
                "href": href,
                "updatedAt": "2026-11-02T00:00:00.000Z"
            }
        })
        .to_string();
        let quoted = serde_json::to_string(&payload).unwrap();
        let page = format!("<script>self.__next_f.push([1,{quoted}])</script>");
        let base = serve(include_bytes!("../assets/sample.epub").to_vec(), Some(page));
        let source = SyncFolder {
            tree: base,
            name: "positions shelf".into(),
            ..SyncFolder::default()
        };
        let report = sync_catalog(&root, source, false);
        assert_eq!(report.error, None);
        let library = Library::load(&root).unwrap();
        let entry = &library.entries[0];
        assert!(entry.locator.is_some());
        assert!(entry.position_updated > 0);
        assert_eq!(entry.locator.unwrap().spine, 0);
        let _ = std::fs::remove_dir_all(root);
        let _ = std::fs::remove_dir_all(sample_root);
    }

    #[test]
    fn sync_mailbox_preserves_latest_wins_generation_and_folder_slots() {
        use ratcore::task_slots::GenerationSlot;

        let mailbox = SyncMailbox::new();
        let mut slot = GenerationSlot::default();
        let gen1 = slot.issue();
        let gen2 = slot.issue();

        let report = |fetched: usize| SyncReport {
            source: None,
            entries: Vec::new(),
            fetched,
            error: None,
            confirmation: None,
        };

        mailbox.publish_report(gen2, report(2));
        // A stale report arriving out of order must not overwrite the newer report.
        mailbox.publish_report(gen1, report(1));
        let (received_gen, received_report) = mailbox.take_report().expect("report present");
        assert_eq!(received_gen, gen2);
        assert_eq!(received_report.fetched, 2);
        assert!(mailbox.take_report().is_none());

        mailbox.queue_folder_chosen("content://old".into(), "Old".into());
        mailbox.queue_folder_chosen("content://new".into(), "New".into());
        assert_eq!(
            mailbox.take_folder_chosen(),
            Some(("content://new".into(), "New".into()))
        );
        assert!(mailbox.take_folder_chosen().is_none());
    }

    #[test]
    fn sync_source_actor_bounds_concurrency_and_coalesces_to_latest_job() {
        use ratcore::task_slots::GenerationSlot;
        use std::sync::atomic::{AtomicUsize, Ordering};
        use std::time::Duration;

        let (started_tx, started_rx) = mpsc::channel();
        let (release_tx, release_rx) = mpsc::channel();
        let (done_tx, done_rx) = mpsc::channel();
        let active = Arc::new(AtomicUsize::new(0));
        let max_active = Arc::new(AtomicUsize::new(0));
        let active_worker = active.clone();
        let max_active_worker = max_active.clone();

        let actor = SyncSourceActor::spawn_with_runner("folio-sync-test", move |job| {
            let now = active_worker.fetch_add(1, Ordering::SeqCst) + 1;
            max_active_worker.fetch_max(now, Ordering::SeqCst);
            if job.source.name == "first" {
                let _ = started_tx.send(());
                let _ = release_rx.recv_timeout(Duration::from_secs(2));
            }
            let _ = done_tx.send((
                job.generation.get(),
                job.source.name,
                job.root,
                job.confirmed,
            ));
            active_worker.fetch_sub(1, Ordering::SeqCst);
        });

        let mut slot = GenerationSlot::default();
        let job = |name: &str, generation: TaskGeneration, confirmed: bool| SyncJob {
            root: PathBuf::from("/tmp/sync-actor-test"),
            source: SyncFolder {
                name: name.into(),
                ..SyncFolder::default()
            },
            confirmed,
            generation,
        };

        let g1 = slot.issue();
        actor.submit(job("first", g1, false));
        started_rx.recv_timeout(Duration::from_secs(2)).unwrap();

        // Submit multiple jobs while `first` is running: middle ones coalesce into `latest`.
        let g2 = slot.issue();
        let g3 = slot.issue();
        let g4 = slot.issue();
        actor.submit(job("middle-1", g2, false));
        actor.submit(job("middle-2", g3, false));
        actor.submit(job("latest", g4, true));
        release_tx.send(()).unwrap();

        assert_eq!(
            done_rx.recv_timeout(Duration::from_secs(2)).unwrap(),
            (
                g1.get(),
                "first".into(),
                PathBuf::from("/tmp/sync-actor-test"),
                false
            )
        );
        assert_eq!(
            done_rx.recv_timeout(Duration::from_secs(2)).unwrap(),
            (
                g4.get(),
                "latest".into(),
                PathBuf::from("/tmp/sync-actor-test"),
                true
            )
        );
        assert!(done_rx.recv_timeout(Duration::from_millis(80)).is_err());
        assert_eq!(max_active.load(Ordering::SeqCst), 1);
    }
}
