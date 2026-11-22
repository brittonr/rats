//! Position sync without the UI: what an Android job runs when Folio is closed.
//!
//! The job only exchanges reading positions — no catalog is listed and no book
//! is fetched — so it costs a few small requests and uses the same decisions as
//! the app: [`bookshelf::saved_position`] for a bookshelf's reader pages,
//! [`calibre::parse_positions`] for a positions service, [`bookshelf::decide`]
//! for newest-wins, and [`crate::cfi`] to map between a server's CFI and a
//! position in the text.

use std::collections::BTreeMap;
use std::path::Path;

use serde::Serialize;

use crate::book::Book;
use crate::bookshelf::{self, ApplyReport, Decision, ListRequest, Listed, Push, Saved};
use crate::calibre;
use crate::cfi;
use crate::doc::Locator;
use crate::library::Library;
use crate::sync::{Pushed, SourceKind};

/// What the shell fetches for a position-only pass, or `None` when no source
/// exchanges positions or no book it knows has been read here.
pub fn request(root: &Path) -> Option<String> {
    let library = Library::load(root).ok()?;
    let mut pages = BTreeMap::new();
    let mut positions = String::new();
    for source in &library.sources {
        match source.kind {
            SourceKind::Bookshelf => {
                for (key, file) in &source.files {
                    if file.removed || file.reader.is_empty() {
                        continue;
                    }
                    let read_here =
                        library.entries.iter().any(|entry| entry.file == file.local && entry.locator.is_some());
                    if read_here {
                        pages.insert(key.clone(), file.reader.clone());
                    }
                }
            }
            SourceKind::Calibre if !source.positions.is_empty() => positions.clone_from(&source.positions),
            _ => {}
        }
    }
    if positions.is_empty() && pages.is_empty() {
        return None;
    }
    let request = ListRequest { feed: String::new(), positions, shelf: String::new(), pages };
    serde_json::to_string(&request).ok()
}

/// What the shell should send, `{pushes, took, errors}` as JSON, after reading
/// what it fetched; positions taken from a server are applied to the latest
/// index under the library edit lock, so a newer local position is not lost.
pub fn apply(root: &Path, listed_json: &str) -> String {
    let answer = apply_inner(root, listed_json);
    serde_json::to_string(&answer).unwrap_or_else(|error| error_json(&error.to_string()))
}

#[derive(Serialize, Default)]
struct Answer {
    pushes: Vec<Push>,
    /// Positions moved to where a server says.
    took: usize,
    errors: Vec<String>,
}

/// A server position mapped to a locator in the local copy, ready to commit.
struct Taken {
    tree: String,
    key: String,
    local: String,
    /// The local file's size when the CFI was mapped.
    size: u64,
    locator: Locator,
    progress: f32,
    updated: u64,
}

