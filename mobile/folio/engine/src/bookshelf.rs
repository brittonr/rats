//! Syncing with a Bookshelf (<https://github.com/murerkinn/bookshelf>): a
//! self-hosted library that lists its books in an OPDS catalog and keeps each
//! profile's reading position in each book, as epub.js CFIs, for its browser
//! reader. Folio reads as the bookshelf's default profile.
//!
//! Pure logic, like [`crate::sync`]: the shell fetches the catalog and reader
//! pages, downloads books and sends positions; this decides what to do.

use std::collections::{BTreeMap, BTreeSet};
use std::net::{Ipv4Addr, Ipv6Addr};

use quick_xml::{Reader, XmlVersion};
use quick_xml::escape::resolve_xml_entity;
use quick_xml::events::{BytesStart, Event};
use serde::{Deserialize, Serialize};

use crate::sync::{Fetched, Listing, Pushed, RemoteBook};
use crate::xhtml::percent_decode;

/// Every book in the catalog, fifty to a page (the shell follows `next` links).
pub const FEED_PATH: &str = "/opds/books";
/// The shelf page: every book, its reader link labelled "Read" when the profile
/// holds no position in it (and "Continue" when it does).
pub const SHELF_PATH: &str = "/";
/// Where positions are sent: `POST` with `{bookId, cfi, href}`.
pub const PROGRESS_PATH: &str = "/api/progress";

/// A bookshelf's address, as Folio stores and shows it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Address {
    /// Scheme, host, port and any path, without a trailing slash.
    pub base: String,
    /// Host and port, for the settings panel.
    pub label: String,
}

/// Reads an address typed by the user: `100.110.43.11:39300`, a full URL, or a
/// URL ending in `/opds`. Plain `http://` is accepted only for addresses that
/// stay on the tailnet or the local network; anything else must use `https://`.
pub fn address(input: &str) -> Result<Address, String> {
    let input = input.trim();
    if input.is_empty() {
        return Err("Enter the bookshelf's address".into());
    }
    let (scheme, rest) = match input.split_once("://") {
        Some((scheme, rest)) => (scheme.to_ascii_lowercase(), rest),
        None => ("http".to_string(), input),
    };
    if scheme != "http" && scheme != "https" {
        return Err("Use an http:// or https:// address".into());
    }
    let end = rest.find(['/', '?', '#']).unwrap_or(rest.len());
    let authority = &rest[..end];
    let path = rest[end..].split(['?', '#']).next().unwrap_or_default();
    if authority.contains('@') {
        return Err("Leave the user name out of the address".into());
    }
    let (host, port) = split_host_port(authority).ok_or("That address has no valid host and port")?;
    let host = host.to_ascii_lowercase();
    if scheme == "http" && !is_private_host(&host) {
        return Err("Plain http:// only works on your tailnet or home network; use https:// for anything else".into());
    }
    let mut path = path.trim_end_matches('/').to_string();
    if path.to_ascii_lowercase().ends_with("/opds") {
        path.truncate(path.len() - "/opds".len());
    }
    let host = if host.contains(':') { format!("[{host}]") } else { host };
    let label = match port {
        Some(port) => format!("{host}:{port}"),
        None => host,
    };
    Ok(Address { base: format!("{scheme}://{label}{path}"), label })
}

/// `host[:port]` or `[v6][:port]` (the host without brackets); the port must be 1–65535.
fn split_host_port(authority: &str) -> Option<(&str, Option<u16>)> {
    let (host, port) = if let Some(bracketed) = authority.strip_prefix('[') {
        let (host, after) = bracketed.split_once(']')?;
        host.parse::<Ipv6Addr>().ok()?;
        let port = if after.is_empty() { None } else { Some(after.strip_prefix(':')?) };
        (host, port)
    } else {
        let (host, port) = match authority.split_once(':') {
            Some((host, port)) => (host, Some(port)),
            None => (authority, None),
        };
        let valid = !host.is_empty() && host.chars().all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '.' | '-' | '_'));
        if !valid {
            return None;
        }
        (host, port)
    };
    let port = match port {
        Some(port) => Some(port.parse::<u16>().ok().filter(|port| *port > 0)?),
        None => None,
    };
    Some((host, port))
}

