use super::actor as warm;
use super::offline;
use super::playback::*;
use super::playback_transport_interrupted;
use super::types::{OFFLINE_MARKER, OfflineMarker, voices};
use folio_engine::audio::{self, Cue, Manifest, Part, TimedChapter};
use folio_engine::doc::{Chapter, TextPosition};
use std::path::{Path, PathBuf};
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
    warm::run_now(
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
    let progress = offline::download(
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
    let progress = offline::download(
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
    let progress = offline::download(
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


#[path = "playback_tests.rs"]
mod playback_tests;