fn apply_inner(root: &Path, listed_json: &str) -> Answer {
    let Ok(library) = Library::load(root) else {
        return Answer { errors: vec!["the library cannot be read".into()], ..Answer::default() };
    };
    let listed: Listed = match serde_json::from_str(listed_json) {
        Ok(listed) => listed,
        Err(error) => return Answer { errors: vec![format!("unexpected listing ({error})")], ..Answer::default() },
    };
    if let Some(error) = listed.error {
        return Answer { errors: vec![error], ..Answer::default() };
    }
    let held = listed.positions.as_deref().and_then(|json| calibre::parse_positions(json).ok());
    let books = library.books_dir();

    // Decide first, from an unchanging view of the library.
    let mut takes: Vec<(usize, String, String, Saved)> = Vec::new();
    let mut sends: Vec<(String, String, String, Locator, u64, PushTarget)> = Vec::new();
    let mut errors = Vec::new();
    for source in &library.sources {
        if !source.shares_positions() {
            continue;
        }
        let target = match source.kind {
            SourceKind::Bookshelf => PushTarget::Bookshelf(source.tree.clone()),
            _ if source.positions.is_empty() => continue,
            _ => PushTarget::Calibre(source.positions.clone()),
        };
        for (key, file) in &source.files {
            let Some(entry) = library.entries.iter().position(|entry| entry.file == file.local) else { continue };
            if file.removed {
                continue;
            }
            let remote = match source.kind {
                SourceKind::Calibre => held.as_ref().and_then(|held| held.get(&file.book_id)).cloned(),
                _ => match listed.pages.get(key) {
                    Some(page) => match bookshelf::saved_position(page) {
                        Ok(saved) => saved,
                        Err(error) => {
                            errors.push(format!("{key}: {error}"));
                            continue;
                        }
                    },
                    None => match listed.page_errors.get(key) {
                        Some(error) => {
                            errors.push(format!("{key}: {error}"));
                            continue;
                        }
                        // Not read here since the last pass: ask next time.
                        None => continue,
                    },
                },
            };
            let entry_locator = library.entries[entry].locator;
            let updated = library.entries[entry].position_updated;
            match bookshelf::decide(entry_locator.map(|_| updated), remote.as_ref(), file.pushed.as_ref(), false) {
                Decision::Keep => {}
                Decision::Apply(saved) => takes.push((entry, source.tree.clone(), key.clone(), saved)),
                Decision::Push => {
                    if let Some(locator) = entry_locator {
                        sends.push((
                            key.clone(),
                            file.local.clone(),
                            file.book_id.clone(),
                            locator,
                            updated,
                            target.clone(),
                        ));
                    }
                }
            }
        }
    }

    // A server's position is taken only when this file agrees on where it is.
    let mut mapped = Vec::new();
    for (entry, tree, key, saved) in takes {
        let entry = &library.entries[entry];
        let local = entry.file.clone();
        let size = entry.size;
        let located = Book::open(&books.join(&local)).ok().and_then(|book| {
            let locator = cfi::locator_for(&book, saved.cfi.as_deref(), saved.href.as_deref())?;
            Some((locator, cfi::progress(&book, locator)))
        });
        match located {
            Some((locator, progress)) => {
                mapped.push(Taken { tree, key, local, size, locator, progress, updated: saved.updated });
            }
            None => errors.push(format!("{local}: the server's position is not in this copy")),
        }
    }

    // Nothing is parsed or fetched under the lock: the latest index is loaded,
    // each candidate is checked against the source and entry it came from, and
    // an older checkpoint loses to a newer one recorded meanwhile.
    let took = match mapped.is_empty() {
        true => 0,
        false => match Library::edit(root, |library| {
            let mut applied = 0;
            for take in &mapped {
                let current = library
                    .source(&take.tree)
                    .and_then(|source| source.files.get(&take.key))
                    .is_some_and(|file| !file.removed && file.local == take.local)
                    && library.entry(&take.local).is_some_and(|entry| entry.size == take.size);
                if current
                    && library.record_position_at(&take.local, take.locator, take.progress, take.updated)
                {
                    applied += 1;
                }
            }
            Ok(applied)
        }) {
            Ok((_, applied)) => applied,
            Err(error) => {
                errors.push(format!("the library cannot be written ({error:#})"));
                0
            }
        },
    };

    let mut pushes = Vec::new();
    for (key, local, book_id, locator, updated, target) in sends {
        let pushed = Book::open(&books.join(&local)).and_then(|book| {
            let (cfi, href) = cfi::cfi_for(&book, locator)?;
            let frac = cfi::progress(&book, locator);
            Ok(match &target {
                PushTarget::Bookshelf(base) => Push::bookshelf(base, &key, &book_id, &cfi, &href, updated),
                PushTarget::Calibre(positions) => Push::calibre(positions, &key, &book_id, &cfi, frac, updated),
            })
        });
        match pushed {
            Ok(push) => pushes.push(push),
            Err(error) => errors.push(format!("{key}: {error:#}")),
        }
    }
    Answer { pushes, took, errors }
}

#[derive(Clone)]
enum PushTarget {
    Bookshelf(String),
    Calibre(String),
}

/// Records which positions the shell stored, from the plan it carried out and
/// the shell's report: a short summary for the log. Only the file records
/// still present in the latest index change.
pub fn done(root: &Path, plan_json: &str, report_json: &str) -> String {
    #[derive(serde::Deserialize)]
    struct Plan {
        #[serde(default)]
        pushes: Vec<Push>,
    }
    let plan: Plan = serde_json::from_str(plan_json).unwrap_or(Plan { pushes: Vec::new() });
    let report: ApplyReport = serde_json::from_str(report_json).unwrap_or_default();
    let mut errors = Vec::new();
    let mut stored: Vec<(String, Pushed)> = Vec::new();
    for push in &plan.pushes {
        let result = report.pushes.iter().find(|result| result.key == push.key);
        match result {
            Some(result) if result.ok => {
                stored.push((push.key.clone(), Pushed { cfi: push.cfi.clone(), updated: push.updated }));
            }
            failed => errors.push(failed.and_then(|result| result.error.clone()).unwrap_or_else(|| "no answer".into())),
        }
    }
    let sent = stored.len();
    if sent > 0 {
        // The shell did the network work; only the records of what it stored
        // change here, and only while the source and file are still present.
        let written = Library::edit(root, |library| {
            for (key, pushed) in &stored {
                for source in &mut library.sources {
                    let Some(file) = source.files.get_mut(key) else { continue };
                    if file.removed {
                        continue;
                    }
                    if file.pushed.as_ref().is_none_or(|previous| pushed.updated >= previous.updated) {
                        file.pushed = Some(pushed.clone());
                    }
                }
            }
            Ok(())
        });
        if written.is_err() {
            return "library unreadable".into();
        }
    }
    match errors.first() {
        None => format!("sent {sent}"),
        Some(first) => format!("sent {sent}, {first}"),
    }
}

