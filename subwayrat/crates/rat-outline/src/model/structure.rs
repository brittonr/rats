use crate::index::FoldState;
use crate::parse::HeadingSyntax;
use crate::todo::replace_todo_in_line;

use super::index::current_heading_index;
use super::messages::{OutlineDiagnostic, OutlineInvalidation, OutlineTransition};
use super::types::{CursorFacts, HeadingFact, MAX_HEADING_LEVEL, OutlineModel, ParserStrategy};

pub(super) fn change_current_fold<F>(model: &OutlineModel, change: F) -> OutlineTransition
where
    F: FnOnce(FoldState) -> FoldState,
{
    let Some(index) = current_heading_index(model) else {
        return OutlineTransition::ignored(model, Some(OutlineDiagnostic::NoCurrentHeading));
    };
    let mut candidate = model.clone();
    candidate.headings[index].fold = change(candidate.headings[index].fold);
    OutlineTransition::accepted(candidate, vec![OutlineInvalidation::Projection])
}

pub(super) fn set_all_folds(model: &OutlineModel, fold: FoldState) -> OutlineTransition {
    if model.headings.iter().all(|heading| heading.fold == fold) {
        return OutlineTransition::ignored(model, None);
    }
    let mut candidate = model.clone();
    for heading in &mut candidate.headings {
        heading.fold = fold;
    }
    OutlineTransition::accepted(candidate, vec![OutlineInvalidation::Projection])
}

pub(super) fn cycle_current_todo(candidate: &mut OutlineModel) -> Result<bool, OutlineDiagnostic> {
    let Some(index) = current_heading_index(candidate) else {
        return Err(OutlineDiagnostic::NoCurrentHeading);
    };
    if matches!(candidate.parser, ParserStrategy::Custom(_)) {
        return Err(OutlineDiagnostic::InvalidStructure);
    }
    if candidate.todo_keywords.is_empty() {
        return Ok(false);
    }
    let heading = &candidate.headings[index];
    let current = heading.todo.as_deref();
    let current_index = current.and_then(|keyword| {
        candidate
            .todo_keywords
            .iter()
            .position(|candidate| candidate == keyword)
    });
    let next = match current_index {
        Some(index) if index + 1 < candidate.todo_keywords.len() => {
            Some(candidate.todo_keywords[index + 1].as_str())
        }
        Some(_) => None,
        None => Some(candidate.todo_keywords[0].as_str()),
    };
    let line_index = heading.line.get();
    candidate.lines[line_index] = replace_todo_in_line(&candidate.lines[line_index], current, next);
    Ok(true)
}

pub(super) fn subtree_end(headings: &[HeadingFact], index: usize, total_lines: usize) -> usize {
    let level = headings[index].level;
    headings[index + 1..]
        .iter()
        .find(|heading| heading.level <= level)
        .map_or(total_lines, |heading| heading.line.get())
}

pub(super) fn can_demote_subtree(model: &OutlineModel, index: usize) -> bool {
    let end = subtree_end(&model.headings, index, model.lines.len());
    model.headings[index..]
        .iter()
        .take_while(|heading| heading.line.get() < end)
        .all(|heading| heading.level.get() < MAX_HEADING_LEVEL)
}

pub(super) fn adjust_current_subtree(
    candidate: &mut OutlineModel,
    delta: i8,
) -> Result<bool, OutlineDiagnostic> {
    let Some(index) = current_heading_index(candidate) else {
        return Err(OutlineDiagnostic::NoCurrentHeading);
    };
    if delta < 0 && candidate.headings[index].level.get() == 1 {
        return Ok(false);
    }
    if delta > 0 && !can_demote_subtree(candidate, index) {
        return Err(OutlineDiagnostic::InvalidStructure);
    }
    let start = candidate.headings[index].line.get();
    let end = subtree_end(&candidate.headings, index, candidate.lines.len());
    let syntax = match candidate.parser {
        ParserStrategy::Org => HeadingSyntax::Org,
        ParserStrategy::Markdown => HeadingSyntax::Markdown,
        ParserStrategy::Custom(_) => return Err(OutlineDiagnostic::InvalidStructure),
    };
    for heading in &candidate.headings[index..] {
        if heading.line.get() >= end {
            break;
        }
        adjust_marker(&mut candidate.lines[heading.line.get()], syntax, delta)?;
    }
    candidate.cursor.line = start;
    Ok(true)
}

