//! Listen mode: splitting a chapter's text into sentences and mapping generated
//! narration back onto those sentences.
//!
//! The narration exporter (a separate Python service) writes a [`Manifest`] for a
//! book and its voice. The reader loads it next to the EPUB, checks that it still
//! belongs to that book, and follows the cues while the audio plays.
//!
//! Sentences are byte ranges into a [`TextBlock`](crate::doc::TextBlock)'s text, so
//! positions survive without storing a copy of the chapter. The rules that produced
//! those ranges are named by [`PARSER`]: a manifest made with other rules is
//! rejected rather than followed into the wrong place.

use std::collections::HashSet;
use std::fs::File;
use std::io::Read as _;
use std::ops::Range;
use std::path::Path;

use anyhow::{Context as _, Result, bail, ensure};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use unicode_segmentation::UnicodeSegmentation;

use crate::doc::{Block, Chapter};

/// The text-extraction and sentence-splitting rules a manifest was made with.
///
/// `xhtml-1` is the block model produced by [`crate::xhtml`] and `sentences-1` is
/// the segmentation below (Unicode sentence boundaries, conservative English
/// abbreviation merging, 400-character bounded clause and word splits).
pub const PARSER: &str = "folio-engine/xhtml-1/sentences-1";

/// Schema version of [`Manifest`].
pub const MANIFEST_VERSION: u32 = 1;

/// Longest span one [`Sentence`] covers, in characters. Longer sentences are split
/// at clause punctuation or whitespace near this limit.
pub const MAX_SENTENCE_CHARS: usize = 400;

/// Pause after a sentence that ends a statement, in milliseconds.
const PAUSE_STATEMENT_MS: u32 = 400;
/// Pause after a sentence that ends in an exclamation or a question.
const PAUSE_EXCLAMATION_MS: u32 = 450;
/// Pause after text without terminal punctuation (a heading, for example).
const PAUSE_OPEN_MS: u32 = 300;
/// Pause inside a long sentence, after clause punctuation.
const PAUSE_CLAUSE_MS: u32 = 120;
/// Pause after a minor punctuation mark that ended a sentence.
const PAUSE_MINOR_MS: u32 = 250;
/// Pause inside a long sentence split at whitespace.
const PAUSE_WORD_MS: u32 = 80;

/// Shortest piece a bounded split may make, in characters, so a comma or space
/// early in a long sentence does not leave a sliver.
const MIN_SPLIT_CHARS: usize = 40;

/// One sentence (or one bounded piece of a long sentence) of a chapter.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sentence<'a> {
    /// Index of the block in the chapter.
    pub block: usize,
    /// Byte offset of the sentence in that block's text.
    pub start: usize,
    /// Byte offset one past the sentence in that block's text.
    pub end: usize,
    /// `block`'s text from `start` to `end`.
    pub text: &'a str,
    /// Silence the player leaves after this piece, in milliseconds.
    pub after_ms: u32,
}

/// Splits every text block of `chapter` into narration sentences.
///
/// Boundaries follow Unicode sentence segmentation (UAX #29), then common English
/// abbreviations that UAX #29 splits in the middle are merged back: titles before a
/// name (`Dr. Smith`), and initials (`J. R. R. Tolkien`). Generic abbreviations
/// (`etc.`, `e.g.`) are merged into a lowercase continuation, but a capitalized
/// continuation is treated as a new sentence.
///
/// Sentences longer than [`MAX_SENTENCE_CHARS`] characters are split at clause
/// punctuation first, then at whitespace, and finally at the character limit for a
/// single unbroken word. Ranges are byte offsets into the block's original text and
/// always fall on UTF-8 character boundaries (a forced split also respects grapheme
/// clusters); the text itself is not rewritten, so a reader can map a cue straight
/// back into the chapter. Inline spans (links, emphasis, superscript) do not change
/// the sentence text: the whole block is read.
///
/// Images, rules and blocks with no letters or digits produce no sentences.
pub fn sentences(chapter: &Chapter) -> Vec<Sentence<'_>> {
    let mut out = Vec::new();
    for (block, item) in chapter.blocks.iter().enumerate() {
        let Block::Text(text) = item else {
            continue;
        };
        for (range, after_ms) in sentence_pieces(&text.text) {
            out.push(Sentence {
                block,
                start: range.start,
                end: range.end,
                text: &text.text[range],
                after_ms,
            });
        }
    }
    out
}

/// The byte ranges of one block's text that [`sentences`] produces, without the
/// block index or pauses. For a reader that hit-tests rendered text and needs the
/// same ranges as the audio cues without holding a [`Chapter`].
///
/// The ranges follow the same rules as [`sentences`]: Unicode sentence boundaries,
/// conservative English abbreviation merging, and bounded clause/word splits. They
/// are in reading order, fall on UTF-8 character boundaries (forced splits respect
/// grapheme clusters), and exclude surrounding whitespace.
pub fn sentence_ranges(text: &str) -> Vec<Range<usize>> {
    sentence_pieces(text)
        .into_iter()
        .map(|(range, _)| range)
        .collect()
}

/// SHA-256 of a file's bytes, lowercase hex.
pub fn sha256(path: &Path) -> Result<String> {
    let mut file = File::open(path).with_context(|| format!("cannot read {}", path.display()))?;
    let mut hasher = Sha256::new();
    let mut buffer = vec![0u8; 64 * 1024];
    loop {
        let read = file
            .read(&mut buffer)
            .with_context(|| format!("cannot read {}", path.display()))?;
        if read == 0 {
            break;
        }
        hasher.update(&buffer[..read]);
    }
    Ok(hex_digest(hasher.finalize()))
}

/// One SHA-256 per block of `chapter`, in block order.
///
/// A timed chapter stores these so the reader can tell whether its cues still
/// address the text they were made for. Text blocks hash their text, images hash
/// their path and alt text, and rules hash a fixed tag. Each field is length-prefixed
/// under a tag, so different block shapes cannot share an encoding.
pub fn block_hashes(chapter: &Chapter) -> Vec<String> {
    chapter.blocks.iter().map(block_hash).collect()
}

