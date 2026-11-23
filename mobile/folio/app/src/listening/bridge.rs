//! Chapter and position requests from the Android service, with no window dependency.

use std::path::{Component, Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::UNIX_EPOCH;

use anyhow::{Context, Result, ensure};
use folio_engine::audio::{self, Cue};
use folio_engine::book::Book;
use folio_engine::doc::{Chapter, Locator, TextPosition};
use folio_engine::library::Library;
use serde::{Deserialize, Serialize};

use super::chapter_title;
use crate::pack_client::{self, Need, Start, Ticket};

#[derive(Deserialize)]
struct Request {
    file: String,
    spine: usize,
    block: usize,
    offset: usize,
    seek_ms: Option<u64>,
    voice: String,
    #[serde(default)]
    server: String,
}

/// Encode native ranges and paths. All text is read from the untouched EPUB,
/// so with no text cleanup a UTF-16 utterance offset can map back locally.
#[derive(Serialize)]
struct Line<'a> {
    block: usize,
    start: usize,
    end: usize,
    progress: f32,
    #[serde(skip_serializing_if = "Option::is_none")]
    text: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    after_ms: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    t0: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    t1: Option<u64>,
}

#[derive(Serialize)]
struct MediaPart<'a> {
    path: &'a Path,
    t0: u64,
    duration_ms: u64,
}

#[derive(Serialize)]
struct Prepared<'a> {
    title: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    chapter_title: Option<&'a str>,
    lang: &'a str,
    spine: usize,
    chapter_count: usize,
    book_weight: usize,
    revision: &'a str,
    complete: bool,
    lines: Vec<Line<'a>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    previous_sentence: Option<TextPosition>,
    #[serde(skip_serializing_if = "Option::is_none")]
    duration_ms: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    seek_target: Option<TextPosition>,
    parts: Option<[MediaPart<'a>; 1]>,
    words: &'a [Cue],
}

pub fn valid_file(file: &str) -> bool {
    let path = Path::new(file);
    !file.contains(['\\', '\0'])
        && path.file_name().is_some_and(|name| name == file)
        && matches!(path.components().next(), Some(Component::Normal(_)))
        && path.extension().is_some_and(|ext| ext.eq_ignore_ascii_case("epub"))
}

fn revision(path: &Path) -> Result<String> {
    let meta = path.symlink_metadata()?;
    ensure!(meta.is_file(), "The local EPUB is not a regular file");
    let changed = meta.modified()?.duration_since(UNIX_EPOCH)?;
    Ok(format!(
        "{}:{}:{}",
        meta.len(),
        changed.as_secs(),
        changed.subsec_nanos()
    ))
}

struct Weights {
    path: PathBuf,
    revision: String,
    /// Index n is the sum of chapter weights before n; the final item is total weight.
    spine: Vec<usize>,
}

fn weights(book: &Book, path: &Path, stamp: &str) -> Arc<Weights> {
    static CACHED: Mutex<Option<Arc<Weights>>> = Mutex::new(None);
    if let Ok(cache) = CACHED.lock()
        && let Some(weights) = cache.as_ref().filter(|w| w.path == path && w.revision == stamp)
    {
        return weights.clone();
    }
    let mut spine = Vec::with_capacity(book.spine.len() + 1);
    let mut total: usize = 0;
    spine.push(total);
    for index in 0..book.spine.len() {
        total = total.saturating_add(book.chapter(index, true).map_or(0, |chapter| chapter.weight()));
        spine.push(total);
    }
    let weights = Arc::new(Weights {
        path: path.to_owned(),
        revision: stamp.to_owned(),
        spine,
    });
    if let Ok(mut cache) = CACHED.lock() {
        *cache = Some(weights.clone());
    }
    weights
}

fn progress_at(blocks: &[usize], before: usize, total: usize, block: usize, byte: usize) -> f32 {
    (before
        .saturating_add(blocks.get(block).copied().unwrap_or_default())
        .saturating_add(byte) as f32
        / total.max(1) as f32)
        .clamp(0.0, 1.0)
}

fn block_prefix(chapter: &Chapter) -> Vec<usize> {
    let mut weight: usize = 0;
    chapter
        .blocks
        .iter()
        .map(|block| {
            let before = weight;
            weight = weight.saturating_add(block.weight());
            before
        })
        .collect()
}

