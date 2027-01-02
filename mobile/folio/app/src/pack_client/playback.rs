//! Playback chapter preparation, verified part fetching, and atomic cache publishing.

#[cfg(not(test))]
use super::actor as warm;
use super::Ticket;
#[cfg(target_os = "android")]
use super::types::read_index;
use super::types::{Remote, manifest};
use anyhow::{Result, ensure};
use folio_engine::audio::{self, Manifest};
use std::fs::{self, File};
use std::path::Path;
use std::time::Duration;
use anyhow::{Context, bail};
use folio_engine::audio::{Cue, Part, TimedChapter};
use folio_engine::doc::{Chapter, TextPosition};
use std::io::{Read, Write};
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Instant;

const MAX_PART: u64 = 32 * 1024 * 1024;
const PACK_WAIT: Duration = Duration::from_secs(90);

pub(super) fn enqueue_status(remote: &Remote, voice: &str, spine: usize) -> Result<u16> {
    let url = format!("{}/{voice}/chapter/{spine}", remote.catalogue);
    let response = remote.agent.post(&url).send_empty()?;
    Ok(response.status().as_u16())
}

fn enqueue(remote: &Remote, voice: &str, spine: usize) -> Result<()> {
    let status = enqueue_status(remote, voice, spine)?;
    ensure!(
        (200..300).contains(&status),
        "The audio server replied {}",
        status
    );
    Ok(())
}

pub(super) fn imported(root: &Path, sha: &str, voice: &str) -> PathBuf {
    root.join("audio").join(sha).join(voice)
}

pub(super) fn cache(root: &Path, sha: &str, voice: &str) -> PathBuf {
    root.join("audio-cache").join(sha).join(voice)
}

pub struct Ready {
    pub chapter: TimedChapter,
    pub part: Option<(Part, PathBuf)>,
    pub seek_target: Option<TextPosition>,
}

impl Ready {
    /// Cues in the prepared part, plus the last cue before it in this chapter.
    /// Only the prepared part's audio goes to the player.
    pub fn cues(&self) -> (&[Cue], Option<&Cue>) {
        let Some((part, _)) = &self.part else { return (&[], None) };
        let segments = &self.chapter.segments;
        let start = segments.partition_point(|cue| cue.3 < part.t0);
        let (earlier, remaining) = segments.split_at(start);
        let end_ms = part.t0 + part.duration_ms;
        let len = remaining.partition_point(|cue| cue.3 < end_ms);
        (&remaining[..len], earlier.last())
    }

    pub fn complete(&self) -> bool {
        self.chapter.complete
            && self
                .part
                .as_ref()
                .is_none_or(|(part, _)| part.t0 + part.duration_ms == self.chapter.duration_ms)
    }

    pub fn duration(&self) -> Option<u64> {
        self.part.as_ref()?;
        timeline_duration(&self.chapter)
    }
}

fn timeline_duration(chapter: &TimedChapter) -> Option<u64> {
    let last = chapter.parts.last()?;
    (chapter.complete && !chapter.segments.is_empty() && last.t0 + last.duration_ms == chapter.duration_ms)
        .then_some(chapter.duration_ms)
}

#[derive(Clone, Copy)]
pub enum Start {
    Text(TextPosition),
    Time(u64),
}

pub(super) fn part_at(chapter: &TimedChapter, start: Start) -> Option<(&Part, &Cue)> {
    let segments = &chapter.segments;
    let index = match start {
        Start::Text(from) => segments.partition_point(|cue| (cue.0, cue.2) <= (from.block, from.offset)),
        // Snap to the sentence in progress, including the silence after it.
        // Before the first or past the last cue, stay inside this chapter.
        Start::Time(ms) => segments.partition_point(|cue| cue.3 <= ms).saturating_sub(1),
    };
    let cue = chapter.segments.get(index)?;
    let index = chapter
        .parts
        .partition_point(|part| part.t0 + part.duration_ms <= cue.3);
    Some((chapter.parts.get(index)?, cue))
}

