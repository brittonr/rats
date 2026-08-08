use portable_pty::{CommandBuilder, PtySize, native_pty_system};
use std::io::{Read as _, Write as _};
use std::path::PathBuf;
use std::time::{Duration, Instant};

const TIMEOUT: Duration = Duration::from_secs(8);
const OUTPUT_LIMIT: usize = 64 * 1024;

fn main() {
    let binary = std::env::args_os().nth(1).map(PathBuf::from);
    let Some(binary) = binary else {
        eprintln!("usage: starter-pty-smoke /path/to/rat-starter");
        std::process::exit(64);
    };
    if let Err(error) = run(&binary) {
        eprintln!("starter-pty-smoke: {error}");
        std::process::exit(1);
    }
}

fn run(binary: &PathBuf) -> Result<(), String> {
    redirected_input_fails(binary)?;
    let output = run_pty(binary)?;
    for marker in [
        "Rats Linux starter",
        "Count:",
        "Acknowledged:",
        "100x30",
        "\u{1b}[?25h",
        "\u{1b}[?1049l",
    ] {
        if !output.contains(marker) {
            return Err(format!("missing bounded PTY marker: {marker:?}"));
        }
    }
    println!("starter Linux PTY render/input/resize/effect/cleanup smoke passed");
    Ok(())
}

fn redirected_input_fails(binary: &PathBuf) -> Result<(), String> {
    let output = std::process::Command::new(binary)
        .output()
        .map_err(|error| format!("redirected launch failed: {error}"))?;
    if output.status.success()
        || !String::from_utf8_lossy(&output.stderr).contains("requires an interactive TTY")
    {
        return Err("missing-TTY negative did not fail closed".to_string());
    }
    Ok(())
}

fn run_pty(binary: &PathBuf) -> Result<String, String> {
    let pair = native_pty_system()
        .openpty(PtySize {
            rows: 24,
            cols: 80,
            pixel_width: 0,
            pixel_height: 0,
        })
        .map_err(|error| format!("PTY open failed: {error}"))?;
    let command = CommandBuilder::new(binary);
    let mut child = pair
        .slave
        .spawn_command(command)
        .map_err(|error| format!("PTY spawn failed: {error}"))?;
    drop(pair.slave);

    let mut reader = pair
        .master
        .try_clone_reader()
        .map_err(|error| format!("PTY reader clone failed: {error}"))?;
    let reader_thread = std::thread::spawn(move || {
        let mut bytes = Vec::new();
        reader.read_to_end(&mut bytes).map(|_| bytes)
    });
    let mut writer = pair
        .master
        .take_writer()
        .map_err(|error| format!("PTY writer failed: {error}"))?;

    std::thread::sleep(Duration::from_millis(100));
    pair.master
        .resize(PtySize {
            rows: 30,
            cols: 100,
            pixel_width: 0,
            pixel_height: 0,
        })
        .map_err(|error| format!("PTY resize failed: {error}"))?;
    std::thread::sleep(Duration::from_millis(50));
    writer
        .write_all(b"ixarqu")
        .map_err(|error| format!("PTY input failed: {error}"))?;
    writer
        .flush()
        .map_err(|error| format!("PTY flush failed: {error}"))?;

    let deadline = Instant::now() + TIMEOUT;
    let status = loop {
        if let Some(status) = child
            .try_wait()
            .map_err(|error| format!("PTY wait failed: {error}"))?
        {
            break status;
        }
        if Instant::now() >= deadline {
            child
                .kill()
                .map_err(|error| format!("timed-out child kill failed: {error}"))?;
            return Err("starter PTY scenario timed out".to_string());
        }
        std::thread::sleep(Duration::from_millis(10));
    };
    drop(writer);
    drop(pair.master);
    let bytes = reader_thread
        .join()
        .map_err(|_| "PTY reader panicked".to_string())?
        .map_err(|error| format!("PTY read failed: {error}"))?;
    if !status.success() {
        return Err(format!("starter exited with {status}"));
    }
    if bytes.len() > OUTPUT_LIMIT {
        return Err(format!("PTY output exceeded {OUTPUT_LIMIT} bytes"));
    }
    Ok(String::from_utf8_lossy(&bytes).into_owned())
}
