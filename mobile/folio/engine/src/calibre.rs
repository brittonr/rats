//! A calibre content server's catalog: its OPDS feeds list every book with an
//! EPUB acquisition link, a title, its authors, and when the copy changed. It
//! keeps reading positions in its own library, but nothing publishes or accepts
//! them over HTTP, so a calibre source is books only.

use quick_xml::escape::resolve_xml_entity;
use quick_xml::events::{BytesStart, Event};
use quick_xml::{Reader, XmlVersion};

use std::collections::BTreeMap;

use crate::bookshelf::{self, CatalogBook, Saved};

/// Longest author-and-title part of a book's key, before the file name.
const MAX_PART: usize = 120;

/// The positions a calibre positions service holds: book id → newest position
/// across its readers.
pub fn parse_positions(json: &str) -> Result<BTreeMap<String, Saved>, String> {
    #[derive(serde::Deserialize)]
    struct Positions {
        #[serde(default)]
        books: BTreeMap<String, Held>,
    }
    #[derive(serde::Deserialize)]
    struct Held {
        cfi: Option<String>,
        /// When it was read there, in seconds.
        #[serde(default)]
        epoch: f64,
    }
    let positions: Positions = serde_json::from_str(json).map_err(|error| format!("unreadable positions ({error})"))?;
    Ok(positions
        .books
        .into_iter()
        .filter_map(|(book, held)| {
            let cfi = held.cfi.filter(|cfi| !cfi.is_empty())?;
            Some((book, Saved { cfi: Some(cfi), href: None, updated: (held.epoch * 1000.).max(0.) as u64 }))
        })
        .collect())
}

/// The EPUB acquisitions in one page of a calibre OPDS feed. Links resolve
/// against `base`, the address the user entered.
pub fn parse_feed(xml: &str, base: &str) -> Result<Vec<CatalogBook>, String> {
    let mut reader = Reader::from_str(xml);
    let (mut books, mut entry, mut root) = (Vec::new(), None::<Entry>, None::<String>);
    let (mut in_title, mut in_name, mut in_id) = (false, false, false);
    loop {
        match reader.read_event() {
            Ok(Event::Start(element)) => {
                let name = element.local_name().into_inner().to_string();
                root.get_or_insert_with(|| name.clone());
                match name.as_str() {
                    "entry" => entry = Some(Entry::default()),
                    "title" => in_title = entry.is_some(),
                    "name" => in_name = entry.as_ref().is_some_and(|entry| entry.in_author),
                    "author" => {
                        if let Some(entry) = &mut entry {
                            entry.in_author = true;
                        }
                    }
                    "id" => in_id = entry.is_some(),
                    "link" => {
                        if let Some(entry) = &mut entry {
                            acquisition(&element, base, entry);
                        }
                    }
                    _ => {}
                }
            }
            Ok(Event::Empty(element)) => {
                root.get_or_insert_with(|| element.local_name().into_inner().to_string());
                if element.local_name().into_inner() == "link"
                    && let Some(entry) = &mut entry
                {
                    acquisition(&element, base, entry);
                }
            }
            Ok(Event::Text(text)) if in_title || in_name || in_id => {
                if let Some(entry) = &mut entry {
                    let text = text.xml10_content();
                    if in_title {
                        entry.title.push_str(text.trim());
                    } else if in_name {
                        entry.author.push_str(text.trim());
                    } else {
                        entry.id.push_str(text.trim());
                    }
                }
            }
            Ok(Event::End(element)) => match element.local_name().into_inner() {
                "title" => in_title = false,
                "name" => in_name = false,
                "author" => {
                    if let Some(entry) = &mut entry {
                        entry.in_author = false;
                        entry.authors.push(std::mem::take(&mut entry.author));
                    }
                }
                "id" => in_id = false,
                "entry" => {
                    if let Some(book) = entry.take().and_then(Entry::into_book) {
                        books.push(book);
                    }
                }
                _ => {}
            },
            Ok(Event::Eof) => break,
            Ok(_) => {}
            Err(error) => return Err(format!("the catalog is unreadable ({error})")),
        }
    }
    match root.as_deref() {
        Some("feed") => Ok(books),
        _ => Err("that address does not serve a book catalog".into()),
    }
}

#[derive(Default)]
struct Entry {
    title: String,
    author: String,
    authors: Vec<String>,
    id: String,
    in_author: bool,
    download: Option<(String, u64, i64)>,
}

impl Entry {
    fn into_book(self) -> Option<CatalogBook> {
        let (url, size, modified) = self.download?;
        // Calibre's own id in the download link (`/get/epub/<id>/<library>`) is
        // short and stable; the uuid would only lengthen keys.
        let number = url.find("/get/").and_then(|at| {
            url[at..].split('/').skip(2).find(|part| !part.is_empty() && part.chars().all(|ch| ch.is_ascii_digit()))
        });
        let number = number.map(str::to_string);
        let id = number.clone().unwrap_or_else(|| self.id.clone());
        let authors: Vec<&str> = self.authors.iter().map(String::as_str).filter(|name| !name.is_empty()).collect();
        let authors = if authors.is_empty() { "Unknown".to_string() } else { authors.join(", ") };
        let title = if self.title.is_empty() { format!("book {id}") } else { self.title };
        let local = format!("{} - {}.epub", part(&authors), part(&title));
        Some(CatalogBook {
            key: format!("{}/{local}", part(&id)),
            id,
            url,
            reader: String::new(),
            size,
            modified,
        })
    }
}