/// Tailnet (100.64.0.0/10 and its IPv6 range), private, loopback and link-local
/// addresses, and names that only resolve inside such networks.
fn is_private_host(host: &str) -> bool {
    if let Ok(v4) = host.parse::<Ipv4Addr>() {
        let [a, b, ..] = v4.octets();
        return v4.is_private() || v4.is_loopback() || v4.is_link_local() || (a == 100 && (64..128).contains(&b));
    }
    if let Ok(v6) = host.parse::<Ipv6Addr>() {
        let first = v6.segments()[0];
        return v6.is_loopback() || (first & 0xfe00) == 0xfc00 || (first & 0xffc0) == 0xfe80;
    }
    const PRIVATE_SUFFIXES: [&str; 6] = [".ts.net", ".local", ".lan", ".home.arpa", ".internal", ".localhost"];
    host == "localhost" || !host.contains('.') || PRIVATE_SUFFIXES.iter().any(|suffix| host.ends_with(suffix))
}

/// One EPUB in the catalog.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CatalogBook {
    /// The server's id for the book (`urn:bookshelf:book:<id>`, or calibre's).
    pub id: String,
    /// The book's key (`<id>/<file>`, decoded): stable, and names the local copy.
    pub key: String,
    pub url: String,
    /// The reader page, which carries the saved position (empty for other OPDS servers).
    pub reader: String,
    pub size: u64,
    /// When the copy changed there (Unix ms; 0 when the catalog does not say).
    pub modified: i64,
}

