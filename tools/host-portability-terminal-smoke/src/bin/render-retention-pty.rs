//! Drives the streaming-retention fixture through a real PTY and checks the
//! interpreted head/tail window, omission notices, scroll state, follow
//! resume, and incremental streaming updates.

use rats_terminal_oracle::oracle::{TerminalSnapshot, TerminalStateOracle as _};
use rats_terminal_oracle::pty::{CHECKPOINT_TIMEOUT, PtyOptions, PtySession};
use std::path::Path;
use std::time::Duration;

const OUTPUT_LIMIT: usize = 256 * 1024;

fn main() {
    let Some(fixture) = std::env::args_os().nth(1).map(std::path::PathBuf::from) else {
        eprintln!("usage: render-retention-pty /path/to/render-retention-fixture");
        std::process::exit(64);
    };
    if let Err(error) = run(&fixture) {
        eprintln!("render-retention-pty: {error}");
        std::process::exit(1);
    }
}

fn run(fixture: &Path) -> Result<(), String> {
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

    let initial = session.wait_for_text(
        "retention: records=12 omitted=0 auto=true",
        CHECKPOINT_TIMEOUT,
    )?;
    assert_screen(&initial, "initial")?;
    assert_visible_records(&initial, "initial", &[3, 4, 5, 6, 7, 8, 9, 10, 11, 12])?;
    assert_no_notice(&initial, "initial")?;
    expect(&initial, "↓follow")?;

    session.send(b"nn")?;
    let streamed = session.wait_for_text(
        "retention: records=28 omitted=12 auto=true",
        CHECKPOINT_TIMEOUT,
    )?;
    assert_screen(&streamed, "streamed")?;
    assert_visible_records(&streamed, "streamed", &[8, 21, 22, 23, 24, 25, 26, 27, 28])?;
    assert_notice(&streamed, "streamed", 12)?;
    expect(&streamed, "↓follow")?;

    session.send(b"k")?;
    let scrolled = session.wait_for_text(
        "retention: records=28 omitted=12 auto=false",
        CHECKPOINT_TIMEOUT,
    )?;
    assert_screen(&scrolled, "scrolled")?;
    assert_visible_records(&scrolled, "scrolled", &[4, 5, 6, 7, 8, 21, 22, 23, 24])?;
    assert_notice(&scrolled, "scrolled", 12)?;
    expect(&scrolled, "scroll")?;

    // Streaming continues while the window is scrolled away from the tail.
    session.send(b"nn")?;
    let scrolled_more = session.wait_for_text(
        "retention: records=44 omitted=28 auto=false",
        CHECKPOINT_TIMEOUT,
    )?;
    assert_screen(&scrolled_more, "scrolled-more")?;
    assert_visible_records(
        &scrolled_more,
        "scrolled-more",
        &[4, 5, 6, 7, 8, 37, 38, 39, 40],
    )?;
    assert_notice(&scrolled_more, "scrolled-more", 28)?;
    reject(&scrolled_more, "record-044")?;

    session.send(b"f")?;
    let resumed = session.wait_for_text(
        "retention: records=44 omitted=28 auto=true",
        CHECKPOINT_TIMEOUT,
    )?;
    assert_screen(&resumed, "resumed")?;
    assert_visible_records(&resumed, "resumed", &[8, 37, 38, 39, 40, 41, 42, 43, 44])?;
    assert_notice(&resumed, "resumed", 28)?;
    expect(&resumed, "↓follow")?;

    session.send(b"g")?;
    let top = session.wait_for_text(
        "retention: records=44 omitted=28 auto=false",
        CHECKPOINT_TIMEOUT,
    )?;
    assert_screen(&top, "top")?;
    assert_visible_records(&top, "top", &[1, 2, 3, 4, 5, 6, 7, 8, 37])?;
    assert_notice(&top, "top", 28)?;

    // A newer update grows the omission count without moving the top window.
    session.send(b"n")?;
    let top_streamed = session.wait_for_text(
        "retention: records=52 omitted=36 auto=false",
        CHECKPOINT_TIMEOUT,
    )?;
    assert_screen(&top_streamed, "top-streamed")?;
    assert_visible_records(&top_streamed, "top-streamed", &[1, 2, 3, 4, 5, 6, 7, 8, 45])?;
    assert_notice(&top_streamed, "top-streamed", 36)?;
    reject(&top_streamed, "record-052")?;

    // Scrolling back down to the bottom re-enables follow.
    session.send(b"jj")?;
    let follow_restored = session.wait_for_text(
        "retention: records=52 omitted=36 auto=true",
        CHECKPOINT_TIMEOUT,
    )?;
    assert_screen(&follow_restored, "follow-restored")?;
    assert_visible_records(
        &follow_restored,
        "follow-restored",
        &[8, 45, 46, 47, 48, 49, 50, 51, 52],
    )?;
    assert_notice(&follow_restored, "follow-restored", 36)?;
    expect(&follow_restored, "↓follow")?;

    session.send(b"q")?;
    let outcome = session.finish(Duration::from_secs(8))?;
    if !outcome.success {
        return Err("retention fixture exited unsuccessfully".to_string());
    }
    if outcome.snapshot.alternate_screen {
        return Err("retention fixture left the alternate screen active".to_string());
    }
    println!(
        "retention-pty oracle={} checkpoints=12,28,44,52 cases=retained-head,retained-tail,omission-notice,scroll-away,streaming,follow-resume,order,cleanup",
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

/// Requires the visible record sequence to match exactly, in screen order.
/// Extra, duplicated, reordered, or stale rows fail.
fn assert_visible_records(
    snapshot: &TerminalSnapshot,
    checkpoint: &str,
    expected: &[u32],
) -> Result<(), String> {
    let actual = visible_records(snapshot);
    if actual != expected {
        return Err(format!(
            "{checkpoint} visible records were {actual:?}, expected {expected:?}; screen was:\n{}",
            snapshot.screen_text()
        ));
    }
    Ok(())
}

fn visible_records(snapshot: &TerminalSnapshot) -> Vec<u32> {
    let mut records = Vec::new();
    for line in snapshot.text_lines() {
        let mut rest = line.as_str();
        while let Some(start) = rest.find("record-") {
            let digits = &rest[start + "record-".len()..];
            let number: String = digits.chars().take_while(char::is_ascii_digit).collect();
            if number.len() == 3 {
                if let Ok(value) = number.parse() {
                    records.push(value);
                }
            }
            rest = digits;
        }
    }
    records
}

fn assert_no_notice(snapshot: &TerminalSnapshot, checkpoint: &str) -> Result<(), String> {
    if snapshot.screen_text().contains("lines omitted") {
        return Err(format!(
            "{checkpoint} displayed an omission notice before truncation; screen was:\n{}",
            snapshot.screen_text()
        ));
    }
    Ok(())
}

fn assert_notice(
    snapshot: &TerminalSnapshot,
    checkpoint: &str,
    omitted: usize,
) -> Result<(), String> {
    let needle = format!("┄ {omitted} lines omitted ┄");
    let text = snapshot.screen_text();
    if !text.contains(&needle) {
        return Err(format!(
            "{checkpoint} missing {needle:?}; screen was:\n{text}"
        ));
    }
    if text.matches("lines omitted").count() != 1 {
        return Err(format!(
            "{checkpoint} duplicated the omission notice; screen was:\n{text}"
        ));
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

#[cfg(test)]
mod tests {
    use super::*;
    use rats_terminal_oracle::oracle::ReferenceTerminal;

    fn snapshot(lines: &[&str]) -> TerminalSnapshot {
        let mut terminal = ReferenceTerminal::new(24, lines.len() as u16);
        terminal.feed(lines.join("\r\n").as_bytes());
        terminal.snapshot()
    }

    #[test]
    fn retention_window_rejects_deleted_reordered_and_duplicated_rows() {
        let expected = [1, 2, 3];
        assert!(
            assert_visible_records(
                &snapshot(&["record-001", "record-002", "record-003"]),
                "synthetic",
                &expected
            )
            .is_ok()
        );
        assert!(
            assert_visible_records(
                &snapshot(&["record-001", "record-003"]),
                "synthetic",
                &expected
            )
            .is_err()
        );
        assert!(
            assert_visible_records(
                &snapshot(&["record-002", "record-001", "record-003"]),
                "synthetic",
                &expected
            )
            .is_err()
        );
        assert!(
            assert_visible_records(
                &snapshot(&["record-001", "record-002", "record-003", "record-003"]),
                "synthetic",
                &expected
            )
            .is_err()
        );
    }
}