fn block_hash(block: &Block) -> String {
    match block {
        Block::Text(text) => digest(&[b"text", text.text.as_bytes()]),
        Block::Image(image) => digest(&[b"image", image.path.as_bytes(), image.alt.as_bytes()]),
        Block::Rule => digest(&[b"rule"]),
    }
}

/// Length-prefixed SHA-256 over a sequence of fields.
fn digest(fields: &[&[u8]]) -> String {
    let mut hasher = Sha256::new();
    for field in fields {
        hasher.update((field.len() as u64).to_be_bytes());
        hasher.update(field);
    }
    hex_digest(hasher.finalize())
}

fn hex_digest(digest: impl std::fmt::LowerHex) -> String {
    format!("{digest:x}")
}

/// A voice the narration was generated with. `id` names the voice in the
/// exporter's catalogue and is also safe to use in a file name.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Voice {
    pub id: String,
    pub model: String,
    pub voice: String,
    pub lang: String,
    pub speed: f32,
    pub licence: String,
    #[serde(default)]
    pub attribution: Option<String>,
    #[serde(default)]
    pub kind: Option<String>,
    #[serde(default)]
    pub narrator: Option<String>,
}

/// One audio part of a chapter: a flat file inside the manifest's audio directory
/// and the span of the chapter's timeline it plays at.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Part {
    /// Flat file name, no directories.
    pub audio: String,
    /// Offset in the chapter's timeline, milliseconds.
    pub t0: u64,
    pub duration_ms: u64,
    /// File size in bytes.
    pub size: u64,
    /// SHA-256 of the audio file, lowercase hex.
    pub sha256: String,
}

/// A cue: `[block, start, end, t0, t1]`.
///
/// `block/start/end` are the byte range in the block's text; `t0/t1` are
/// milliseconds into the chapter's timeline.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Cue(pub usize, pub usize, pub usize, pub u64, pub u64);

/// A chapter that has been narrated.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TimedChapter {
    /// Index into the book's spine.
    pub spine: usize,
    /// Length of the chapter's timeline, milliseconds.
    pub duration_ms: u64,
    /// Whether the exporter believes it narrated all of the chapter's text.
    pub complete: bool,
    pub parts: Vec<Part>,
    /// [`block_hashes`] of the chapter when it was narrated.
    pub block_hashes: Vec<String>,
    /// Sentence cues, in reading order.
    pub segments: Vec<Cue>,
    /// Optional word cues, for word-level highlighting while playing.
    #[serde(default)]
    pub words: Vec<Cue>,
    /// Fraction of the chapter's text covered by `segments`, in `0.0..=1.0`.
    #[serde(default)]
    pub coverage: Option<f32>,
}

impl TimedChapter {
    /// Checks the timing shape of the chapter: block and part digests, part names,
    /// order and bounds, cue order and playable ranges (including optional
    /// `words`), and `coverage`.
    ///
    /// This does not look at the chapter's text; [`Self::validate_text`] adds the
    /// byte-boundary and block-hash checks that need it.
    fn validate_timing(&self) -> Result<()> {
        if let Some(coverage) = self.coverage {
            ensure!(
                coverage.is_finite() && (0.0f32..=1.0).contains(&coverage),
                "chapter {}: coverage {coverage} is not between 0 and 1",
                self.spine
            );
        }
        for (index, hash) in self.block_hashes.iter().enumerate() {
            ensure!(
                valid_digest(hash),
                "chapter {}: block {index} has an invalid SHA-256",
                self.spine
            );
        }
        self.validate_audio_parts()?;
        if self.duration_ms > 0 {
            ensure!(
                !self.parts.is_empty(),
                "chapter {}: has duration but no audio parts",
                self.spine
            );
        }
        self.validate_cues(&self.segments, "segment")?;
        self.validate_cues(&self.words, "word")?;
        Ok(())
    }

    fn validate_audio_parts(&self) -> Result<()> {
        let mut names = HashSet::new();
        let mut previous_end = 0u64;
        for part in &self.parts {
            ensure!(
                valid_file_name(&part.audio),
                "chapter {}: audio part {:?} is not a safe flat file name",
                self.spine,
                part.audio
            );
            ensure!(
                valid_digest(&part.sha256),
                "chapter {}: audio part {:?} has an invalid SHA-256",
                self.spine,
                part.audio
            );
            ensure!(
                part.size > 0,
                "chapter {}: audio part {:?} is empty",
                self.spine,
                part.audio
            );
            ensure!(
                part.duration_ms > 0,
                "chapter {}: audio part {:?} has no duration",
                self.spine,
                part.audio
            );
            ensure!(
                names.insert(part.audio.as_str()),
                "chapter {}: duplicate audio part {:?}",
                self.spine,
                part.audio
            );
            let end = part
                .t0
                .checked_add(part.duration_ms)
                .with_context(|| format!("chapter {}: audio part {:?} overflows its timeline", self.spine, part.audio))?;
            ensure!(
                end <= self.duration_ms,
                "chapter {}: audio part {:?} ends at {end} ms, past the chapter's {} ms",
                self.spine,
                part.audio,
                self.duration_ms
            );
            ensure!(
                part.t0 >= previous_end,
                "chapter {}: audio part {:?} overlaps or is out of order",
                self.spine,
                part.audio
            );
            previous_end = end;
        }
        Ok(())
    }

    fn validate_cues(&self, cues: &[Cue], what: &str) -> Result<()> {
        let mut previous_end = 0u64;
        for &Cue(block, start, end, t0, t1) in cues {
            ensure!(
                block < self.block_hashes.len(),
                "chapter {}: {what} cue block {block} is outside the chapter's {} blocks",
                self.spine,
                self.block_hashes.len()
            );
            ensure!(
                start < end,
                "chapter {}: {what} cue covers no text",
                self.spine
            );
            ensure!(
                t0 < t1,
                "chapter {}: {what} cue has an empty time range",
                self.spine
            );
            ensure!(
                t1 <= self.duration_ms,
                "chapter {}: {what} cue ends at {t1} ms, past the chapter's {} ms",
                self.spine,
                self.duration_ms
            );
            ensure!(
                t0 >= previous_end,
                "chapter {}: {what} cues overlap or are out of order",
                self.spine
            );
            previous_end = t1;
            ensure!(
                self.parts.iter().any(|part| {
                    let part_end = part.t0.saturating_add(part.duration_ms);
                    t0 >= part.t0 && t1 <= part_end
                }),
                "chapter {}: {what} cue {t0}..{t1} ms is not inside a playable audio part",
                self.spine
            );
        }
        Ok(())
    }