pub fn prepare(root: &Path, request: &str, cache_only: bool, ticket: Option<Ticket<'_>>) -> Result<Option<String>> {
    let request: Request = serde_json::from_str(request)?;
    ensure!(valid_file(&request.file), "Invalid EPUB name");
    let path = root.join("books").join(request.file);
    let stamp = revision(&path).context("The book is no longer on this device")?;
    let book = Book::open(&path)?;
    let parsed = book.chapter(request.spine, true)?;
    let ready = if request.voice == "system" {
        ensure!(request.seek_ms.is_none(), "Android voice has no timed chapter");
        None
    } else {
        let sha = audio::sha256(&path)?;
        let start = request.seek_ms.map_or(
            Start::Text(TextPosition { block: request.block, offset: request.offset }),
            Start::Time,
        );
        let Some(ready) = pack_client::prepare(Need {
            root,
            sha: &sha,
            voice: &request.voice,
            server: &request.server,
            spine: request.spine,
            chapter_count: book.spine.len(),
            text: &parsed,
            start,
            request: ticket,
        }, cache_only)? else {
            return Ok(None);
        };
        Some(ready)
    };
    let weights = weights(&book, &path, &stamp);
    let book_weight = weights.spine.last().copied().unwrap_or_default();
    let prefix = block_prefix(&parsed);
    let progress = |block, start| progress_at(&prefix, weights.spine[request.spine], book_weight, block, start);
    let mut output = Prepared {
        title: &book.title,
        chapter_title: chapter_title(&book, request.spine),
        lang: book.language.as_deref().unwrap_or("en"),
        spine: request.spine,
        chapter_count: book.spine.len(),
        book_weight,
        revision: &stamp,
        complete: true,
        lines: Vec::new(),
        previous_sentence: None,
        duration_ms: None,
        seek_target: None,
        parts: None,
        words: &[],
    };
    let Some(ready) = &ready else {
        output.lines = audio::sentences(&parsed)
            .into_iter()
            .map(|sentence| Line {
                block: sentence.block,
                start: sentence.start,
                end: sentence.end,
                progress: progress(sentence.block, sentence.start),
                text: Some(sentence.text),
                after_ms: Some(sentence.after_ms),
                t0: None,
                t1: None,
            })
            .collect();
        ensure!(revision(&path)? == stamp, "The EPUB changed while audio was opening");
        return Ok(Some(serde_json::to_string(&output)?));
    };
    output.complete = ready.complete();
    output.duration_ms = ready.duration();
    output.seek_target = ready.seek_target;
    if let Some((part, path)) = &ready.part {
        output.parts = Some([MediaPart {
            path,
            t0: part.t0,
            duration_ms: part.duration_ms,
        }]);
        let start = ready.chapter.words.partition_point(|cue| cue.3 < part.t0);
        let end = ready
            .chapter
            .words
            .partition_point(|cue| cue.3 < part.t0 + part.duration_ms);
        output.words = &ready.chapter.words[start..end];
    }
    let (cues, previous) = ready.cues();
    output.previous_sentence = previous.map(|&Cue(block, offset, ..)| TextPosition { block, offset });
    output.lines = cues
        .iter()
        .map(|&Cue(block, start, end, t0, t1)| Line {
            block,
            start,
            end,
            progress: progress(block, start),
            text: None,
            after_ms: None,
            t0: Some(t0),
            t1: Some(t1),
        })
        .collect();
    ensure!(revision(&path)? == stamp, "The EPUB changed while audio was opening");
    Ok(Some(serde_json::to_string(&output)?))
}

pub fn checkpoint(root: &Path, file: &str, stamp: &str, locator: Locator, progress: f32, updated: u64) -> Result<()> {
    ensure!(valid_file(file) && progress.is_finite(), "Invalid listening checkpoint");
    Library::edit(root, |library| {
        ensure!(
            revision(&library.book_path(file))? == stamp,
            "The EPUB was replaced while listening"
        );
        library.record_position_at(file, locator, progress, updated);
        Ok(())
    })?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn system_chapter_and_checkpoint_keep_the_sentence_byte_not_the_page_start() {
        let root = std::env::temp_dir().join(format!("folio-audio-bridge-{}", std::process::id()));
        let mut library = Library::load(&root).unwrap();
        let file = "sample.epub";
        let content = include_bytes!("../../assets/sample.epub");
        std::fs::write(library.book_path(file), content).unwrap();
        library.insert(
            Library::describe(&library.books_dir(), file, content.len() as u64)
                .unwrap()
                .0,
        );
        library.save().unwrap();
        let request = serde_json::json!({"file":file,"spine":0,"block":0,"offset":0,"voice":"system"});
        let prepared = prepare(&root, &request.to_string(), false, None).unwrap().unwrap();
        let result: serde_json::Value = serde_json::from_str(&prepared).unwrap();
        let book = Book::open(&library.book_path(file)).unwrap();
        let expected_weight: usize = (0..book.spine.len()).map(|i| book.chapter(i, true).unwrap().weight()).sum();
        assert_eq!(result["book_weight"].as_u64(), Some(expected_weight as u64));
        let line = result["lines"]
            .as_array()
            .unwrap()
            .iter()
            .find(|line| line["start"].as_u64().unwrap() > 0)
            .unwrap();
        let locator = Locator {
            spine: 0,
            position: TextPosition {
                block: line["block"].as_u64().unwrap() as usize,
                offset: line["start"].as_u64().unwrap() as usize,
            },
        };
        let stamp = result["revision"].as_str().unwrap();
        checkpoint(&root, file, stamp, locator, 0.2, 10_000).unwrap();
        let loaded = Library::load(&root).unwrap();
        assert_eq!(loaded.entry(file).unwrap().locator, Some(locator));
        std::fs::write(loaded.book_path(file), b"replacement").unwrap();
        assert!(checkpoint(&root, file, stamp, Locator::default(), 0.1, 10_001).is_err());
        assert_eq!(
            Library::load(&root).unwrap().entry(file).unwrap().locator,
            Some(locator)
        );
        std::fs::remove_dir_all(root).unwrap();
    }
}
