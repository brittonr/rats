use super::*;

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