    /// Checks that the timed chapter still belongs to `chapter`'s text.
    ///
    /// Verifies the timing shape (see [`Manifest::validate`]), that `block_hashes`
    /// describe every block of this chapter, and that every segment and word cue
    /// covers a non-empty byte range of a text block on UTF-8 character boundaries.
    /// It reads no audio.
    pub fn validate_text(&self, chapter: &Chapter) -> Result<()> {
        self.validate_timing()
            .with_context(|| format!("chapter {}", self.spine))?;
        let expected = block_hashes(chapter);
        ensure!(
            self.block_hashes.len() == expected.len(),
            "chapter {}: {} block hashes for {} blocks",
            self.spine,
            self.block_hashes.len(),
            expected.len()
        );
        for (index, (stored, actual)) in self.block_hashes.iter().zip(&expected).enumerate() {
            ensure!(
                stored.eq_ignore_ascii_case(actual),
                "chapter {}: block {index} does not match the chapter's text",
                self.spine
            );
        }
        for cue in self.segments.iter().chain(&self.words) {
            self.validate_cue_text(chapter, *cue)?;
        }
        Ok(())
    }

    fn validate_cue_text(&self, chapter: &Chapter, cue: Cue) -> Result<()> {
        let Cue(block, start, end, _, _) = cue;
        let Some(Block::Text(text)) = chapter.blocks.get(block) else {
            bail!("chapter {}: cue block {block} is not a text block", self.spine);
        };
        ensure!(
            end <= text.text.len(),
            "chapter {}: cue {}..{} is past the block's {} bytes",
            self.spine,
            start,
            end,
            text.text.len()
        );
        ensure!(
            text.text.is_char_boundary(start) && text.text.is_char_boundary(end),
            "chapter {}: cue {}..{} is not on UTF-8 character boundaries",
            self.spine,
            start,
            end
        );
        Ok(())
    }
}

/// A book's narration: the voice, and a timed chapter for each narrated spine item.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Manifest {
    pub version: u32,
    /// SHA-256 of the EPUB file this narration belongs to.
    pub book_sha256: String,
    /// [`PARSER`] the cues were made with.
    pub parser: String,
    pub voice: Voice,
    pub chapters: Vec<TimedChapter>,
}

impl Manifest {
    /// Checks the manifest against the book it is being opened with.
    ///
    /// `sha` is the SHA-256 of the EPUB file and `voice` the voice the reader
    /// expects. Rejects a manifest with another schema version or parser, of
    /// another book or voice, with duplicate chapter spines or part files, with
    /// unsafe file names or digests, and with timestamps or cue ranges outside the
    /// chapter's playable audio. Call [`TimedChapter::validate_text`] with each
    /// chapter to also check the cues against the book's current text.
    pub fn validate(&self, sha: &str, voice: &str) -> Result<()> {
        ensure!(
            self.version == MANIFEST_VERSION,
            "manifest version {} is not supported (expected {MANIFEST_VERSION})",
            self.version
        );
        ensure!(
            self.parser == PARSER,
            "manifest parser {:?} is not {PARSER:?}",
            self.parser
        );
        ensure!(valid_digest(sha), "the book's SHA-256 is not a hex digest");
        ensure!(
            valid_digest(&self.book_sha256),
            "the manifest's book SHA-256 is not a hex digest"
        );
        ensure!(
            self.book_sha256.eq_ignore_ascii_case(sha),
            "the manifest was made for another book"
        );
        ensure!(
            valid_id(&self.voice.id),
            "manifest voice id {:?} is not a safe ASCII id",
            self.voice.id
        );
        ensure!(
            self.voice.id == voice,
            "the manifest was made for voice {:?}, not {voice:?}",
            self.voice.id
        );
        ensure!(
            self.voice.speed.is_finite() && self.voice.speed > 0.0,
            "manifest voice speed {} is not positive",
            self.voice.speed
        );
        let mut spines = HashSet::new();
        let mut names = HashSet::new();
        for chapter in &self.chapters {
            ensure!(
                spines.insert(chapter.spine),
                "duplicate chapter spine {}",
                chapter.spine
            );
            for part in &chapter.parts {
                ensure!(
                    names.insert(part.audio.as_str()),
                    "duplicate audio part {:?}",
                    part.audio
                );
            }
            chapter
                .validate_timing()
                .with_context(|| format!("chapter {}", chapter.spine))?;
        }
        Ok(())
    }
}

/// Whether `id` is a safe ASCII slug: 1–64 bytes, starting with an ASCII letter or
/// digit, then ASCII letters, digits, `-` or `_`. Safe as one path component on
/// every platform the reader runs on, and as the voice key a manifest declares.
pub fn valid_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 64
        && id.bytes().enumerate().all(|(index, byte)| {
            byte.is_ascii_alphanumeric() || (index > 0 && (byte == b'-' || byte == b'_'))
        })
}

/// A flat file name: no separators, no parent directory, ASCII letters, digits,
/// `-`, `_` and `.`, 1–128 bytes, no leading or trailing dot.
fn valid_file_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 128
        && !name.starts_with('.')
        && !name.ends_with('.')
        && name
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.'))
}

/// A SHA-256 digest: 64 lowercase hexadecimal characters.
fn valid_digest(digest: &str) -> bool {
    digest.len() == 64
        && digest
            .bytes()
            .all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f'))
}

