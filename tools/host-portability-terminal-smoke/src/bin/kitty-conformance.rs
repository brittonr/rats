use rats_terminal_oracle::oracle::{
    GHOSTTY_VT_DEPENDENCY, ReferenceTerminal, TerminalStateOracle, ghostty_vt_oracle,
};
use rats_terminal_oracle::pty::{PtyOptions, PtySession};
use std::io::Write as _;
use std::time::Duration;

const QUIET: u8 = 2;

fn main() {
    if std::env::args().nth(1).as_deref() == Some("--emit-kitty") {
        emit_kitty();
        return;
    }
    if let Err(error) = run() {
        eprintln!("kitty-conformance: {error}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), String> {
    let mut cases = 0_usize;
    tiny_png_case(&mut cases)?;
    pty_transmit_case(&mut cases)?;
    chunked_case(&mut cases)?;
    rgba_case(&mut cases)?;
    place_and_resize_case(&mut cases)?;
    delete_lifecycle_case(&mut cases)?;
    replace_case(&mut cases)?;
    cleanup_case(&mut cases)?;
    placeholder_case(&mut cases)?;
    malformed_case(&mut cases)?;
    response_suppression_case(&mut cases)?;
    ghostty_seam_case()?;
    println!(
        "kitty-conformance oracle={} cases={cases} ghostty_vt={} dependency={GHOSTTY_VT_DEPENDENCY}",
        ReferenceTerminal::new(1, 1).profile(),
        if cfg!(feature = "ghostty-vt") {
            "available"
        } else {
            "unavailable"
        }
    );
    Ok(())
}

/// Child mode: emits one prepared transmit through the real terminal-output
/// path. The parent captures it from a PTY and interprets it with the oracle.
fn emit_kitty() {
    let profile = rat_image::TerminalImageLimits::conservative();
    let data = tiny_png();
    let prepared = rat_image::prepare_kitty_transmit(
        encoded_request(&data, key(42, 7), placement(4, 2)),
        &profile,
    )
    .expect("prepared PTY transmit");
    let mut stdout = std::io::stdout();
    stdout
        .write_all(prepared.bytes())
        .and_then(|()| stdout.flush())
        .expect("write PTY transmit");
}

fn pty_transmit_case(cases: &mut usize) -> Result<(), String> {
    let executable = std::env::current_exe().map_err(|error| format!("current exe: {error}"))?;
    let session = PtySession::spawn(
        &executable,
        &["--emit-kitty"],
        PtyOptions {
            columns: 40,
            rows: 10,
            output_limit: 64 * 1024,
            timeout: Duration::from_secs(8),
        },
    )?;
    let outcome = session.finish(Duration::from_secs(8))?;
    if !outcome.success {
        return Err("PTY Kitty emitter exited unsuccessfully".to_string());
    }
    if !outcome.snapshot.errors.is_empty() {
        return Err(format!(
            "PTY Kitty oracle errors: {:?}",
            outcome.snapshot.errors
        ));
    }
    expect_eq(outcome.snapshot.images.len(), 1, "PTY image count")?;
    expect_eq(outcome.snapshot.images[0].id, 42, "PTY image id")?;
    expect_eq(outcome.snapshot.placements.len(), 1, "PTY placement count")?;
    expect_eq(
        outcome.snapshot.placements[0].columns,
        4,
        "PTY placement columns",
    )?;
    expect_eq(outcome.snapshot.placements[0].rows, 2, "PTY placement rows")?;
    if !outcome.snapshot.responses.is_empty() {
        return Err("PTY q=2 transmit emitted a response".to_string());
    }
    *cases += 1;
    Ok(())
}

fn tiny_png() -> Vec<u8> {
    use base64::Engine as _;
    base64::engine::general_purpose::STANDARD
        .decode("iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mP8z8BQDwAEhQGAhKmMIQAAAABJRU5ErkJggg==")
        .expect("embedded 1x1 PNG")
}

fn noisy_png(width: u32, height: u32) -> Vec<u8> {
    let mut image = image::RgbaImage::new(width, height);
    for (x, y, pixel) in image.enumerate_pixels_mut() {
        *pixel = image::Rgba([
            x.wrapping_mul(31).to_le_bytes()[0],
            y.wrapping_mul(47).to_le_bytes()[0],
            x.wrapping_add(y).to_le_bytes()[0],
            255,
        ]);
    }
    let mut bytes = Vec::new();
    image
        .write_to(
            &mut std::io::Cursor::new(&mut bytes),
            image::ImageFormat::Png,
        )
        .expect("encode PNG");
    bytes
}

fn key(image: u32, placement: u32) -> rat_image::KittyImageKey {
    rat_image::KittyImageKey::try_new(image, placement).expect("key")
}

fn placement(columns: u16, rows: u16) -> rat_image::KittyPlacement {
    rat_image::KittyPlacement::try_new(columns, rows).expect("placement")
}

fn encoded_request<'a>(
    data: &'a [u8],
    key: rat_image::KittyImageKey,
    placement: rat_image::KittyPlacement,
) -> rat_image::KittyTransmitRequest<'a> {
    rat_image::KittyTransmitRequest {
        key,
        placement,
        source: rat_image::KittyImageSource::Encoded(data),
        unicode_placeholder: false,
    }
}

