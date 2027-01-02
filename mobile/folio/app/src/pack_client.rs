//! Opt-in audio pack discovery, validation and caching. No EPUB bytes leave the app.

use std::fs::{self, File};
use std::io::Read;
use std::path::Path;
use std::time::Duration;

use anyhow::{Result, anyhow, ensure};
use folio_engine::audio::{self, Manifest};
use serde::{Deserialize, Serialize};

const MAX_INDEX: u64 = 16 * 1024 * 1024;
const OFFLINE_MARKER: &str = "offline.json";
const OFFLINE_VERSION: u32 = 1;

mod request;
#[cfg(target_os = "android")]
pub(crate) use request::RequestLane;
pub(crate) use request::Ticket;

/// A per-book budget for explicitly downloaded audio. Streaming cache may grow
/// past this over time, but "Download for offline" stops at the budget instead
/// of filling the phone.
pub const MAX_OFFLINE_BYTES: u64 = 512 * 1024 * 1024;
pub const MAX_OFFLINE_PARTS: usize = 2048;

#[cfg(target_os = "android")]
pub use playback::import;
#[cfg(any(target_os = "android", test))]
pub use playback::{Need, Start, prepare};
pub use playback::offline::remove;
pub use playback::offline::{DownloadProgress, download};

/// Use the HTTP error type, not a bare I/O error that could come from the EPUB or cache.
#[cfg(any(target_os = "android", test))]
pub(crate) fn playback_transport_interrupted(error: &anyhow::Error) -> bool {
    use std::io::ErrorKind;
    use ureq::Error as HttpError;

    error.is::<playback::InterruptedPartBody>() || match error.downcast_ref::<HttpError>() {
        Some(HttpError::Timeout(_) | HttpError::HostNotFound | HttpError::ConnectionFailed) => true,
        Some(HttpError::Io(error)) => matches!(error.kind(),
            ErrorKind::ConnectionRefused | ErrorKind::ConnectionReset | ErrorKind::ConnectionAborted
            | ErrorKind::NotConnected | ErrorKind::BrokenPipe | ErrorKind::TimedOut | ErrorKind::UnexpectedEof
            | ErrorKind::NetworkDown | ErrorKind::NetworkUnreachable | ErrorKind::HostUnreachable),
        _ => false,
    }
}

#[derive(Clone, Debug, Deserialize, Default)]
pub struct VoiceChoice {
    pub id: String,
    pub label: String,
    pub status: String,
    #[serde(default)]
    pub licence: String,
    #[serde(default)]
    pub attribution: String,
    #[serde(default)]
    pub chapter_coverage: Option<u8>,
    #[serde(default)]
    pub kind: Option<String>,
    /// Bytes of this voice's parts already on this device.
    #[serde(default)]
    pub bytes: u64,
    /// Number of this voice's parts already on this device.
    #[serde(default)]
    pub parts: usize,
    /// An imported pack is final and is never removed by cache controls.
    #[serde(default)]
    pub imported: bool,
    /// Streaming or explicitly downloaded cache owned by this app.
    #[serde(default)]
    pub removable: bool,
    /// An explicit "Download for offline" has verified every part it planned.
    #[serde(default)]
    pub offline: bool,
}

#[derive(Clone, Debug)]
pub struct Voices {
    pub choices: Vec<VoiceChoice>,
    pub problem: Option<String>,
}

struct Remote {
    agent: ureq::Agent,
    catalogue: String,
}

impl Remote {
    fn new(address: &str, sha: &str) -> Result<Self> {
        let base = folio_engine::bookshelf::address(address)
            .map_err(|error| anyhow!(error))?
            .base;
        let base = base.trim_end_matches("/folio/audio");
        let agent = ureq::Agent::config_builder()
            .max_redirects(0)
            .timeout_global(Some(Duration::from_secs(20)))
            .build()
            .into();
        Ok(Self {
            agent,
            catalogue: format!("{base}/folio/audio/{sha}"),
        })
    }

    fn index(&self, url: &str) -> Result<Vec<u8>> {
        let mut response = self.agent.get(url).call()?;
        ensure!(
            response.status().is_success(),
            "The audio server replied {}",
            response.status()
        );
        let mut data = Vec::new();
        response
            .body_mut()
            .as_reader()
            .take(MAX_INDEX + 1)
            .read_to_end(&mut data)
            .map_err(ureq::Error::from)?;
        ensure!(data.len() as u64 <= MAX_INDEX, "Audio index is too large");
        Ok(data)
    }
}

fn read_index(path: &Path) -> Result<Vec<u8>> {
    let mut data = Vec::new();
    File::open(path)?.take(MAX_INDEX + 1).read_to_end(&mut data)?;
    ensure!(data.len() as u64 <= MAX_INDEX, "Audio index is too large");
    Ok(data)
}

fn manifest(dir: &Path, sha: &str, voice: &str) -> Result<Manifest> {
    let result: Manifest = serde_json::from_slice(&read_index(&dir.join("manifest.json"))?)?;
    result.validate(sha, voice)?;
    Ok(result)
}

/// Marker written only by "Download for offline". Imported packs never have
/// one, so cache removal can never confuse the two.
#[derive(Clone, Debug, Deserialize, Serialize)]
struct OfflineMarker {
    version: u32,
    book_sha256: String,
    voice: String,
    complete: bool,
}

fn read_marker(dir: &Path, sha: &str, voice: &str) -> Option<OfflineMarker> {
    let marker: OfflineMarker = serde_json::from_slice(&fs::read(dir.join(OFFLINE_MARKER)).ok()?).ok()?;
    (marker.version == OFFLINE_VERSION
        && marker.book_sha256.eq_ignore_ascii_case(sha)
        && marker.voice == voice)
        .then_some(marker)
}

/// Parts present by size, without hashing every file in the panel.
fn on_device(dir: &Path, pack: &Manifest) -> (usize, u64) {
    let mut parts = 0usize;
    let mut bytes = 0u64;
    for part in pack.chapters.iter().flat_map(|chapter| &chapter.parts) {
        if let Ok(meta) = dir.join(&part.audio).metadata()
            && meta.is_file()
            && meta.len() == part.size
        {
            parts += 1;
            bytes = bytes.saturating_add(meta.len());
        }
    }
    (parts, bytes)
}

fn expected_parts(pack: &Manifest) -> usize {
    pack.chapters.iter().map(|chapter| chapter.parts.len()).sum()
}

pub fn voices(root: &Path, file: &Path, server: &str, spine: usize) -> Result<Voices> {
    let sha = audio::sha256(file)?;
    let mut choices = vec![VoiceChoice {
        id: "system".into(),
        label: "Android voice".into(),
        status: "on device".into(),
        licence: String::new(),
        attribution: String::new(),
        chapter_coverage: None,
        ..VoiceChoice::default()
    }];
    let mut problem = None;
    if !server.is_empty() {
        #[derive(Deserialize)]
        struct Catalogue {
            voices: Vec<VoiceChoice>,
        }
        let discover = || -> Result<Catalogue> {
            let remote = Remote::new(server, &sha)?;
            Ok(serde_json::from_slice(
                &remote.index(&format!("{}/voices", remote.catalogue))?,
            )?)
        };
        match discover() {
            Ok(data) => choices.extend(
                data.voices
                    .into_iter()
                    .filter(|voice| audio::valid_id(&voice.id) && voice.id != "system")
                    .take(64),
            ),
            Err(error) => problem = Some(format!("Audio server: {error}")),
        }
    }
    for folder in ["audio-cache", "audio"] {
        let Ok(dirs) = fs::read_dir(root.join(folder).join(&sha)) else {
            continue;
        };
        for dir in dirs.flatten().take(64) {
            let Some(id) = dir.file_name().to_str().map(str::to_owned) else {
                continue;
            };
            if id == "system" || !audio::valid_id(&id) || !dir.file_type().is_ok_and(|kind| kind.is_dir()) {
                continue;
            }
            let Ok(pack) = manifest(&dir.path(), &sha, &id) else {
                continue;
            };
            let imported = folder == "audio";
            let (parts, bytes) = on_device(&dir.path(), &pack);
            let marker = (!imported)
                .then(|| read_marker(&dir.path(), &sha, &id))
                .flatten();
            let offline = marker
                .as_ref()
                .is_some_and(|marker| marker.complete && parts == expected_parts(&pack));
            let status = if imported {
                "imported"
            } else if offline {
                "downloaded for offline"
            } else if marker.is_some() {
                "download incomplete"
            } else {
                "cached in part"
            };
            let label = format!("{} · {}", pack.voice.model, pack.voice.voice);
            let chapter_coverage = (pack.voice.kind.as_deref() == Some("narration")).then(|| {
                (pack
                    .chapters
                    .iter()
                    .find(|chapter| chapter.spine == spine)
                    .and_then(|chapter| chapter.coverage)
                    .unwrap_or(0.0)
                    * 100.0)
                    .round() as u8
            });
            choices.retain(|choice| choice.id != id);
            choices.push(VoiceChoice {
                id,
                label,
                status: status.into(),
                licence: pack.voice.licence,
                attribution: pack.voice.attribution.unwrap_or_default(),
                chapter_coverage,
                kind: pack.voice.kind,
                bytes,
                parts,
                imported,
                removable: !imported,
                offline,
            });
        }
    }
    Ok(Voices { choices, problem })
}