/// Efficient sentence pieces with their pauses, shared by [`sentences`] and
/// [`sentence_ranges`]. One range is held back until the next segment shows
/// whether an abbreviation continues it, so the whole block is split in one pass.
fn sentence_pieces(text: &str) -> Vec<(Range<usize>, u32)> {
    let mut pieces = Vec::new();
    let mut pending: Option<(usize, usize)> = None;
    for (start, segment) in text.split_sentence_bound_indices() {
        if !segment.chars().any(char::is_alphanumeric) {
            continue;
        }
        let end = start + segment.len();
        let (start, end) = trim(text, start, end);
        if start >= end {
            continue;
        }
        match pending {
            Some((last_start, last_end))
                if abbreviation_gap(text, last_end, start)
                    && continues_abbreviation(&text[last_start..last_end], &text[start..end]) =>
            {
                pending = Some((last_start, end));
            }
            Some((last_start, last_end)) => {
                push_bounded(&mut pieces, text, last_start, last_end);
                pending = Some((start, end));
            }
            None => pending = Some((start, end)),
        }
    }
    if let Some((start, end)) = pending {
        push_bounded(&mut pieces, text, start, end);
    }
    pieces
}

fn trim(text: &str, mut start: usize, mut end: usize) -> (usize, usize) {
    while start < end {
        let Some(ch) = text[start..end].chars().next() else {
            break;
        };
        if !ch.is_whitespace() {
            break;
        }
        start += ch.len_utf8();
    }
    while start < end {
        let Some(ch) = text[start..end].chars().next_back() else {
            break;
        };
        if !ch.is_whitespace() {
            break;
        }
        end -= ch.len_utf8();
    }
    (start, end)
}

fn abbreviation_gap(text: &str, last_end: usize, start: usize) -> bool {
    let gap = &text[last_end..start];
    !gap.is_empty()
        && gap.chars().all(char::is_whitespace)
        && !gap.contains('\n')
        && !gap.contains('\r')
}

/// Titles merge before a name (which may be capitalized), while other
/// abbreviations only merge into a lowercase or numeric continuation. A single
/// capitalized initial merges into a following capitalized word, so initials in
/// names stay together; `A.` and `I.` are excluded because they are usually the
/// article and the pronoun ending a sentence.
fn continues_abbreviation(left: &str, right: &str) -> bool {
    if !left.ends_with('.') {
        return false;
    }
    let Some(next) = right.chars().next() else {
        return false;
    };
    let raw = last_token(left).trim_end_matches('.');
    if raw.is_empty() {
        return false;
    }
    let key = raw.to_ascii_lowercase();
    if TITLES.contains(&key.as_str()) {
        return next.is_alphabetic() || next.is_ascii_digit();
    }
    if (GENERIC.contains(&key.as_str()) || dotted_abbreviation(&key))
        && (next.is_lowercase() || next.is_ascii_digit())
    {
        return true;
    }
    let single_initial = raw.len() == 1 && raw.as_bytes()[0].is_ascii_uppercase();
    single_initial && raw != "A" && raw != "I" && next.is_uppercase()
}

fn last_token(left: &str) -> &str {
    let mut start = left.len();
    for (index, ch) in left.char_indices().rev() {
        if ch.is_ascii_alphanumeric() || ch == '.' {
            start = index;
        } else {
            break;
        }
    }
    &left[start..]
}

/// A dotted abbreviation such as `e.g`, `a.m`, `U.S` or `Ph.D` (lowercased).
fn dotted_abbreviation(key: &str) -> bool {
    let mut parts = 0;
    for part in key.split('.') {
        if part.is_empty()
            || part.len() > 4
            || !part.bytes().all(|byte| byte.is_ascii_lowercase())
        {
            return false;
        }
        parts += 1;
    }
    parts >= 2
}

const TITLES: &[&str] = &[
    "mr", "mrs", "ms", "dr", "prof", "rev", "hon", "capt", "col", "gen", "lt", "sgt", "fr",
    "st", "sr", "jr",
];

const GENERIC: &[&str] = &[
    "e.g", "i.e", "etc", "vs", "cf", "al", "a.m", "p.m", "am", "pm", "approx", "dept", "est",
    "fig", "figs", "no", "vol", "vols", "ch", "chs", "sec", "secs", "p", "pp", "min", "max",
    "misc", "esp", "ca", "ed", "eds", "trans", "repr", "ibid", "op", "cit", "loc", "viz",
    "resp",
];

fn push_bounded(out: &mut Vec<(Range<usize>, u32)>, text: &str, start: usize, end: usize) {
    let pause = pause_after(&text[start..end]);
    let mut piece_start = start;
    loop {
        let window_end = char_boundary_after(text, piece_start, MAX_SENTENCE_CHARS, end);
        if window_end == end {
            let (piece_start, piece_end) = trim(text, piece_start, end);
            if piece_start < piece_end {
                out.push((piece_start..piece_end, pause));
            }
            return;
        }
        let (break_end, pause_ms) = find_break(text, piece_start, window_end);
        let (trim_start, trim_end) = trim(text, piece_start, break_end);
        if trim_start < trim_end {
            out.push((trim_start..trim_end, pause_ms));
        }
        let next = skip_whitespace(text, break_end, end);
        if next <= piece_start {
            return;
        }
        piece_start = next;
    }
}

fn char_boundary_after(text: &str, start: usize, count: usize, limit: usize) -> usize {
    let mut index = start;
    for _ in 0..count {
        let Some(ch) = text[index..limit].chars().next() else {
            return limit;
        };
        index += ch.len_utf8();
    }
    index
}

fn skip_whitespace(text: &str, start: usize, limit: usize) -> usize {
    let mut index = start;
    while index < limit {
        let Some(ch) = text[index..limit].chars().next() else {
            return limit;
        };
        if !ch.is_whitespace() {
            return index;
        }
        index += ch.len_utf8();
    }
    index
}

