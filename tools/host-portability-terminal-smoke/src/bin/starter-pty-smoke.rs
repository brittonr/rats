use rats_terminal_oracle::oracle::TerminalStateOracle as _;
use rats_terminal_oracle::pty::{CHECKPOINT_TIMEOUT, PtyOptions, PtySession};
use std::path::{Path, PathBuf};
use std::time::Duration;

const OUTPUT_LIMIT: usize = 256 * 1024;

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
    no_color_cues(binary)?;
    let mut session = PtySession::spawn(
        binary,
        &[],
        PtyOptions {
            columns: 80,
            rows: 24,
            output_limit: OUTPUT_LIMIT,
            timeout: CHECKPOINT_TIMEOUT,
        },
    )?;

    let initial = session.wait_for_text("80x24", CHECKPOINT_TIMEOUT)?;
    assert_screen(&initial, "initial")?;
    expect(&initial, "Rats Linux starter")?;
    expect(&initial, "Count: 0")?;
    expect(&initial, "Acknowledged: none")?;
    if initial.columns != 80 || initial.rows != 24 {
        return Err(format!(
            "initial dimensions were {}x{}",
            initial.columns, initial.rows
        ));
    }

    session.resize(100, 30)?;
    let resized = session.wait_for_text("100x30", CHECKPOINT_TIMEOUT)?;
    assert_screen(&resized, "resized")?;
    expect(&resized, "Count: 0")?;
    reject(&resized, "80x24")?;
    if resized.columns != 100 || resized.rows != 30 {
        return Err(format!(
            "resized dimensions were {}x{}",
            resized.columns, resized.rows
        ));
    }

    session.send(b"iii")?;
    let counted = session.wait_for_text("Count: 3", CHECKPOINT_TIMEOUT)?;
    assert_screen(&counted, "counted")?;
    if counted.count("Count: 3") != 1 {
        return Err(format!(
            "expected one visible Count: 3 record, saw {}",
            counted.count("Count: 3")
        ));
    }
    for stale in ["Count: 1", "Count: 2"] {
        reject(&counted, stale)?;
    }

    session.send(b"q")?;
    let outcome = session.finish(Duration::from_secs(8))?;
    if !outcome.success {
        return Err("starter exited unsuccessfully".to_string());
    }
    if outcome.bytes.len() > OUTPUT_LIMIT {
        return Err(format!(
            "PTY output exceeded {OUTPUT_LIMIT} bytes: {}",
            outcome.bytes.len()
        ));
    }
    for marker in [b"\x1b[?25h".as_slice(), b"\x1b[?1049l".as_slice()] {
        if !outcome
            .bytes
            .windows(marker.len())
            .any(|window| window == marker)
        {
            return Err(format!(
                "missing cleanup sequence {:?}",
                String::from_utf8_lossy(marker)
            ));
        }
    }
    println!(
        "starter Linux PTY render/input/resize/effect/cleanup integrity passed ({} bytes, oracle={})",
        outcome.bytes.len(),
        rats_terminal_oracle::oracle::ReferenceTerminal::new(1, 1).profile()
    );
    Ok(())
}

fn no_color_cues(binary: &Path) -> Result<(), String> {
    let mut session = PtySession::spawn_with_env(
        binary,
        &[],
        PtyOptions {
            columns: 80,
            rows: 24,
            output_limit: OUTPUT_LIMIT,
            timeout: CHECKPOINT_TIMEOUT,
        },
        &[("NO_COLOR", "1")],
    )?;
    let snapshot = session.wait_for_text("colour: none (NO_COLOR)", CHECKPOINT_TIMEOUT)?;
    assert_screen(&snapshot, "no-color")?;
    expect(&snapshot, "Count: 0")?;
    for cue in ["focus [*]", "error [!]", "selection [>]"] {
        expect(&snapshot, cue)?;
    }
    session.send(b"q")?;
    let outcome = session.finish(Duration::from_secs(8))?;
    if !outcome.success {
        return Err("NO_COLOR starter exited unsuccessfully".to_string());
    }
    if outcome.snapshot.alternate_screen {
        return Err("NO_COLOR session left the alternate screen active".to_string());
    }
    Ok(())
}

fn expect(
    snapshot: &rats_terminal_oracle::oracle::TerminalSnapshot,
    needle: &str,
) -> Result<(), String> {
    if snapshot.screen_text().contains(needle) {
        Ok(())
    } else {
        Err(format!(
            "missing {needle:?}; screen was:\n{}",
            snapshot.screen_text()
        ))
    }
}

fn reject(
    snapshot: &rats_terminal_oracle::oracle::TerminalSnapshot,
    needle: &str,
) -> Result<(), String> {
    if snapshot.screen_text().contains(needle) {
        Err(format!(
            "stale {needle:?} remained visible; screen was:\n{}",
            snapshot.screen_text()
        ))
    } else {
        Ok(())
    }
}

fn assert_screen(
    snapshot: &rats_terminal_oracle::oracle::TerminalSnapshot,
    checkpoint: &str,
) -> Result<(), String> {
    if !snapshot.errors.is_empty() {
        return Err(format!(
            "{checkpoint} oracle errors: {}",
            snapshot.errors.join("; ")
        ));
    }
    if snapshot.alternate_screen != true {
        return Err(format!("{checkpoint} was not on the alternate screen"));
    }
    Ok(())
}

fn redirected_input_fails(binary: &Path) -> Result<(), String> {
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