fn adjust_marker(
    line: &mut String,
    syntax: HeadingSyntax,
    delta: i8,
) -> Result<(), OutlineDiagnostic> {
    let marker = match syntax {
        HeadingSyntax::Org => b'*',
        HeadingSyntax::Markdown => b'#',
    };
    let count = line.bytes().take_while(|byte| *byte == marker).count();
    let next = if delta < 0 {
        count.checked_sub(delta.unsigned_abs() as usize)
    } else {
        count.checked_add(delta as usize)
    }
    .filter(|level| (1..=MAX_HEADING_LEVEL).contains(level))
    .ok_or(OutlineDiagnostic::InvalidStructure)?;
    *line = format!(
        "{}{}",
        (marker as char).to_string().repeat(next),
        &line[count..]
    );
    Ok(())
}

fn sibling_index(headings: &[HeadingFact], index: usize, down: bool) -> Option<usize> {
    let level = headings[index].level;
    if down {
        for (next, heading) in headings.iter().enumerate().skip(index + 1) {
            if heading.level == level {
                return Some(next);
            }
            if heading.level < level {
                return None;
            }
        }
    } else {
        for previous in (0..index).rev() {
            if headings[previous].level == level {
                return Some(previous);
            }
            if headings[previous].level < level {
                return None;
            }
        }
    }
    None
}

pub(super) fn move_current_subtree(
    candidate: &mut OutlineModel,
    down: bool,
) -> Result<bool, OutlineDiagnostic> {
    let Some(index) = current_heading_index(candidate) else {
        return Err(OutlineDiagnostic::NoCurrentHeading);
    };
    let Some(sibling) = sibling_index(&candidate.headings, index, down) else {
        return Ok(false);
    };
    let current_start = candidate.headings[index].line.get();
    let current_end = subtree_end(&candidate.headings, index, candidate.lines.len());
    let sibling_start = candidate.headings[sibling].line.get();
    if down {
        let sibling_end = subtree_end(&candidate.headings, sibling, candidate.lines.len());
        let next_len = sibling_end - sibling_start;
        candidate.lines[current_start..sibling_end].rotate_left(current_end - current_start);
        candidate.cursor = CursorFacts {
            line: current_start + next_len,
            column: 0,
        };
    } else {
        candidate.lines[sibling_start..current_end].rotate_right(current_end - current_start);
        candidate.cursor = CursorFacts {
            line: sibling_start,
            column: 0,
        };
    }
    Ok(true)
}

pub(super) fn insert_heading(
    candidate: &mut OutlineModel,
    as_child: bool,
) -> Result<bool, OutlineDiagnostic> {
    let level = current_heading_index(candidate).map_or(1, |index| {
        candidate.headings[index].level.get() + usize::from(as_child)
    });
    if level > MAX_HEADING_LEVEL {
        return Err(OutlineDiagnostic::InvalidStructure);
    }
    let marker = match candidate.parser {
        ParserStrategy::Org => '*',
        ParserStrategy::Markdown => '#',
        ParserStrategy::Custom(_) => return Err(OutlineDiagnostic::InvalidStructure),
    };
    let insert_at = candidate.cursor.line + 1;
    candidate
        .lines
        .insert(insert_at, format!("{} ", marker.to_string().repeat(level)));
    candidate.cursor = CursorFacts {
        line: insert_at,
        column: level + 1,
    };
    Ok(true)
}