/// Picks where a too-long sentence may end: after the last clause punctuation
/// before `window_end`, otherwise before the last whitespace, otherwise exactly at
/// the last grapheme boundary at or before `window_end`. Pieces shorter than
/// [`MIN_SPLIT_CHARS`] are not preferred.
fn find_break(text: &str, start: usize, window_end: usize) -> (usize, u32) {
    let mut clause = None;
    let mut word = None;
    let mut chars = 0;
    for (offset, ch) in text[start..window_end].char_indices() {
        chars += 1;
        if chars < MIN_SPLIT_CHARS {
            continue;
        }
        let index = start + offset;
        if matches!(ch, ',' | ';' | ':' | '—' | '–' | '，' | '；' | '：') {
            clause = Some((index + ch.len_utf8(), PAUSE_CLAUSE_MS));
        }
        if ch.is_whitespace() {
            word = Some((index, PAUSE_WORD_MS));
        }
    }
    match clause.or(word) {
        Some(found) => found,
        None => {
            let boundary = grapheme_boundary(text, start, window_end);
            (
                if boundary > start { boundary } else { window_end },
                PAUSE_WORD_MS,
            )
        }
    }
}

/// The last grapheme cluster boundary at or before `limit`, never before `start`.
fn grapheme_boundary(text: &str, start: usize, limit: usize) -> usize {
    let mut boundary = start;
    for (offset, grapheme) in text[start..].grapheme_indices(true) {
        let next = start + offset + grapheme.len();
        if next > limit {
            break;
        }
        boundary = next;
    }
    boundary
}

