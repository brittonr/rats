//! EPUB container access through [rbook](https://github.com/DevinSterling/rbook):
//! metadata, reading order, table of contents, resources and the cover image.

use std::path::Path;
use std::cmp::Ordering;
use std::collections::HashMap;

use anyhow::{Context as _, Result, bail};
use quick_xml::Reader;
use quick_xml::events::Event;
use rbook::Epub;

use crate::doc::{Block, Chapter, ImageBlock};
use crate::xhtml::{self, DocumentMap, percent_decode};

/// One spine entry: a chapter-sized unit of reading order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SpineItem {
    /// Absolute, percent-decoded archive path.
    pub path: String,
    pub media_type: String,
    /// Position among all of the package's spine itemrefs (CFIs count every one).
    pub itemref: usize,
    /// Manifest href relative to the package document, percent-encoded, as
    /// epub.js reports a chapter.
    pub href: String,
}

/// A table-of-contents entry that resolves to a spine item.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TocItem {
    pub label: String,
    /// 0 for top-level entries.
    pub depth: usize,
    pub spine: usize,
    pub fragment: Option<String>,
}

pub struct Book {
    epub: Epub,
    pub title: String,
    pub authors: Vec<String>,
    /// BCP 47 tag from `dc:language`, for hyphenation.
    pub language: Option<String>,
    /// The ISBN among its identifiers, digits only, when it declares one.
    pub isbn: Option<String>,
    pub spine: Vec<SpineItem>,
    pub toc: Vec<TocItem>,
    /// CFI step of the package's `<spine>` element (`6` in nearly every book).
    pub spine_step: u32,
}

/// The ISBN in an identifier: `urn:isbn:…`, `ISBN:…` or a bare one, digits only.
fn isbn_of(identifier: &str) -> Option<String> {
    let lower = identifier.to_ascii_lowercase();
    let digits: String = lower
        .trim_start_matches("urn:isbn:")
        .trim_start_matches("isbn:")
        .trim_start_matches("isbn")
        .chars()
        .filter(|ch| ch.is_ascii_digit() || *ch == 'x')
        .collect();
    let looks_right = match digits.len() {
        13 => digits.starts_with("978") || digits.starts_with("979"),
        10 => true,
        _ => false,
    };
    looks_right.then_some(digits)
}

impl Book {
    pub fn open(path: &Path) -> Result<Self> {
        let epub = Epub::options()
            .strict(false)
            .open(path)
            .with_context(|| format!("cannot open EPUB {}", path.display()))?;
        let metadata = epub.metadata();
        let title = metadata
            .title()
            .map(|title| collapse(title.value()))
            .filter(|title| !title.is_empty())
            .or_else(|| path.file_stem().map(|stem| stem.to_string_lossy().into_owned()))
            .unwrap_or_default();
        let authors = metadata
            .creators()
            .map(|creator| collapse(creator.value()))
            .filter(|name| !name.is_empty())
            .collect();
        let language = metadata.language().map(|language| language.value().trim().to_string());
        let isbn = metadata.identifiers().find_map(|identifier| isbn_of(identifier.value()));

        let directory = epub.package().directory().as_str().trim_end_matches('/').to_string();
        let spine: Vec<SpineItem> = epub
            .spine()
            .iter()
            .enumerate()
            .filter_map(|(itemref, entry)| {
                let manifest = entry.manifest_entry()?;
                let encoded = manifest.href().path().as_str();
                let href = encoded
                    .strip_prefix(directory.as_str())
                    .and_then(|relative| relative.strip_prefix('/'))
                    .unwrap_or_else(|| encoded.trim_start_matches('/'))
                    .to_string();
                Some(SpineItem {
                    path: manifest.href().path().decode().into_owned(),
                    media_type: manifest.media_type().to_ascii_lowercase(),
                    itemref,
                    href,
                })
            })
            .collect();
        if spine.is_empty() {
            bail!("EPUB has no readable spine: {}", path.display());
        }
        let spine_step = spine_step(&epub).unwrap_or(6);

        let toc = epub
            .toc()
            .contents()
            .map(|root| {
                root.flatten()
                    .filter_map(|entry| {
                        let href = entry.href()?;
                        let target = href.path().decode();
                        let spine = spine.iter().position(|item| item.path == target)?;
                        let label = collapse(entry.label());
                        (!label.is_empty()).then(|| TocItem {
                            label,
                            depth: entry.depth().saturating_sub(1),
                            spine,
                            fragment: href.fragment().map(|fragment| percent_decode(fragment).into_owned()),
                        })
                    })
                    .collect()
            })
            .unwrap_or_default();

        Ok(Self { epub, title, authors, language, isbn, spine, toc, spine_step })
    }

