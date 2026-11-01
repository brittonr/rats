use rat_diff::{DiffLineKind, DiffView};

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        self.0.wrapping_mul(0x2545F4914F6CDD1D)
    }
    fn below(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }
}
const LINES: &[&str] = &[
    "alpha",
    "beta",
    "",
    "  indented",
    "中文",
    "é",
    "gamma",
    "delta",
    "x",
];

fn random_text(rng: &mut Rng) -> String {
    let count = rng.below(12);
    let mut text = String::new();
    for _ in 0..count {
        text.push_str(LINES[rng.below(LINES.len())]);
        text.push('\n');
    }
    if rng.below(3) == 0 && !text.is_empty() {
        text.pop();
    }
    if rng.below(5) == 0 {
        text = text.replace('\n', "\r\n");
    }
    text
}

fn split_lines(text: &str) -> Vec<String> {
    text.lines().map(str::to_string).collect()
}

/// Applies the rendered hunks to `old`, checking every hunk header against the position it must
/// start at, and returns the reconstructed text.
fn apply(diff: &DiffView, old: &str) -> Result<Vec<String>, String> {
    let old_lines = split_lines(old);
    let mut position = 0usize; // zero-based index into old_lines
    let mut output: Vec<String> = Vec::new();
    let mut index = 0usize;
    while index < diff.lines.len() {
        let line = &diff.lines[index];
        index += 1;
        if line.kind != DiffLineKind::HunkHeader {
            continue;
        }
        let header = line
            .text
            .strip_prefix("@@ -")
            .and_then(|rest| rest.split_once(" +"))
            .and_then(|(old_part, new_part)| {
                let (old_start, old_len) = old_part.split_once(',')?;
                let (new_range, _) = new_part.split_once(" @@")?;
                let (new_start, new_len) = new_range.split_once(',')?;
                Some((
                    old_start.parse::<usize>().ok()?,
                    old_len.parse::<usize>().ok()?,
                    new_start.parse::<usize>().ok()?,
                    new_len.parse::<usize>().ok()?,
                ))
            })
            .ok_or_else(|| format!("unparsable hunk header {:?}", line.text))?;
        let (old_start, old_len, _new_start, new_len) = header;
        let expected_start = if old_len == 0 { position } else { position + 1 };
        if old_start != expected_start {
            return Err(format!(
                "hunk starts at old line {old_start}, expected {expected_start} (position {position}, header {:?})",
                line.text
            ));
        }
        output.extend_from_slice(
            &old_lines[position.min(old_lines.len())..position.min(old_lines.len())],
        );
        let mut old_used = 0usize;
        let mut new_used = 0usize;
        while old_used < old_len || new_used < new_len {
            let Some(body) = diff.lines.get(index) else {
                return Err(format!(
                    "hunk ended early: {old_used}/{old_len} old, {new_used}/{new_len} new"
                ));
            };
            index += 1;
            match &body.kind {
                DiffLineKind::Context => {
                    let body_text = body
                        .text
                        .strip_prefix(' ')
                        .ok_or_else(|| format!("context without prefix: {:?}", body.text))?;
                    let expected = old_lines.get(position + old_used).ok_or_else(|| {
                        format!("context past end of old text at {position}+{old_used}")
                    })?;
                    if body_text != expected {
                        return Err(format!(
                            "context mismatch: {:?} vs {:?}",
                            body_text, expected
                        ));
                    }
                    output.push(body_text.to_string());
                    old_used += 1;
                    new_used += 1;
                }
                DiffLineKind::Removed => {
                    let body_text = body
                        .text
                        .strip_prefix('-')
                        .ok_or_else(|| format!("removal without prefix: {:?}", body.text))?;
                    let expected = old_lines
                        .get(position + old_used)
                        .ok_or_else(|| format!("removal past end at {position}+{old_used}"))?;
                    if body_text != expected {
                        return Err(format!(
                            "removal mismatch: {:?} vs {:?}",
                            body_text, expected
                        ));
                    }
                    old_used += 1;
                }
                DiffLineKind::Added => {
                    let body_text = body
                        .text
                        .strip_prefix('+')
                        .ok_or_else(|| format!("addition without prefix: {:?}", body.text))?;
                    output.push(body_text.to_string());
                    new_used += 1;
                }
                other => {
                    return Err(format!(
                        "unexpected {other:?} inside a hunk: {:?}",
                        body.text
                    ));
                }
            }
        }
        if old_used != old_len || new_used != new_len {
            return Err(format!(
                "hunk counts disagree: used {old_used}/{old_len} old, {new_used}/{new_len} new"
            ));
        }
        position += old_len;
    }
    output.extend_from_slice(&old_lines[position.min(old_lines.len())..]);
    Ok(output)
}

#[test]
fn rendered_hunks_rebuild_the_new_lines() {
    let mut failures = Vec::new();
    for seed in 1..=300u64 {
        let mut rng = Rng(seed.wrapping_mul(0x9E3779B97F4A7C15) | 1);
        let old = random_text(&mut rng);
        let new = random_text(&mut rng);
        let Ok(diff) = DiffView::from_contents("file.txt", &old, &new) else {
            failures.push(format!("seed {seed}: diff rejected"));
            continue;
        };
        match apply(&diff, &old) {
            Ok(applied) if applied == new.lines().map(str::to_string).collect::<Vec<_>>() => {}
            Ok(applied) => failures.push(format!(
                "seed {seed}: old {old:?} new {new:?} applied {applied:?}"
            )),
            Err(error) => failures.push(format!("seed {seed}: old {old:?} new {new:?}: {error}")),
        }
    }
    assert!(failures.is_empty());
}