fn pause_after(text: &str) -> u32 {
    for ch in text.chars().rev() {
        match ch {
            '!' | '?' | '！' | '？' | '‼' | '⁇' | '⁈' | '⁉' => return PAUSE_EXCLAMATION_MS,
            '.' | '。' | '．' | '…' | '⋯' | '؟' | '۔' | '।' | '॥' => return PAUSE_STATEMENT_MS,
            ':' | ';' | '：' | '；' | '—' | '–' | ',' | '，' => return PAUSE_MINOR_MS,
            '"' | '\'' | '”' | '’' | '»' | '›' | ')' | ']' | '}' | '」' | '』' | '）' | '】'
            | '〕' | '⟩' => {}
            _ => return PAUSE_OPEN_MS,
        }
    }
    PAUSE_OPEN_MS
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;
    use std::path::PathBuf;

    use super::*;
    use crate::doc::{Align, ImageBlock, InlineStyle, Span, TextBlock, TextKind};
    use sha2::{Digest, Sha256};

    const BOOK_SHA: &str = "9f86d081884c7d659a2feaa0c55ad015a3bf4f1b2b0b822cd15d6c15b0f00a08";
    const PART_SHA: &str = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";
    const VOICE: &str = "piper-amy";

    fn text_block(text: &str) -> Block {
        Block::Text(TextBlock {
            text: text.to_string(),
            spans: vec![Span { len: text.len(), style: InlineStyle::default() }],
            kind: TextKind::Body,
            align: Align::Auto,
            indent: 0,
            marker: None,
            continues: false,
            links: Vec::new(),
        })
    }

    fn chapter(text: &str) -> Chapter {
        Chapter { blocks: vec![text_block(text)], anchors: HashMap::new() }
    }

    fn texts(chapter: &Chapter) -> Vec<(&str, u32)> {
        sentences(chapter)
            .into_iter()
            .map(|sentence| (sentence.text, sentence.after_ms))
            .collect()
    }

    fn voice() -> Voice {
        Voice {
            id: VOICE.to_string(),
            model: "piper".to_string(),
            voice: "amy".to_string(),
            lang: "en".to_string(),
            speed: 1.0,
            licence: "MIT".to_string(),
            attribution: None,
            kind: Some("local".to_string()),
            narrator: None,
        }
    }

    fn timed(chapter: &Chapter) -> TimedChapter {
        let mut segments = Vec::new();
        let mut end = 0u64;
        for sentence in sentences(chapter) {
            let t0 = end;
            end += 400;
            segments.push(Cue(sentence.block, sentence.start, sentence.end, t0, end));
        }
        let duration_ms = end.max(1);
        TimedChapter {
            spine: 0,
            duration_ms,
            complete: true,
            parts: vec![Part {
                audio: "amy-0001.opus".to_string(),
                t0: 0,
                duration_ms,
                size: 1024,
                sha256: PART_SHA.to_string(),
            }],
            block_hashes: block_hashes(chapter),
            segments,
            words: Vec::new(),
            coverage: Some(1.0),
        }
    }

    fn manifest(chapter: &Chapter) -> Manifest {
        Manifest {
            version: MANIFEST_VERSION,
            book_sha256: BOOK_SHA.to_string(),
            parser: PARSER.to_string(),
            voice: voice(),
            chapters: vec![timed(chapter)],
        }
    }

    fn temp_file(name: &str, bytes: &[u8]) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("folio-audio-{name}-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("temp dir");
        let path = dir.join("book.bin");
        std::fs::write(&path, bytes).expect("write file");
        path
    }

    #[test]
    fn splits_unicode_sentences_and_sets_pauses() {
        let chapter = chapter("第一句。第二句！第三句？");
        assert_eq!(
            texts(&chapter),
            vec![
                ("第一句。", PAUSE_STATEMENT_MS),
                ("第二句！", PAUSE_EXCLAMATION_MS),
                ("第三句？", PAUSE_EXCLAMATION_MS),
            ]
        );
    }

    #[test]
    fn keeps_unicode_quotes_with_their_sentence() {
        let chapter = chapter("“Go.” She left — quietly. “Come back?” He asked.");
        assert_eq!(
            texts(&chapter),
            vec![
                ("“Go.”", PAUSE_STATEMENT_MS),
                ("She left — quietly.", PAUSE_STATEMENT_MS),
                ("“Come back?”", PAUSE_EXCLAMATION_MS),
                ("He asked.", PAUSE_STATEMENT_MS),
            ]
        );
    }

    #[test]
    fn merges_english_abbreviations_without_swallowing_sentences() {
        let chapter = chapter(
            "Dr. Smith left. He waved. Ask J. R. R. Tolkien about it. Bring pens, etc. The rest is provided.",
        );
        assert_eq!(
            texts(&chapter),
            vec![
                ("Dr. Smith left.", PAUSE_STATEMENT_MS),
                ("He waved.", PAUSE_STATEMENT_MS),
                ("Ask J. R. R. Tolkien about it.", PAUSE_STATEMENT_MS),
                ("Bring pens, etc.", PAUSE_STATEMENT_MS),
                ("The rest is provided.", PAUSE_STATEMENT_MS),
            ]
        );
    }

    #[test]
    fn does_not_merge_abbreviations_across_paragraphs() {
        let chapter = chapter("See etc.\nNext line.");
        assert_eq!(
            texts(&chapter),
            vec![("See etc.", PAUSE_STATEMENT_MS), ("Next line.", PAUSE_STATEMENT_MS)]
        );
    }

    #[test]
    fn trims_whitespace_but_keeps_original_offsets() {
        let original = "  One.  Two.  ";
        let chapter = chapter(original);
        let got = sentences(&chapter);
        assert_eq!(got.len(), 2);
        assert_eq!((got[0].start, got[0].end), (2, 6));
        assert_eq!((got[1].start, got[1].end), (8, 12));
        for sentence in &got {
            assert_eq!(sentence.text, &original[sentence.start..sentence.end]);
        }
    }

    #[test]
    fn reads_text_blocks_only_and_reports_their_index() {
        let chapter = Chapter {
            blocks: vec![
                text_block("Heading"),
                Block::Image(ImageBlock { path: "/images/pic.png".to_string(), alt: "a picture".to_string() }),
                Block::Rule,
                text_block("   "),
                text_block("Body one. Body two."),
            ],
            anchors: HashMap::new(),
        };
        let got = sentences(&chapter);
        assert_eq!(got.len(), 3);
        assert_eq!((got[0].block, got[0].text, got[0].after_ms), (0, "Heading", PAUSE_OPEN_MS));
        assert_eq!((got[1].block, got[1].text, got[1].after_ms), (4, "Body one.", PAUSE_STATEMENT_MS));
        assert_eq!((got[2].block, got[2].text, got[2].after_ms), (4, "Body two.", PAUSE_STATEMENT_MS));
    }

    #[test]
    fn bounds_long_sentences_at_clause_and_word_breaks() {
        let mut paragraph = String::new();
        for index in 0..60 {
            if index > 0 {
                paragraph.push(' ');
            }
            paragraph.push_str(&format!("clause number {index},"));
        }
        paragraph.push_str(" and the end.");
        let chapter = chapter(&paragraph);
        let got = sentences(&chapter);
        assert!(got.len() > 1);
        for sentence in &got {
            assert!(sentence.text.chars().count() <= MAX_SENTENCE_CHARS);
            assert_eq!(sentence.text, &paragraph[sentence.start..sentence.end]);
            assert_eq!(sentence.text.trim(), sentence.text);
            assert!(paragraph.is_char_boundary(sentence.start));
            assert!(paragraph.is_char_boundary(sentence.end));
        }
        assert_eq!(got.last().map(|sentence| sentence.after_ms), Some(PAUSE_STATEMENT_MS));
        assert!(got[..got.len() - 1]
            .iter()
            .all(|sentence| sentence.after_ms == PAUSE_CLAUSE_MS || sentence.after_ms == PAUSE_WORD_MS));
        let rejoined = got.iter().map(|sentence| sentence.text).collect::<Vec<_>>().join(" ");
        assert_eq!(rejoined, paragraph.trim());
    }

    #[test]
    fn bounds_long_unpunctuated_text_at_whitespace() {
        let paragraph = format!("{}end.", "word ".repeat(200));
        let chapter = chapter(&paragraph);
        let got = sentences(&chapter);
        assert!(got.len() > 1);
        for sentence in &got {
            assert!(sentence.text.chars().count() <= MAX_SENTENCE_CHARS);
            assert!(sentence
                .text
                .split_whitespace()
                .all(|word| word == "word" || word == "end."));
            assert_eq!(sentence.text.trim_start(), sentence.text);
        }
        let rejoined = got.iter().map(|sentence| sentence.text).collect::<Vec<_>>().join(" ");
        assert_eq!(rejoined, paragraph.trim());
        for sentence in &got[..got.len() - 1] {
            assert_eq!(sentence.after_ms, PAUSE_WORD_MS);
        }
        assert_eq!(got[got.len() - 1].after_ms, PAUSE_STATEMENT_MS);
    }

    #[test]
    fn forced_splits_stay_on_character_boundaries() {
        let token = "é".repeat(900);
        let chapter = chapter(&token);
        let got = sentences(&chapter);
        assert_eq!(got.len(), 3);
        assert_eq!(
            got.iter().map(|sentence| sentence.text.chars().count()).collect::<Vec<_>>(),
            vec![400, 400, 100]
        );
        for sentence in &got {
            assert_eq!(sentence.text, &token[sentence.start..sentence.end]);
            assert!(token.is_char_boundary(sentence.start) && token.is_char_boundary(sentence.end));
        }
        assert_eq!(got[0].after_ms, PAUSE_WORD_MS);
        assert_eq!(got[1].after_ms, PAUSE_WORD_MS);
        assert_eq!(got[2].after_ms, PAUSE_OPEN_MS);
    }

    #[test]
    fn forced_splits_stay_on_grapheme_boundaries() {
        let text = format!("x{}", "e\u{301}".repeat(900));
        let chapter = chapter(&text);
        let got = sentences(&chapter);
        assert!(got.len() > 1);
        assert_eq!(got[0].end, 598, "split before the combining mark");
        for sentence in &got {
            assert_eq!(sentence.text, &text[sentence.start..sentence.end]);
            assert!(
                !sentence.text.starts_with('\u{301}'),
                "cue starts inside a grapheme"
            );
        }
    }

    #[test]
    fn sentence_ranges_match_sentences() {
        let text = "“Go.” Dr. Smith left — quietly, etc. Then J. R. R. Tolkien wrote a long, long sentence that keeps going and going, with clauses, and words, until it is definitely longer than the limit imposed by the parser for a single narration piece, which is four hundred characters, and we need to keep filling this up so that the split path runs at least once in this test case, like so, and so, and so, and so, and so, and then finally ends.";
        let chapter = chapter(text);
        let expected: Vec<Range<usize>> =
            sentences(&chapter).into_iter().map(|sentence| sentence.start..sentence.end).collect();
        assert_eq!(sentence_ranges(text), expected);
        for range in sentence_ranges(text) {
            assert!(range.start < range.end);
            assert!(text.is_char_boundary(range.start) && text.is_char_boundary(range.end));
            assert_eq!(&text[range.clone()], text[range].trim());
        }
    }

    #[test]
    fn accepts_only_safe_ids() {
        for id in ["a", "amy", "piper-amy", "kokoro_af_heart", "Voice1", "123"] {
            assert!(valid_id(id), "{id:?} should be valid");
        }
        let longest = "a".repeat(64);
        assert!(valid_id(&longest));
        for id in ["", "a/b", "a.b", "-amy", "_amy", "am y", "é", "a\nb"] {
            assert!(!valid_id(id), "{id:?} should be invalid");
        }
        assert!(!valid_id(&"a".repeat(65)));
    }

    #[test]
    fn cue_serializes_as_a_five_element_array() {
        let cue = Cue(1, 2, 3, 4, 5);
        assert_eq!(serde_json::to_value(cue).expect("cue"), serde_json::json!([1, 2, 3, 4, 5]));
        let decoded: Cue = serde_json::from_value(serde_json::json!([1, 2, 3, 4, 5])).expect("cue");
        assert_eq!(decoded, cue);
    }

    #[test]
    fn manifest_round_trips_through_json() {
        let chapter = chapter("One sentence. Another!");
        let valid = manifest(&chapter);
        let json = serde_json::to_string(&valid).expect("serialize");
        let parsed: Manifest = serde_json::from_str(&json).expect("deserialize");
        assert_eq!(parsed, valid);
        parsed.validate(BOOK_SHA, VOICE).expect("validate");
        parsed.chapters[0].validate_text(&chapter).expect("text");
    }

    #[test]
    fn manifest_defaults_optional_fields() {
        let json = serde_json::json!({
            "version": MANIFEST_VERSION,
            "book_sha256": BOOK_SHA,
            "parser": PARSER,
            "voice": {
                "id": VOICE,
                "model": "piper",
                "voice": "amy",
                "lang": "en",
                "speed": 1.0,
                "licence": "MIT"
            },
            "chapters": [{
                "spine": 0,
                "duration_ms": 0,
                "complete": false,
                "parts": [],
                "block_hashes": [],
                "segments": []
            }]
        });
        let manifest: Manifest = serde_json::from_value(json).expect("deserialize");
        assert_eq!(manifest.voice.attribution, None);
        assert_eq!(manifest.voice.kind, None);
        assert_eq!(manifest.voice.narrator, None);
        assert!(manifest.chapters[0].words.is_empty());
        assert_eq!(manifest.chapters[0].coverage, None);
        manifest.validate(BOOK_SHA, VOICE).expect("validate");
        manifest.chapters[0].validate_text(&Chapter::default()).expect("empty chapter");
    }

    #[test]
    fn rejects_manifest_missing_required_fields() {
        assert!(serde_json::from_str::<Manifest>("{}").is_err());
        let json = serde_json::json!({
            "version": MANIFEST_VERSION,
            "book_sha256": BOOK_SHA,
            "parser": PARSER,
            "voice": serde_json::Value::Null,
            "chapters": []
        });
        assert!(serde_json::from_value::<Manifest>(json).is_err());
    }

    #[test]
    fn rejects_stale_or_foreign_manifests() {
        let chapter = chapter("One sentence.");
        let valid = manifest(&chapter);
        valid.validate(BOOK_SHA, VOICE).expect("valid");
        valid.chapters[0].validate_text(&chapter).expect("text");

        let mut stale = valid.clone();
        stale.book_sha256 = "f".repeat(64);
        assert!(stale.validate(BOOK_SHA, VOICE).is_err());
        assert!(valid.validate(BOOK_SHA, "piper-other").is_err());

        let mut version = valid.clone();
        version.version = MANIFEST_VERSION + 1;
        assert!(version.validate(BOOK_SHA, VOICE).is_err());

        let mut parser = valid.clone();
        parser.parser = "folio-engine/xhtml-0/sentences-1".to_string();
        assert!(parser.validate(BOOK_SHA, VOICE).is_err());

        let mut unsafe_voice = valid.clone();
        unsafe_voice.voice.id = "../amy".to_string();
        assert!(unsafe_voice.validate(BOOK_SHA, "../amy").is_err());

        let mut slow = valid.clone();
        slow.voice.speed = 0.0;
        assert!(slow.validate(BOOK_SHA, VOICE).is_err());
    }

    #[test]
    fn rejects_duplicate_and_unsafe_parts() {
        let chapter = chapter("One sentence.");
        let valid = manifest(&chapter);

        let mut duplicate_chapter = valid.clone();
        let copy = duplicate_chapter.chapters[0].clone();
        duplicate_chapter.chapters.push(copy);
        assert!(duplicate_chapter.validate(BOOK_SHA, VOICE).is_err());

        for name in ["../amy.opus", "/amy.opus", "sub/amy.opus", ".hidden.opus", "amy.opus.", ""] {
            let mut unsafe_part = valid.clone();
            unsafe_part.chapters[0].parts[0].audio = name.to_string();
            assert!(unsafe_part.validate(BOOK_SHA, VOICE).is_err(), "{name:?} should be unsafe");
        }

        let mut bad_digest = valid.clone();
        bad_digest.chapters[0].parts[0].sha256 = "not-a-digest".to_string();
        assert!(bad_digest.validate(BOOK_SHA, VOICE).is_err());

        let mut bad_block = valid.clone();
        bad_block.chapters[0].block_hashes[0] = "not-a-digest".to_string();
        assert!(bad_block.validate(BOOK_SHA, VOICE).is_err());

        let mut duplicate_part = valid.clone();
        let part = duplicate_part.chapters[0].parts[0].clone();
        duplicate_part.chapters[0].parts.push(part);
        assert!(duplicate_part.validate(BOOK_SHA, VOICE).is_err());
    }

    #[test]
    fn rejects_out_of_bounds_and_unplayable_cues() {
        let chapter = chapter("First sentence. Second one!");
        let valid = manifest(&chapter);

        let mut past = valid.clone();
        past.chapters[0].duration_ms = 1;
        assert!(past.validate(BOOK_SHA, VOICE).is_err());

        let mut coverage = valid.clone();
        coverage.chapters[0].coverage = Some(1.5);
        assert!(coverage.validate(BOOK_SHA, VOICE).is_err());

        let mut empty_part = valid.clone();
        empty_part.chapters[0].parts[0].size = 0;
        assert!(empty_part.validate(BOOK_SHA, VOICE).is_err());

        let mut no_duration = valid.clone();
        no_duration.chapters[0].parts[0].duration_ms = 0;
        assert!(no_duration.validate(BOOK_SHA, VOICE).is_err());

        let mut overlapping = valid.clone();
        let duration = overlapping.chapters[0].duration_ms;
        overlapping.chapters[0].parts = vec![
            Part {
                audio: "a.opus".to_string(),
                t0: 0,
                duration_ms: duration,
                size: 1,
                sha256: PART_SHA.to_string(),
            },
            Part {
                audio: "b.opus".to_string(),
                t0: duration / 2,
                duration_ms: duration / 2,
                size: 1,
                sha256: PART_SHA.to_string(),
            },
        ];
        assert!(overlapping.validate(BOOK_SHA, VOICE).is_err());

        let mut cue_past = valid.clone();
        let last = cue_past.chapters[0].segments.len() - 1;
        let duration = cue_past.chapters[0].duration_ms;
        cue_past.chapters[0].segments[last].4 = duration + 1;
        assert!(cue_past.validate(BOOK_SHA, VOICE).is_err());

        // Gaps between parts are allowed: only cues must stay playable.
        let mut gapped = valid.clone();
        let duration = gapped.chapters[0].duration_ms;
        gapped.chapters[0].parts = vec![
            Part {
                audio: "a.opus".to_string(),
                t0: 0,
                duration_ms: 300,
                size: 1,
                sha256: PART_SHA.to_string(),
            },
            Part {
                audio: "b.opus".to_string(),
                t0: 500,
                duration_ms: duration - 500,
                size: 1,
                sha256: PART_SHA.to_string(),
            },
        ];
        gapped.chapters[0].segments = vec![Cue(0, 0, 5, 520, 700)];
        gapped.validate(BOOK_SHA, VOICE).expect("gap between parts is fine");
        gapped.chapters[0].validate_text(&chapter).expect("cue in the second part");

        let mut in_gap = gapped.clone();
        in_gap.chapters[0].segments = vec![Cue(0, 0, 5, 320, 400)];
        assert!(in_gap.validate(BOOK_SHA, VOICE).is_err());
        assert!(in_gap.chapters[0].validate_text(&chapter).is_err());
    }

    #[test]
    fn validate_text_rejects_changed_text_and_bad_ranges() {
        let original = chapter("First sentence. Second one!");
        let valid = timed(&original);
        valid.validate_text(&original).expect("matching text");

        let changed = chapter("First Sentence. Second one!");
        assert!(valid.validate_text(&changed).is_err());

        let mut past_end = valid.clone();
        past_end.segments = vec![Cue(0, 0, 1000, 0, 400)];
        assert!(past_end.validate_text(&original).is_err());

        let mut missing_block = valid.clone();
        missing_block.segments = vec![Cue(9, 0, 1, 0, 400)];
        assert!(missing_block.validate_text(&original).is_err());

        let unicode = chapter("Café. Voilà!");
        let mut unicode_timed = timed(&unicode);
        unicode_timed.segments = vec![Cue(0, 4, 6, 0, 400)];
        assert!(unicode_timed.validate_text(&unicode).is_err(), "cue starts inside é");
        unicode_timed.segments = vec![Cue(0, 0, 5, 0, 400)];
        unicode_timed.validate_text(&unicode).expect("cue ends after é");

        let mut with_words = valid.clone();
        with_words.words = vec![Cue(0, 0, 5, 0, 100), Cue(0, 6, 14, 100, 200)];
        with_words.validate_text(&original).expect("valid word cues");

        let mut bad_word = valid.clone();
        bad_word.words = vec![Cue(0, 0, 999, 0, 400)];
        assert!(bad_word.validate_text(&original).is_err());

        let rule = Chapter { blocks: vec![Block::Rule], anchors: HashMap::new() };
        let mut rule_timed = timed(&rule);
        rule_timed.segments = vec![Cue(0, 0, 1, 0, 1)];
        assert!(rule_timed.validate_text(&rule).is_err(), "cue on a non-text block");
    }

    #[test]
    fn block_hashes_cover_every_block_and_track_text() {
        let image = Block::Image(ImageBlock {
            path: "/images/x.png".to_string(),
            alt: "x".to_string(),
        });
        let chapter = Chapter {
            blocks: vec![text_block("hello"), image.clone(), Block::Rule],
            anchors: HashMap::new(),
        };
        let hashes = block_hashes(&chapter);
        assert_eq!(hashes.len(), 3);
        assert!(
            hashes
                .iter()
                .all(|hash| hash.len() == 64 && hash.bytes().all(|byte| byte.is_ascii_hexdigit()))
        );
        assert_eq!(hashes, block_hashes(&chapter));

        let mut hasher = Sha256::new();
        hasher.update(4u64.to_be_bytes());
        hasher.update(b"text");
        hasher.update(5u64.to_be_bytes());
        hasher.update(b"hello");
        assert_eq!(hashes[0], format!("{:x}", hasher.finalize()));

        let changed = Chapter {
            blocks: vec![text_block("hellO"), image, Block::Rule],
            anchors: HashMap::new(),
        };
        assert_ne!(hashes[0], block_hashes(&changed)[0]);
        assert_ne!(hashes[0], hashes[1]);
        assert_ne!(hashes[1], hashes[2]);
    }

    #[test]
    fn hashes_files() {
        let path = temp_file("sha", b"abc");
        assert_eq!(sha256(&path).expect("sha"), PART_SHA);
        assert!(sha256(&path.with_file_name("missing.bin")).is_err());
        let _ = std::fs::remove_dir_all(path.parent().expect("parent"));
    }
}