pub(super) fn empty(spine: usize) -> TimedChapter {
    TimedChapter {
        spine,
        duration_ms: 0,
        complete: true,
        parts: Vec::new(),
        block_hashes: Vec::new(),
        segments: Vec::new(),
        words: Vec::new(),
        coverage: None,
    }
}

pub struct Need<'a> {
    pub root: &'a Path,
    pub sha: &'a str,
    pub voice: &'a str,
    pub server: &'a str,
    pub spine: usize,
    pub chapter_count: usize,
    pub text: &'a Chapter,
    pub start: Start,
    pub request: Option<Ticket<'a>>,
}

pub(super) fn matched(need: &Need<'_>, pack: Manifest, dir: &Path, remote: Option<&Remote>) -> Result<Option<Ready>> {
    let narration = pack.voice.kind.as_deref() == Some("narration");
    let by_time = matches!(need.start, Start::Time(_));
    let Some(mut chapter) = pack.chapters.into_iter().find(|chapter| chapter.spine == need.spine) else {
        return Ok((narration && !by_time).then(|| Ready {
            chapter: empty(need.spine),
            part: None,
            seek_target: None,
        }));
    };
    chapter.validate_text(need.text)?;
    // An imported narration is final even if the edition left some text
    // unvoiced. Never wait for generation of the omitted sentences.
    chapter.complete |= narration;
    if by_time && timeline_duration(&chapter).is_none() {
        return Ok(None);
    }
    let Some((part, cue)) = part_at(&chapter, need.start) else {
        return Ok((chapter.complete && !by_time).then_some(Ready { chapter, part: None, seek_target: None }));
    };
    let path = dir.join(&part.audio);
    if !file_matches(&path, part)? {
        let Some(remote) = remote else { return Ok(None) };
        let keep_going = || need.request.is_none_or(Ticket::current);
        let fetch = || fetch_part_checked(remote, need.voice, part, &path, &keep_going);
        let mut fetched = fetch();
        if let Some(request) = need.request
            && fetched.as_ref().is_err_and(|error| error.is::<InterruptedPartBody>())
        {
            // Keep the same cue and cancellation ticket. A network read
            // may be retried once; a bad checksum or local I/O may not.
            request.wait(Duration::from_millis(350))?;
            fetched = if file_matches(&path, part)? { Ok(Fetch::Complete) } else { fetch() };
        }
        if fetched? == Fetch::Stopped {
            bail!("Audio request was superseded");
        }
    }
    let part = part.clone();
    let seek_target = by_time.then_some(TextPosition { block: cue.0, offset: cue.1 });
    Ok(Some(Ready {
        chapter,
        part: Some((part, path)),
        seek_target,
    }))
}