mod playback {
    use super::*;
    use anyhow::{Context, bail};
    use folio_engine::audio::{Cue, Part, TimedChapter};
    use folio_engine::doc::{Chapter, TextPosition};
    use std::io::{Read, Write};
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicU64, Ordering};
    use std::time::Instant;

    const MAX_PART: u64 = 32 * 1024 * 1024;
    const PACK_WAIT: Duration = Duration::from_secs(90);

    fn enqueue_status(remote: &Remote, voice: &str, spine: usize) -> Result<u16> {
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

    fn imported(root: &Path, sha: &str, voice: &str) -> PathBuf {
        root.join("audio").join(sha).join(voice)
    }

    fn cache(root: &Path, sha: &str, voice: &str) -> PathBuf {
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

    fn part_at(chapter: &TimedChapter, start: Start) -> Option<(&Part, &Cue)> {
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

    fn empty(spine: usize) -> TimedChapter {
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

    fn matched(need: &Need<'_>, pack: Manifest, dir: &Path, remote: Option<&Remote>) -> Result<Option<Ready>> {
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

    fn file_matches(path: &Path, part: &Part) -> Result<bool> {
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
    enum Fetch {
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

    fn part_body_error(error: std::io::Error) -> anyhow::Error {
        use std::io::ErrorKind;
        let disconnected = matches!(error.kind(),
            ErrorKind::UnexpectedEof | ErrorKind::ConnectionReset | ErrorKind::ConnectionAborted);
        let error = anyhow::Error::from(ureq::Error::from(error));
        if disconnected { error.context(InterruptedPartBody) } else { error }
    }

    /// One part, one request, one checksum. `keep_going` is checked between
    /// chunks so a cancelled download or an obsolete voice stops promptly.
    fn fetch_part_checked(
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

    fn publish(path: &Path, write: impl FnOnce(&mut File) -> Result<()>) -> Result<()> {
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
    /// Requests dedupe on the exact generation, cap the pending queue with
    /// latest-wins semantics, and a new book or voice immediately retires queued
    /// work and stops an obsolete transfer between chunks.
    #[cfg_attr(test, allow(dead_code))]
    pub(super) mod warm {
        use super::{
            Fetch, Remote, cache, fetch_part_checked, file_matches, manifest, publish,
        };
        use anyhow::Result;
        use folio_engine::audio::{Manifest, Part, TimedChapter};
        use std::collections::{HashSet, VecDeque};
        use std::io::Write;
        use std::path::{Path, PathBuf};
        use std::sync::atomic::{AtomicU64, Ordering};
        use std::sync::{Arc, LazyLock, Mutex, mpsc};

        pub(super) const MAX_QUEUED: usize = 8;
        const CHANNEL_CAPACITY: usize = MAX_QUEUED * 2;

        #[derive(Clone, Debug, PartialEq, Eq, Hash)]
        struct Key {
            root: PathBuf,
            sha: String,
            voice: String,
            spine: usize,
            after: String,
        }

        #[derive(Clone, Debug, PartialEq, Eq)]
        struct Scope {
            root: PathBuf,
            sha: String,
            voice: String,
        }

        #[derive(Clone, Debug)]
        pub(super) struct WarmRequest {
            pub root: PathBuf,
            pub sha: String,
            pub voice: String,
            pub server: String,
            pub spine: usize,
            pub after: String,
            pub chapter_count: usize,
        }

        impl WarmRequest {
            fn key(&self) -> Key {
                Key {
                    root: self.root.clone(),
                    sha: self.sha.clone(),
                    voice: self.voice.clone(),
                    spine: self.spine,
                    after: self.after.clone(),
                }
            }

            fn scope(&self) -> Scope {
                Scope {
                    root: self.root.clone(),
                    sha: self.sha.clone(),
                    voice: self.voice.clone(),
                }
            }
        }

        /// Tracks the active `(root, sha, voice)` focus so an in-flight chunked
        /// download stops immediately on scope change without waiting for the
        /// actor loop to drain its channel.
        #[derive(Default)]
        pub(super) struct ScopeTracker {
            generation: AtomicU64,
            scope: Mutex<Option<Scope>>,
        }

        impl ScopeTracker {
            fn set_focus(&self, scope: Scope) -> bool {
                let mut guard = self
                    .scope
                    .lock()
                    .unwrap_or_else(|poisoned| poisoned.into_inner());
                let changed = guard.as_ref() != Some(&scope);
                if changed {
                    *guard = Some(scope);
                    self.generation.fetch_add(1, Ordering::Release);
                }
                changed
            }

            fn ensure_scope(&self, scope: Scope) -> bool {
                let mut guard = self
                    .scope
                    .lock()
                    .unwrap_or_else(|poisoned| poisoned.into_inner());
                match guard.as_ref() {
                    Some(current) if *current != scope => false,
                    Some(_) => true,
                    None => {
                        *guard = Some(scope);
                        self.generation.fetch_add(1, Ordering::Release);
                        true
                    }
                }
            }

            pub(super) fn is_current(&self, job: &WarmRequest) -> bool {
                let guard = self
                    .scope
                    .lock()
                    .unwrap_or_else(|poisoned| poisoned.into_inner());
                guard.as_ref().is_some_and(|scope| {
                    scope.root == job.root && scope.sha == job.sha && scope.voice == job.voice
                })
            }

            fn matches_scope(&self, job: &WarmRequest) -> bool {
                self.is_current(job)
            }
        }

        enum WarmCommand {
            Focus,
            Ahead(WarmRequest),
        }

        /// Bounded single-worker actor for background audio pack warming.
        pub(super) struct PackClientActor {
            tx: mpsc::SyncSender<WarmCommand>,
            tracker: Arc<ScopeTracker>,
        }

        impl PackClientActor {
            fn spawn() -> Self {
                Self::spawn_with_handler("folio-audio-warm", |job, tracker| {
                    if let Err(error) = warm_one(job, tracker) {
                        log::debug!("Could not warm audio ahead: {error}");
                    }
                })
            }

            pub(super) fn spawn_with_handler<F>(name: &str, mut handler: F) -> Self
            where
                F: FnMut(&WarmRequest, &ScopeTracker) + Send + 'static,
            {
                let (tx, rx) = mpsc::sync_channel::<WarmCommand>(CHANNEL_CAPACITY);
                let tracker = Arc::new(ScopeTracker::default());
                let worker_tracker = tracker.clone();
                if let Err(error) = std::thread::Builder::new()
                    .name(name.into())
                    .spawn(move || {
                        let mut queue: VecDeque<WarmRequest> = VecDeque::new();
                        let mut queued_keys: HashSet<Key> = HashSet::new();
                        let ingest = |cmd: WarmCommand,
                                      queue: &mut VecDeque<WarmRequest>,
                                      queued_keys: &mut HashSet<Key>,
                                      tracker: &ScopeTracker| {
                            match cmd {
                                WarmCommand::Focus => {
                                    queue.retain(|item| tracker.matches_scope(item));
                                    queued_keys.clear();
                                    for item in queue.iter() {
                                        queued_keys.insert(item.key());
                                    }
                                }
                                WarmCommand::Ahead(request) => {
                                    if !tracker.matches_scope(&request) {
                                        return;
                                    }
                                    let key = request.key();
                                    if queued_keys.contains(&key) {
                                        return;
                                    }
                                    // Bounded latest-wins queue: evict the oldest
                                    // queued request when full.
                                    while queue.len() >= MAX_QUEUED {
                                        if let Some(evicted) = queue.pop_front() {
                                            queued_keys.remove(&evicted.key());
                                        }
                                    }
                                    queued_keys.insert(key);
                                    queue.push_back(request);
                                }
                            }
                        };

                        while let Ok(first) = rx.recv() {
                            ingest(first, &mut queue, &mut queued_keys, &worker_tracker);
                            while let Ok(cmd) = rx.try_recv() {
                                ingest(cmd, &mut queue, &mut queued_keys, &worker_tracker);
                            }
                            while let Some(job) = queue.pop_front() {
                                queued_keys.remove(&job.key());
                                // Drain any newly arrived focus/ahead commands before
                                // starting the next network transfer.
                                while let Ok(cmd) = rx.try_recv() {
                                    ingest(cmd, &mut queue, &mut queued_keys, &worker_tracker);
                                }
                                if worker_tracker.is_current(&job) {
                                    handler(&job, &worker_tracker);
                                }
                            }
                        }
                    })
                {
                    log::warn!("Could not start the audio warming actor: {error}");
                }
                Self { tx, tracker }
            }

            pub(super) fn focus(&self, root: &Path, sha: &str, voice: &str) {
                let scope = Scope {
                    root: root.to_owned(),
                    sha: sha.to_owned(),
                    voice: voice.to_owned(),
                };
                if self.tracker.set_focus(scope) {
                    let _ = self.tx.try_send(WarmCommand::Focus);
                }
            }

            pub(super) fn ahead(&self, request: WarmRequest) {
                if request.server.is_empty() {
                    return;
                }
                if !self.tracker.ensure_scope(request.scope()) {
                    return;
                }
                let _ = self.tx.try_send(WarmCommand::Ahead(request));
            }
        }

        static ACTOR: LazyLock<PackClientActor> = LazyLock::new(PackClientActor::spawn);

        pub(super) fn focus(root: &Path, sha: &str, voice: &str) {
            ACTOR.focus(root, sha, voice);
        }

        pub(super) fn ahead(request: WarmRequest) {
            ACTOR.ahead(request);
        }

        /// The next part after `after`, crossing into later playable chapters.
        fn next_part<'a>(
            pack: &'a Manifest,
            spine: usize,
            after: &str,
        ) -> Option<&'a Part> {
            let mut chapters: Vec<&TimedChapter> = pack
                .chapters
                .iter()
                .filter(|chapter| chapter.spine >= spine)
                .collect();
            chapters.sort_by_key(|chapter| chapter.spine);
            for chapter in chapters {
                let start = if chapter.spine == spine {
                    match chapter.parts.iter().position(|part| part.audio == after) {
                        Some(index) => index + 1,
                        None => return None,
                    }
                } else {
                    0
                };
                if let Some(part) = chapter.parts.get(start) {
                    return Some(part);
                }
            }
            None
        }

        fn refresh(job: &WarmRequest, remote: &Remote, dir: &Path) -> Option<Manifest> {
            let url = format!("{}/{}/manifest.json", remote.catalogue, job.voice);
            if let Ok(data) = remote.index(&url)
                && let Ok(pack) = serde_json::from_slice::<Manifest>(&data)
                && pack.validate(&job.sha, &job.voice).is_ok()
                && pack
                    .chapters
                    .iter()
                    .all(|chapter| chapter.spine < job.chapter_count)
            {
                if let Err(error) =
                    publish(&dir.join("manifest.json"), |file| Ok(file.write_all(&data)?))
                {
                    log::debug!("Could not cache the audio manifest: {error}");
                }
                return Some(pack);
            }
            manifest(dir, &job.sha, &job.voice).ok()
        }

        fn warm_one(job: &WarmRequest, tracker: &ScopeTracker) -> Result<()> {
            let dir = cache(&job.root, &job.sha, &job.voice);
            // A cached part ahead is already the buffer. Do not touch the
            // server just because a server happens to be configured.
            let cached = manifest(&dir, &job.sha, &job.voice).ok();
            if let Some(pack) = &cached
                && let Some(part) = next_part(pack, job.spine, &job.after)
                && file_matches(&dir.join(&part.audio), part).unwrap_or(false)
            {
                return Ok(());
            }
            let remote = Remote::new(&job.server, &job.sha)?;
            let pack = refresh(job, &remote, &dir)
                .or(cached)
                .ok_or_else(|| anyhow::anyhow!("No audio manifest to warm from"))?;
            let Some(part) = next_part(&pack, job.spine, &job.after) else {
                return Ok(());
            };
            let path = dir.join(&part.audio);
            if file_matches(&path, part)? {
                return Ok(());
            }
            let keep_going = || tracker.is_current(job);
            if keep_going() {
                match fetch_part_checked(&remote, &job.voice, part, &path, &keep_going)? {
                    Fetch::Complete => {}
                    Fetch::Stopped => {}
                }
            }
            Ok(())
        }

        #[cfg(test)]
        pub(super) fn run_now(
            root: &Path,
            sha: &str,
            voice: &str,
            server: &str,
            spine: usize,
            after: &str,
            chapter_count: usize,
        ) -> Result<()> {
            let tracker = ScopeTracker::default();
            tracker.set_focus(Scope {
                root: root.to_owned(),
                sha: sha.to_owned(),
                voice: voice.to_owned(),
            });
            warm_one(
                &WarmRequest {
                    root: root.to_owned(),
                    sha: sha.to_owned(),
                    voice: voice.to_owned(),
                    server: server.to_owned(),
                    spine,
                    after: after.to_owned(),
                    chapter_count,
                },
                &tracker,
            )
        }
    }

    /// Explicit "Download for offline". One job at a time, one part at a time,
    /// verified against the manifest and the current edition. A partial run
    /// resumes from the parts already on disk and never calls a partial pack
    /// complete.
    pub mod offline {
        use super::{
            Fetch, Remote, cache, enqueue_status, fetch_part_checked, file_matches, manifest,
            publish,
        };
        use crate::pack_client::{
            MAX_OFFLINE_BYTES, MAX_OFFLINE_PARTS, OFFLINE_MARKER, OFFLINE_VERSION, OfflineMarker,
            read_marker,
        };
        use anyhow::{Context, Result, bail, ensure};
        use folio_engine::audio::{self, Manifest, Part, TimedChapter};
        use std::collections::HashSet;
        use std::fs;
        use std::io::Write;
        use std::path::Path;
        use std::sync::atomic::{AtomicBool, Ordering};
        use std::sync::{Arc, Mutex, MutexGuard};
        use std::time::{Duration, Instant};

        pub const MAX_OFFLINE_TIME: Duration = Duration::from_secs(30 * 60);
        const POLL: Duration = Duration::from_secs(2);
        const STALL: Duration = Duration::from_secs(5 * 60);
        const REPORT_EVERY: Duration = Duration::from_millis(300);

        #[derive(Clone, Debug, Default, PartialEq, Eq)]
        pub struct DownloadProgress {
            pub parts_present: usize,
            pub parts_total: usize,
            pub bytes_present: u64,
            pub bytes_total: u64,
            /// Parts transferred by this run, not the parts already on disk.
            pub parts_saved: usize,
            pub bytes_saved: u64,
            pub complete: bool,
            pub truncated: bool,
            pub cancelled: bool,
            pub note: String,
        }

        struct Active {
            sha: String,
            voice: String,
            cancel: Arc<AtomicBool>,
        }

        /// Bounded single-concurrency coordinator for offline pack downloads
        /// and cache removal, replacing scattered `ACTIVE`/`RUN` globals.
        pub(super) struct OfflineDownloadCoordinator {
            active: Mutex<Option<Active>>,
            run: Mutex<()>,
        }

        impl OfflineDownloadCoordinator {
            pub(super) const fn new() -> Self {
                Self {
                    active: Mutex::new(None),
                    run: Mutex::new(()),
                }
            }

            /// Cancels any previous offline download, waits for its turn on the
            /// single execution slot, and registers this run until the permit drops.
            pub(super) fn acquire<'a>(
                &'a self,
                sha: &str,
                voice: &str,
                cancel: &Arc<AtomicBool>,
            ) -> OfflinePermit<'a> {
                {
                    let mut slot = self
                        .active
                        .lock()
                        .unwrap_or_else(|poisoned| poisoned.into_inner());
                    if let Some(previous) = slot.take() {
                        previous.cancel.store(true, Ordering::Relaxed);
                    }
                }
                let run = self
                    .run
                    .lock()
                    .unwrap_or_else(|poisoned| poisoned.into_inner());
                {
                    let mut slot = self
                        .active
                        .lock()
                        .unwrap_or_else(|poisoned| poisoned.into_inner());
                    *slot = Some(Active {
                        sha: sha.to_owned(),
                        voice: voice.to_owned(),
                        cancel: cancel.clone(),
                    });
                }
                OfflinePermit {
                    coordinator: self,
                    _run: run,
                    sha: sha.to_owned(),
                    voice: voice.to_owned(),
                    cancel: cancel.clone(),
                }
            }

            /// Cancels any active download matching `(sha, voice)` and waits for
            /// the exclusive execution slot before removing files on disk.
            pub(super) fn acquire_for_removal(&self, sha: &str, voice: &str) -> MutexGuard<'_, ()> {
                {
                    let slot = self
                        .active
                        .lock()
                        .unwrap_or_else(|poisoned| poisoned.into_inner());
                    if let Some(active) = slot
                        .as_ref()
                        .filter(|active| active.sha == sha && active.voice == voice)
                    {
                        active.cancel.store(true, Ordering::Relaxed);
                    }
                }
                self.run
                    .lock()
                    .unwrap_or_else(|poisoned| poisoned.into_inner())
            }
        }

        pub(super) struct OfflinePermit<'a> {
            coordinator: &'a OfflineDownloadCoordinator,
            _run: MutexGuard<'a, ()>,
            sha: String,
            voice: String,
            cancel: Arc<AtomicBool>,
        }

        impl Drop for OfflinePermit<'_> {
            fn drop(&mut self) {
                let mut slot = self
                    .coordinator
                    .active
                    .lock()
                    .unwrap_or_else(|poisoned| poisoned.into_inner());
                if slot.as_ref().is_some_and(|active| {
                    active.sha == self.sha
                        && active.voice == self.voice
                        && Arc::ptr_eq(&active.cancel, &self.cancel)
                }) {
                    *slot = None;
                }
            }
        }

        static OFFLINE: OfflineDownloadCoordinator = OfflineDownloadCoordinator::new();

        fn missing(error: &anyhow::Error) -> bool {
            error
                .downcast_ref::<ureq::Error>()
                .is_some_and(|error| matches!(error, ureq::Error::StatusCode(404)))
        }

        fn fetch_manifest(
            remote: &Remote,
            dir: &Path,
            sha: &str,
            voice: &str,
            chapter_count: usize,
        ) -> Result<Option<Manifest>> {
            let url = format!("{}/{voice}/manifest.json", remote.catalogue);
            match remote.index(&url) {
                Ok(data) => {
                    let pack: Manifest =
                        serde_json::from_slice(&data).context("Invalid audio manifest")?;
                    pack.validate(sha, voice)?;
                    ensure!(
                        pack.chapters
                            .iter()
                            .all(|chapter| chapter.spine < chapter_count),
                        "Audio spine is outside this EPUB"
                    );
                    let path = dir.join("manifest.json");
                    let changed = fs::read(&path).map_or(true, |old| old != data);
                    if changed {
                        publish(&path, |file| Ok(file.write_all(&data)?))?;
                    }
                    Ok(Some(pack))
                }
                Err(error) if missing(&error) => Ok(None),
                Err(error) => Err(error).context("Audio server could not provide the pack"),
            }
        }

        fn write_marker(
            dir: &Path,
            sha: &str,
            voice: &str,
            complete: bool,
        ) -> Result<()> {
            let marker = OfflineMarker {
                version: OFFLINE_VERSION,
                book_sha256: sha.to_owned(),
                voice: voice.to_owned(),
                complete,
            };
            let data = serde_json::to_vec(&marker)?;
            publish(&dir.join(OFFLINE_MARKER), |file| Ok(file.write_all(&data)?))
        }

        fn dir_bytes(dir: &Path) -> u64 {
            let Ok(entries) = fs::read_dir(dir) else {
                return 0;
            };
            entries
                .flatten()
                .filter_map(|entry| entry.metadata().ok())
                .filter(|meta| meta.is_file())
                .map(|meta| meta.len())
                .fold(0u64, u64::saturating_add)
        }

        fn present_on_disk(dir: &Path, part: &Part, verified: &HashSet<String>) -> bool {
            verified.contains(&part.audio)
                && dir
                    .join(&part.audio)
                    .metadata()
                    .is_ok_and(|meta| meta.is_file() && meta.len() == part.size)
        }

        fn chapters(pack: &Manifest) -> Vec<&TimedChapter> {
            let mut chapters: Vec<&TimedChapter> = pack.chapters.iter().collect();
            chapters.sort_by_key(|chapter| chapter.spine);
            chapters
        }

        fn manifest_present(
            dir: &Path,
            pack: &Manifest,
            verified: &HashSet<String>,
        ) -> (usize, u64) {
            let mut parts = 0usize;
            let mut bytes = 0u64;
            for part in chapters(pack).into_iter().flat_map(|chapter| &chapter.parts) {
                if present_on_disk(dir, part, verified) {
                    parts += 1;
                    bytes = bytes.saturating_add(part.size);
                }
            }
            (parts, bytes)
        }

        fn structure_complete(
            dir: &Path,
            pack: &Manifest,
            verified: &HashSet<String>,
            chapter_count: usize,
        ) -> bool {
            if pack.voice.kind.as_deref() == Some("narration") {
                // Narration import publishes only the chapters it voiced. An
                // absent spine is an unvoiced omission, not a pending chapter.
                return true;
            }
            let mut seen = HashSet::new();
            for chapter in &pack.chapters {
                if chapter.spine >= chapter_count || !chapter.complete {
                    return false;
                }
                if !chapter
                    .parts
                    .iter()
                    .all(|part| present_on_disk(dir, part, verified))
                {
                    return false;
                }
                seen.insert(chapter.spine);
            }
            (0..chapter_count).all(|spine| seen.contains(&spine))
        }

        fn missing_chapters(
            dir: &Path,
            pack: &Manifest,
            verified: &HashSet<String>,
            chapter_count: usize,
        ) -> Vec<usize> {
            let mut done = HashSet::new();
            for chapter in &pack.chapters {
                if chapter.complete
                    && chapter
                        .parts
                        .iter()
                        .all(|part| present_on_disk(dir, part, verified))
                {
                    done.insert(chapter.spine);
                }
            }
            (0..chapter_count)
                .filter(|spine| !done.contains(spine))
                .take(2)
                .collect()
        }

        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        enum Queued {
            Accepted,
            Busy,
            Unavailable,
        }

        fn queue_chapters(remote: &Remote, voice: &str, spines: &[usize]) -> Result<Queued> {
            let mut accepted = false;
            for &spine in spines {
                match enqueue_status(remote, voice, spine) {
                    Ok(status) if (200..300).contains(&status) => accepted = true,
                    Ok(409) => return Ok(Queued::Unavailable),
                    Ok(429) => {}
                    Ok(404) => bail!("The audio server no longer knows this voice"),
                    Ok(status) => log::debug!("Server did not queue chapter {spine}: {status}"),
                    Err(error) => return Err(error).context("Could not queue narration"),
                }
            }
            Ok(if accepted {
                Queued::Accepted
            } else {
                Queued::Busy
            })
        }

        fn sleep_cancellable(cancel: &AtomicBool, duration: Duration) {
            let mut remaining = duration;
            while !remaining.is_zero() {
                if cancel.load(Ordering::Relaxed) {
                    return;
                }
                let step = remaining.min(Duration::from_millis(200));
                std::thread::sleep(step);
                remaining = remaining.saturating_sub(step);
            }
        }

        struct Scan {
            cancelled: bool,
            truncated: bool,
        }

        fn scan_parts(
            remote: &Remote,
            dir: &Path,
            voice: &str,
            pack: &Manifest,
            cancel: &AtomicBool,
            verified: &mut HashSet<String>,
            disk_used: &mut u64,
            saved_parts: &mut usize,
            saved_bytes: &mut u64,
            progress: &mut DownloadProgress,
            emit: &mut dyn FnMut(&DownloadProgress, bool),
        ) -> Result<Scan> {
            let ordered = chapters(pack);
            let total = ordered.iter().map(|chapter| chapter.parts.len()).sum::<usize>();
            let total_bytes = ordered
                .iter()
                .flat_map(|chapter| &chapter.parts)
                .map(|part| part.size)
                .fold(0u64, u64::saturating_add);
            let (present, present_bytes) = manifest_present(dir, pack, verified);
            progress.parts_total = total;
            progress.bytes_total = total_bytes;
            progress.parts_present = present;
            progress.bytes_present = present_bytes;
            progress.parts_saved = *saved_parts;
            progress.bytes_saved = *saved_bytes;
            if total > MAX_OFFLINE_PARTS {
                progress.truncated = true;
            }
            let mut processed = 0usize;
            for chapter in ordered {
                for part in &chapter.parts {
                    if processed >= MAX_OFFLINE_PARTS {
                        progress.truncated = true;
                        return Ok(Scan {
                            cancelled: false,
                            truncated: true,
                        });
                    }
                    processed += 1;
                    if cancel.load(Ordering::Relaxed) {
                        return Ok(Scan {
                            cancelled: true,
                            truncated: progress.truncated,
                        });
                    }
                    if present_on_disk(dir, part, verified) {
                        continue;
                    }
                    let path = dir.join(&part.audio);
                    if file_matches(&path, part).unwrap_or(false) {
                        verified.insert(part.audio.clone());
                        progress.parts_present += 1;
                        progress.bytes_present =
                            progress.bytes_present.saturating_add(part.size);
                        emit(progress, true);
                        continue;
                    }
                    let previous = path.metadata().map_or(0, |meta| meta.len());
                    if disk_used
                        .saturating_sub(previous)
                        .saturating_add(part.size)
                        > MAX_OFFLINE_BYTES
                    {
                        progress.truncated = true;
                        return Ok(Scan {
                            cancelled: false,
                            truncated: true,
                        });
                    }
                    let keep_going = || !cancel.load(Ordering::Relaxed);
                    match fetch_part_checked(remote, voice, part, &path, &keep_going)? {
                        Fetch::Complete => {}
                        Fetch::Stopped => {
                            return Ok(Scan {
                                cancelled: true,
                                truncated: progress.truncated,
                            });
                        }
                    }
                    *disk_used = disk_used
                        .saturating_sub(previous)
                        .saturating_add(part.size);
                    verified.insert(part.audio.clone());
                    *saved_parts += 1;
                    *saved_bytes = saved_bytes.saturating_add(part.size);
                    progress.parts_present += 1;
                    progress.bytes_present = progress.bytes_present.saturating_add(part.size);
                    progress.parts_saved = *saved_parts;
                    progress.bytes_saved = *saved_bytes;
                    // One report per saved part; the panel's saved count and
                    // a cancel arriving during the scan both need to be seen.
                    emit(progress, true);
                }
            }
            Ok(Scan {
                cancelled: false,
                truncated: progress.truncated,
            })
        }

        pub fn download(
            root: &Path,
            book_file: &Path,
            server: &str,
            voice: &str,
            chapter_count: usize,
            cancel: &Arc<AtomicBool>,
            mut report: impl FnMut(DownloadProgress),
        ) -> Result<DownloadProgress> {
            ensure!(
                audio::valid_id(voice) && voice != "system",
                "Invalid audio voice"
            );
            ensure!(!server.is_empty(), "Set an audio server to download this voice");
            ensure!(chapter_count > 0, "The EPUB has no chapters");
            let sha = audio::sha256(book_file)?;
            let _active = OFFLINE.acquire(&sha, voice, cancel);
            let dir = cache(root, &sha, voice);
            fs::create_dir_all(&dir)?;
            let remote = Remote::new(server, &sha)?;
            let mut progress = DownloadProgress {
                note: "Checking the audio pack…".into(),
                ..DownloadProgress::default()
            };
            let mut last_report = Instant::now();
            let mut emit = |progress: &DownloadProgress, force: bool| {
                if force || last_report.elapsed() >= REPORT_EVERY {
                    last_report = Instant::now();
                    report(progress.clone());
                }
            };
            emit(&progress, true);
            let mut verified = HashSet::new();
            let mut disk_used = dir_bytes(&dir);
            let mut saved_parts = 0usize;
            let mut saved_bytes = 0u64;
            let mut marker_written = false;
            let start = Instant::now();
            let mut last_change = Instant::now();
            let mut last_seen = (usize::MAX, usize::MAX);
            loop {
                if cancel.load(Ordering::Relaxed) {
                    progress.cancelled = true;
                    progress.note = "Offline download stopped.".into();
                    break;
                }
                let fetched = fetch_manifest(&remote, &dir, &sha, voice, chapter_count);
                let (pack, degraded) = match fetched {
                    Ok(Some(pack)) => (Some(pack), false),
                    Ok(None) => match manifest(&dir, &sha, voice) {
                        Ok(pack) => (Some(pack), true),
                        Err(_) => (None, false),
                    },
                    Err(error) => match manifest(&dir, &sha, voice) {
                        Ok(pack) => {
                            progress.note =
                                "Audio server unavailable; saved parts are kept.".into();
                            (Some(pack), true)
                        }
                        Err(_) => return Err(error),
                    },
                };
                if let Some(pack) = pack {
                    if !marker_written {
                        // Preserve an earlier complete marker while a refresh
                        // runs; the final write recomputes presence.
                        if read_marker(&dir, &sha, voice).is_none() {
                            write_marker(&dir, &sha, voice, false)?;
                        }
                        marker_written = true;
                    }
                    let scan = match scan_parts(
                        &remote,
                        &dir,
                        voice,
                        &pack,
                        cancel,
                        &mut verified,
                        &mut disk_used,
                        &mut saved_parts,
                        &mut saved_bytes,
                        &mut progress,
                        &mut emit,
                    ) {
                        Ok(scan) => scan,
                        Err(_) if cancel.load(Ordering::Relaxed) => {
                            progress.cancelled = true;
                            progress.note = "Offline download stopped.".into();
                            emit(&progress, true);
                            break;
                        }
                        Err(error) if degraded => {
                            progress.note = format!(
                                "Audio server unavailable; saved parts are kept. ({error})"
                            );
                            emit(&progress, true);
                            break;
                        }
                        Err(error) => return Err(error),
                    };
                    emit(&progress, true);
                    if scan.cancelled || cancel.load(Ordering::Relaxed) {
                        progress.cancelled = true;
                        progress.note = "Offline download stopped.".into();
                        break;
                    }
                    if scan.truncated {
                        progress.truncated = true;
                        progress.note = format!(
                            "Stopped at the offline limit of {} MB or {} parts.",
                            MAX_OFFLINE_BYTES / (1024 * 1024),
                            MAX_OFFLINE_PARTS
                        );
                        break;
                    }
                    let narration = pack.voice.kind.as_deref() == Some("narration");
                    let all_present =
                        progress.parts_total > 0 && progress.parts_present == progress.parts_total;
                    if all_present && structure_complete(&dir, &pack, &verified, chapter_count) {
                        progress.complete = true;
                        progress.note.clear();
                        break;
                    }
                    if narration {
                        progress.note = if progress.parts_total == 0 {
                            "This narration pack has no voiced chapters for this book.".into()
                        } else {
                            "This narration pack is already complete for its voiced chapters."
                                .into()
                        };
                        break;
                    }
                    if degraded {
                        progress.note =
                            "Audio server unavailable; saved parts are kept.".into();
                        break;
                    }
                    let missing = missing_chapters(&dir, &pack, &verified, chapter_count);
                    if missing.is_empty() {
                        progress.note =
                            "The server has not marked every chapter complete.".into();
                        break;
                    }
                    match queue_chapters(&remote, voice, &missing)? {
                        Queued::Accepted => {
                            progress.note =
                                "Waiting for the server to narrate the next chapters…".into()
                        }
                        Queued::Busy => {
                            progress.note = "The server is still generating audio…".into()
                        }
                        Queued::Unavailable => {
                            progress.note =
                                "The server cannot narrate more chapters for this voice.".into();
                            emit(&progress, true);
                            break;
                        }
                    }
                    emit(&progress, true);
                    let seen = (progress.parts_present, progress.parts_total);
                    if seen != last_seen {
                        last_seen = seen;
                        last_change = Instant::now();
                    }
                } else {
                    let first: Vec<usize> = (0..chapter_count.min(2)).collect();
                    match queue_chapters(&remote, voice, &first)? {
                        Queued::Accepted => {
                            progress.note =
                                "Waiting for the server to start narrating this book…".into()
                        }
                        Queued::Busy => {
                            progress.note = "The server is still generating audio…".into()
                        }
                        Queued::Unavailable => {
                            progress.note =
                                "This voice has no narration for this book yet.".into();
                            emit(&progress, true);
                            break;
                        }
                    }
                    emit(&progress, true);
                }
                if cancel.load(Ordering::Relaxed) {
                    progress.cancelled = true;
                    progress.note = "Offline download stopped.".into();
                    break;
                }
                if start.elapsed() >= MAX_OFFLINE_TIME {
                    progress.note =
                        "Offline download stopped at the time limit; saved parts are kept."
                            .into();
                    break;
                }
                if last_change.elapsed() >= STALL {
                    progress.note =
                        "The server did not produce more audio; saved parts are kept. Tap Download again to resume."
                            .into();
                    break;
                }
                sleep_cancellable(cancel, POLL);
            }
            if let Ok(pack) = manifest(&dir, &sha, voice) {
                let (present, present_bytes) = manifest_present(&dir, &pack, &verified);
                progress.parts_total = pack
                    .chapters
                    .iter()
                    .map(|chapter| chapter.parts.len())
                    .sum();
                progress.bytes_total = pack
                    .chapters
                    .iter()
                    .flat_map(|chapter| &chapter.parts)
                    .map(|part| part.size)
                    .fold(0u64, u64::saturating_add);
                progress.parts_present = present;
                progress.bytes_present = present_bytes;
                progress.complete = present > 0
                    && present == progress.parts_total
                    && structure_complete(&dir, &pack, &verified, chapter_count);
                if progress.complete {
                    progress.truncated = false;
                    progress.note.clear();
                }
            }
            if audio::sha256(book_file)? != sha {
                bail!("The EPUB changed while downloading audio");
            }
            if marker_written {
                write_marker(&dir, &sha, voice, progress.complete)?;
            }
            emit(&progress, true);
            Ok(progress)
        }

        pub fn remove(root: &Path, book_file: &Path, voice: &str) -> Result<u64> {
            ensure!(
                audio::valid_id(voice) && voice != "system",
                "Invalid audio voice"
            );
            let sha = audio::sha256(book_file)?;
            let _run = OFFLINE.acquire_for_removal(&sha, voice);
            let dir = cache(root, &sha, voice);
            let bytes = dir_bytes(&dir);
            if dir.exists() {
                fs::remove_dir_all(&dir)?;
            }
            Ok(bytes)
        }
    }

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

    #[cfg(test)]
    mod tests {
        use super::*;
        use crate::pack_client::{OFFLINE_MARKER, OfflineMarker};
        use std::collections::HashMap;
        use std::io::{Read, Write};
        use std::net::TcpListener;
        use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
        use std::sync::{Arc, Mutex};
        use std::thread::JoinHandle;
        use std::time::Duration;

        static OFFLINE_TEST_LOCK: Mutex<()> = Mutex::new(());

        struct Fixture {
            address: String,
            requests: Arc<Mutex<Vec<String>>>,
            posts: Arc<Mutex<Vec<String>>>,
            truncated_parts: Arc<AtomicU64>,
            stop: Arc<AtomicBool>,
            thread: Option<JoinHandle<()>>,
        }

        impl Fixture {
            fn new(sha: &str, voice: &str, manifest: Vec<u8>, parts: Vec<(&str, Vec<u8>)>) -> Self {
                let listener = TcpListener::bind("127.0.0.1:0").expect("bind fixture server");
                listener
                    .set_nonblocking(true)
                    .expect("nonblocking fixture server");
                let port = listener.local_addr().expect("fixture address").port();
                let address = format!("http://127.0.0.1:{port}");
                let manifest = Arc::new(Mutex::new(manifest));
                let parts: Arc<Mutex<HashMap<String, Vec<u8>>>> = Arc::new(Mutex::new(
                    parts
                        .into_iter()
                        .map(|(name, bytes)| (name.to_owned(), bytes))
                        .collect(),
                ));
                let requests = Arc::new(Mutex::new(Vec::new()));
                let posts = Arc::new(Mutex::new(Vec::new()));
                let truncated_parts = Arc::new(AtomicU64::new(0));
                let stop = Arc::new(AtomicBool::new(false));
                let thread = {
                    let manifest = manifest.clone();
                    let parts = parts.clone();
                    let requests = requests.clone();
                    let posts = posts.clone();
                    let truncated_parts = truncated_parts.clone();
                    let stop = stop.clone();
                    let sha = sha.to_owned();
                    let voice = voice.to_owned();
                    std::thread::spawn(move || {
                        let prefix = format!("/folio/audio/{sha}/{voice}/");
                        while !stop.load(Ordering::Relaxed) {
                            let (mut stream, _) = match listener.accept() {
                                Ok(accepted) => accepted,
                                Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                                    std::thread::sleep(Duration::from_millis(2));
                                    continue;
                                }
                                Err(_) => break,
                            };
                            let _ = stream.set_read_timeout(Some(Duration::from_secs(2)));
                            let mut buffer = Vec::new();
                            let mut chunk = [0u8; 1024];
                            loop {
                                match stream.read(&mut chunk) {
                                    Ok(0) => break,
                                    Ok(read) => {
                                        buffer.extend_from_slice(&chunk[..read]);
                                        if buffer.windows(4).any(|window| window == b"\r\n\r\n") {
                                            break;
                                        }
                                    }
                                    Err(_) => break,
                                }
                            }
                            let request = String::from_utf8_lossy(&buffer);
                            let mut lines = request.split("\r\n");
                            let first = lines.next().unwrap_or_default();
                            let mut words = first.split_whitespace();
                            let method = words.next().unwrap_or_default();
                            let path = words.next().unwrap_or_default();
                            let (status, body) = if method == "POST" {
                                posts.lock().unwrap().push(path.to_owned());
                                if path
                                    .strip_prefix(prefix.as_str())
                                    .is_some_and(|rest| rest.starts_with("chapter/"))
                                {
                                    (202, b"{\"status\":\"queued\"}".to_vec())
                                } else {
                                    (404, Vec::new())
                                }
                            } else {
                                requests.lock().unwrap().push(path.to_owned());
                                match path.strip_prefix(prefix.as_str()) {
                                    Some("manifest.json") => {
                                        (200, manifest.lock().unwrap().clone())
                                    }
                                    Some(name) => match parts.lock().unwrap().get(name) {
                                        Some(bytes) => (200, bytes.clone()),
                                        None => (404, Vec::new()),
                                    },
                                    None => (404, Vec::new()),
                                }
                            };
                            let reason = match status {
                                200 => "OK",
                                202 => "Accepted",
                                _ => "Not Found",
                            };
                            let _ = write!(
                                stream,
                                "HTTP/1.1 {status} {reason}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                                body.len()
                            );
                            let short = status == 200 && path.ends_with(".opus")
                                && truncated_parts.fetch_update(Ordering::Relaxed, Ordering::Relaxed,
                                    |remaining| remaining.checked_sub(1)).is_ok();
                            let bytes = if short { &body[..body.len() / 2] } else { &body };
                            let _ = stream.write_all(bytes);
                        }
                    })
                };
                Self {
                    address,
                    requests,
                    posts,
                    truncated_parts,
                    stop,
                    thread: Some(thread),
                }
            }

            fn server(&self) -> String {
                self.address.clone()
            }

            fn requests(&self) -> Vec<String> {
                self.requests.lock().unwrap().clone()
            }

            fn posts(&self) -> Vec<String> {
                self.posts.lock().unwrap().clone()
            }

            fn clear_requests(&self) {
                self.requests.lock().unwrap().clear();
            }

        }

        impl Drop for Fixture {
            fn drop(&mut self) {
                self.stop.store(true, Ordering::Relaxed);
                if let Some(thread) = self.thread.take() {
                    let _ = thread.join();
                }
            }
        }

        fn scratch(name: &str) -> PathBuf {
            static NEXT: AtomicU64 = AtomicU64::new(0);
            std::env::temp_dir().join(format!(
                "folio-pack-{name}-{}-{}",
                std::process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            ))
        }

        fn book(root: &Path) -> (PathBuf, String) {
            std::fs::create_dir_all(root.join("books")).unwrap();
            let path = root.join("books").join("sample.epub");
            std::fs::write(&path, b"epub fixture").unwrap();
            let sha = audio::sha256(&path).unwrap();
            (path, sha)
        }

        fn digest(bytes: &[u8]) -> String {
            static NEXT: AtomicU64 = AtomicU64::new(0);
            let path = std::env::temp_dir().join(format!(
                "folio-part-hash-{}-{}",
                std::process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            ));
            std::fs::write(&path, bytes).unwrap();
            let sha = audio::sha256(&path).unwrap();
            let _ = std::fs::remove_file(&path);
            sha
        }

        fn manifest_bytes(sha: &str, voice: &str, kind: &str, chapter: TimedChapter) -> Vec<u8> {
            serde_json::to_vec(&Manifest {
                version: 1,
                book_sha256: sha.to_owned(),
                parser: audio::PARSER.to_owned(),
                voice: audio::Voice {
                    id: voice.to_owned(),
                    model: "Fixture".into(),
                    voice: "Narrator".into(),
                    lang: "en".into(),
                    speed: 1.0,
                    licence: "fixture".into(),
                    attribution: Some("fixture".into()),
                    kind: Some(kind.into()),
                    narrator: None,
                },
                chapters: vec![chapter],
            })
            .unwrap()
        }

        fn two_part_chapter(text: &Chapter) -> (TimedChapter, Vec<(&'static str, Vec<u8>)>) {
            let sentences = audio::sentences(text);
            let first = sentences.first().expect("first sentence");
            let second = sentences.get(1).expect("second sentence");
            let zero = b"part-zero".to_vec();
            let one = b"part-one".to_vec();
            let chapter = TimedChapter {
                spine: 0,
                duration_ms: 200,
                complete: true,
                parts: vec![
                    Part {
                        audio: "00.opus".into(),
                        t0: 0,
                        duration_ms: 100,
                        size: zero.len() as u64,
                        sha256: digest(&zero),
                    },
                    Part {
                        audio: "01.opus".into(),
                        t0: 100,
                        duration_ms: 100,
                        size: one.len() as u64,
                        sha256: digest(&one),
                    },
                ],
                block_hashes: audio::block_hashes(text),
                segments: vec![
                    Cue(first.block, first.start, first.end, 0, 80),
                    Cue(second.block, second.start, second.end, 100, 180),
                ],
                words: Vec::new(),
                coverage: Some(1.0),
            };
            (chapter, vec![("00.opus", zero), ("01.opus", one)])
        }

        fn need<'a>(
            root: &'a Path,
            sha: &'a str,
            voice: &'a str,
            server: &'a str,
            text: &'a Chapter,
            from: TextPosition,
        ) -> Need<'a> {
            Need {
                root,
                sha,
                voice,
                server,
                spine: 0,
                chapter_count: 1,
                text,
                start: Start::Text(from),
                request: None,
            }
        }

        #[test]
        fn a_warmed_next_part_plays_from_cache_without_the_server() {
            let root = scratch("warm");
            let (_book, sha) = book(&root);
            let text = folio_engine::xhtml::parse_chapter(
                "<html><body><p>First sentence here. Second sentence here.</p></body></html>",
                "chapter.xhtml",
                true,
                |_| None,
            );
            let (chapter, parts) = two_part_chapter(&text);
            let manifest = manifest_bytes(&sha, "reader", "tts", chapter);
            let fixture = Fixture::new(&sha, "reader", manifest, parts);
            let sentences = audio::sentences(&text);
            let first = &sentences[0];
            let second = &sentences[1];
            let ready = prepare(need(
                &root,
                &sha,
                "reader",
                &fixture.server(),
                &text,
                TextPosition {
                    block: first.block,
                    offset: first.start,
                },
            ), false)
            .unwrap()
            .unwrap();
            assert_eq!(ready.part.as_ref().map(|(part, _)| part.audio.as_str()), Some("00.opus"));
            super::warm::run_now(
                &root,
                &sha,
                "reader",
                &fixture.server(),
                0,
                "00.opus",
                1,
            )
            .unwrap();
            let second_path = cache(&root, &sha, "reader").join("01.opus");
            assert!(second_path.is_file());
            fixture.clear_requests();
            let ready = prepare(need(
                &root,
                &sha,
                "reader",
                &fixture.server(),
                &text,
                TextPosition {
                    block: second.block,
                    offset: second.start,
                },
            ), false)
            .unwrap()
            .unwrap();
            assert_eq!(ready.part.as_ref().map(|(part, _)| part.audio.as_str()), Some("01.opus"));
            assert!(ready.complete());
            assert!(fixture.requests().is_empty(), "{:?}", fixture.requests());
            assert!(fixture.posts().is_empty());
            drop(fixture);
            std::fs::remove_dir_all(root).unwrap();
        }

        #[test]
        fn a_cancelled_download_is_kept_but_not_marked_complete() {
            let _guard = OFFLINE_TEST_LOCK
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            let root = scratch("partial");
            let (book_path, sha) = book(&root);
            let text = folio_engine::xhtml::parse_chapter(
                "<html><body><p>First sentence here. Second sentence here.</p></body></html>",
                "chapter.xhtml",
                true,
                |_| None,
            );
            let (chapter, parts) = two_part_chapter(&text);
            let first_size = chapter.parts[0].size;
            let manifest = manifest_bytes(&sha, "reader", "tts", chapter);
            let fixture = Fixture::new(&sha, "reader", manifest, parts);
            let cancel = Arc::new(AtomicBool::new(false));
            let stop_after_one = cancel.clone();
            let progress = super::offline::download(
                &root,
                &book_path,
                &fixture.server(),
                "reader",
                1,
                &cancel,
                |progress| {
                    if progress.parts_saved >= 1 {
                        stop_after_one.store(true, Ordering::Relaxed);
                    }
                },
            )
            .unwrap();
            assert!(progress.cancelled);
            assert!(!progress.complete);
            assert_eq!(progress.parts_saved, 1);
            assert_eq!(progress.parts_present, 1);
            assert_eq!(progress.parts_total, 2);
            assert_eq!(progress.bytes_present, first_size);
            let marker: OfflineMarker = serde_json::from_slice(
                &std::fs::read(cache(&root, &sha, "reader").join(OFFLINE_MARKER)).unwrap(),
            )
            .unwrap();
            assert!(!marker.complete);
            let listing = voices(&root, &book_path, "", 0).unwrap();
            let voice = listing.choices.iter().find(|voice| voice.id == "reader").unwrap();
            assert!(!voice.offline);
            assert!(voice.removable);
            assert!(!voice.imported);
            assert_eq!(voice.parts, 1);
            assert_eq!(voice.status.as_str(), "download incomplete");
            let resume = Arc::new(AtomicBool::new(false));
            let progress = super::offline::download(
                &root,
                &book_path,
                &fixture.server(),
                "reader",
                1,
                &resume,
                |_| {},
            )
            .unwrap();
            assert!(progress.complete);
            assert_eq!(progress.parts_saved, 1);
            let listing = voices(&root, &book_path, "", 0).unwrap();
            let voice = listing.choices.iter().find(|voice| voice.id == "reader").unwrap();
            assert!(voice.offline);
            assert_eq!(voice.status.as_str(), "downloaded for offline");
            let imported = root.join("audio").join(&sha).join("reader");
            std::fs::create_dir_all(&imported).unwrap();
            crate::pack_client::remove(&root, &book_path, "reader").unwrap();
            assert!(!cache(&root, &sha, "reader").exists());
            assert!(imported.exists());
            drop(fixture);
            std::fs::remove_dir_all(root).unwrap();
        }

        #[test]
        fn a_finished_download_is_marked_only_when_every_part_is_present() {
            let _guard = OFFLINE_TEST_LOCK
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            let root = scratch("complete");
            let (book_path, sha) = book(&root);
            let text = folio_engine::xhtml::parse_chapter(
                "<html><body><p>First sentence here. Second sentence here.</p></body></html>",
                "chapter.xhtml",
                true,
                |_| None,
            );
            let (chapter, parts) = two_part_chapter(&text);
            let total = chapter.parts.iter().map(|part| part.size).sum::<u64>();
            let manifest = manifest_bytes(&sha, "reader", "tts", chapter);
            let fixture = Fixture::new(&sha, "reader", manifest, parts);
            let cancel = Arc::new(AtomicBool::new(false));
            let progress = super::offline::download(
                &root,
                &book_path,
                &fixture.server(),
                "reader",
                1,
                &cancel,
                |_| {},
            )
            .unwrap();
            assert!(progress.complete);
            assert!(!progress.cancelled);
            assert!(!progress.truncated);
            assert_eq!(progress.parts_present, 2);
            assert_eq!(progress.bytes_present, total);
            let listing = voices(&root, &book_path, "", 0).unwrap();
            let voice = listing.choices.iter().find(|voice| voice.id == "reader").unwrap();
            assert!(voice.offline);
            assert_eq!(voice.status.as_str(), "downloaded for offline");
            assert_eq!(voice.parts, 2);
            drop(fixture);
            std::fs::remove_dir_all(root).unwrap();
        }

        #[test]
        fn unvoiced_narration_advances_without_a_server_request() {
            let root = scratch("narration");
            let (_book_path, sha) = book(&root);
            let text = folio_engine::xhtml::parse_chapter(
                "<html><body><p>Voiced sentence. Unvoiced sentence.</p></body></html>",
                "chapter.xhtml",
                true,
                |_| None,
            );
            let sentences = audio::sentences(&text);
            let first = &sentences[0];
            let second = &sentences[1];
            let part = b"narrated-part".to_vec();
            let chapter = TimedChapter {
                spine: 0,
                duration_ms: 100,
                complete: false,
                parts: vec![Part {
                    audio: "00.opus".into(),
                    t0: 0,
                    duration_ms: 100,
                    size: part.len() as u64,
                    sha256: digest(&part),
                }],
                block_hashes: audio::block_hashes(&text),
                segments: vec![Cue(first.block, first.start, first.end, 0, 80)],
                words: Vec::new(),
                coverage: Some(0.5),
            };
            let manifest = manifest_bytes(&sha, "narrated", "narration", chapter);
            let fixture = Fixture::new(&sha, "narrated", manifest.clone(), vec![("00.opus", part)]);
            let dir = cache(&root, &sha, "narrated");
            std::fs::create_dir_all(&dir).unwrap();
            std::fs::write(dir.join("manifest.json"), &manifest).unwrap();
            let server = fixture.server();
            let mut request = need(
                &root,
                &sha,
                "narrated",
                &server,
                &text,
                TextPosition { block: 0, offset: 0 },
            );
            request.spine = 1;
            request.chapter_count = 2;
            let ready = prepare(request, false).unwrap().unwrap();
            assert!(ready.complete());
            assert!(ready.part.is_none());
            let ready = prepare(need(
                &root,
                &sha,
                "narrated",
                &server,
                &text,
                TextPosition {
                    block: second.block,
                    offset: second.start,
                },
            ), false)
            .unwrap()
            .unwrap();
            assert!(ready.complete());
            assert!(ready.part.is_none());
            assert!(fixture.requests().is_empty(), "{:?}", fixture.requests());
            assert!(fixture.posts().is_empty(), "{:?}", fixture.posts());
            drop(fixture);
            let _ = std::fs::remove_dir_all(root);
        }

        #[test]
        fn an_omitted_narration_tail_advances_without_requesting_generation() {
            let text = folio_engine::xhtml::parse_chapter(
                "<html><body><p>Spoken. Not voiced.</p></body></html>", "chapter.xhtml", true, |_| None,
            );
            let sha = "1".repeat(64);
            let pack: Manifest = serde_json::from_value(serde_json::json!({
                "version": 1, "book_sha256": sha, "parser": audio::PARSER,
                "voice": {"id":"narrated","model":"Human","voice":"Narrator","lang":"en",
                    "speed":1,"licence":"fixture","kind":"narration"},
                "chapters": [{"spine":0,"complete":false,"duration_ms":100,
                    "block_hashes":audio::block_hashes(&text),"segments":[[0,0,7,0,80]],
                    "parts":[{"audio":"00.opus","t0":0,"duration_ms":100,"size":1,"sha256": "2".repeat(64)}]}]
            })).unwrap();
            let need = Need { root: Path::new("."), sha: &sha, voice: "narrated", server: "", spine: 0,
                chapter_count: 2, text: &text, start: Start::Text(TextPosition { block: 0, offset: 7 }), request: None };
            let ready = matched(&need, pack, Path::new("."), None).unwrap().unwrap();
            assert!(ready.complete());
            let (cues, previous) = ready.cues();
            assert!(cues.is_empty() && previous.is_none());
        }

        #[test]
        fn locators_seek_across_unvoiced_ranges_and_parts() {
            let mut chapter = empty(1);
            chapter.parts = vec![
                Part {
                    audio: "01.opus".into(),
                    t0: 0,
                    duration_ms: 100,
                    size: 1,
                    sha256: String::new(),
                },
                Part {
                    audio: "02.opus".into(),
                    t0: 100,
                    duration_ms: 120,
                    size: 1,
                    sha256: String::new(),
                },
            ];
            chapter.segments = vec![Cue(0, 0, 6, 0, 80), Cue(2, 7, 18, 100, 200)];
            assert_eq!(
                part_at(&chapter, Start::Text(TextPosition { block: 0, offset: 3 })).map(|(part, _)| part.t0),
                Some(0)
            );
            assert_eq!(
                part_at(&chapter, Start::Text(TextPosition { block: 0, offset: 6 })).map(|(part, _)| part.t0),
                Some(100)
            );
            assert_eq!(
                part_at(&chapter, Start::Text(TextPosition { block: 2, offset: 18 })).map(|(part, _)| part.t0),
                None
            );
        }

        #[test]
        fn chapter_time_seek_resolves_parts_without_exposing_an_unfinished_timeline() {
            let root = scratch("time-seek");
            let (_, sha) = book(&root);
            let text = folio_engine::xhtml::parse_chapter(
                "<html><body><p>First sentence here. Second sentence here.</p></body></html>",
                "chapter.xhtml", true, |_| None,
            );
            let (mut chapter, parts) = two_part_chapter(&text);
            let dir = imported(&root, &sha, "reader");
            std::fs::create_dir_all(&dir).unwrap();
            for (name, bytes) in parts {
                std::fs::write(dir.join(name), bytes).unwrap();
            }
            let first = chapter.segments[0];
            let second = chapter.segments[1];
            let start = TextPosition::default();
            let request = |at| Need { start: at, ..need(&root, &sha, "reader", "", &text, start) };
            let path = dir.join("manifest.json");
            std::fs::write(&path, manifest_bytes(&sha, "reader", "tts", chapter.clone())).unwrap();
            let ready = prepare(request(Start::Text(start)), false).unwrap().unwrap();
            assert!(!ready.complete(), "the current part is not the last part");
            assert_eq!(ready.duration(), Some(200));

            for (when, cue) in [(0, first), (99, first), (100, second), (u64::MAX, second)] {
                let ready = prepare(request(Start::Time(when)), false).unwrap().unwrap();
                assert_eq!(ready.seek_target, Some(TextPosition { block: cue.0, offset: cue.1 }));
                assert_eq!(ready.part.unwrap().0.t0, cue.3);
            }
            chapter.complete = false;
            std::fs::write(&path, manifest_bytes(&sha, "reader", "tts", chapter)).unwrap();
            assert!(prepare(request(Start::Time(150)), false).is_err());
            assert_eq!(prepare(request(Start::Text(start)), false).unwrap().unwrap().duration(), None);
            std::fs::remove_dir_all(root).unwrap();
        }

        #[test]
        fn cache_only_seek_verifies_the_target_without_contacting_the_server() {
            let root = scratch("cached-seek");
            let (_, sha) = book(&root);
            let text = folio_engine::xhtml::parse_chapter(
                "<html><body><p>First sentence here. Second sentence here.</p></body></html>",
                "chapter.xhtml", true, |_| None,
            );
            let (chapter, parts) = two_part_chapter(&text);
            let cue = chapter.segments[1];
            let (name, bytes) = &parts[1];
            let index = manifest_bytes(&sha, "reader", "tts", chapter);
            let dir = cache(&root, &sha, "reader");
            std::fs::create_dir_all(&dir).unwrap();
            std::fs::write(dir.join("manifest.json"), &index).unwrap();
            let path = dir.join(name);
            std::fs::write(&path, bytes).unwrap();
            let fixture = Fixture::new(&sha, "reader", index, parts);
            let server = fixture.server();
            let request = || Need {
                start: Start::Time(150),
                ..need(&root, &sha, "reader", &server, &text, TextPosition::default())
            };

            let ready = prepare(request(), true).unwrap().unwrap();
            assert_eq!(ready.seek_target, Some(TextPosition { block: cue.0, offset: cue.1 }));
            assert_eq!(ready.part.unwrap().1, path);
            std::fs::write(&path, b"part-two").unwrap(); // Same size; wrong checksum.
            assert!(prepare(request(), true).unwrap().is_none());
            std::fs::remove_file(&path).unwrap();
            assert!(prepare(request(), true).unwrap().is_none());
            assert!(fixture.requests().is_empty(), "{:?}", fixture.requests());
            assert!(fixture.posts().is_empty());
            drop(fixture);
            std::fs::remove_dir_all(root).unwrap();
        }

        #[test]
        fn playback_retries_a_truncated_part_only_once_and_never_retries_a_checksum_failure() {
            use crate::pack_client::request::RequestLane;

            let root = scratch("part-retry");
            let (_, sha) = book(&root);
            let text = folio_engine::xhtml::parse_chapter(
                "<html><body><p>First sentence here. Second sentence here.</p></body></html>",
                "chapter.xhtml", true, |_| None,
            );
            let (chapter, parts) = two_part_chapter(&text);
            let dir = cache(&root, &sha, "reader");
            let path = dir.join("01.opus");
            let cue = chapter.segments[1];
            let lane = RequestLane::new();
            lane.advance(1);
            for drops in [1, 2, 0] {
                let mut wire = parts.clone();
                if drops == 0 {
                    wire[1].1[0] ^= 1;
                }
                let index = manifest_bytes(&sha, "reader", "tts", chapter.clone());
                let fixture = Fixture::new(&sha, "reader", index, wire);
                fixture.truncated_parts.store(drops, Ordering::Relaxed);
                let server = fixture.server();
                let request = Need {
                    start: Start::Time(150),
                    request: Some(lane.ticket(1)),
                    ..need(&root, &sha, "reader", &server, &text, TextPosition::default())
                };
                let result = prepare(request, false);
                if drops == 1 {
                    let ready = result.unwrap().unwrap();
                    assert_eq!(ready.seek_target, Some(TextPosition { block: cue.0, offset: cue.1 }));
                    assert_eq!(std::fs::read(&path).unwrap(), parts[1].1);
                    std::fs::remove_file(&path).unwrap();
                } else {
                    let error = result.err().expect("damaged part must not play");
                    assert_eq!(playback_transport_interrupted(&error), drops == 2);
                    assert!(!path.exists());
                }
                assert_eq!(fixture.requests().iter().filter(|url| url.ends_with("/01.opus")).count(),
                    if drops == 0 { 1 } else { 2 });
                assert!(fixture.posts().is_empty());
                assert!(std::fs::read_dir(&dir).unwrap().all(|entry|
                    !entry.unwrap().file_name().to_string_lossy().starts_with(".partial-")));
            }
            std::fs::remove_dir_all(root).unwrap();
        }

        #[test]
        fn playback_recovers_transport_failures_but_not_server_or_disk_errors() {
            use std::io::{self, ErrorKind};
            use ureq::Error as HttpError;

            let refused = HttpError::Io(io::Error::from(ErrorKind::ConnectionRefused));
            let request = anyhow::Error::new(refused).context("Audio server could not provide the pack");
            assert!(playback_transport_interrupted(&request));
            let timed_out = part_body_error(HttpError::Timeout(ureq::Timeout::Global).into_io());
            assert!(playback_transport_interrupted(&timed_out));
            assert!(!timed_out.is::<InterruptedPartBody>(), "do not increase the automatic retry budget");

            for error in [HttpError::StatusCode(401), HttpError::StatusCode(503), HttpError::Tls("untrusted peer")] {
                assert!(!playback_transport_interrupted(&error.into()));
            }
            let disk = anyhow::Error::new(io::Error::from(ErrorKind::UnexpectedEof)).context("Reading cached audio");
            assert!(!playback_transport_interrupted(&disk));
        }

        #[test]
        fn pack_client_actor_dedupes_bounds_and_cancels_obsolete_scope() {
            use std::sync::mpsc;

            let (started_tx, started_rx) = mpsc::channel();
            let (release_tx, release_rx) = mpsc::channel();
            let (seen_tx, seen_rx) = mpsc::channel();
            let observed_cancelled = Arc::new(AtomicBool::new(false));
            let observed_cancelled_worker = observed_cancelled.clone();

            let actor = warm::PackClientActor::spawn_with_handler(
                "folio-audio-warm-test",
                move |job, tracker| {
                    let _ = seen_tx.send((job.voice.clone(), job.after.clone()));
                    if job.after == "00.opus" {
                        let _ = started_tx.send(());
                        let _ = release_rx.recv_timeout(Duration::from_secs(2));
                        if !tracker.is_current(job) {
                            observed_cancelled_worker.store(true, Ordering::SeqCst);
                        }
                    }
                },
            );

            let root = PathBuf::from("/tmp/pack-client-actor-test");
            actor.focus(&root, "book-a", "voice-1");
            let req = |voice: &str, after: &str| warm::WarmRequest {
                root: root.clone(),
                sha: "book-a".into(),
                voice: voice.into(),
                server: "http://127.0.0.1:1".into(),
                spine: 0,
                after: after.into(),
                chapter_count: 3,
            };

            // First job starts and blocks on `release_rx`.
            actor.ahead(req("voice-1", "00.opus"));
            started_rx.recv_timeout(Duration::from_secs(2)).unwrap();

            // Queue stale-voice request (ignored) and queued requests that will
            // be retired when focus switches before `00.opus` finishes.
            actor.ahead(req("voice-2", "99.opus"));
            actor.ahead(req("voice-1", "01.opus"));
            actor.ahead(req("voice-1", "01.opus"));

            // Switch focus while `00.opus` is in flight -> cancels it and drops queued `01.opus`.
            actor.focus(&root, "book-a", "voice-2");
            actor.ahead(req("voice-2", "02.opus"));
            release_tx.send(()).unwrap();

            let first = seen_rx.recv_timeout(Duration::from_secs(2)).unwrap();
            let second = seen_rx.recv_timeout(Duration::from_secs(2)).unwrap();
            assert_eq!(first, ("voice-1".into(), "00.opus".into()));
            assert_eq!(second, ("voice-2".into(), "02.opus".into()));
            assert!(observed_cancelled.load(Ordering::SeqCst));
            assert!(seen_rx.recv_timeout(Duration::from_millis(80)).is_err());
        }

        #[test]
        fn offline_coordinator_serializes_and_cancels_previous_or_matching_runs() {
            let coordinator = Arc::new(offline::OfflineDownloadCoordinator::new());
            let cancel_first = Arc::new(AtomicBool::new(false));
            let cancel_second = Arc::new(AtomicBool::new(false));

            let permit = coordinator.acquire("sha-a", "voice-1", &cancel_first);
            let coord_clone = coordinator.clone();
            let cancel_second_clone = cancel_second.clone();
            let handle = std::thread::spawn(move || {
                let _permit2 = coord_clone.acquire("sha-b", "voice-2", &cancel_second_clone);
            });

            // Wait until the second acquire signals cancellation of the first.
            let deadline = std::time::Instant::now() + Duration::from_secs(2);
            while !cancel_first.load(Ordering::Relaxed) && std::time::Instant::now() < deadline {
                std::thread::yield_now();
            }
            assert!(cancel_first.load(Ordering::Relaxed));
            drop(permit);
            handle.join().unwrap();
            assert!(!cancel_second.load(Ordering::Relaxed));

            // Removal only cancels a matching (sha, voice) run.
            let cancel_third = Arc::new(AtomicBool::new(false));
            let permit3 = coordinator.acquire("sha-c", "voice-3", &cancel_third);
            let coord_remove = coordinator.clone();
            let remove_handle = std::thread::spawn(move || {
                let _guard = coord_remove.acquire_for_removal("sha-c", "voice-3");
            });
            let deadline = std::time::Instant::now() + Duration::from_secs(2);
            while !cancel_third.load(Ordering::Relaxed) && std::time::Instant::now() < deadline {
                std::thread::yield_now();
            }
            assert!(cancel_third.load(Ordering::Relaxed));
            drop(permit3);
            remove_handle.join().unwrap();
        }
    }
}
