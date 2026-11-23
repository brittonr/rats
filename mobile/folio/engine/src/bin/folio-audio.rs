//! `folio-audio`: inspect an EPUB for narration and verify a narration manifest.
//!
//! `export` writes the narration contract as one JSON document on stdout: chapter
//! labels, block hashes and sentence ranges. The Python narration exporter turns
//! that document into audio and a [`Manifest`]; `verify` then checks a manifest
//! against the book without decoding any audio.
//!
//! Usage:
//!
//! ```text
//! folio-audio export <EPUB> [<SPINE>]
//! folio-audio verify <EPUB> <MANIFEST>
//! ```
#![cfg_attr(test, allow(clippy::expect_used, clippy::unwrap_used, clippy::panic))]

use std::io::Write as _;
use std::path::{Path, PathBuf};

use anyhow::{Context as _, Result, ensure};
use folio_engine::audio::{self, Manifest};
use folio_engine::book::Book;
use serde::Serialize;

const USAGE: &str = "usage: folio-audio export <EPUB> [<SPINE>]\n       folio-audio verify <EPUB> <MANIFEST>";

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let Some(command) = parse_args(&args) else {
        eprintln!("{USAGE}");
        std::process::exit(2);
    };
    let result = match command {
        Command::Export { epub, spine } => export(&epub, spine).and_then(|document| write_json(&document)),
        Command::Verify { epub, manifest } => {
            verify(&epub, &manifest).and_then(|report| write_json(&report))
        }
    };
    if let Err(error) = result {
        eprintln!("folio-audio: {error:#}");
        std::process::exit(1);
    }
}

/// The narration contract the Python exporter consumes, from one EPUB.
#[derive(Debug, Serialize)]
struct Export {
    book_sha256: String,
    title: String,
    /// BCP 47 tag, empty when the package declares none.
    language: String,
    parser: &'static str,
    chapter_count: usize,
    chapters: Vec<ExportChapter>,
}

#[derive(Debug, Serialize)]
struct ExportChapter {
    spine: usize,
    label: String,
    block_hashes: Vec<String>,
    sentences: Vec<ExportSentence>,
}

#[derive(Debug, Serialize)]
struct ExportSentence {
    block: usize,
    start: usize,
    end: usize,
    text: String,
    after_ms: u32,
}

#[derive(Debug, Serialize)]
struct VerifyReport {
    ok: bool,
    book_sha256: String,
    voice: String,
    chapters: usize,
}

enum Command {
    Export { epub: PathBuf, spine: Option<usize> },
    Verify { epub: PathBuf, manifest: PathBuf },
}

fn parse_args(args: &[String]) -> Option<Command> {
    let mut args = args.iter();
    match args.next()?.as_str() {
        "export" => {
            let epub = PathBuf::from(args.next()?);
            let spine = match args.next() {
                Some(spine) => Some(spine.parse::<usize>().ok()?),
                None => None,
            };
            if args.next().is_some() {
                return None;
            }
            Some(Command::Export { epub, spine })
        }
        "verify" => {
            let epub = PathBuf::from(args.next()?);
            let manifest = PathBuf::from(args.next()?);
            if args.next().is_some() {
                return None;
            }
            Some(Command::Verify { epub, manifest })
        }
        _ => None,
    }
}

fn export(epub: &Path, spine: Option<usize>) -> Result<Export> {
    let book_sha256 = audio::sha256(epub)?;
    let book = Book::open(epub)?;
    let indexes: Vec<usize> = match spine {
        Some(index) => {
            ensure!(
                index < book.spine.len(),
                "spine {index} is out of range (the book has {} chapters)",
                book.spine.len()
            );
            vec![index]
        }
        None => (0..book.spine.len()).collect(),
    };
    let mut chapters = Vec::with_capacity(indexes.len());
    for index in indexes {
        let chapter = book
            .chapter(index, true)
            .with_context(|| format!("cannot read spine {index}"))?;
        let block_hashes = audio::block_hashes(&chapter);
        let sentences = audio::sentences(&chapter)
            .into_iter()
            .map(|sentence| ExportSentence {
                block: sentence.block,
                start: sentence.start,
                end: sentence.end,
                text: sentence.text.to_string(),
                after_ms: sentence.after_ms,
            })
            .collect();
        chapters.push(ExportChapter {
            spine: index,
            label: chapter_label(&book, index),
            block_hashes,
            sentences,
        });
    }
    Ok(Export {
        book_sha256,
        title: book.title.clone(),
        language: book.language.clone().unwrap_or_default(),
        parser: audio::PARSER,
        chapter_count: chapters.len(),
        chapters,
    })
}