/// The EPUB acquisitions in one page of an OPDS 1.2 (Atom) catalog. Relative
/// links resolve against `base`.
pub fn parse_feed(xml: &str, base: &str) -> Result<Vec<CatalogBook>, String> {
    let mut reader = Reader::from_str(xml);
    let (mut books, mut entry, mut in_id, mut root) = (Vec::new(), None::<FeedEntry>, false, None);
    loop {
        match reader.read_event() {
            Ok(Event::Start(element)) => {
                let name = element.local_name().into_inner().to_string();
                root.get_or_insert_with(|| name.clone());
                match name.as_str() {
                    "entry" => entry = Some(FeedEntry::default()),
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
            Ok(Event::Text(text)) if in_id => {
                if let Some(entry) = &mut entry {
                    entry.id.push_str(text.xml10_content().trim());
                }
            }
            Ok(Event::End(element)) => match element.local_name().into_inner() {
                "id" => in_id = false,
                "entry" => {
                    if let Some(FeedEntry { id, download: Some((url, size)) }) = entry.take() {
                        let (key, reader) = match url.rfind("/download/") {
                            Some(at) => (
                                percent_decode(&url[at + "/download/".len()..]).into_owned(),
                                format!("{}/read/{}", &url[..at], &url[at + "/download/".len()..]),
                            ),
                            None => (url.clone(), String::new()),
                        };
                        let id = id
                            .strip_prefix("urn:bookshelf:book:")
                            .map(str::to_string)
                            .unwrap_or_else(|| key.split('/').next().unwrap_or_default().to_string());
                        books.push(CatalogBook { id, key, url, reader, size, modified: 0 });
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
        _ => Err("that address does not serve an OPDS catalog".into()),
    }
}

#[derive(Default)]
struct FeedEntry {
    id: String,
    download: Option<(String, u64)>,
}

/// Records an `http://opds-spec.org/acquisition…` link to an EPUB.
fn acquisition(element: &BytesStart<'_>, base: &str, entry: &mut FeedEntry) {
    let (mut rel, mut kind, mut href, mut length) = (String::new(), String::new(), String::new(), 0);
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
            _ => {}
        }
    }
    if entry.download.is_none()
        && rel.starts_with("http://opds-spec.org/acquisition")
        && kind.starts_with("application/epub+zip")
        && !href.is_empty()
    {
        entry.download = Some((resolve(base, &href), length));
    }
}

/// `href` on the bookshelf's address (`base` is `scheme://host[:port][/path]`).
/// Absolute links keep only their path: the bookshelf writes them with its
/// configured site address, which this device may not reach under that name,
/// and Folio talks to no other server than the one the user entered.
pub(crate) fn resolve(base: &str, href: &str) -> String {
    let origin_end = |url: &str| {
        let start = url.find("://").map_or(0, |at| at + 3);
        url[start..].find('/').map_or(url.len(), |at| start + at)
    };
    let origin = &base[..origin_end(base)];
    if href.starts_with("http://") || href.starts_with("https://") {
        return format!("{origin}{}", &href[origin_end(href)..]);
    }
    if href.starts_with('/') { format!("{origin}{href}") } else { format!("{base}/{href}") }
}

/// The catalog as a sync listing: books by key, changed when their size changes.
/// (A bookshelf dates every entry by the catalog's last publication, so its
/// `modified` is 0 and only the size says anything about one book.)
pub fn listing(books: &[CatalogBook]) -> Listing {
    let books = books
        .iter()
        .map(|book| RemoteBook {
            path: book.key.clone(),
            document: book.url.clone(),
            size: book.size,
            modified: book.modified,
        })
        .collect();
    Listing { books, ..Listing::default() }
}

/// A position the bookshelf holds for a book.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Saved {
    pub cfi: Option<String>,
    /// The chapter, relative to the package document.
    pub href: Option<String>,
    /// When the bookshelf stored it (Unix ms, by its clock).
    pub updated: u64,
}

/// The position a reader page (`/read/<key>`) carries: `Ok(None)` when the
/// default profile has none, an error when the page says nothing either way.
pub fn saved_position(page: &str) -> Result<Option<Saved>, String> {
    #[derive(Deserialize)]
    struct Stored {
        cfi: Option<String>,
        href: Option<String>,
        #[serde(rename = "updatedAt")]
        updated_at: Option<String>,
    }
    // The reader's props travel as JSON inside `self.__next_f.push([1, "…"])` chunks.
    const PUSH: &str = "self.__next_f.push(";
    const SAVED: &str = "\"saved\":";
    for (at, _) in page.match_indices(PUSH) {
        let Some(Ok(value)) =
            serde_json::Deserializer::from_str(&page[at + PUSH.len()..]).into_iter::<serde_json::Value>().next()
        else {
            continue;
        };
        let Some(chunk) = value.get(1).and_then(serde_json::Value::as_str) else { continue };
        let Some(found) = chunk.find(SAVED) else { continue };
        let after = &chunk[found + SAVED.len()..];
        return match serde_json::Deserializer::from_str(after).into_iter::<Option<Stored>>().next() {
            Some(Ok(None)) => Ok(None),
            Some(Ok(Some(stored))) => Ok(Some(Saved {
                cfi: stored.cfi.filter(|cfi| !cfi.is_empty()),
                href: stored.href.filter(|href| !href.is_empty()),
                updated: stored.updated_at.as_deref().and_then(parse_time).unwrap_or(0),
            })),
            _ => Err("the reader page's saved position is unreadable".into()),
        };
    }
    Err("the reader page carries no reading position".into())
}

/// Unix ms of a UTC ISO 8601 time as JavaScript writes it: `2026-10-31T03:27:50.790Z`.
pub fn parse_time(iso: &str) -> Option<u64> {
    let (date, time) = iso.trim().split_once('T')?;
    let time = time.strip_suffix('Z').or_else(|| time.strip_suffix("+00:00"))?;
    let mut date = date.splitn(3, '-').map(str::parse::<i64>);
    let (year, month, day) = (date.next()?.ok()?, date.next()?.ok()?, date.next()?.ok()?);
    let (clock, fraction) = time.split_once('.').unwrap_or((time, "0"));
    let mut clock = clock.splitn(3, ':').map(str::parse::<i64>);
    let (hour, minute, second) = (clock.next()?.ok()?, clock.next()?.ok()?, clock.next()?.ok()?);
    if !(1..=12).contains(&month) || !(1..=31).contains(&day) || hour > 23 || minute > 59 || second > 60 {
        return None;
    }
    let millis: i64 = format!("{:0<3}", fraction.get(..fraction.len().min(3))?).parse().ok()?;
    // Days from 1970-01-01 (Howard Hinnant's civil-from-days, inverted).
    let year = if month <= 2 { year - 1 } else { year };
    let era = year.div_euclid(400);
    let year_of_era = year - era * 400;
    let day_of_year = (153 * (month + if month > 2 { -3 } else { 9 }) + 2) / 5 + day - 1;
    let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;
    let days = era * 146_097 + day_of_era - 719_468;
    let millis = ((days * 24 + hour) * 60 + minute) * 60_000 + second * 1000 + millis;
    u64::try_from(millis).ok()
}

/// What to do with one book's position.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Decision {
    Keep,
    /// The bookshelf's position is newer: move the book there.
    Apply(Saved),
    /// Folio's position is newer: send it.
    Push,
}

/// Newest wins. `local` is the library entry's `position_updated` when it has a
/// position; `pushed`, what Folio last exchanged with the bookshelf, tells its own
/// position (stamped by the bookshelf's clock when it arrived) from one read in
/// the browser. A local position dated exactly like the bookshelf's was taken
/// from it, even when the record of that is gone (another address for the same
/// bookshelf). The book open in the reader is not moved under it.
pub fn decide(local: Option<u64>, remote: Option<&Saved>, pushed: Option<&Pushed>, reading: bool) -> Decision {
    let ours = match (remote, pushed) {
        (Some(remote), Some(pushed)) => remote.cfi.as_deref() == Some(pushed.cfi.as_str()),
        _ => false,
    };
    if let Some(remote) = remote
        && !ours
        && remote.updated > local.unwrap_or(0)
    {
        return if reading { Decision::Keep } else { Decision::Apply(remote.clone()) };
    }
    match local {
        Some(updated)
            if pushed.is_none_or(|pushed| updated > pushed.updated)
                && remote.is_none_or(|remote| remote.updated != updated) =>
        {
            Decision::Push
        }
        _ => Decision::Keep,
    }
}

/// What the shell fetches to list a catalog source.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ListRequest {
    pub feed: String,
    /// A positions service to read every linked book's position from, if any.
    #[serde(default)]
    pub positions: String,
    /// The shelf page, read first so that books without a position need no
    /// reader page of their own.
    pub shelf: String,
    /// Reader pages to read positions from: key → URL.
    pub pages: BTreeMap<String, String>,
}

/// What the shell found.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct Listed {
    /// Why the catalog could not be read; nothing else is set then.
    pub error: Option<String>,
    /// Each catalog page's Atom XML.
    pub feeds: Vec<String>,
    /// Reader pages (the part carrying the reader's props): key → text.
    pub pages: BTreeMap<String, String>,
    pub page_errors: BTreeMap<String, String>,
    /// Books the shelf page shows without a position; their reader pages were not fetched.
    pub unsaved: BTreeSet<String>,
    /// Every position the positions service holds, as it sent them.
    pub positions: Option<String>,
}

