//! Audio pack discovery, voice metadata, remote client, and manifest helpers.

use std::fs::{self, File};
use std::io::Read;
use std::path::Path;
use std::time::Duration;

use anyhow::{Result, anyhow, ensure};
use folio_engine::audio::{self, Manifest};
use serde::{Deserialize, Serialize};

pub(super) const MAX_INDEX: u64 = 16 * 1024 * 1024;
pub(super) const OFFLINE_MARKER: &str = "offline.json";
pub(super) const OFFLINE_VERSION: u32 = 1;


/// Use the HTTP error type, not a bare I/O error that could come from the EPUB or cache.
#[cfg(any(target_os = "android", test))]
pub(crate) fn playback_transport_interrupted(error: &anyhow::Error) -> bool {
    use std::io::ErrorKind;
    use ureq::Error as HttpError;

    error.is::<super::playback::InterruptedPartBody>() || match error.downcast_ref::<HttpError>() {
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

pub(super) struct Remote {
    pub(super) agent: ureq::Agent,
    pub(super) catalogue: String,
}

impl Remote {
    pub(super) fn new(address: &str, sha: &str) -> Result<Self> {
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

    pub(super) fn index(&self, url: &str) -> Result<Vec<u8>> {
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

pub(super) fn read_index(path: &Path) -> Result<Vec<u8>> {
    let mut data = Vec::new();
    File::open(path)?.take(MAX_INDEX + 1).read_to_end(&mut data)?;
    ensure!(data.len() as u64 <= MAX_INDEX, "Audio index is too large");
    Ok(data)
}

pub(super) fn manifest(dir: &Path, sha: &str, voice: &str) -> Result<Manifest> {
    let result: Manifest = serde_json::from_slice(&read_index(&dir.join("manifest.json"))?)?;
    result.validate(sha, voice)?;
    Ok(result)
}

/// Marker written only by "Download for offline". Imported packs never have
/// one, so cache removal can never confuse the two.
#[derive(Clone, Debug, Deserialize, Serialize)]
pub(super) struct OfflineMarker {
    pub(super) version: u32,
    pub(super) book_sha256: String,
    pub(super) voice: String,
    pub(super) complete: bool,
}

pub(super) fn read_marker(dir: &Path, sha: &str, voice: &str) -> Option<OfflineMarker> {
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