/// A cache-only seek neither waits for a transfer nor queues work on the server.
/// `None` means the caller must retry on the streaming worker.
pub fn prepare(need: Need<'_>, cache_only: bool) -> Result<Option<Ready>> {
    ensure!(need.request.is_none_or(Ticket::current), "Audio request was superseded");
    ensure!(
        audio::valid_id(need.voice) && need.voice != "system",
        "Invalid audio voice"
    );
    // Normal preparation retires warming queued for an older book or
    // voice; a cache-only probe must not change what the worker is doing.
    #[cfg(not(test))]
    if !cache_only {
        warm::focus(need.root, need.sha, need.voice);
    }
    let local = imported(need.root, need.sha, need.voice);
    if local.join("manifest.json").exists() {
        let pack = manifest(&local, need.sha, need.voice).context("Imported audio is stale or unreadable")?;
        if let Some(ready) = matched(&need, pack, &local, None)? {
            return Ok(Some(ready));
        }
        if need.server.is_empty() {
            bail!("This part is not in the imported audio pack")
        }
    }
    let dir = cache(need.root, need.sha, need.voice);
    if let Ok(pack) = manifest(&dir, need.sha, need.voice)
        && let Some(ready) = matched(&need, pack, &dir, None)?
    {
        if !cache_only {
            warm_ahead(&need, &ready);
        }
        return Ok(Some(ready));
    }
    if cache_only {
        return Ok(None);
    }
    ensure!(
        !need.server.is_empty(),
        "This voice has no downloaded audio for this chapter"
    );
    let remote = Remote::new(need.server, need.sha)?;
    let _active = need.request.map(|ticket| ticket.bind(&remote.agent)).transpose()?;
    let url = format!("{}/{}/manifest.json", remote.catalogue, need.voice);
    let mut queued = false;
    let deadline = Instant::now() + PACK_WAIT;
    loop {
        match remote.index(&url) {
            Ok(data) => {
                let pack: Manifest = serde_json::from_slice(&data).context("Invalid audio manifest")?;
                pack.validate(need.sha, need.voice)?;
                ensure!(
                    pack.chapters.iter().all(|chapter| chapter.spine < need.chapter_count),
                    "Audio spine is outside this EPUB"
                );
                let narration = pack.voice.kind.as_deref() == Some("narration");
                if let Some(ready) = matched(&need, pack, &dir, Some(&remote))? {
                    publish(&dir.join("manifest.json"), |file| Ok(file.write_all(&data)?))?;
                    if !queued && !narration && ready.part.is_some() {
                        queue_ahead(&remote, &need);
                    }
                    warm_ahead(&need, &ready);
                    return Ok(Some(ready));
                }
            }
            Err(error)
                if error
                    .downcast_ref::<ureq::Error>()
                    .is_some_and(|error| matches!(error, ureq::Error::StatusCode(404))) => {}
            Err(error) => return Err(error).context("Audio server could not provide the pack"),
        }
        ensure!(!matches!(need.start, Start::Time(_)), "This chapter's timed audio is not available");
        if !queued {
            enqueue(&remote, need.voice, need.spine).context("Could not queue this chapter")?;
            queue_ahead(&remote, &need);
            queued = true;
        }
        ensure!(
            Instant::now() < deadline,
            "Audio is still generating; try Listen again in a moment"
        );
        let delay = Duration::from_secs(2);
        if let Some(request) = need.request {
            request.wait(delay)?;
        } else {
            std::thread::sleep(delay);
        }
    }
}

#[cfg(not(test))]
fn warm_ahead(need: &Need<'_>, ready: &Ready) {
    let Some((part, _)) = &ready.part else { return };
    if need.server.is_empty() {
        return;
    }
    warm::ahead(warm::WarmRequest {
        root: need.root.to_owned(),
        sha: need.sha.to_owned(),
        voice: need.voice.to_owned(),
        server: need.server.to_owned(),
        spine: need.spine,
        after: part.audio.clone(),
        chapter_count: need.chapter_count,
    });
}