    /// Parses spine item `index` into blocks, with or without the book's own styles
    /// (see [`xhtml::parse_chapter`]).
    pub fn chapter(&self, index: usize, book_styles: bool) -> Result<Chapter> {
        let item = self.spine.get(index).context("chapter index out of range")?;
        if item.media_type.starts_with("image/") {
            return Ok(Chapter {
                blocks: vec![Block::Image(ImageBlock { path: item.path.clone(), alt: String::new() })],
                anchors: Default::default(),
            });
        }
        let xhtml = self
            .epub
            .read_resource_str(item.path.as_str())
            .with_context(|| format!("cannot read chapter {}", item.path))?;
        Ok(xhtml::parse_chapter(&xhtml, &item.path, book_styles, |css| {
            self.epub.read_resource_str(css).ok()
        }))
    }

    /// Spine item `index` with its text mapped back to the document, for CFIs.
    pub fn chapter_mapped(&self, index: usize) -> Result<(Chapter, DocumentMap)> {
        let item = self.spine.get(index).context("chapter index out of range")?;
        if item.media_type.starts_with("image/") {
            return Ok((self.chapter(index, true)?, DocumentMap::default()));
        }
        let xhtml = self
            .epub
            .read_resource_str(item.path.as_str())
            .with_context(|| format!("cannot read chapter {}", item.path))?;
        Ok(xhtml::parse_chapter_mapped(&xhtml, &item.path, true, |css| self.epub.read_resource_str(css).ok()))
    }

    pub fn resource(&self, path: &str) -> Result<Vec<u8>> {
        self.epub
            .read_resource_bytes(path)
            .with_context(|| format!("cannot read resource {path}"))
    }

    pub fn cover_image(&self) -> Option<Vec<u8>> {
        self.epub.manifest().cover_image().and_then(|cover| cover.read_bytes().ok())
    }

    /// Spine index of an absolute archive path, if it is part of the reading order.
    pub fn spine_index(&self, path: &str) -> Option<usize> {
        self.spine.iter().position(|item| item.path == path)
    }

    /// Index of the table-of-contents entry in effect at `block` of spine item
    /// `spine`: the last entry, in reading order, that starts at or before it.
    /// `anchors` are that chapter's element ids, so entries pointing into the
    /// middle of one large file (several chapters per spine item) resolve too.
    pub fn toc_entry_at(&self, spine: usize, block: usize, anchors: &HashMap<String, usize>) -> Option<usize> {
        let mut current = None;
        for (index, item) in self.toc.iter().enumerate() {
            let starts_before = match item.spine.cmp(&spine) {
                Ordering::Less => true,
                Ordering::Equal => xhtml::anchor_block(anchors, item.fragment.as_deref()).unwrap_or(0) <= block,
                Ordering::Greater => false,
            };
            if starts_before {
                current = Some(index);
            }
        }
        current
    }

    pub fn author_line(&self) -> String {
        self.authors.join(", ")
    }
}

/// CFI step of `<spine>` among the package element's children.
fn spine_step(epub: &Epub) -> Option<u32> {
    let location = epub.package().location().decode().into_owned();
    let package = epub.read_resource_str(location.as_str()).ok()?;
    let mut reader = Reader::from_str(&package);
    let (mut depth, mut children) = (0u32, 0u32);
    loop {
        match reader.read_event().ok()? {
            Event::Start(element) => {
                if depth == 1 {
                    children += 1;
                    if element.local_name().into_inner() == "spine" {
                        return Some(children * 2);
                    }
                }
                depth += 1;
            }
            Event::Empty(element) if depth == 1 => {
                children += 1;
                if element.local_name().into_inner() == "spine" {
                    return Some(children * 2);
                }
            }
            Event::End(_) => depth = depth.saturating_sub(1),
            Event::Eof => return None,
            _ => {}
        }
    }
}

