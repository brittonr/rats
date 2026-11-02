//! Catalog source sync for the Iced shell.
//!
//! The pure engine decides what to fetch; this module performs the network and
//! file operations for Bookshelf and calibre OPDS catalogs. Folder/SAF sync is
//! not implemented here.

use std::collections::HashMap;
use std::path::Path;

use folio_engine::bookshelf;
use folio_engine::catalog::{self, Served};
use folio_engine::library::{Entry, Library};
use folio_engine::sync::{self, Download, Listing, RemoteBook, SourceKind, SyncFolder, SyncedFile};
use quick_xml::events::Event;
use quick_xml::{Reader, XmlVersion};

#[derive(Debug, Clone)]
pub struct SyncReport {
    pub source: Option<SyncFolder>,
    pub entries: Vec<Entry>,
    pub fetched: usize,
    pub error: Option<String>,
}

/// Synchronizes one Bookshelf or calibre catalog into the library.
pub fn sync_catalog(root: &Path, mut source: SyncFolder) -> SyncReport {
    let mut library = match Library::load(root) {
        Ok(library) => library,
        Err(error) => {
            return SyncReport {
                source: None,
                entries: Vec::new(),
                fetched: 0,
                error: Some(format!("library unavailable: {error}")),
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
        match detect(&mut source) {
            Ok(()) => {}
            Err(error) => {
                return SyncReport {
                    source: Some(source),
                    entries: library.entries.clone(),
                    fetched: 0,
                    error: Some(error),
                };
            }
        }
    }

    let mut books = Vec::new();
    let mut feed = source.feed.clone();
    let mut seen = std::collections::HashSet::new();
    for _ in 0..100 {
        if !seen.insert(feed.clone()) {
            break;
        }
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
    for (path, record) in plan.adopted {
        source.files.insert(path, record);
    }
    let mut fetched = 0;
    let mut failed = 0;
    for download in plan.downloads {
        match fetch_download(&library, &download) {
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
    if let Err(error) = refreshed.save() {
        return report_error(&mut refreshed, source, error.to_string());
    }
    SyncReport {
        source: Some(source),
        entries: refreshed.entries,
        fetched,
        error: None,
    }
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
        }
    }
    Ok(())
}

fn fetch_download(library: &Library, download: &Download) -> Result<SyncedFile, String> {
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
    Ok(SyncedFile {
        local: download.local.clone(),
        size: download.size,
        modified: download.modified,
        book_id: download
            .path
            .split('/')
            .next()
            .unwrap_or_default()
            .to_string(),
        reader: String::new(),
        ..SyncedFile::default()
    })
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
    }
}

fn get_text(url: &str) -> Result<String, String> {
    let bytes = get(url)?;
    String::from_utf8(bytes).map_err(|error| error.to_string())
}

fn get(url: &str) -> Result<Vec<u8>, String> {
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

    fn serve(epub: Vec<u8>) -> String {
        let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
        let address = format!("http://{}", listener.local_addr().expect("address"));
        thread::spawn(move || {
            for stream in listener.incoming().take(3) {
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
                    _ => b"not found".to_vec(),
                };
                let status = if path == "/download/one/Sample.epub" || path.starts_with("/opds") {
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
    fn downloads_a_bookshelf_catalog_into_the_library() {
        let root = temp_root("bookshelf");
        let base = serve(include_bytes!("../assets/sample.epub").to_vec());
        let source = SyncFolder {
            tree: base.clone(),
            name: "test shelf".into(),
            ..SyncFolder::default()
        };
        let report = sync_catalog(&root, source);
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
}
