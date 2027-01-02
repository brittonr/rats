//! Background warm-ahead actor for audio pack parts.
//!
//! Requests dedupe on the exact generation, cap the pending queue with
//! latest-wins semantics, and a new book or voice immediately retires queued
//! work and stops an obsolete transfer between chunks.

use super::playback::{Fetch, cache, fetch_part_checked, file_matches, publish};
use super::types::{Remote, manifest};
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