fn feed(oracle: &mut ReferenceTerminal, prepared: &rat_image::PreparedKittyImage) {
    oracle.feed(prepared.bytes());
}

fn tiny_png_case(cases: &mut usize) -> Result<(), String> {
    let profile = rat_image::TerminalImageLimits::conservative();
    let data = tiny_png();
    let prepared = rat_image::prepare_kitty_transmit(
        encoded_request(&data, key(42, 7), placement(4, 2)),
        &profile,
    )
    .map_err(|error| format!("tiny transmit failed: {error:?}"))?;
    let mut oracle = ReferenceTerminal::new(40, 10);
    feed(&mut oracle, &prepared);
    let snapshot = oracle.snapshot();
    expect_eq(snapshot.images.len(), 1, "image count")?;
    expect_eq(snapshot.images[0].id, 42, "image id")?;
    expect_eq(snapshot.images[0].format, 100, "image format")?;
    expect_eq(snapshot.images[0].quiet, QUIET, "quiet level")?;
    expect_eq(snapshot.placements.len(), 1, "placement count")?;
    expect_eq(snapshot.placements[0].columns, 4, "placement columns")?;
    expect_eq(snapshot.placements[0].rows, 2, "placement rows")?;
    if !snapshot.responses.is_empty() {
        return Err("q=2 transmit emitted a terminal response".to_string());
    }
    *cases += 1;
    Ok(())
}

fn chunked_case(cases: &mut usize) -> Result<(), String> {
    let profile = rat_image::TerminalImageLimits::conservative();
    let data = noisy_png(64, 64);
    let prepared = rat_image::prepare_kitty_transmit(
        encoded_request(&data, key(7, 9), placement(8, 4)),
        &profile,
    )
    .map_err(|error| format!("chunked transmit failed: {error:?}"))?;
    let mut oracle = ReferenceTerminal::new(40, 20);
    feed(&mut oracle, &prepared);
    let snapshot = oracle.snapshot();
    expect_eq(snapshot.images.len(), 1, "chunked image count")?;
    if snapshot.images[0].chunks < 2 {
        return Err(format!(
            "expected multiple chunks, saw {}",
            snapshot.images[0].chunks
        ));
    }
    expect_eq(
        snapshot.images[0].payload_bytes,
        data.len(),
        "chunked payload length",
    )?;
    if !snapshot.errors.is_empty() {
        return Err(format!("chunked oracle errors: {:?}", snapshot.errors));
    }
    *cases += 1;
    Ok(())
}

fn rgba_case(cases: &mut usize) -> Result<(), String> {
    let profile = rat_image::TerminalImageLimits::conservative();
    let pixels = [255u8, 0, 0, 255, 0, 255, 0, 255];
    let request = rat_image::KittyTransmitRequest {
        key: key(11, 3),
        placement: placement(2, 1),
        source: rat_image::KittyImageSource::Rgba8 {
            bytes: &pixels,
            width: 2,
            height: 1,
        },
        unicode_placeholder: false,
    };
    let prepared = rat_image::prepare_kitty_transmit(request, &profile)
        .map_err(|error| format!("rgba transmit failed: {error:?}"))?;
    let mut oracle = ReferenceTerminal::new(20, 5);
    feed(&mut oracle, &prepared);
    let snapshot = oracle.snapshot();
    expect_eq(snapshot.images.len(), 1, "rgba image count")?;
    expect_eq(snapshot.images[0].format, 32, "rgba format")?;
    expect_eq(snapshot.images[0].pixel_width, 2, "rgba width")?;
    expect_eq(snapshot.images[0].pixel_height, 1, "rgba height")?;
    expect_eq(snapshot.images[0].payload_bytes, 8, "rgba payload")?;
    *cases += 1;
    Ok(())
}