/// The first table-of-contents entry at or before the chapter's start, or the
/// chapter file's own name when the book has no entry for it.
fn chapter_label(book: &Book, spine: usize) -> String {
    let listed = book
        .toc
        .iter()
        .find(|entry| entry.spine == spine && entry.fragment.is_none())
        .or_else(|| book.toc.iter().find(|entry| entry.spine == spine));
    if let Some(entry) = listed {
        return entry.label.clone();
    }
    let Some(item) = book.spine.get(spine) else {
        return format!("Chapter {}", spine + 1);
    };
    let name = item.path.rsplit('/').next().unwrap_or(item.path.as_str());
    let stem = name.rsplit_once('.').map_or(name, |(stem, _)| stem);
    if stem.is_empty() {
        format!("Chapter {}", spine + 1)
    } else {
        stem.to_string()
    }
}

fn verify(epub: &Path, manifest_path: &Path) -> Result<VerifyReport> {
    let book_sha256 = audio::sha256(epub)?;
    let text = std::fs::read_to_string(manifest_path)
        .with_context(|| format!("cannot read manifest {}", manifest_path.display()))?;
    let manifest: Manifest = serde_json::from_str(&text)
        .with_context(|| format!("cannot parse manifest {}", manifest_path.display()))?;
    manifest.validate(&book_sha256, &manifest.voice.id)?;
    let book = Book::open(epub)?;
    for chapter in &manifest.chapters {
        let parsed = book.chapter(chapter.spine, true).with_context(|| {
            format!("manifest chapter {} is not in {}", chapter.spine, epub.display())
        })?;
        chapter.validate_text(&parsed).with_context(|| {
            format!("manifest chapter {} does not match {}", chapter.spine, epub.display())
        })?;
    }
    let chapters = manifest.chapters.len();
    let voice = manifest.voice.id;
    Ok(VerifyReport { ok: true, book_sha256, voice, chapters })
}

