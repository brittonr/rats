//! Checked 11-case Kitty oracle backed by `libghostty-vt 0.2.2`.
//!
//! This binary exists only when the `ghostty-vt` feature is enabled. The
//! default tools/workspace build never compiles Zig or libghostty. Run it with
//! `tools/check-ghostty-oracle.sh runtime`.

use libghostty_vt::kitty::graphics::ImageFormat;
use libghostty_vt::log::{Level, Logger};
use rats_terminal_oracle::ghostty::{
    GHOSTTY_COMMIT, GHOSTTY_VT_HEADER_SHA256, GhosttyTerminal, LIBGHOSTTY_VT_SHA256,
    LIBGHOSTTY_VT_SYS_SHA256, LIBGHOSTTY_VT_SYS_VERSION, LIBGHOSTTY_VT_VERSION, ZIG_VERSION,
    verify_build_info, verify_lock_pins,
};
use rats_terminal_oracle::oracle::{ColorSpec, SnapshotCell, TerminalSnapshot};
use rats_terminal_oracle::pty::{PtyOptions, PtySession};
use std::io::Write as _;
use std::path::Path;
use std::sync::Mutex;
use std::time::Duration;

static LOGS: Mutex<Vec<(Level, String, String)>> = Mutex::new(Vec::new());

struct CaptureLogger;

impl Logger for CaptureLogger {
    fn log(&self, level: Level, scope: &str, message: &str) {
        if let Ok(mut logs) = LOGS.lock() {
            logs.push((level, scope.to_string(), message.to_string()));
        }
    }
}

fn log_count() -> usize {
    LOGS.lock().map(|logs| logs.len()).unwrap_or(0)
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    if std::env::args().nth(1).as_deref() == Some("--emit-kitty") {
        emit_kitty();
        return Ok(());
    }
    if let Err(error) = run() {
        eprintln!("kitty-ghostty-oracle: {error}");
        std::process::exit(1);
    }
    Ok(())
}

fn run() -> Result<(), String> {
    let manifest = Path::new(env!("CARGO_MANIFEST_DIR"));
    verify_lock_pins(&manifest.join("Cargo.lock"))?;
    let info = verify_build_info()?;
    libghostty_vt::set_logger(Some(Box::new(CaptureLogger)))
        .map_err(|error| format!("install logger: {error}"))?;

    println!(
        "ghostty-pins crate={LIBGHOSTTY_VT_VERSION} crate_sha256={LIBGHOSTTY_VT_SHA256} sys={LIBGHOSTTY_VT_SYS_VERSION} sys_sha256={LIBGHOSTTY_VT_SYS_SHA256} zig={ZIG_VERSION} ghostty_commit={GHOSTTY_COMMIT} vt_h_sha256={GHOSTTY_VT_HEADER_SHA256} version={} optimize={} kitty_graphics={} lock=verified",
        info.version, info.optimize, info.kitty_graphics
    );

    let mut cases = 0_usize;
    let mut failures = Vec::new();
    macro_rules! case {
        ($name:literal, $body:expr) => {{
            match $body {
                Ok(()) => {
                    cases += 1;
                    println!("case {}: PASS", $name);
                }
                Err(error) => {
                    failures.push(format!("{}: {error}", $name));
                    println!("case {}: FAIL: {error}", $name);
                }
            }
        }};
    }

    case!("tiny-png", tiny_png_case());
    case!("pty-transmit", pty_transmit_case());
    case!("pty-subwayrat-shell", pty_subwayrat_shell_case());
    case!("resize-readback", resize_readback_case());
    case!("chunked", chunked_case());
    case!("rgba8", rgba_case());
    case!("place-resize", place_and_resize_case());
    case!("delete-lifecycle", delete_lifecycle_case());
    case!("replace", replace_case());
    case!("cleanup", cleanup_case());
    case!("unicode-placeholder", placeholder_case());
    case!("malformed", malformed_case());
    case!("response-suppression", response_suppression_case());

    println!("ghostty-oracle pass={cases} fail={}", failures.len());
    if failures.is_empty() {
        Ok(())
    } else {
        Err(failures.join("; "))
    }
}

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