fn error_json(error: &str) -> String {
    serde_json::json!({ "pushes": [], "took": 0, "errors": [error] }).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sync::SyncFolder;

    fn temp_dir(name: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!("folio-headless-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("books")).unwrap();
        std::fs::create_dir_all(dir.join("covers")).unwrap();
        dir
    }

    #[test]
    fn a_position_only_pass_asks_only_for_what_the_sources_keep() {
        let root = temp_dir("request");
        let mut library = Library::empty(root.clone());
        // A calibre source with a positions service: one positions request.
        let mut calibre = SyncFolder::calibre("http://books:6768".into(), "books".into());
        calibre.positions = "http://books:6768/folio".into();
        calibre.files.insert(
            "44/Wu - Switch.epub".into(),
            crate::sync::SyncedFile { local: "a.epub".into(), ..Default::default() },
        );
        library.sources.push(calibre);
        // A bookshelf: only books read here have a reader page worth asking for.
        let mut shelf = SyncFolder::bookshelf("http://shelf:39300".into(), "shelf".into());
        shelf.files.insert(
            "x/read-me.epub".into(),
            crate::sync::SyncedFile { local: "read.epub".into(), reader: "http://shelf/read/x".into(), ..Default::default() },
        );
        shelf.files.insert(
            "y/unread.epub".into(),
            crate::sync::SyncedFile { local: "unread.epub".into(), reader: "http://shelf/read/y".into(), ..Default::default() },
        );
        library.sources.push(shelf);
        let entry = |file: &str, read: bool| crate::library::Entry {
            file: file.into(),
            title: file.into(),
            authors: String::new(),
            cover: None,
            size: 0,
            added: 0,
            opened: 0,
            locator: read.then_some(Locator::default()),
            progress: 0.0,
            position_updated: if read { 1 } else { 0 },
            isbn: String::new(),
            title_override: String::new(),
            authors_override: String::new(),
            bookmarks: Vec::new(),
        };
        library.entries = vec![entry("read.epub", true), entry("unread.epub", false)];
        library.save().unwrap();

        let request: ListRequest = serde_json::from_str(&request(&root).expect("a request")).unwrap();
        assert_eq!(request.feed, "", "no catalog is listed in the background");
        assert_eq!(request.positions, "http://books:6768/folio");
        assert_eq!(request.pages.keys().collect::<Vec<_>>(), vec!["x/read-me.epub"], "only what was read here");
    }

    #[test]
    fn nothing_to_exchange_asks_for_nothing() {
        let root = temp_dir("nothing");
        let mut library = Library::empty(root.clone());
        library.sources.push(SyncFolder::calibre("http://books:6767".into(), "books".into()));
        library.save().unwrap();
        assert!(request(&root).is_none());
    }

    #[test]
    fn done_keeps_a_newer_pushed_record_and_unrelated_settings() {
        let root = temp_dir("done-stale");
        let mut library = Library::empty(root.clone());
        library.settings.font_size = 22.0;
        let mut source = SyncFolder::bookshelf("http://shelf:39300".into(), "shelf".into());
        source.files.insert(
            "x/read.epub".into(),
            crate::sync::SyncedFile {
                local: "read.epub".into(),
                pushed: Some(Pushed { cfi: "epubcfi(new)".into(), updated: 5_000 }),
                ..Default::default()
            },
        );
        library.sources.push(source);
        library.save().unwrap();

        let plan = serde_json::json!({
            "pushes": [{
                "key": "x/read.epub",
                "url": "http://shelf/api/progress",
                "body": "{}",
                "cfi": "epubcfi(old)",
                "updated": 1_000
            }]
        })
        .to_string();
        let report = serde_json::json!({ "pushes": [{ "key": "x/read.epub", "ok": true }] }).to_string();
        assert_eq!(done(&root, &plan, &report), "sent 1");

        let loaded = Library::load(&root).unwrap();
        assert_eq!(loaded.settings.font_size, 22.0);
        assert_eq!(
            loaded.sources[0].files["x/read.epub"].pushed,
            Some(Pushed { cfi: "epubcfi(new)".into(), updated: 5_000 }),
            "a delayed report does not replace a newer exchange"
        );
    }

    #[test]
    fn a_taken_position_that_is_not_in_the_copy_is_reported() {
        let root = temp_dir("missing");
        let mut library = Library::empty(root.clone());
        let mut calibre = SyncFolder::calibre("http://books:6768".into(), "books".into());
        calibre.positions = "http://books:6768/folio".into();
        calibre.files.insert(
            "44/Wu - Switch.epub".into(),
            crate::sync::SyncedFile { local: "gone.epub".into(), book_id: "44".into(), ..Default::default() },
        );
        library.sources.push(calibre);
        library.entries = vec![crate::library::Entry {
            file: "gone.epub".into(),
            title: "gone".into(),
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
        }];
        library.save().unwrap();
        let listed = serde_json::json!({
            "positions": serde_json::json!({ "books": { "44": { "cfi": "epubcfi(/6/10!/4/2/6/1:12)", "epoch": 100.0, "frac": 0.2 } } }).to_string()
        })
        .to_string();
        let answer: serde_json::Value = serde_json::from_str(&apply(&root, &listed)).unwrap();
        assert_eq!(answer["took"], 0);
        assert!(answer["errors"][0].as_str().unwrap().contains("gone.epub"));
    }
}