fn write_json<T: Serialize>(value: &T) -> Result<()> {
    let stdout = std::io::stdout();
    let mut out = stdout.lock();
    serde_json::to_writer(&mut out, value).context("cannot write JSON")?;
    out.write_all(b"\n").context("cannot write JSON")?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::fs::File;
    use std::io::Write as _;
    use std::path::PathBuf;

    use super::*;

    const CONTAINER: &[u8] = br#"<?xml version="1.0"?><container version="1.0" xmlns="urn:oasis:names:tc:opendocument:xmlns:container"><rootfiles><rootfile full-path="OEBPS/content.opf" media-type="application/oebps-package+xml"/></rootfiles></container>"#;
    const PACKAGE: &[u8] = br#"<?xml version="1.0"?><package xmlns="http://www.idpf.org/2007/opf" version="3.0" unique-identifier="id"><metadata xmlns:dc="http://purl.org/dc/elements/1.1/"><dc:identifier id="id">urn:test</dc:identifier><dc:title>Audio Test</dc:title><dc:language>en-GB</dc:language></metadata><manifest><item id="nav" href="nav.xhtml" media-type="application/xhtml+xml" properties="nav"/><item id="c1" href="c1.xhtml" media-type="application/xhtml+xml"/></manifest><spine><itemref idref="c1"/></spine></package>"#;
    const NAV: &[u8] = br#"<?xml version="1.0"?><html xmlns="http://www.w3.org/1999/xhtml" xmlns:epub="http://www.idpf.org/2007/ops"><body><nav epub:type="toc"><ol><li><a href="c1.xhtml">Audio Chapter</a></li></ol></nav></body></html>"#;
    const CHAPTER: &[u8] = br#"<?xml version="1.0"?><html xmlns="http://www.w3.org/1999/xhtml"><body><p>First sentence. Second one!</p></body></html>"#;

    fn temp_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("folio-audio-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("temp dir");
        dir
    }

    fn write_epub(dir: &Path) -> PathBuf {
        let path = dir.join("book.epub");
        let file = File::create(&path).expect("create epub");
        let mut zip = zip::ZipWriter::new(file);
        let stored = zip::write::SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Stored);
        let entries: [(&str, &[u8]); 5] = [
            ("mimetype", b"application/epub+zip"),
            ("META-INF/container.xml", CONTAINER),
            ("OEBPS/content.opf", PACKAGE),
            ("OEBPS/nav.xhtml", NAV),
            ("OEBPS/c1.xhtml", CHAPTER),
        ];
        for (name, bytes) in entries {
            zip.start_file(name, stored).expect("start entry");
            zip.write_all(bytes).expect("write entry");
        }
        zip.finish().expect("finish epub");
        path
    }

    #[test]
    fn parses_commands_and_rejects_junk() {
        let args = |values: &[&str]| values.iter().map(|value| value.to_string()).collect::<Vec<_>>();
        assert!(matches!(
            parse_args(&args(&["export", "book.epub"])),
            Some(Command::Export { spine: None, .. })
        ));
        assert!(matches!(
            parse_args(&args(&["export", "book.epub", "3"])),
            Some(Command::Export { spine: Some(3), .. })
        ));
        assert!(matches!(
            parse_args(&args(&["verify", "book.epub", "manifest.json"])),
            Some(Command::Verify { .. })
        ));
        for bad in [
            vec![],
            args(&["export"]),
            args(&["export", "book.epub", "x"]),
            args(&["export", "book.epub", "1", "extra"]),
            args(&["verify", "book.epub"]),
            args(&["verify", "book.epub", "manifest.json", "extra"]),
            args(&["unknown"]),
        ] {
            assert!(parse_args(&bad).is_none(), "should reject {bad:?}");
        }
    }

    #[test]
    fn exports_and_verifies_a_manifest() {
        let dir = temp_dir("export");
        let epub = write_epub(&dir);
        let document = export(&epub, None).expect("export");
        assert_eq!(document.book_sha256, audio::sha256(&epub).expect("sha"));
        assert_eq!(document.title, "Audio Test");
        assert_eq!(document.language, "en-GB");
        assert_eq!(document.parser, audio::PARSER);
        assert_eq!(document.chapter_count, 1);
        let chapter = &document.chapters[0];
        assert_eq!(chapter.spine, 0);
        assert_eq!(chapter.label, "Audio Chapter");
        assert_eq!(chapter.block_hashes.len(), 1);
        assert_eq!(chapter.sentences.len(), 2);
        assert_eq!(chapter.sentences[0].text, "First sentence.");
        assert_eq!(chapter.sentences[0].after_ms, 400);
        assert_eq!(chapter.sentences[1].text, "Second one!");
        assert_eq!(chapter.sentences[1].after_ms, 450);
        assert_eq!(chapter.sentences[0].text, &"First sentence. Second one!"[chapter.sentences[0].start..chapter.sentences[0].end]);

        let segments: Vec<serde_json::Value> = chapter
            .sentences
            .iter()
            .enumerate()
            .map(|(index, sentence)| {
                let t0 = index as u64 * 500;
                serde_json::json!([sentence.block, sentence.start, sentence.end, t0, t0 + 400])
            })
            .collect();
        let manifest = serde_json::json!({
            "version": audio::MANIFEST_VERSION,
            "book_sha256": document.book_sha256,
            "parser": audio::PARSER,
            "voice": {
                "id": "voice-1",
                "model": "piper",
                "voice": "amy",
                "lang": "en-gb",
                "speed": 1.0,
                "licence": "MIT"
            },
            "chapters": [{
                "spine": 0,
                "duration_ms": 2000,
                "complete": true,
                "parts": [{
                    "audio": "voice-1-0001.opus",
                    "t0": 0,
                    "duration_ms": 2000,
                    "size": 4096,
                    "sha256": "a".repeat(64)
                }],
                "block_hashes": chapter.block_hashes,
                "segments": segments
            }]
        });
        let manifest_path = dir.join("manifest.json");
        std::fs::write(&manifest_path, serde_json::to_vec_pretty(&manifest).expect("json"))
            .expect("write manifest");

        let report = verify(&epub, &manifest_path).expect("verify");
        assert!(report.ok);
        assert_eq!(report.voice, "voice-1");
        assert_eq!(report.chapters, 1);
        assert_eq!(report.book_sha256, document.book_sha256);

        let mut stale = manifest.clone();
        stale["book_sha256"] = serde_json::json!("0".repeat(64));
        std::fs::write(&manifest_path, serde_json::to_vec(&stale).expect("json"))
            .expect("write stale");
        assert!(verify(&epub, &manifest_path).is_err());

        std::fs::write(&manifest_path, b"not json").expect("write junk");
        assert!(verify(&epub, &manifest_path).is_err());

        assert_eq!(export(&epub, Some(0)).expect("spine zero").chapter_count, 1);
        assert!(export(&epub, Some(1)).is_err());
        let _ = std::fs::remove_dir_all(dir);
    }
}
