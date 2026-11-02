//! Catalog source sync for the Iced shell.
//!
//! The pure engine decides what to fetch; this module performs the network and
//! file operations for Bookshelf and calibre OPDS catalogs. Folder/SAF sync is
//! not implemented here.

#[cfg(target_os = "android")]
use jni::JavaVM;
#[cfg(target_os = "android")]
use jni::objects::{JObject, JString, JValue};
use std::collections::HashMap;
use std::path::Path;
#[cfg(target_os = "android")]
#[cfg(target_os = "android")]
use std::sync::{Mutex, OnceLock};
#[cfg(target_os = "android")]
use winit::platform::android::activity::AndroidApp;

use folio_engine::book::Book;
use folio_engine::bookshelf::{self, Decision};
use folio_engine::calibre;
use folio_engine::catalog::{self, Served};
use folio_engine::cfi;
use folio_engine::library::{Entry, Library};
use folio_engine::sync::{
    self, Download, Listing, Pushed, RemoteBook, SourceKind, SyncFolder, SyncedFile,
};
use quick_xml::events::Event;
use quick_xml::{Reader, XmlVersion};

#[cfg(target_os = "android")]
static PENDING: Mutex<Option<SyncReport>> = Mutex::new(None);
#[cfg(target_os = "android")]
static ANDROID_APP: OnceLock<AndroidApp> = OnceLock::new();
#[cfg(target_os = "android")]
static FOLDER_CHOSEN: Mutex<Option<(String, String)>> = Mutex::new(None);
#[cfg(target_os = "android")]
pub fn queue_folder_chosen(tree: String, name: String) {
    if let Ok(mut slot) = FOLDER_CHOSEN.lock() {
        *slot = Some((tree, name));
    }
}