fn collapse(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[cfg(test)]
pub(crate) mod tests {
    use std::io::Write as _;
    use std::path::PathBuf;

    use super::*;
    use crate::doc::TextBlock;

    /// Writes a small EPUB 3 with a nav TOC, a linked style sheet and a cover image.
    pub(crate) fn write_sample_epub(dir: &Path) -> PathBuf {
        let path = dir.join("sample.epub");
        let file = std::fs::File::create(&path).expect("create epub");
        let mut zip = zip::ZipWriter::new(file);
        let stored = zip::write::SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Stored);
        let files: [(&str, &[u8]); 7] = [
            ("mimetype", b"application/epub+zip"),
            (
                "META-INF/container.xml",
                br#"<?xml version="1.0"?><container version="1.0" xmlns="urn:oasis:names:tc:opendocument:xmlns:container"><rootfiles><rootfile full-path="OEBPS/content.opf" media-type="application/oebps-package+xml"/></rootfiles></container>"#,
            ),
            (
                "OEBPS/content.opf",
                br#"<?xml version="1.0"?><package xmlns="http://www.idpf.org/2007/opf" version="3.0" unique-identifier="id"><metadata xmlns:dc="http://purl.org/dc/elements/1.1/"><dc:identifier id="id">urn:test</dc:identifier><dc:title>  A   Test Book </dc:title><dc:creator>Ada Lovelace</dc:creator><dc:language>en</dc:language></metadata><manifest><item id="nav" href="nav.xhtml" media-type="application/xhtml+xml" properties="nav"/><item id="c1" href="text/chapter%201.xhtml" media-type="application/xhtml+xml"/><item id="c2" href="text/c2.xhtml" media-type="application/xhtml+xml"/><item id="css" href="css/style.css" media-type="text/css"/><item id="cover" href="images/cover.png" media-type="image/png" properties="cover-image"/></manifest><spine><itemref idref="c1"/><itemref idref="c2"/></spine></package>"#,
            ),
            (
                "OEBPS/nav.xhtml",
                br#"<?xml version="1.0"?><html xmlns="http://www.w3.org/1999/xhtml" xmlns:epub="http://www.idpf.org/2007/ops"><body><nav epub:type="toc"><ol><li><a href="text/chapter%201.xhtml">One</a><ol><li><a href="text/chapter%201.xhtml#later">One, later</a></li></ol></li><li><a href="text/c2.xhtml">Two</a></li></ol></nav></body></html>"#,
            ),
            (
                "OEBPS/text/chapter 1.xhtml",
                br#"<?xml version="1.0"?><html xmlns="http://www.w3.org/1999/xhtml"><head><link rel="stylesheet" type="text/css" href="../css/style.css"/></head><body><h1>One</h1><p class="note">First&nbsp;paragraph.</p><p id="later">Later.</p><img src="../images/cover.png" alt="cover"/></body></html>"#,
            ),
            (
                "OEBPS/text/c2.xhtml",
                br#"<html><body><p>Two.</p></body></html>"#,
            ),
            ("OEBPS/css/style.css", b".note { font-style: italic }"),
        ];
        for (name, bytes) in files {
            zip.start_file(name, stored).expect("start entry");
            zip.write_all(bytes).expect("write entry");
        }
        zip.start_file("OEBPS/images/cover.png", stored).expect("start cover");
        zip.write_all(&[0x89, b'P', b'N', b'G']).expect("write cover");
        zip.finish().expect("finish epub");
        path
    }

    pub(crate) fn temp_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("epub-gpui-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("temp dir");
        dir
    }

    #[test]
    fn opens_metadata_spine_toc_chapters_and_cover() {
        let dir = temp_dir("book");
        let book = Book::open(&write_sample_epub(&dir)).expect("open sample");
        assert_eq!(book.title, "A Test Book");
        assert_eq!(book.author_line(), "Ada Lovelace");
        let paths: Vec<&str> = book.spine.iter().map(|item| item.path.as_str()).collect();
        assert_eq!(paths, ["/OEBPS/text/chapter 1.xhtml", "/OEBPS/text/c2.xhtml"]);

        let toc: Vec<(&str, usize, usize, Option<&str>)> = book
            .toc
            .iter()
            .map(|item| (item.label.as_str(), item.depth, item.spine, item.fragment.as_deref()))
            .collect();
        assert_eq!(toc, [("One", 0, 0, None), ("One, later", 1, 0, Some("later")), ("Two", 0, 1, None)]);

        let chapter = book.chapter(0, true).expect("chapter one");
        assert_eq!(book.toc_entry_at(0, 0, &chapter.anchors), Some(0));
        assert_eq!(book.toc_entry_at(0, 2, &chapter.anchors), Some(1), "a section inside the file");
        assert_eq!(book.toc_entry_at(1, 0, &book.chapter(1, true).expect("two").anchors), Some(2));
        let Block::Text(TextBlock { text, spans, .. }) = &chapter.blocks[1] else {
            panic!("expected paragraph");
        };
        assert_eq!(text, "First\u{a0}paragraph.");
        assert!(spans.iter().all(|span| span.style.italic), "linked CSS applies");
        assert_eq!(chapter.anchors.get("later"), Some(&2));
        let Block::Image(image) = &chapter.blocks[3] else { panic!("expected image") };
        assert_eq!(book.resource(&image.path).expect("image bytes"), [0x89, b'P', b'N', b'G']);
        assert_eq!(book.cover_image().as_deref(), Some(&[0x89, b'P', b'N', b'G'][..]));
        assert_eq!(book.spine_index("/OEBPS/text/c2.xhtml"), Some(1));
        let _ = std::fs::remove_dir_all(dir);
    }
}