fn place_and_resize_case(cases: &mut usize) -> Result<(), String> {
    let profile = rat_image::TerminalImageLimits::conservative();
    let data = tiny_png();
    let mut oracle = ReferenceTerminal::new(40, 10);
    let transmit = rat_image::prepare_kitty_transmit(
        encoded_request(&data, key(42, 7), placement(4, 2)),
        &profile,
    )
    .map_err(|error| format!("place transmit failed: {error:?}"))?;
    feed(&mut oracle, &transmit);
    let place = rat_image::prepare_kitty_place(key(42, 7), placement(8, 3), false, &profile)
        .map_err(|error| format!("place failed: {error:?}"))?;
    feed(&mut oracle, &place);
    let snapshot = oracle.snapshot();
    expect_eq(snapshot.placements.len(), 1, "re-place keeps one placement")?;
    expect_eq(snapshot.placements[0].columns, 8, "re-place columns")?;
    expect_eq(snapshot.placements[0].rows, 3, "re-place rows")?;
    *cases += 1;
    Ok(())
}

fn delete_lifecycle_case(cases: &mut usize) -> Result<(), String> {
    let profile = rat_image::TerminalImageLimits::conservative();
    let data = tiny_png();
    let mut oracle = ReferenceTerminal::new(40, 10);
    let transmit = rat_image::prepare_kitty_transmit(
        encoded_request(&data, key(42, 7), placement(4, 2)),
        &profile,
    )
    .map_err(|error| format!("delete transmit failed: {error:?}"))?;
    feed(&mut oracle, &transmit);
    let placement_delete = rat_image::prepare_kitty_delete_placement(key(42, 7), &profile)
        .map_err(|error| format!("delete placement failed: {error:?}"))?;
    feed(&mut oracle, &placement_delete);
    let snapshot = oracle.snapshot();
    expect_eq(snapshot.placements.len(), 0, "placement removed")?;
    expect_eq(
        snapshot.images.len(),
        1,
        "image retained after placement delete",
    )?;
    let image_delete = rat_image::prepare_kitty_delete_image(key(42, 7), &profile)
        .map_err(|error| format!("delete image failed: {error:?}"))?;
    feed(&mut oracle, &image_delete);
    let snapshot = oracle.snapshot();
    expect_eq(
        snapshot.placements.len(),
        0,
        "placements after image delete",
    )?;
    expect_eq(snapshot.images.len(), 0, "image data removed")?;
    *cases += 1;
    Ok(())
}

fn replace_case(cases: &mut usize) -> Result<(), String> {
    let profile = rat_image::TerminalImageLimits::conservative();
    let data = tiny_png();
    let mut oracle = ReferenceTerminal::new(40, 10);
    let transmit = rat_image::prepare_kitty_transmit(
        encoded_request(&data, key(42, 7), placement(4, 2)),
        &profile,
    )
    .map_err(|error| format!("replace transmit failed: {error:?}"))?;
    feed(&mut oracle, &transmit);
    let replacement = rat_image::prepare_kitty_replace(
        encoded_request(&data, key(42, 7), placement(6, 3)),
        &profile,
    )
    .map_err(|error| format!("replace failed: {error:?}"))?;
    feed(&mut oracle, &replacement);
    let snapshot = oracle.snapshot();
    expect_eq(snapshot.images.len(), 1, "replace keeps one image")?;
    expect_eq(snapshot.placements.len(), 1, "replace keeps one placement")?;
    expect_eq(snapshot.placements[0].columns, 6, "replace columns")?;
    *cases += 1;
    Ok(())
}

fn cleanup_case(cases: &mut usize) -> Result<(), String> {
    let profile = rat_image::TerminalImageLimits::conservative();
    let data = tiny_png();
    let mut oracle = ReferenceTerminal::new(40, 10);
    for (image, placement_id) in [(1, 2), (3, 4)] {
        let transmit = rat_image::prepare_kitty_transmit(
            encoded_request(&data, key(image, placement_id), placement(2, 1)),
            &profile,
        )
        .map_err(|error| format!("cleanup transmit failed: {error:?}"))?;
        feed(&mut oracle, &transmit);
    }
    expect_eq(
        oracle.snapshot().images.len(),
        2,
        "two images before cleanup",
    )?;
    let keys = [key(1, 2), key(3, 4), key(1, 9)];
    let cleanup = rat_image::prepare_kitty_cleanup(&keys, &profile)
        .map_err(|error| format!("cleanup failed: {error:?}"))?;
    feed(&mut oracle, &cleanup);
    let snapshot = oracle.snapshot();
    expect_eq(snapshot.images.len(), 0, "all image data cleaned")?;
    expect_eq(snapshot.placements.len(), 0, "all placements cleaned")?;
    *cases += 1;
    Ok(())
}