#[cfg(test)]
fn warm_ahead(_need: &Need<'_>, _ready: &Ready) {}

fn queue_ahead(remote: &Remote, need: &Need<'_>) {
    for spine in (need.spine + 1)..(need.spine.saturating_add(3).min(need.chapter_count)) {
        if let Err(error) = enqueue(remote, need.voice, spine) {
            log::debug!("Could not queue audio ahead: {error}");
        }
    }
}

pub(super) fn file_matches(path: &Path, part: &Part) -> Result<bool> {
    if !path
        .metadata()
        .is_ok_and(|meta| meta.is_file() && meta.len() == part.size)
        || part.size > MAX_PART
    {
        return Ok(false);
    }
    Ok(audio::sha256(path)? == part.sha256)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Fetch {
    Complete,
    Stopped,
}

#[derive(Debug)]
pub(super) struct InterruptedPartBody;

impl std::fmt::Display for InterruptedPartBody {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Audio part transfer was interrupted")
    }
}

pub(super) fn part_body_error(error: std::io::Error) -> anyhow::Error {
    use std::io::ErrorKind;
    let disconnected = matches!(error.kind(),
        ErrorKind::UnexpectedEof | ErrorKind::ConnectionReset | ErrorKind::ConnectionAborted);
    let error = anyhow::Error::from(ureq::Error::from(error));
    if disconnected { error.context(InterruptedPartBody) } else { error }
}

/// One part, one request, one checksum. `keep_going` is checked between
/// chunks so a cancelled download or an obsolete voice stops promptly.
pub(super) fn fetch_part_checked(
    remote: &Remote,
    voice: &str,
    part: &Part,
    path: &Path,
    keep_going: &dyn Fn() -> bool,
) -> Result<Fetch> {
    ensure!(part.size <= MAX_PART, "Audio part is too large");
    if !keep_going() {
        return Ok(Fetch::Stopped);
    }
    let url = format!("{}/{voice}/{}", remote.catalogue, part.audio);
    let mut response = remote
        .agent
        .get(&url)
        .call()
        .context("Cannot download this audio part")?;
    ensure!(
        response.status() == 200,
        "The audio server replied {}",
        response.status()
    );
    let temp = staging_file(path)?;
    let result = (|| -> Result<Fetch> {
        let mut file = File::options().write(true).create_new(true).open(&temp)?;
        let mut reader = response.body_mut().as_reader().take(part.size + 1);
        let mut buffer = [0u8; 64 * 1024];
        let mut actual = 0u64;
        loop {
            if !keep_going() {
                return Ok(Fetch::Stopped);
            }
            let read = reader.read(&mut buffer).map_err(part_body_error)?;
            if read == 0 {
                break;
            }
            file.write_all(&buffer[..read])?;
            actual = actual.saturating_add(read as u64);
        }
        drop(file);
        ensure!(
            actual == part.size && file_matches(&temp, part)?,
            "Audio part checksum or size mismatch"
        );
        fs::rename(&temp, path)?;
        Ok(Fetch::Complete)
    })();
    if !matches!(result, Ok(Fetch::Complete)) {
        let _ = fs::remove_file(&temp);
    }
    result
}

fn staging_file(path: &Path) -> Result<PathBuf> {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let dir = path.parent().context("Missing audio cache directory")?;
    fs::create_dir_all(dir)?;
    Ok(dir.join(format!(
        ".partial-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    )))
}

pub(super) fn publish(path: &Path, write: impl FnOnce(&mut File) -> Result<()>) -> Result<()> {
    let temp = staging_file(path)?;
    let result = (|| -> Result<()> {
        let mut file = File::options().write(true).create_new(true).open(&temp)?;
        write(&mut file)?;
        drop(file);
        fs::rename(&temp, path)?;
        Ok(())
    })();
    if result.is_err() {
        let _ = fs::remove_file(&temp);
    }
    result
}

/// One bounded-channel actor keeps at most one unplayed audio part in flight.

#[cfg(target_os = "android")]
pub fn import(root: &Path, book_file: &Path, stage: &Path) -> Result<String> {
    let sha = audio::sha256(book_file)?;
    let pack: Manifest = serde_json::from_slice(&read_index(&stage.join("manifest.json"))?)?;
    let voice = pack.voice.id.clone();
    ensure!(voice != "system", "The Android voice is not an audio pack");
    pack.validate(&sha, &voice)?;
    let book = folio_engine::book::Book::open(book_file)?;
    for chapter in &pack.chapters {
        chapter.validate_text(&book.chapter(chapter.spine, true)?)?;
        for part in &chapter.parts {
            ensure!(
                file_matches(&stage.join(&part.audio), part)?,
                "Missing or changed part {}",
                part.audio
            );
        }
    }
    let dest = imported(root, &sha, &voice);
    ensure!(!dest.exists(), "This voice pack is already imported");
    fs::create_dir_all(dest.parent().context("Missing audio directory")?)?;
    fs::rename(stage, dest)?;
    Ok(voice)
}
