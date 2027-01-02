//! Explicit "Download for offline" coordinator and storage management.
//!
//! One job at a time, one part at a time, verified against the manifest and
//! the current edition. A partial run resumes from the parts already on disk
//! and never calls a partial pack complete.

use super::playback::{Fetch, cache, enqueue_status, fetch_part_checked, file_matches, publish};
use super::types::{Remote, manifest};
use super::types::{OFFLINE_MARKER, OFFLINE_VERSION, OfflineMarker, read_marker};
use super::{MAX_OFFLINE_BYTES, MAX_OFFLINE_PARTS};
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