#[derive(Debug, Clone)]
pub struct SyncReport {
    pub source: Option<SyncFolder>,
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

/// Starts a sync on a worker thread for the custom Android runner, which does
/// not run Iced's task executor. The report is collected on the next frame.
#[cfg(target_os = "android")]
pub fn set_android_app(app: AndroidApp) {
    let _ = ANDROID_APP.set(app);
}

#[cfg(target_os = "android")]
pub fn take_folder_chosen() -> Option<(String, String)> {
    FOLDER_CHOSEN.lock().ok().and_then(|mut slot| slot.take())
}

#[cfg(target_os = "android")]
pub fn start_background(root: std::path::PathBuf, source: SyncFolder, confirmed: bool) {
    log::debug!("sync: background start");
    std::thread::spawn(move || {
        let report = if source.kind == SourceKind::Folder {
            match ANDROID_APP.get() {
                Some(app) => sync_folder(&root, source, app.clone(), confirmed),
                None => SyncReport {
                    source: Some(source),
                    entries: Vec::new(),
                    fetched: 0,
                    error: Some("Android folder bridge is unavailable".into()),
                    confirmation: None,
                },
            }
        } else {
            sync_catalog(&root, source, confirmed)
        };
        log::debug!("sync: background done error={:?}", report.error);
        if let Ok(mut slot) = PENDING.lock() {
            *slot = Some(report);
        }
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
    let mut library = match Library::load(root) {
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
    let listing_json = match folder_list(&app, &source.tree) {
        Ok(json) => json,
        Err(error) => return report_error(&mut library, source, error),
    };
    let listing: Listing = match serde_json::from_str(&listing_json) {
        Ok(listing) => listing,
        Err(error) => {
            return report_error(&mut library, source, format!("folder listing: {error}"));
        }
    };
    if let Some(error) = listing.error.clone() {
        return report_error(&mut library, source, error);
    }
    let on_disk: HashMap<String, u64> = match library.book_files() {
        Ok(files) => files.into_iter().collect(),
        Err(error) => return report_error(&mut library, source, error.to_string()),
    };
    let plan = sync::plan(&source, &library.entries, &on_disk, &listing, None);
    if !confirmed && let Some(confirmation) = needs_confirmation(&source, &plan.downloads) {
        return SyncReport {
            source: Some(source),
            entries: library.entries,
            fetched: 0,
            error: None,
            confirmation: Some(confirmation),
        };
    }
    let plan_json = match serde_json::to_string(&plan) {
        Ok(json) => json,
        Err(error) => return report_error(&mut library, source, error.to_string()),
    };
    let applied_json = match folder_apply(&app, &source.tree, &plan_json) {
        Ok(json) => json,
        Err(error) => return report_error(&mut library, source, error),
    };
    let applied: sync::Applied = match serde_json::from_str(&applied_json) {
        Ok(applied) => applied,
        Err(error) => return report_error(&mut library, source, format!("folder apply: {error}")),
    };
    if let Some(error) = applied.error.clone() {
        return report_error(&mut library, source, error);
    }
    let remote: HashMap<&str, &RemoteBook> = listing
        .books
        .iter()
        .map(|book| (book.path.as_str(), book))
        .collect();
    for (path, record) in plan.adopted {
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
        if outcome.is_some_and(|outcome| outcome.ok) {
            fetched += 1;
            source.files.insert(
                download.path.clone(),
                SyncedFile {
                    local: download.local.clone(),
                    size: record.map_or(download.size, |book| book.size),
                    modified: record.map_or(download.modified, |book| book.modified),
                    ..SyncedFile::default()
                },
            );
        } else {
            failed += 1;
            source.files.insert(
                download.path.clone(),
                SyncedFile {
                    local: download.local.clone(),
                    unreadable: true,
                    reason: outcome
                        .and_then(|outcome| outcome.error.clone())
                        .unwrap_or_else(|| "folder copy failed".into()),
                    ..SyncedFile::default()
                },
            );
        }
    }
    source.last_sync = folio_engine::library::now();
    source.last_outcome = if failed == 0 {
        format!("Fetched {fetched} book(s)")
    } else {
        format!("Fetched {fetched}; {failed} failed")
    };
    library.sources.retain(|known| known.tree != source.tree);
    library.sources.push(source.clone());
    if let Err(error) = library.save() {
        return report_error(&mut library, source, error.to_string());
    }
    let mut refreshed = match Library::load(root) {
        Ok(library) => library,
        Err(error) => return report_error(&mut library, source, error.to_string()),
    };
    if let Err(error) = refreshed.scan() {
        return report_error(&mut refreshed, source, error.to_string());
    }
    let pending = match refreshed.scan() {
        Ok(pending) => pending,
        Err(error) => return report_error(&mut refreshed, source, error.to_string()),
    };
    for (file, size) in pending {
        if let Ok((entry, _)) = Library::describe(&refreshed.books_dir(), &file, size) {
            refreshed.insert(entry);
        }
    }
    if let Err(error) = refreshed.save() {
        return report_error(&mut refreshed, source, error.to_string());
    }
    SyncReport {
        source: Some(source),
        entries: refreshed.entries,
        fetched,
        error: None,
        confirmation: None,
    }
}

#[cfg(target_os = "android")]
pub fn take_report() -> Option<SyncReport> {
    PENDING.lock().ok().and_then(|mut slot| slot.take())
}

/// Synchronizes one Bookshelf or calibre catalog into the library.
pub fn sync_catalog(root: &Path, mut source: SyncFolder, confirmed: bool) -> SyncReport {
    log::debug!("sync: catalog start {}", source.tree);
    let mut library = match Library::load(root) {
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

    if source.feed.is_empty() {
        log::debug!("sync: detecting {}", source.tree);
        match detect(&mut source) {
            Ok(()) => {}
            Err(error) => {
                return SyncReport {
                    source: Some(source),
                    entries: library.entries.clone(),
                    fetched: 0,
                    error: Some(error),
                    confirmation: None,
                };
            }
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
                return report_error(&mut library, source, error);
            }
        };
        match bookshelf::parse_feed(&xml, &feed) {
            Ok(mut page) => books.append(&mut page),
            Err(error) => return report_error(&mut library, source, error),
        }
        match next_link(&xml, &feed) {
            Some(next) => feed = next,
            None => break,
        }
    }
    if books.is_empty() {
        return report_error(&mut library, source, "the catalog lists no EPUBs".into());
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
        Err(error) => return report_error(&mut library, source, error.to_string()),
    };
    let plan = sync::plan(&source, &library.entries, &on_disk, &listing, None);
    if !confirmed && let Some(confirmation) = needs_confirmation(&source, &plan.downloads) {
        return SyncReport {
            source: Some(source),
            entries: library.entries,
            fetched: 0,
            error: None,
            confirmation: Some(confirmation),
        };
    }
    let adopted_count = plan.adopted.len();
    for (path, record) in plan.adopted {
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
        match fetch_download(&library, &metadata, &download) {
            Ok(record) => {
                source.files.insert(download.path, record);
                fetched += 1;
            }
            Err(error) => {
                failed += 1;
                source.files.insert(
                    download.path,
                    SyncedFile {
                        local: download.local,
                        unreadable: true,
                        reason: error,
                        ..SyncedFile::default()
                    },
                );
            }
        }
    }

    source.last_sync = folio_engine::library::now();
    source.last_outcome = if failed == 0 {
        format!("Fetched {fetched} book(s)")
    } else {
        format!("Fetched {fetched}; {failed} failed")
    };
    library.sources.retain(|known| known.tree != source.tree);
    library.sources.push(source.clone());
    if let Err(error) = library.save() {
        return report_error(&mut library, source, error.to_string());
    }
    // Re-open and scan so entries describe the downloaded files with their sizes.
    let mut refreshed = match Library::load(root) {
        Ok(library) => library,
        Err(error) => return report_error(&mut library, source, error.to_string()),
    };
    if let Err(error) = refreshed.scan() {
        return report_error(&mut refreshed, source, error.to_string());
    }
    let pending = match refreshed.scan() {
        Ok(pending) => pending,
        Err(error) => return report_error(&mut refreshed, source, error.to_string()),
    };
    for (file, size) in pending {
        if let Ok((entry, _)) = Library::describe(&refreshed.books_dir(), &file, size) {
            refreshed.insert(entry);
        }
    }
    sync_bookshelf_positions(&mut refreshed);
    sync_calibre_positions(&mut refreshed);
    if let Err(error) = refreshed.save() {
        return report_error(&mut refreshed, source, error.to_string());
    }
    SyncReport {
        source: Some(source),
        entries: refreshed.entries,
        fetched,
        error: None,
        confirmation: None,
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

fn sync_bookshelf_positions(library: &mut Library) {
    let Some(source) = library
        .sources
        .iter()
        .find(|source| source.kind == SourceKind::Bookshelf)
        .cloned()
    else {
        return;
    };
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
    let mut pushes = Vec::new();
    for (path, local, reader, book_id, pushed) in records {
        let Some(entry_index) = library.entries.iter().position(|entry| entry.file == local) else {
            continue;
        };
        let Ok(book) = Book::open(&library.books_dir().join(&local)) else {
            continue;
        };
        let Ok(page) = get_text(&reader) else {
            continue;
        };
        let Ok(Some(remote)) = bookshelf::saved_position(&page) else {
            continue;
        };
        let entry = &library.entries[entry_index];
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
                library.entries[entry_index].locator = Some(locator);
                library.entries[entry_index].progress = cfi::progress(&book, locator);
                library.entries[entry_index].position_updated = saved.updated;
                library.entries[entry_index].opened = library.entries[entry_index]
                    .opened
                    .max(saved.updated / 1000);
                pushes.push((
                    path,
                    Pushed {
                        cfi: saved.cfi.unwrap_or_default(),
                        updated: saved.updated,
                    },
                ));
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
                    pushes.push((path, Pushed { cfi, updated }));
                }
            }
            Decision::Keep => {}
        }
    }
    if let Some(source) = library
        .sources
        .iter_mut()
        .find(|known| known.tree == source.tree)
    {
        for (path, pushed) in pushes {
            if let Some(file) = source.files.get_mut(&path) {
                file.pushed = Some(pushed);
            }
        }
    }
}

fn sync_calibre_positions(library: &mut Library) {
    let Some(source) = library
        .sources
        .iter()
        .find(|source| source.kind == SourceKind::Calibre && !source.positions.is_empty())
        .cloned()
    else {
        return;
    };
    let Ok(text) = get_text(&format!(
        "{}/positions",
        source.positions.trim_end_matches('/')
    )) else {
        return;
    };
    let Ok(remote) = calibre::parse_positions(&text) else {
        return;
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
    let mut pushes = Vec::new();
    for (path, local, book_id, pushed) in records {
        let Some(entry_index) = library.entries.iter().position(|entry| entry.file == local) else {
            continue;
        };
        let Ok(book) = Book::open(&library.books_dir().join(&local)) else {
            continue;
        };
        let entry = &library.entries[entry_index];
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
                library.entries[entry_index].locator = Some(locator);
                library.entries[entry_index].progress = cfi::progress(&book, locator);
                library.entries[entry_index].position_updated = saved.updated;
                library.entries[entry_index].opened = library.entries[entry_index]
                    .opened
                    .max(saved.updated / 1000);
                pushes.push((
                    path,
                    Pushed {
                        cfi: saved.cfi.unwrap_or_default(),
                        updated: saved.updated,
                    },
                ));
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
                    pushes.push((path, Pushed { cfi, updated }));
                }
            }
            Decision::Keep => {}
        }
    }
    if let Some(source) = library
        .sources
        .iter_mut()
        .find(|known| known.tree == source.tree)
    {
        for (path, pushed) in pushes {
            if let Some(file) = source.files.get_mut(&path) {
                file.pushed = Some(pushed);
            }
        }
    }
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

fn report_error(library: &mut Library, mut source: SyncFolder, error: String) -> SyncReport {
    source.last_outcome = error.clone();
    if !source.tree.is_empty() {
        library.sources.retain(|known| known.tree != source.tree);
        library.sources.push(source.clone());
    }
    let _ = library.save();
    SyncReport {
        source: Some(source),
        entries: library.entries.clone(),
        fetched: 0,
        error: Some(error),
        confirmation: None,
    }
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
    if href.starts_with('/') {
        if let Some(scheme) = base.find("://") {
            let rest = &base[scheme + 3..];
            let host_end = rest.find('/').unwrap_or(rest.len());
            return format!("{}{}", &base[..scheme + 3 + host_end], href);
        }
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
        sync_calibre_positions(&mut library);
        library.save().unwrap();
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
}
