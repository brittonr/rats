//! Opt-in audio pack discovery, validation and caching. No EPUB bytes leave the app.

use std::fs::{self, File};
use std::io::Read;
use std::path::Path;
use std::time::Duration;

use anyhow::{Result, anyhow, ensure};
use folio_engine::audio::{self, Manifest};
use serde::Deserialize;

const MAX_INDEX: u64 = 16 * 1024 * 1024;

#[cfg(target_os = "android")]
pub use playback::import;
#[cfg(any(target_os = "android", test))]
pub use playback::{Need, prepare};

#[derive(Clone, Debug, Deserialize)]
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
            .read_to_end(&mut data)?;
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

pub fn voices(root: &Path, file: &Path, server: &str, spine: usize) -> Result<Voices> {
    let sha = audio::sha256(file)?;
    let mut choices = vec![VoiceChoice {
        id: "system".into(),
        label: "Android voice".into(),
        status: "on device".into(),
        licence: String::new(),
        attribution: String::new(),
        chapter_coverage: None,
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
            let status = if folder == "audio" {
                "imported"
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
            });
        }
    }
    Ok(Voices { choices, problem })
}

#[cfg(any(target_os = "android", test))]
mod playback {
    use super::*;
    use anyhow::{Context, bail};
    use folio_engine::audio::{Cue, Part, TimedChapter};
    use folio_engine::doc::{Chapter, TextPosition};
    use std::io::Write;
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicU64, Ordering};
    use std::time::Instant;

    const MAX_PART: u64 = 32 * 1024 * 1024;
    const PACK_WAIT: Duration = Duration::from_secs(90);

    fn enqueue(remote: &Remote, voice: &str, spine: usize) -> Result<()> {
        let url = format!("{}/{voice}/chapter/{spine}", remote.catalogue);
        let response = remote.agent.post(&url).send_empty()?;
        ensure!(
            response.status().is_success(),
            "The audio server replied {}",
            response.status()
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
    }

    impl Ready {
        /// Only the downloaded part goes to the player. The next request resumes at
        /// its last sentence's byte end, without restating the sound already heard.
        pub fn cues(&self) -> &[Cue] {
            let Some((part, _)) = &self.part else { return &[] };
            let start = self.chapter.segments.partition_point(|cue| cue.3 < part.t0);
            let end = self
                .chapter
                .segments
                .partition_point(|cue| cue.3 < part.t0 + part.duration_ms);
            &self.chapter.segments[start..end]
        }

        pub fn complete(&self) -> bool {
            self.chapter.complete
                && self
                    .part
                    .as_ref()
                    .is_none_or(|(part, _)| part.t0 + part.duration_ms == self.chapter.duration_ms)
        }
    }

    fn part_at(chapter: &TimedChapter, from: TextPosition) -> Option<&Part> {
        let index = chapter
            .segments
            .partition_point(|cue| (cue.0, cue.2) <= (from.block, from.offset));
        let cue = chapter.segments.get(index)?;
        let index = chapter
            .parts
            .partition_point(|part| part.t0 + part.duration_ms <= cue.3);
        chapter.parts.get(index)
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
        pub from: TextPosition,
    }

    fn matched(need: &Need<'_>, pack: Manifest, dir: &Path, remote: Option<&Remote>) -> Result<Option<Ready>> {
        let narration = pack.voice.kind.as_deref() == Some("narration");
        let Some(mut chapter) = pack.chapters.into_iter().find(|chapter| chapter.spine == need.spine) else {
            return Ok(narration.then(|| Ready {
                chapter: empty(need.spine),
                part: None,
            }));
        };
        chapter.validate_text(need.text)?;
        // An imported narration is final even if the edition left some text
        // unvoiced. Never wait for generation of the omitted sentences.
        chapter.complete |= narration;
        let Some(part) = part_at(&chapter, need.from) else {
            return Ok(chapter.complete.then_some(Ready { chapter, part: None }));
        };
        let path = dir.join(&part.audio);
        if !file_matches(&path, part)? {
            let Some(remote) = remote else { return Ok(None) };
            fetch_part(remote, need.voice, part, &path)?;
        }
        let part = part.clone();
        Ok(Some(Ready {
            chapter,
            part: Some((part, path)),
        }))
    }

    pub fn prepare(need: Need<'_>) -> Result<Ready> {
        ensure!(
            audio::valid_id(need.voice) && need.voice != "system",
            "Invalid audio voice"
        );
        let local = imported(need.root, need.sha, need.voice);
        if local.join("manifest.json").exists() {
            let pack = manifest(&local, need.sha, need.voice).context("Imported audio is stale or unreadable")?;
            if let Some(ready) = matched(&need, pack, &local, None)? {
                return Ok(ready);
            }
            if need.server.is_empty() {
                bail!("This part is not in the imported audio pack")
            }
        }
        let dir = cache(need.root, need.sha, need.voice);
        if let Ok(pack) = manifest(&dir, need.sha, need.voice)
            && let Some(ready) = matched(&need, pack, &dir, None)?
        {
            return Ok(ready);
        }
        ensure!(
            !need.server.is_empty(),
            "This voice has no downloaded audio for this chapter"
        );
        let remote = Remote::new(need.server, need.sha)?;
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
                    if let Some(ready) = matched(&need, pack, &dir, Some(&remote))? {
                        publish(&dir.join("manifest.json"), |file| Ok(file.write_all(&data)?))?;
                        if !queued && ready.chapter.complete && ready.part.is_some() {
                            queue_ahead(&remote, &need);
                        }
                        return Ok(ready);
                    }
                }
                Err(error)
                    if error
                        .downcast_ref::<ureq::Error>()
                        .is_some_and(|error| matches!(error, ureq::Error::StatusCode(404))) => {}
                Err(error) => return Err(error).context("Audio server could not provide the pack"),
            }
            if !queued {
                enqueue(&remote, need.voice, need.spine).context("Could not queue this chapter")?;
                queue_ahead(&remote, &need);
                queued = true;
            }
            ensure!(
                Instant::now() < deadline,
                "Audio is still generating; try Listen again in a moment"
            );
            std::thread::sleep(Duration::from_secs(2));
        }
    }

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

    fn fetch_part(remote: &Remote, voice: &str, part: &Part, path: &Path) -> Result<()> {
        ensure!(part.size <= MAX_PART, "Audio part is too large");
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
        let result = (|| -> Result<()> {
            let mut file = File::options().write(true).create_new(true).open(&temp)?;
            let actual = std::io::copy(&mut response.body_mut().as_reader().take(part.size + 1), &mut file)?;
            drop(file);
            ensure!(
                actual == part.size && file_matches(&temp, part)?,
                "Audio part checksum or size mismatch"
            );
            fs::rename(&temp, path)?;
            Ok(())
        })();
        if result.is_err() {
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
                chapter_count: 2, text: &text, from: TextPosition { block: 0, offset: 7 } };
            let ready = matched(&need, pack, Path::new("."), None).unwrap().unwrap();
            assert!(ready.complete());
            assert!(ready.cues().is_empty());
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
                part_at(&chapter, TextPosition { block: 0, offset: 3 }).map(|p| p.t0),
                Some(0)
            );
            assert_eq!(
                part_at(&chapter, TextPosition { block: 0, offset: 6 }).map(|p| p.t0),
                Some(100)
            );
            assert_eq!(
                part_at(&chapter, TextPosition { block: 2, offset: 18 }).map(|p| p.t0),
                None
            );
        }
    }
}
