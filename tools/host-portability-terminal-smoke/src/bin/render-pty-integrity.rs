//! Drives the deterministic Ratatui fixture through a real PTY and checks
//! interpreted cells rather than wire substrings.

use rats_terminal_oracle::oracle::{TerminalSnapshot, TerminalStateOracle as _};
use rats_terminal_oracle::pty::{CHECKPOINT_TIMEOUT, PtyOptions, PtySession};
use std::path::PathBuf;
use std::time::Duration;

const OUTPUT_LIMIT: usize = 256 * 1024;

fn main() {
    let Some(fixture) = std::env::args_os().nth(1).map(PathBuf::from) else {
        eprintln!("usage: render-pty-integrity /path/to/render-integrity-fixture");
        std::process::exit(64);
    };
    if let Err(error) = run(&fixture) {
        eprintln!("render-pty-integrity: {error}");
        std::process::exit(1);
    }
}

fn run(fixture: &PathBuf) -> Result<(), String> {
    let mut session = PtySession::spawn(
        fixture,
        &[],
        PtyOptions {
            columns: 80,
            rows: 24,
            output_limit: OUTPUT_LIMIT,
            timeout: CHECKPOINT_TIMEOUT,
        },
    )?;

    let initial = session.wait_for_text("viewport: 80x24", CHECKPOINT_TIMEOUT)?;
    assert_screen(&initial, "initial")?;
    expect(&initial, "wide: 你好世界")?;
    expect(&initial, "combining: e\u{0301} a\u{0308}")?;
    expect(&initial, "emoji: 🚀🧪")?;
    expect(&initial, "record-01")?;
    reject(&initial, "record-20")?;
    assert_record_order(&initial, "initial")?;
    expect(&initial, "long:")?;
    assert_cell(&initial, 6, 1, "你", 2)?;
    assert_cell(&initial, 8, 1, "好", 2)?;
    assert_cell(&initial, 11, 2, "e\u{0301}", 1)?;
    assert_cell(&initial, 13, 2, "a\u{0308}", 1)?;
    assert_cell(&initial, 7, 3, "🚀", 2)?;
    assert_cell(&initial, 9, 3, "🧪", 2)?;
    expect(&initial, "wrap-tail")?;

    session.resize(100, 30)?;
    let resized = session.wait_for_text("viewport: 100x30", CHECKPOINT_TIMEOUT)?;
    assert_screen(&resized, "resized")?;
    reject(&resized, "80x24")?;
    expect(&resized, "record-01")?;
    expect(&resized, "record-20")?;
    assert_record_order(&resized, "resized")?;
    expect(&resized, "wide: 你好世界")?;
    expect(&resized, "wrap-tail")?;
    expect(&resized, "combining: e\u{0301} a\u{0308}")?;
    if resized.count("wide:") != 1 {
        return Err("a legitimate redraw duplicated the wide record".to_string());
    }

    session.resize(60, 16)?;
    let narrow = session.wait_for_text("viewport: 60x16", CHECKPOINT_TIMEOUT)?;
    assert_screen(&narrow, "narrow")?;
    reject(&narrow, "100x30")?;
    expect(&narrow, "record-01")?;
    reject(&narrow, "record-20")?;
    assert_record_order(&narrow, "narrow")?;
    expect(&narrow, "wide: 你好世界")?;
    expect(&narrow, "wrap-tail")?;

    session.send(b"q")?;
    let outcome = session.finish(Duration::from_secs(8))?;
    if !outcome.success {
        return Err("renderer fixture exited unsuccessfully".to_string());
    }
    if outcome.snapshot.alternate_screen {
        return Err("renderer fixture left the alternate screen active".to_string());
    }
    println!(
        "renderer PTY wide/combining/wrap/clip/resize integrity passed ({} bytes, oracle={})",
        outcome.bytes.len(),
        rats_terminal_oracle::oracle::ReferenceTerminal::new(1, 1).profile()
    );
    Ok(())
}

fn assert_screen(snapshot: &TerminalSnapshot, checkpoint: &str) -> Result<(), String> {
    if !snapshot.errors.is_empty() {
        return Err(format!(
            "{checkpoint} oracle errors: {}",
            snapshot.errors.join("; ")
        ));
    }
    if !snapshot.alternate_screen {
        return Err(format!("{checkpoint} was not on the alternate screen"));
    }
    Ok(())
}

fn assert_cell(
    snapshot: &TerminalSnapshot,
    column: u16,
    row: u16,
    text: &str,
    width: u8,
) -> Result<(), String> {
    let cell = snapshot
        .cell(column, row)
        .ok_or_else(|| format!("missing cell {column},{row}"))?;
    if cell.text != text || cell.width != width {
        return Err(format!(
            "cell {column},{row} was {:?} width {}, expected {text:?} width {width}",
            cell.text, cell.width
        ));
    }
    Ok(())
}

/// Requires the visible record rows to remain contiguous and increasing, so a
/// reordered frame cannot pass merely because every label is still present.
fn assert_record_order(snapshot: &TerminalSnapshot, checkpoint: &str) -> Result<(), String> {
    let numbers = snapshot
        .text_lines()
        .iter()
        .filter_map(|line| {
            let start = line.find("record-")? + "record-".len();
            let digits: String = line[start..]
                .chars()
                .take_while(char::is_ascii_digit)
                .collect();
            digits.parse::<u32>().ok()
        })
        .collect::<Vec<_>>();
    if numbers.len() < 2 {
        return Err(format!(
            "{checkpoint} exposed {} ordered record rows",
            numbers.len()
        ));
    }
    if numbers[0] != 1 {
        return Err(format!("{checkpoint} started at record-{:02}", numbers[0]));
    }
    for pair in numbers.windows(2) {
        if pair[1] != pair[0] + 1 {
            return Err(format!(
                "{checkpoint} reordered or skipped records: {} then {}",
                pair[0], pair[1]
            ));
        }
    }
    Ok(())
}

fn expect(snapshot: &TerminalSnapshot, needle: &str) -> Result<(), String> {
    if snapshot.screen_text().contains(needle) {
        Ok(())
    } else {
        Err(format!(
            "missing {needle:?}; screen was:\n{}",
            snapshot.screen_text()
        ))
    }
}

fn reject(snapshot: &TerminalSnapshot, needle: &str) -> Result<(), String> {
    if snapshot.screen_text().contains(needle) {
        Err(format!(
            "stale {needle:?} remained visible; screen was:\n{}",
            snapshot.screen_text()
        ))
    } else {
        Ok(())
    }
}