fn placeholder_case(cases: &mut usize) -> Result<(), String> {
    let profile = rat_image::TerminalImageLimits::conservative();
    let data = tiny_png();
    let request = rat_image::KittyTransmitRequest {
        key: key(42, 7),
        placement: placement(2, 1),
        source: rat_image::KittyImageSource::Encoded(&data),
        unicode_placeholder: true,
    };
    let prepared = rat_image::prepare_kitty_unicode_placeholder(request, &profile)
        .map_err(|error| format!("placeholder failed: {error:?}"))?;
    let mut oracle = ReferenceTerminal::new(20, 5);
    feed(&mut oracle, &prepared);
    let snapshot = oracle.snapshot();
    expect_eq(snapshot.placements.len(), 1, "virtual placement")?;
    if !snapshot.placements[0].unicode_placeholder {
        return Err("placement was not marked as a Unicode placeholder".to_string());
    }
    let cell = snapshot.cell(0, 0).ok_or("missing placeholder cell")?;
    if cell.text != "\u{10EEEE}\u{0305}\u{0305}" {
        return Err(format!(
            "unexpected placeholder cell {:?}; placements={:?}; lines={:?}",
            cell.text,
            snapshot.placements,
            snapshot.text_lines()
        ));
    }
    if cell.fg != rats_terminal_oracle::oracle::ColorSpec::Rgb(42, 0, 0) {
        return Err(format!("placeholder id colour was {:?}", cell.fg));
    }
    expect_eq(
        snapshot.screen_text().matches('\u{10EEEE}').count(),
        2,
        "placeholder cell count",
    )?;
    *cases += 1;
    Ok(())
}

fn malformed_case(cases: &mut usize) -> Result<(), String> {
    let mut oracle = ReferenceTerminal::new(20, 5);
    oracle.feed(b"\x1b_Ggarbage\x1b\\");
    oracle.feed(b"\x1b_Ga=T,q=2,i=1,p=1,f=100,c=1,r=1;%%%not-base64%%%\x1b\\");
    oracle.feed(b"\x1b_Gm=0;QUJD\x1b\\");
    let snapshot = oracle.snapshot();
    expect_eq(
        snapshot.images.len(),
        0,
        "malformed input creates no images",
    )?;
    if snapshot.errors.len() < 2 {
        return Err(format!(
            "expected malformed-input diagnostics, saw {:?}",
            snapshot.errors
        ));
    }
    *cases += 1;
    Ok(())
}

fn response_suppression_case(cases: &mut usize) -> Result<(), String> {
    let mut oracle = ReferenceTerminal::new(20, 5);
    oracle.feed(b"\x1b_Ga=T,i=1,p=1,f=100,c=1,r=1;QUJD\x1b\\");
    let legacy_responses = oracle.snapshot().responses.len();
    if legacy_responses == 0 {
        return Err("legacy transmit without q did not request a response".to_string());
    }
    let before = oracle.snapshot().responses.len();
    oracle.feed(b"\x1b_Ga=T,q=2,i=2,p=2,f=100,c=1,r=1;QUJD\x1b\\");
    if oracle.snapshot().responses.len() != before {
        return Err("q=2 transmit emitted a response".to_string());
    }
    *cases += 1;
    Ok(())
}

fn ghostty_seam_case() -> Result<(), String> {
    #[cfg(not(feature = "ghostty-vt"))]
    {
        match ghostty_vt_oracle() {
            Ok(_) => {
                Err("libghostty unexpectedly available without the opt-in feature".to_string())
            }
            Err(error) => {
                if !error.dependency.contains("libghostty-vt")
                    || !error.dependency.contains("0.2.2")
                {
                    return Err(format!("ghostty seam dependency drift: {error:?}"));
                }
                Ok(())
            }
        }
    }
    #[cfg(feature = "ghostty-vt")]
    {
        let oracle = ghostty_vt_oracle()
            .map_err(|error| format!("pinned ghostty backend unavailable: {error:?}"))?;
        if oracle.profile() != "libghostty-vt-0.2.2" {
            return Err(format!("ghostty profile drift: {}", oracle.profile()));
        }
        Ok(())
    }
}

fn expect_eq<T: PartialEq + std::fmt::Debug>(
    actual: T,
    expected: T,
    label: &str,
) -> Result<(), String> {
    if actual == expected {
        Ok(())
    } else {
        Err(format!("{label}: expected {expected:?}, got {actual:?}"))
    }
}
