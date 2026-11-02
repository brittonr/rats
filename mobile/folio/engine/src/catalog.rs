//! Telling OPDS servers apart: a bookshelf and a calibre content server both
//! answer `/opds` with a navigation feed, but only a bookshelf's root points at
//! a feed of books (`kind=acquisition`); calibre's root only navigates, and its
//! whole library is the search feed.

use quick_xml::events::Event;
use quick_xml::{Reader, XmlVersion};
use quick_xml::escape::resolve_xml_entity;

use crate::bookshelf::resolve;

/// Where both servers keep the OPDS root.
pub const ROOT_PATH: &str = "/opds";
/// Calibre's whole library, thirty books to a page (the shell follows `next`).
pub const CALIBRE_FEED_PATH: &str = "/opds/search/";
/// Bookshelf's books, when the root does not say (older servers).
pub const BOOKSHELF_FEED_PATH: &str = "/opds/books";

/// What a catalog server turned out to be, and the feed holding its books.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Served {
    Bookshelf(String),
    Calibre(String),
}

/// Reads an OPDS root: a bookshelf names its acquisition feed there; calibre
/// identifies itself and navigates to feeds of its own.
pub fn detect(root: &str, base: &str) -> Result<Served, String> {
    let mut reader = Reader::from_str(root);
    let (mut id, mut in_id, mut seen_entry, mut root_name) = (String::new(), false, false, None::<String>);
    let mut acquisition = None;
    loop {
        match reader.read_event() {
            Ok(Event::Start(element)) => {
                let name = element.local_name().into_inner().to_string();
                if root_name.is_none() {
                    root_name = Some(name.clone());
                }
                match name.as_str() {
                    "entry" => {
                        acquisition = None;
                        seen_entry = true;
                    }
                    "id" => in_id = !seen_entry,
                    "link" => {
                        if acquisition.is_none()
                            && let Some(href) = acquisition_link(&element)
                        {
                            acquisition = Some(href);
                        }
                    }
                    _ => {}
                }
            }
            Ok(Event::Empty(element)) => {
                if root_name.is_none() {
                    root_name = Some(element.local_name().into_inner().to_string());
                }
                if acquisition.is_none()
                    && let Some(href) = acquisition_link(&element)
                {
                    acquisition = Some(href);
                }
            }
            Ok(Event::Text(text)) if in_id => {
                id.push_str(text.xml10_content().trim());
            }
            Ok(Event::End(element)) => match element.local_name().into_inner() {
                "id" => in_id = false,
                "entry" => {
                    if let Some(href) = acquisition.take() {
                        return Ok(Served::Bookshelf(resolve(base, &href)));
                    }
                }
                _ => {}
            },
            Ok(Event::Eof) => break,
            Ok(_) => {}
            Err(error) => return Err(format!("the catalog is unreadable ({error})")),
        }
    }
    if root_name.as_deref() != Some("feed") {
        return Err("that address does not serve a book catalog".into());
    }
    if id == "urn:calibre:main" || id.starts_with("calibre-") {
        return Ok(Served::Calibre(format!("{base}{CALIBRE_FEED_PATH}")));
    }
    Ok(Served::Bookshelf(format!("{base}{BOOKSHELF_FEED_PATH}")))
}

/// The `href` of a link whose type says `kind=acquisition`.
fn acquisition_link(element: &quick_xml::events::BytesStart<'_>) -> Option<String> {
    let (mut rel, mut kind, mut href) = (String::new(), String::new(), String::new());
    for attribute in element.attributes().with_checks(false).flatten() {
        let value = attribute
            .normalized_value_with(XmlVersion::Implicit1_0, 8, resolve_xml_entity)
            .map(|value| value.into_owned())
            .unwrap_or_else(|_| attribute.value.to_string());
        match attribute.key.local_name().as_ref() {
            "rel" => rel = value,
            "type" => kind = value,
            "href" => href = value,
            _ => {}
        }
    }
    (kind.contains("kind=acquisition") && !href.is_empty() && !rel.contains("subsection")).then_some(href)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A real bookshelf root (`/opds`): its entries name their own feeds.
    const BOOKSHELF: &str = r#"<?xml version="1.0" encoding="utf-8"?>
<feed xmlns="http://www.w3.org/2005/Atom">
<id>http://100.110.43.11:39300/opds</id>
<title>Bookshelf</title>
<author><name>Bookshelf</name></author>
<link rel="self" href="http://100.110.43.11:39300/opds" type="application/atom+xml;profile=opds-catalog;kind=navigation"/>
<entry><id>urn:bookshelf:books</id><title>All books</title><updated>2026-09-13T05:33:47.506Z</updated><link rel="subsection" href="http://100.110.43.11:39300/opds/books" type="application/atom+xml;profile=opds-catalog;kind=acquisition" thr:count="1"/></entry>
<entry><id>urn:bookshelf:authors</id><title>By author</title><updated>2026-09-13T05:33:47.506Z</updated><link rel="subsection" href="http://100.110.43.11:39300/opds/authors" type="application/atom+xml;profile=opds-catalog;kind=navigation" thr:count="1"/></entry>
</feed>"#;

    /// A real calibre root (`/opds`), abridged: navigation only.
    const CALIBRE: &str = r#"<?xml version='1.0' encoding='utf-8'?>
<feed xmlns="http://www.w3.org/2005/Atom" xmlns:dc="http://purl.org/dc/terms/" xmlns:opds="http://opds-spec.org/2010/catalog">
  <title>calibre Library</title>
  <author><name>calibre</name></author>
  <id>urn:calibre:main</id>
  <link rel="search" title="Search" href="/opds/search/{searchTerms}?library_id=Calibre_Library" type="application/atom+xml"/>
  <entry><title>By Newest</title><id>calibre-navcatalog:1599abe0ad72203aab3103107a0d78c16c41d412</id>
    <link href="/opds/navcatalog/4f6e6577657374?library_id=Calibre_Library" type="application/atom+xml;type=feed;profile=opds-catalog;kind=navigation"/></entry>
</feed>"#;

    #[test]
    fn a_catalog_server_is_read_from_its_root() {
        // The bookshelf names its acquisition feed, served from the address entered.
        assert_eq!(
            detect(BOOKSHELF, "http://100.110.43.11:39300"),
            Ok(Served::Bookshelf("http://100.110.43.11:39300/opds/books".into()))
        );
        // Calibre's whole library is its (empty) search feed.
        assert_eq!(
            detect(CALIBRE, "http://100.110.43.11:6767"),
            Ok(Served::Calibre("http://100.110.43.11:6767/opds/search/".into()))
        );
        // Anything else, such as an HTML error page, is refused.
        assert!(detect("<html><body>Not a catalog</body></html>", "http://x").is_err());
        assert_eq!(
            detect("<feed><id>urn:whatever</id></feed>", "http://x"),
            Ok(Served::Bookshelf("http://x/opds/books".into()))
        );
    }
}