/// What the shell carries out.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct ApplyPlan {
    pub downloads: Vec<Fetch>,
    pub pushes: Vec<Push>,
    /// Reader pages of newly fetched books, for positions read elsewhere: key → URL.
    pub pages: BTreeMap<String, String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Fetch {
    pub document: String,
    pub local: String,
}

/// A position to send: `url` takes `body` as JSON, and answers `{"saved":true}`
/// when it stored it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Push {
    /// The book in the source's own key.
    pub key: String,
    pub url: String,
    pub body: String,
    /// The CFI it sends, so a pass can record what the server stored.
    pub cfi: String,
    /// The entry's `position_updated` this stands for, carried through the shell
    /// so a background pass can record what was stored.
    pub updated: u64,
}

impl Push {
    /// A bookshelf's `/api/progress`.
    pub fn bookshelf(base: &str, key: &str, book_id: &str, cfi: &str, href: &str, updated: u64) -> Self {
        let body = serde_json::json!({ "bookId": book_id, "cfi": cfi, "href": href });
        Self { key: key.to_string(), url: format!("{base}{PROGRESS_PATH}"), body: body.to_string(), cfi: cfi.to_string(), updated }
    }

    /// A calibre positions service: the book's id and its CFI, with the fraction.
    pub fn calibre(positions: &str, key: &str, book_id: &str, cfi: &str, frac: f32, updated: u64) -> Self {
        let body = serde_json::json!({ "book": book_id, "cfi": cfi, "frac": frac });
        Self { key: key.to_string(), url: format!("{positions}/positions"), body: body.to_string(), cfi: cfi.to_string(), updated }
    }
}