/// A part of a key: no separators or control characters, and not too long.
fn part(text: &str) -> String {
    let text: String = text
        .chars()
        .map(|ch| if ch.is_control() || ch.is_whitespace() { ' ' } else { ch })
        .map(|ch| if ch == '/' || ch == '\\' { '-' } else { ch })
        .collect();
    let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
    match text.char_indices().nth(MAX_PART) {
        Some((end, _)) => text[..end].trim_end().to_string(),
        None => text,
    }
}

/// Records the EPUB acquisition link: its URL, length and modification time.
fn acquisition(element: &BytesStart<'_>, base: &str, entry: &mut Entry) {
    let (mut rel, mut kind, mut href, mut length, mut mtime) = (String::new(), String::new(), String::new(), 0, 0);
    for attribute in element.attributes().with_checks(false).flatten() {
        let value = attribute
            .normalized_value_with(XmlVersion::Implicit1_0, 8, resolve_xml_entity)
            .map(|value| value.into_owned())
            .unwrap_or_else(|_| attribute.value.to_string());
        match attribute.key.local_name().as_ref() {
            "rel" => rel = value,
            "type" => kind = value,
            "href" => href = value,
            "length" => length = value.trim().parse().unwrap_or(0),
            "mtime" => mtime = bookshelf::parse_time(&value).map_or(0, |ms| ms as i64),
            _ => {}
        }
    }
    if entry.download.is_none()
        && rel.starts_with("http://opds-spec.org/acquisition")
        && kind.starts_with("application/epub+zip")
        && !href.is_empty()
    {
        entry.download = Some((bookshelf::resolve(base, &href), length, mtime));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Two real calibre entries: one with an EPUB and a MOBI, one with neither.
    const FEED: &str = r#"<?xml version='1.0' encoding='utf-8'?>
<feed xmlns="http://www.w3.org/2005/Atom" xmlns:dc="http://purl.org/dc/terms/" xmlns:opds="http://opds-spec.org/2010/catalog">
  <title>calibre Library :: By Newest</title>
  <id>calibre-all:timestamp</id>
  <link href="/opds/search/?offset=30" type="application/atom+xml;profile=opds-catalog;kind=acquisition" rel="next" title="Next"/>
  <entry>
    <title>The Master Switch</title>
    <author><name>Tim Wu</name></author>
    <id>urn:uuid:1ef1f49d-a395-4039-bbae-080ac1210891</id>
    <updated>2026-01-11T07:52:51+00:00</updated>
    <content type="xhtml"><div xmlns="http://www.w3.org/1999/xhtml"><p>Not a title.</p></div></content>
    <link type="application/epub+zip" href="/get/epub/44/Calibre_Library" rel="http://opds-spec.org/acquisition" length="2691691" mtime="2026-01-11T06:56:37.127370+00:00"/>
    <link type="application/x-mobipocket-ebook" href="/get/mobi/44/Calibre_Library" rel="http://opds-spec.org/acquisition" length="822793" mtime="2026-01-11T07:52:51.007539+00:00"/>
    <link type="image/jpeg" href="/get/cover/44/Calibre_Library" rel="http://opds-spec.org/cover"/>
  </entry>
  <entry>
    <title>SICP: Structure and Interpretation / Programs</title>
    <author><name>Harold Abelson</name></author>
    <author><name>Gerald Jay Sussman</name></author>
    <id>urn:uuid:8081f982-3945-4542-ba01-e9891afa088a</id>
    <link type="application/epub+zip" href="/get/epub/42/Calibre_Library" rel="http://opds-spec.org/acquisition" length="4371608" mtime="2026-01-07T03:29:20.508332+00:00"/>
  </entry>
  <entry>
    <title>An audio book</title>
    <id>urn:uuid:00000000-0000-0000-0000-000000000000</id>
    <link type="audio/mpeg" href="/get/mp3/7/Calibre_Library" rel="http://opds-spec.org/acquisition" length="10"/>
  </entry>
</feed>"#;

    #[test]
    fn calibre_books_take_their_names_from_title_and_authors() {
        let books = parse_feed(FEED, "http://100.110.43.11:6767").expect("a catalog");
        assert_eq!(books.len(), 2, "the audio book has no EPUB");
        let first = &books[0];
        assert_eq!(first.id, "44");
        assert_eq!(first.url, "http://100.110.43.11:6767/get/epub/44/Calibre_Library");
        assert_eq!(first.reader, "");
        assert_eq!(first.size, 2_691_691);
        // Calibre's mtime, in Unix ms.
        assert_eq!(first.modified, 1_768_114_597_127);
        assert_eq!(first.key, "44/Tim Wu - The Master Switch.epub");
        assert_eq!(crate::sync::local_name(&first.key), "Tim Wu - The Master Switch.epub");
        // Several authors, and a separator in the title that may not become a directory.
        assert_eq!(books[1].key, "42/Harold Abelson, Gerald Jay Sussman - SICP: Structure and Interpretation - Programs.epub");
        // The local name has no colon: the separator in the title survives only in the key.
        assert_eq!(crate::sync::local_name(&books[1].key), "Harold Abelson, Gerald Jay Sussman - SICP_ Structure and Interpretation - Programs.epub");
        let listed = bookshelf::listing(&books);
        assert_eq!(listed.books[0].path, first.key);
        assert_eq!(listed.books[0].modified, 1_768_114_597_127);
        assert!(parse_feed("<html>Not a catalog</html>", "http://x").is_err());
    }
}