fn pty_transmit_case() -> Result<(), String> {
    let executable = std::env::current_exe().map_err(|error| format!("current exe: {error}"))?;
    let oracle = GhosttyTerminal::new(40, 10)?;
    let session = PtySession::spawn_with_oracle(
        &executable,
        &["--emit-kitty"],
        PtyOptions {
            columns: 40,
            rows: 10,
            output_limit: 64 * 1024,
            timeout: Duration::from_secs(8),
        },
        oracle,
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
    if outcome.snapshot.images.len() != 1 {
        return Err(format!(
            "PTY image count: expected 1, got {}",
            outcome.snapshot.images.len()
        ));
    }
    if outcome.snapshot.images[0].id != 42 {
        return Err(format!(
            "PTY image id: expected 42, got {}",
            outcome.snapshot.images[0].id
        ));
    }
    if outcome.snapshot.placements.len() != 1 {
        return Err(format!(
            "PTY placement count: expected 1, got {}",
            outcome.snapshot.placements.len()
        ));
    }
    let placement = &outcome.snapshot.placements[0];
    expect_eq(placement.x, 0, "PTY placement column")?;
    expect_eq(placement.y, 0, "PTY placement row")?;
    expect_eq(placement.columns, 4, "PTY placement columns")?;
    expect_eq(placement.rows, 2, "PTY placement rows")?;
    if !outcome.snapshot.responses.is_empty() {
        return Err("PTY q=2 transmit emitted a response".to_string());
    }
    println!(
        "  pty-transmit: oracle={} images={} placement={},{};{}x{} responses={}",
        outcome.snapshot.profile(),
        outcome.snapshot.images.len(),
        placement.x,
        placement.y,
        placement.columns,
        placement.rows,
        outcome.snapshot.responses.len()
    );
    Ok(())
}

fn pty_subwayrat_shell_case() -> Result<(), String> {
    let shell = std::env::var_os("RAT_STARTER_BIN")
        .ok_or("RAT_STARTER_BIN is not set; build -p rat-starter and point the oracle at it")?;
    let shell = Path::new(&shell);
    if !shell.is_file() {
        return Err(format!(
            "RAT_STARTER_BIN does not name a file: {}",
            shell.display()
        ));
    }
    let oracle = GhosttyTerminal::new(40, 12)?;
    let mut session = PtySession::spawn_with_oracle(
        shell,
        &[],
        PtyOptions {
            columns: 40,
            rows: 12,
            output_limit: 256 * 1024,
            timeout: Duration::from_secs(8),
        },
        oracle,
    )?;
    session.wait_for_text("Count: 0", Duration::from_secs(8))?;
    let initial = session.wait_for_text("40x12", Duration::from_secs(8))?;
    let before = session.read_back();
    if initial.columns != 40 || initial.rows != 12 {
        return Err(format!(
            "starter initial viewport: expected 40x12, got {}x{}",
            initial.columns, initial.rows
        ));
    }
    if !before.lines.iter().any(|line| line.contains("Count: 0")) {
        return Err("starter read-back did not contain the rendered count".to_string());
    }
    if session.read_back_is_stale(&before) {
        return Err("starter read-back was stale immediately after capture".to_string());
    }
    session.resize(60, 20)?;
    let resized = session.wait_for(
        |snapshot| {
            snapshot.columns == 60
                && snapshot.rows == 20
                && snapshot.screen_text().contains("Count: 0")
                && snapshot.screen_text().contains("60x20")
        },
        Duration::from_secs(8),
    )?;
    if !session.read_back_is_stale(&before) {
        return Err("starter resize did not invalidate the pre-resize read-back".to_string());
    }
    let after = session.read_back();
    if !after.lines.iter().any(|line| line.contains("Count: 0")) {
        return Err("starter read-back lost the rendered count across the resize".to_string());
    }
    if after.columns != 60 || after.rows != 20 {
        return Err(format!(
            "starter resized read-back: expected 60x20, got {}x{}",
            after.columns, after.rows
        ));
    }
    if resized.errors.is_empty() {
        // Keep the interpreted screen live so the assertions above cannot
        // silently pass on a snapshot the library refused to build.
        if resized.cells.len() != usize::from(20) {
            return Err("starter resize lost visible rows".to_string());
        }
    } else {
        return Err(format!("starter oracle errors: {:?}", resized.errors));
    }
    session.send(b"q")?;
    let outcome = session.finish(Duration::from_secs(8))?;
    if !outcome.success {
        return Err("rat-starter shell exited unsuccessfully".to_string());
    }
    if outcome.snapshot.alternate_screen {
        return Err("rat-starter left the alternate screen active".to_string());
    }
    println!(
        "  pty-shell: target=rat-starter initial=40x12 resized=60x20 stale=yes cells=yes oracle={}",
        outcome.snapshot.profile()
    );
    Ok(())
}

fn resize_readback_case() -> Result<(), String> {
    let mut terminal = new_terminal(20, 4)?;
    for index in 1..=8 {
        terminal.vt_write(format!("line-{index}\r\n").as_bytes());
    }
    let before = terminal.read_back();
    if before.rows != 4 || before.columns != 20 {
        return Err(format!(
            "resize before: expected 20x4, got {}x{}",
            before.columns, before.rows
        ));
    }
    if terminal.read_back_is_stale(&before) {
        return Err("resize before read-back was stale immediately after capture".to_string());
    }
    if !before.lines.iter().any(|line| line.contains("line-8")) {
        return Err("resize before read-back lost the visible tail".to_string());
    }
    if !before.scrollback.iter().any(|line| line.contains("line-1")) {
        return Err(format!(
            "resize before read-back lost scrollback: {:?}",
            before.scrollback
        ));
    }
    terminal.resize(40, 8)?;
    if !terminal.read_back_is_stale(&before) {
        return Err("resize did not invalidate the pre-resize read-back".to_string());
    }
    let after = terminal.read_back();
    if after.columns != 40 || after.rows != 8 {
        return Err(format!(
            "resize after: expected 40x8, got {}x{}",
            after.columns, after.rows
        ));
    }
    if !after.lines.iter().any(|line| line.contains("line-8")) {
        return Err("resize after read-back lost the visible tail".to_string());
    }
    if !after.scrollback.iter().any(|line| line.contains("line-1")) {
        return Err("resize after read-back lost scrollback".to_string());
    }
    if terminal.read_back_is_stale(&after) {
        return Err("resize after read-back was stale immediately after capture".to_string());
    }
    terminal.vt_write(b"line-9\r\n");
    if !terminal.read_back_is_stale(&after) {
        return Err("streamed content did not invalidate the read-back".to_string());
    }
    println!(
        "  resize-readback: oracle={} from=20x4 to=40x8 scrollback={} stale=yes",
        after.profile,
        after.scrollback.len()
    );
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

fn new_terminal(columns: u16, rows: u16) -> Result<GhosttyTerminal, String> {
    GhosttyTerminal::new(columns, rows)
}

fn tiny_png_case() -> Result<(), String> {
    let profile = rat_image::TerminalImageLimits::conservative();
    let data = tiny_png();
    let prepared = rat_image::prepare_kitty_transmit(
        encoded_request(&data, key(42, 7), placement(4, 2)),
        &profile,
    )
    .map_err(|error| format!("prepare: {error:?}"))?;
    let mut terminal = new_terminal(40, 10)?;
    terminal.vt_write(prepared.bytes());
    let snapshot = terminal.snapshot();
    expect_eq(snapshot.images.len(), 1, "image count")?;
    expect_eq(snapshot.images[0].id, 42, "image id")?;
    expect_eq(snapshot.images[0].pixel_width, 1, "image width")?;
    expect_eq(snapshot.images[0].pixel_height, 1, "image height")?;
    expect_eq(snapshot.images[0].format, 32, "decoded RGBA format")?;
    expect_eq(snapshot.placements.len(), 1, "placement count")?;
    expect_eq(snapshot.placements[0].columns, 4, "placement columns")?;
    expect_eq(snapshot.placements[0].rows, 2, "placement rows")?;
    if !snapshot.responses.is_empty() {
        return Err(format!(
            "q=2 transmit emitted responses: {:?}",
            snapshot.responses
        ));
    }
    Ok(())
}

fn chunked_case() -> Result<(), String> {
    let profile = rat_image::TerminalImageLimits::conservative();
    let data = noisy_png(64, 64);
    let prepared = rat_image::prepare_kitty_transmit(
        encoded_request(&data, key(7, 9), placement(8, 4)),
        &profile,
    )
    .map_err(|error| format!("prepare: {error:?}"))?;
    let chunks = prepared
        .bytes()
        .windows(3)
        .filter(|window| window == b"m=1")
        .count()
        + 1;
    println!(
        "  chunked: png={} prepared={} m1={chunks}",
        data.len(),
        prepared.bytes().len()
    );
    if chunks < 2 {
        return Err(format!(
            "expected multiple prepared chunks, saw {chunks} in {} prepared bytes",
            prepared.bytes().len()
        ));
    }
    let mut terminal = new_terminal(40, 20)?;
    terminal.vt_write(prepared.bytes());
    let snapshot = terminal.snapshot();
    expect_eq(snapshot.images.len(), 1, "chunked image count")?;
    expect_eq(snapshot.images[0].pixel_width, 64, "chunked width")?;
    expect_eq(snapshot.images[0].pixel_height, 64, "chunked height")?;
    expect_eq(
        snapshot.images[0].payload_bytes,
        64 * 64 * 4,
        "chunked decoded RGBA bytes",
    )?;
    expect_eq(
        snapshot.placements[0].columns,
        8,
        "chunked placement columns",
    )?;
    expect_eq(snapshot.placements[0].rows, 4, "chunked placement rows")?;
    if !snapshot.responses.is_empty() {
        return Err(format!(
            "chunked emitted responses: {:?}",
            snapshot.responses
        ));
    }
    Ok(())
}

fn rgba_case() -> Result<(), String> {
    let profile = rat_image::TerminalImageLimits::conservative();
    let pixels = [255_u8, 0, 0, 255, 0, 255, 0, 255];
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
        .map_err(|e| format!("prepare: {e:?}"))?;
    let mut terminal = new_terminal(20, 5)?;
    terminal.vt_write(prepared.bytes());
    let graphics = terminal
        .terminal()
        .kitty_graphics()
        .map_err(|error| format!("kitty graphics: {error}"))?;
    let image = graphics.image(11).ok_or("RGBA image missing")?;
    expect_eq(
        image.format().map_err(|e| format!("format: {e}"))?,
        ImageFormat::Rgba,
        "rgba format",
    )?;
    expect_eq(
        image.width().map_err(|e| format!("width: {e}"))?,
        2,
        "rgba width",
    )?;
    expect_eq(
        image.height().map_err(|e| format!("height: {e}"))?,
        1,
        "rgba height",
    )?;
    expect_eq(
        image.data().map_err(|e| format!("data: {e}"))?.len(),
        8,
        "rgba payload",
    )?;
    Ok(())
}

fn place_and_resize_case() -> Result<(), String> {
    let profile = rat_image::TerminalImageLimits::conservative();
    let data = tiny_png();
    let mut terminal = new_terminal(40, 10)?;
    let transmit = rat_image::prepare_kitty_transmit(
        encoded_request(&data, key(42, 7), placement(4, 2)),
        &profile,
    )
    .map_err(|error| format!("transmit: {error:?}"))?;
    terminal.vt_write(transmit.bytes());
    let place = rat_image::prepare_kitty_place(key(42, 7), placement(8, 3), false, &profile)
        .map_err(|error| format!("place: {error:?}"))?;
    terminal.vt_write(place.bytes());
    let snapshot = terminal.snapshot();
    expect_eq(snapshot.placements.len(), 1, "re-place keeps one placement")?;
    expect_eq(snapshot.placements[0].columns, 8, "re-place columns")?;
    expect_eq(snapshot.placements[0].rows, 3, "re-place rows")?;
    Ok(())
}

fn delete_lifecycle_case() -> Result<(), String> {
    let profile = rat_image::TerminalImageLimits::conservative();
    let data = tiny_png();
    let mut terminal = new_terminal(40, 10)?;
    let transmit = rat_image::prepare_kitty_transmit(
        encoded_request(&data, key(42, 7), placement(4, 2)),
        &profile,
    )
    .map_err(|error| format!("transmit: {error:?}"))?;
    terminal.vt_write(transmit.bytes());
    let delete_placement = rat_image::prepare_kitty_delete_placement(key(42, 7), &profile)
        .map_err(|error| format!("delete placement: {error:?}"))?;
    terminal.vt_write(delete_placement.bytes());
    if !terminal.snapshot().placements.is_empty() {
        return Err("placement was not removed".to_string());
    }
    if !terminal.image_present(42)? {
        return Err("image data was removed with its placement".to_string());
    }
    let delete_image = rat_image::prepare_kitty_delete_image(key(42, 7), &profile)
        .map_err(|error| format!("delete image: {error:?}"))?;
    terminal.vt_write(delete_image.bytes());
    if !terminal.snapshot().placements.is_empty() {
        return Err("placements survived image delete".to_string());
    }
    if terminal.image_present(42)? {
        return Err("image data survived delete".to_string());
    }
    Ok(())
}

fn replace_case() -> Result<(), String> {
    let profile = rat_image::TerminalImageLimits::conservative();
    let data = tiny_png();
    let mut terminal = new_terminal(40, 10)?;
    let transmit = rat_image::prepare_kitty_transmit(
        encoded_request(&data, key(42, 7), placement(4, 2)),
        &profile,
    )
    .map_err(|error| format!("transmit: {error:?}"))?;
    terminal.vt_write(transmit.bytes());
    let replacement = rat_image::prepare_kitty_replace(
        encoded_request(&data, key(42, 7), placement(6, 3)),
        &profile,
    )
    .map_err(|error| format!("replace: {error:?}"))?;
    terminal.vt_write(replacement.bytes());
    let snapshot = terminal.snapshot();
    expect_eq(snapshot.images.len(), 1, "replace keeps one image")?;
    expect_eq(snapshot.placements.len(), 1, "replace keeps one placement")?;
    expect_eq(snapshot.placements[0].columns, 6, "replace columns")?;
    Ok(())
}

fn cleanup_case() -> Result<(), String> {
    let profile = rat_image::TerminalImageLimits::conservative();
    let data = tiny_png();
    let mut terminal = new_terminal(40, 10)?;
    for (image, placement_id) in [(1, 2), (3, 4)] {
        let transmit = rat_image::prepare_kitty_transmit(
            encoded_request(&data, key(image, placement_id), placement(2, 1)),
            &profile,
        )
        .map_err(|error| format!("transmit: {error:?}"))?;
        terminal.vt_write(transmit.bytes());
    }
    expect_eq(
        terminal.snapshot().images.len(),
        2,
        "two images before cleanup",
    )?;
    let keys = [key(1, 2), key(3, 4), key(1, 9)];
    let cleanup = rat_image::prepare_kitty_cleanup(&keys, &profile)
        .map_err(|error| format!("cleanup: {error:?}"))?;
    terminal.vt_write(cleanup.bytes());
    let snapshot = terminal.snapshot();
    expect_eq(snapshot.images.len(), 0, "all image data cleaned")?;
    expect_eq(snapshot.placements.len(), 0, "all placements cleaned")?;
    Ok(())
}

fn placeholder_case() -> Result<(), String> {
    let profile = rat_image::TerminalImageLimits::conservative();
    let data = tiny_png();
    let request = rat_image::KittyTransmitRequest {
        key: key(42, 7),
        placement: placement(2, 1),
        source: rat_image::KittyImageSource::Encoded(&data),
        unicode_placeholder: true,
    };
    let prepared = rat_image::prepare_kitty_unicode_placeholder(request, &profile)
        .map_err(|error| format!("prepare: {error:?}"))?;
    let mut terminal = new_terminal(20, 5)?;
    terminal.vt_write(prepared.bytes());
    let snapshot = terminal.snapshot();
    expect_eq(snapshot.placements.len(), 1, "virtual placement")?;
    if !snapshot.placements[0].unicode_placeholder {
        return Err("placement was not marked virtual".to_string());
    }
    let count = snapshot.screen_text().matches('\u{10EEEE}').count();
    expect_eq(count, 2, "placeholder cell count")?;
    let first_fg = first_fg(&snapshot);
    println!(
        "  placeholder first_fg={first_fg:?} text={:?}",
        snapshot.screen_text()
    );
    expect_eq(first_fg, Some(ColorSpec::Rgb(42, 0, 0)), "placeholder fg")?;
    Ok(())
}

fn first_fg(snapshot: &TerminalSnapshot) -> Option<ColorSpec> {
    fn first(row: &[SnapshotCell]) -> Option<ColorSpec> {
        for cell in row {
            if cell.fg != ColorSpec::Default {
                return Some(cell.fg);
            }
        }
        None
    }
    snapshot.cells.iter().find_map(|row| first(row))
}

fn malformed_case() -> Result<(), String> {
    let mut terminal = new_terminal(20, 5)?;
    let before_logs = log_count();
    terminal.vt_write(b"\x1b_Ggarbage\x1b\\");
    terminal.vt_write(b"\x1b_Ga=T,q=2,i=1,p=1,f=100,c=1,r=1;%%%not-base64%%%\x1b\\");
    terminal.vt_write(b"\x1b_Gm=0;QUJD\x1b\\");
    let snapshot = terminal.snapshot();
    expect_eq(
        snapshot.images.len(),
        0,
        "malformed input creates no images",
    )?;
    let logged = log_count().saturating_sub(before_logs);
    println!(
        "  malformed: captured_logs={logged} responses={}",
        snapshot.responses.len()
    );
    if logged == 0 {
        return Err("libghostty logged no malformed-input diagnostic".to_string());
    }
    let profile = rat_image::TerminalImageLimits::conservative();
    let data = tiny_png();
    let prepared = rat_image::prepare_kitty_transmit(
        encoded_request(&data, key(77, 1), placement(1, 1)),
        &profile,
    )
    .map_err(|error| format!("post-malformed transmit: {error:?}"))?;
    terminal.vt_write(prepared.bytes());
    if !terminal.image_present(77)? {
        return Err("terminal did not recover after malformed input".to_string());
    }
    Ok(())
}

fn response_suppression_case() -> Result<(), String> {
    let mut terminal = new_terminal(20, 5)?;
    terminal.vt_write(b"\x1b_Ga=T,i=1,p=1,f=100,c=1,r=1;QUJD\x1b\\");
    let before = terminal.response_count();
    if before == 0 {
        return Err("legacy transmit without q did not request a response".to_string());
    }
    terminal.vt_write(b"\x1b_Ga=T,q=2,i=2,p=2,f=100,c=1,r=1;QUJD\x1b\\");
    let after = terminal.response_count();
    if after != before {
        return Err(format!(
            "q=2 transmit emitted a response ({before} -> {after})"
        ));
    }
    Ok(())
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