/// The shell's report on an [`ApplyPlan`].
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(default)]
pub struct ApplyReport {
    pub error: Option<String>,
    pub downloads: Vec<Fetched>,
    pub pushes: Vec<PushResult>,
    pub pages: BTreeMap<String, String>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct PushResult {
    pub key: String,
    pub ok: bool,
    pub error: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn addresses_stay_on_private_networks_unless_encrypted() {
        let ok = |input: &str| address(input).map(|address| (address.base, address.label));
        assert_eq!(
            ok("100.110.43.11:39300"),
            Ok(("http://100.110.43.11:39300".to_string(), "100.110.43.11:39300".to_string()))
        );
        // Pasted catalog URLs and trailing slashes are fine.
        assert_eq!(ok(" http://100.110.43.11:39300/opds/ ").map(|(base, _)| base), Ok("http://100.110.43.11:39300".into()));
        assert_eq!(ok("HTTP://Britton-Desktop:39300").map(|(base, _)| base), Ok("http://britton-desktop:39300".into()));
        assert_eq!(ok("https://books.example.org/shelf").map(|(base, _)| base), Ok("https://books.example.org/shelf".into()));
        // IPv6 literals keep their brackets.
        assert_eq!(
            ok("http://[fd7a:115c:a1e0::1]:39300"),
            Ok(("http://[fd7a:115c:a1e0::1]:39300".to_string(), "[fd7a:115c:a1e0::1]:39300".to_string()))
        );
        assert_eq!(ok("[::1]").map(|(base, _)| base), Ok("http://[::1]".into()));
        for private in [
            "http://10.0.2.2:39301",
            "http://192.168.1.20",
            "http://172.20.0.5:80",
            "http://127.0.0.1:3000",
            "http://britton-desktop.bison-tailor.ts.net:39300",
            "http://shelf.local",
            "http://[fd7a:115c:a1e0::1]:39300",
            "http://[::1]:3000",
        ] {
            assert!(address(private).is_ok(), "{private}");
        }
        for refused in [
            "",
            "http://books.example.org",
            "http://8.8.8.8:39300",
            "http://100.128.0.1",
            "http://[2001:db8::1]:80",
            "ftp://100.110.43.11",
            "http://user@100.110.43.11:39300",
            "http://100.110.43.11:0",
            "http://100.110.43.11:99999",
            "http://:39300",
            "http://bad host",
            "http://fd7a:115c:a1e0::1",
            "http://[fd7a::1]39300",
            "http://[shelf]:39300",
        ] {
            assert!(address(refused).is_err(), "{refused}");
        }
    }

    /// The shape the bookshelf serves at `/opds/books`, plus a PDF, a relative
    /// link and a link written with another address for the same server.
    const FEED: &str = r#"<?xml version="1.0" encoding="utf-8"?>
<feed xmlns="http://www.w3.org/2005/Atom" xmlns:opds="http://opds-spec.org/2010/catalog">
  <id>http://shelf.example:39300/opds/books</id>
  <link rel="self" href="http://shelf.example:39300/opds/books" type="application/atom+xml;profile=opds-catalog;kind=acquisition"/>
  <entry>
    <title>Pride and Prejudice</title>
    <id>urn:bookshelf:book:pride-and-prejudice</id>
    <updated>2026-09-13T05:33:47.506Z</updated>
    <link rel="http://opds-spec.org/acquisition/open-access" href="http://shelf.example:39300/download/pride-and-prejudice/pride-and-prejudice.epub" type="application/epub+zip" length="558381"/>
    <link rel="http://opds-spec.org/image" href="http://shelf.example:39300/cover/pride-and-prejudice/cover.webp" type="image/webp"/>
    <link rel="alternate" href="http://shelf.example:39300/read/pride-and-prejudice/pride-and-prejudice.epub" type="text/html"/>
  </entry>
  <entry>
    <title>A manual</title>
    <id>urn:bookshelf:book:a-manual</id>
    <link rel="http://opds-spec.org/acquisition/open-access" href="/download/a-manual/a-manual.pdf" type="application/pdf" length="1200"/>
  </entry>
  <entry>
    <title>Two Words</title>
    <id>urn:bookshelf:book:two-words</id>
    <link rel="http://opds-spec.org/acquisition" href="/download/two-words/two%20words.epub" type="application/epub+zip" length="99"/>
  </entry>
  <entry>
    <title>Three</title>
    <id>urn:bookshelf:book:three</id>
    <link rel="http://opds-spec.org/acquisition" href="http://bookshelf.example.com/download/three/three.epub" type="application/epub+zip" length="10"/>
  </entry>
</feed>"#;

    #[test]
    fn the_catalog_lists_its_epubs_with_keys_ids_sizes_and_reader_pages() {
        let books = parse_feed(FEED, "http://shelf.example:39300").expect("a catalog");
        assert_eq!(
            books,
            [
                CatalogBook {
                    id: "pride-and-prejudice".into(),
                    key: "pride-and-prejudice/pride-and-prejudice.epub".into(),
                    url: "http://shelf.example:39300/download/pride-and-prejudice/pride-and-prejudice.epub".into(),
                    reader: "http://shelf.example:39300/read/pride-and-prejudice/pride-and-prejudice.epub".into(),
                    size: 558_381,
                    modified: 0,
                },
                // Relative links resolve against the address; keys are decoded.
                CatalogBook {
                    id: "two-words".into(),
                    key: "two-words/two words.epub".into(),
                    url: "http://shelf.example:39300/download/two-words/two%20words.epub".into(),
                    reader: "http://shelf.example:39300/read/two-words/two%20words.epub".into(),
                    size: 99,
                    modified: 0,
                },
                // Fetched from the address entered, whatever site address the bookshelf writes.
                CatalogBook {
                    id: "three".into(),
                    key: "three/three.epub".into(),
                    url: "http://shelf.example:39300/download/three/three.epub".into(),
                    reader: "http://shelf.example:39300/read/three/three.epub".into(),
                    size: 10,
                    modified: 0,
                },
            ]
        );
        let listed = listing(&books);
        assert_eq!(listed.books[1].path, "two-words/two words.epub");
        assert_eq!(crate::sync::local_name(&listed.books[1].path), "two words.epub");
        assert!(listed.books.iter().all(|book| book.modified == 0));
        assert!(parse_feed("<html><body>Not a catalog</body></html>", "http://x").is_err());
        assert!(parse_feed("<feed><entry><id>broken", "http://x").map(|books| books.is_empty()).unwrap_or(true));
    }

    /// The end of a real reader page, before and after a position was saved.
    const NO_POSITION: &str = r#"<script>self.__next_f.push([1,"10:[\"$\",\"$L1a\",null,{\"opfUrl\":\"/book/pride-and-prejudice/pride-and-prejudice.epub/epub/content.opf\",\"bookKey\":\"pride-and-prejudice/pride-and-prejudice.epub\",\"bookId\":\"pride-and-prejudice\",\"profileId\":\"default\",\"saved\":null,\"canSync\":true}]\n"])</script></body></html>"#;
    const POSITION: &str = r#"<script>self.__next_f.push([1,"10:[\"$\",\"$L1a\",null,{\"bookId\":\"frankenstein\",\"profileId\":\"default\",\"saved\":{\"cfi\":\"epubcfi(/6/10!/4/2/6/1:12)\",\"href\":\"text/chapter-1.xhtml\",\"updatedAt\":\"2026-10-31T03:27:50.790Z\"},\"canSync\":true}]\n"])</script>"#;

    #[test]
    fn reader_pages_carry_the_saved_position() {
        assert_eq!(saved_position(NO_POSITION), Ok(None));
        assert_eq!(
            saved_position(POSITION),
            Ok(Some(Saved {
                cfi: Some("epubcfi(/6/10!/4/2/6/1:12)".into()),
                href: Some("text/chapter-1.xhtml".into()),
                updated: 1_793_417_270_790,
            }))
        );
        assert!(saved_position("<html><body>404</body></html>").is_err());
        assert!(saved_position(&POSITION.replace("updatedAt", "updatedAt\\\":{")).is_err());
    }

    #[test]
    fn times_parse_as_javascript_writes_them() {
        assert_eq!(parse_time("1970-01-01T00:00:00.000Z"), Some(0));
        assert_eq!(parse_time("2026-10-31T03:27:50.790Z"), Some(1_793_417_270_790));
        assert_eq!(parse_time("2000-02-29T12:00:00Z"), Some(951_825_600_000));
        assert_eq!(parse_time("2026-10-31T03:27:50.7+00:00"), Some(1_793_417_270_700));
        for bad in ["", "2026-10-31", "2026-13-01T00:00:00Z", "2026-10-31T03:27:50.790", "x-y-zT0:0:0Z"] {
            assert_eq!(parse_time(bad), None, "{bad}");
        }
    }

    #[test]
    fn the_newest_position_wins_and_folio_recognises_its_own() {
        let saved = |cfi: &str, updated| Saved { cfi: Some(cfi.into()), href: None, updated };
        let pushed = |cfi: &str, updated| Pushed { cfi: cfi.into(), updated };
        // Read further in the browser: move there; not while the book is open here.
        let web = saved("epubcfi(/6/12!/4/2/30/1:680)", 2_000);
        assert_eq!(decide(Some(1_000), Some(&web), None, false), Decision::Apply(web.clone()));
        assert_eq!(decide(Some(1_000), Some(&web), None, true), Decision::Keep);
        assert_eq!(decide(None, Some(&web), None, false), Decision::Apply(web.clone()));
        // Read further here: send it; nothing on the bookshelf yet: send it.
        assert_eq!(decide(Some(3_000), Some(&web), None, false), Decision::Push);
        assert_eq!(decide(Some(3_000), None, None, true), Decision::Push);
        // The bookshelf stamps what Folio sent with its own, later clock: still Folio's.
        let sent = pushed("epubcfi(/6/12!/4/2/30/1:680)", 3_000);
        let stamped = saved("epubcfi(/6/12!/4/2/30/1:680)", 9_000);
        assert_eq!(decide(Some(3_000), Some(&stamped), Some(&sent), false), Decision::Keep);
        // Read on here since: send again. Read in the browser since: take it.
        assert_eq!(decide(Some(4_000), Some(&stamped), Some(&sent), false), Decision::Push);
        let browser = saved("epubcfi(/6/14!/4/2/2/1:0)", 9_500);
        assert_eq!(decide(Some(4_000), Some(&browser), Some(&sent), false), Decision::Apply(browser.clone()));
        // Taken from the bookshelf, the record of it lost (another address): not sent back.
        assert_eq!(decide(Some(2_000), Some(&web), None, false), Decision::Keep);
        // Nothing anywhere, or nothing new: keep.
        assert_eq!(decide(None, None, None, false), Decision::Keep);
        assert_eq!(decide(Some(3_000), None, Some(&sent), false), Decision::Keep);
    }
}
