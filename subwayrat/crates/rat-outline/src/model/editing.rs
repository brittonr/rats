use super::messages::{
    CursorMove, OutlineDiagnostic, OutlineInvalidation, OutlineTransition, TextEdit,
};
use super::types::{CursorFacts, OutlineModel};

pub(super) fn clamp_cursor(cursor: CursorFacts, lines: &[String]) -> CursorFacts {
    let line = cursor.line.min(lines.len().saturating_sub(1));
    let column = floor_char_boundary(&lines[line], cursor.column.min(lines[line].len()));
    CursorFacts { line, column }
}

fn floor_char_boundary(text: &str, mut index: usize) -> usize {
    while index > 0 && !text.is_char_boundary(index) {
        index -= 1;
    }
    index
}

fn previous_char_boundary(text: &str, index: usize) -> usize {
    text[..index]
        .char_indices()
        .next_back()
        .map_or(0, |(offset, _)| offset)
}

fn next_char_boundary(text: &str, index: usize) -> usize {
    text[index..]
        .char_indices()
        .nth(1)
        .map_or(text.len(), |(offset, _)| index + offset)
}

pub(super) fn apply_text_edit(
    candidate: &mut OutlineModel,
    edit: TextEdit,
) -> Result<bool, OutlineDiagnostic> {
    let cursor = candidate.cursor;
    if cursor.line >= candidate.lines.len()
        || cursor.column > candidate.lines[cursor.line].len()
        || !candidate.lines[cursor.line].is_char_boundary(cursor.column)
    {
        return Err(OutlineDiagnostic::InvalidCursor);
    }
    match edit {
        TextEdit::Insert('\n') => {
            let suffix = candidate.lines[cursor.line].split_off(cursor.column);
            candidate.lines.insert(cursor.line + 1, suffix);
            candidate.cursor = CursorFacts {
                line: cursor.line + 1,
                column: 0,
            };
            Ok(true)
        }
        TextEdit::Insert(character) => {
            candidate.lines[cursor.line].insert(cursor.column, character);
            candidate.cursor.column += character.len_utf8();
            Ok(true)
        }
        TextEdit::DeleteBackward if cursor.column > 0 => {
            let previous = previous_char_boundary(&candidate.lines[cursor.line], cursor.column);
            candidate.lines[cursor.line].drain(previous..cursor.column);
            candidate.cursor.column = previous;
            Ok(true)
        }
        TextEdit::DeleteBackward if cursor.line > 0 => {
            let suffix = candidate.lines.remove(cursor.line);
            let previous_line = cursor.line - 1;
            let column = candidate.lines[previous_line].len();
            candidate.lines[previous_line].push_str(&suffix);
            candidate.cursor = CursorFacts {
                line: previous_line,
                column,
            };
            Ok(true)
        }
        TextEdit::DeleteBackward => Ok(false),
        TextEdit::DeleteForward if cursor.column < candidate.lines[cursor.line].len() => {
            let next = next_char_boundary(&candidate.lines[cursor.line], cursor.column);
            candidate.lines[cursor.line].drain(cursor.column..next);
            Ok(true)
        }
        TextEdit::DeleteForward if cursor.line + 1 < candidate.lines.len() => {
            let suffix = candidate.lines.remove(cursor.line + 1);
            candidate.lines[cursor.line].push_str(&suffix);
            Ok(true)
        }
        TextEdit::DeleteForward => Ok(false),
        TextEdit::DeleteWordBackward if cursor.column == 0 => {
            apply_text_edit(candidate, TextEdit::DeleteBackward)
        }
        TextEdit::DeleteWordBackward => {
            let prefix = &candidate.lines[cursor.line][..cursor.column];
            let mut start = cursor.column;
            let mut saw_non_whitespace = false;
            for (offset, character) in prefix.char_indices().rev() {
                if saw_non_whitespace && character.is_whitespace() {
                    break;
                }
                if !character.is_whitespace() {
                    saw_non_whitespace = true;
                }
                start = offset;
            }
            candidate.lines[cursor.line].drain(start..cursor.column);
            candidate.cursor.column = start;
            Ok(true)
        }
    }
}

pub(super) fn move_cursor(model: &OutlineModel, movement: CursorMove) -> OutlineTransition {
    let mut candidate = model.clone();
    let old = candidate.cursor;
    candidate.cursor = match movement {
        CursorMove::Left if old.column > 0 => CursorFacts {
            line: old.line,
            column: previous_char_boundary(&candidate.lines[old.line], old.column),
        },
        CursorMove::Left if old.line > 0 => CursorFacts {
            line: old.line - 1,
            column: candidate.lines[old.line - 1].len(),
        },
        CursorMove::Left => old,
        CursorMove::Right if old.column < candidate.lines[old.line].len() => CursorFacts {
            line: old.line,
            column: next_char_boundary(&candidate.lines[old.line], old.column),
        },
        CursorMove::Right if old.line + 1 < candidate.lines.len() => CursorFacts {
            line: old.line + 1,
            column: 0,
        },
        CursorMove::Right => old,
        CursorMove::Up if old.line > 0 => CursorFacts {
            line: old.line - 1,
            column: floor_char_boundary(
                &candidate.lines[old.line - 1],
                old.column.min(candidate.lines[old.line - 1].len()),
            ),
        },
        CursorMove::Up => old,
        CursorMove::Down if old.line + 1 < candidate.lines.len() => CursorFacts {
            line: old.line + 1,
            column: floor_char_boundary(
                &candidate.lines[old.line + 1],
                old.column.min(candidate.lines[old.line + 1].len()),
            ),
        },
        CursorMove::Down => old,
        CursorMove::Home => CursorFacts {
            line: old.line,
            column: 0,
        },
        CursorMove::End => CursorFacts {
            line: old.line,
            column: candidate.lines[old.line].len(),
        },
        CursorMove::To(target) => {
            if target.line >= candidate.lines.len()
                || target.column > candidate.lines[target.line].len()
                || !candidate.lines[target.line].is_char_boundary(target.column)
            {
                return OutlineTransition::rejected(model, OutlineDiagnostic::InvalidCursor);
            }
            target
        }
    };
    if candidate.cursor == old {
        OutlineTransition::ignored(model, None)
    } else {
        OutlineTransition::accepted(
            candidate,
            vec![OutlineInvalidation::Cursor, OutlineInvalidation::Projection],
        )
    }
}
