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
/// what it fetched; positions taken from a server are already applied here.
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

fn apply_inner(root: &Path, listed_json: &str) -> Answer {
    let Ok(mut library) = Library::load(root) else {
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
    let mut takes: Vec<(usize, Saved)> = Vec::new();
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
                Decision::Apply(saved) => takes.push((entry, saved)),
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
    let mut took = 0;
    for (entry, saved) in takes {
        let local = library.entries[entry].file.clone();
        let mapped = Book::open(&books.join(&local)).ok().and_then(|book| {
            let locator = cfi::locator_for(&book, saved.cfi.as_deref(), saved.href.as_deref())?;
            Some((locator, cfi::progress(&book, locator)))
        });
        match mapped {
            Some((locator, progress)) => {
                let entry = &mut library.entries[entry];
                entry.locator = Some(locator);
                entry.progress = progress;
                entry.position_updated = saved.updated;
                entry.opened = entry.opened.max(saved.updated / 1000);
                took += 1;
            }
            None => errors.push(format!("{local}: the server's position is not in this copy")),
        }
    }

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
    if took > 0 || !errors.is_empty() {
        let _ = library.save();
    }
    Answer { pushes, took, errors }
}

#[derive(Clone)]
enum PushTarget {
    Bookshelf(String),
    Calibre(String),
}

/// Records which positions the shell stored, from the plan it carried out and
/// the shell's report: a short summary for the log.
pub fn done(root: &Path, plan_json: &str, report_json: &str) -> String {
    #[derive(serde::Deserialize)]
    struct Plan {
        #[serde(default)]
        pushes: Vec<Push>,
    }
    let Ok(mut library) = Library::load(root) else { return "library unreadable".into() };
    let plan: Plan = serde_json::from_str(plan_json).unwrap_or(Plan { pushes: Vec::new() });
    let report: ApplyReport = serde_json::from_str(report_json).unwrap_or_default();
    let mut stored = 0;
    let mut errors = Vec::new();
    for push in &plan.pushes {
        let result = report.pushes.iter().find(|result| result.key == push.key);
        match result {
            Some(result) if result.ok => {
                for source in &mut library.sources {
                    if let Some(file) = source.files.get_mut(&push.key) {
                        file.pushed = Some(Pushed { cfi: push.cfi.clone(), updated: push.updated });
                    }
                }
                stored += 1;
            }
            failed => errors.push(failed.and_then(|result| result.error.clone()).unwrap_or_else(|| "no answer".into())),
        }
    }
    if stored > 0 {
        let _ = library.save();
    }
    match errors.first() {
        None => format!("sent {stored}"),
        Some(first) => format!("sent {stored}, {first}"),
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
