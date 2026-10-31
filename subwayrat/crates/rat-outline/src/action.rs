//! Action enum and dispatch for the outline editor.

use crate::fold::{cycle_visibility, cycle_visibility_global, visible_lines};
use crate::index::{FoldState, subtree_range};
use crate::model::MAX_HEADING_LEVEL;
use crate::parse::HeadingSyntax;
use crate::state::OutlineState;
use crate::structure::{demote, move_subtree_down, move_subtree_up, promote};
use crate::todo::{cycle_todo, keyword_end_in_line};

/// Actions that can be performed on an outline.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    // ── Folding ──
    /// Cycle visibility of the heading at cursor: folded→children→all→folded.
    CycleVisibility,
    /// Fold all headings.
    FoldAll,
    /// Unfold all headings.
    UnfoldAll,

    // ── Structure ──
    /// Promote heading (and subtree) at cursor — decrease level.
    Promote,
    /// Demote heading (and subtree) at cursor — increase level.
    Demote,
    /// Move subtree at cursor above its previous sibling.
    MoveSubtreeUp,
    /// Move subtree at cursor below its next sibling.
    MoveSubtreeDown,

    // ── TODO ──
    /// Cycle the TODO keyword on the heading at cursor.
    CycleTodo,

    // ── Heading insertion ──
    /// Insert a new heading at the same level after the current subtree.
    InsertHeading,
    /// Insert a new sub-heading (level + 1) after the current line.
    InsertSubheading,

    // ── Text editing (delegated to inner Editor) ──
    InsertChar(char),
    DeleteBack,
    DeleteForward,
    DeleteWordBack,
    MoveLeft,
    MoveRight,
    MoveUp,
    MoveDown,
    MoveHome,
    MoveEnd,
}

/// Result of handling an action.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ActionResult {
    /// Action was handled, state changed.
    Handled,
    /// Action was not applicable (e.g. promote at level 1).
    Noop,
}

/// Process an action on the outline state.
pub fn handle_action(state: &mut OutlineState, action: Action) -> ActionResult {
    state.ensure_index();

    // A custom parser does not grant authority to rewrite built-in markers.
    if matches!(
        action,
        Action::Promote
            | Action::Demote
            | Action::CycleTodo
            | Action::InsertHeading
            | Action::InsertSubheading
    ) && state.uses_custom_parser()
    {
        return ActionResult::Noop;
    }

    match action {
        Action::CycleVisibility => {
            if let Some(hi) = state.current_heading_idx() {
                cycle_visibility(&mut state.headings, hi);
                ActionResult::Handled
            } else {
                ActionResult::Noop
            }
        }
        Action::FoldAll => {
            cycle_visibility_global(&mut state.headings, FoldState::Folded);
            ActionResult::Handled
        }
        Action::UnfoldAll => {
            cycle_visibility_global(&mut state.headings, FoldState::All);
            ActionResult::Handled
        }
        Action::Promote => {
            if let Some(hi) = state.current_heading_idx() {
                let syntax = state.syntax();
                let mut lines = state.lines().to_vec();
                if promote(&mut lines, &state.headings, hi, syntax) {
                    replace_buffer(state, &lines);
                    ActionResult::Handled
                } else {
                    ActionResult::Noop
                }
            } else {
                ActionResult::Noop
            }
        }
        Action::Demote => {
            if let Some(hi) = state.current_heading_idx() {
                let syntax = state.syntax();
                let mut lines = state.lines().to_vec();
                if demote(&mut lines, &state.headings, hi, syntax) {
                    replace_buffer(state, &lines);
                    ActionResult::Handled
                } else {
                    ActionResult::Noop
                }
            } else {
                ActionResult::Noop
            }
        }
        Action::MoveSubtreeUp => {
            if let Some(hi) = state.current_heading_idx() {
                let mut lines = state.lines().to_vec();
                if let Some(new_line) = move_subtree_up(&mut lines, &state.headings, hi) {
                    replace_buffer(state, &lines);
                    state.editor.set_cursor(new_line.get(), 0);
                    ActionResult::Handled
                } else {
                    ActionResult::Noop
                }
            } else {
                ActionResult::Noop
            }
        }
        Action::MoveSubtreeDown => {
            if let Some(hi) = state.current_heading_idx() {
                let mut lines = state.lines().to_vec();
                if let Some(new_line) = move_subtree_down(&mut lines, &state.headings, hi) {
                    replace_buffer(state, &lines);
                    state.editor.set_cursor(new_line.get(), 0);
                    ActionResult::Handled
                } else {
                    ActionResult::Noop
                }
            } else {
                ActionResult::Noop
            }
        }
        Action::CycleTodo => {
            if let Some(hi) = state.current_heading_idx() {
                let heading = state.headings[hi.get()].clone();
                let kws = state.todo_keywords.clone();
                let heading_line = heading.line.get();
                let (cursor_line, cursor_col) =
                    (state.editor.cursor_line(), state.editor.cursor_col());
                let old_len = state.lines()[heading_line].len();
                let keyword_end = keyword_end_in_line(&state.lines()[heading_line], &heading);
                cycle_todo(state.editor.content_mut(), &heading, &kws);
                if cursor_line == heading_line {
                    // The rewrite changes the heading line's length. Text after the keyword
                    // keeps its place relative to the end of the line, so shift a cursor that
                    // was past the keyword by the change; `set_cursor` clamps the column and
                    // snaps it to a character boundary, as a stale column would otherwise
                    // panic the next edit.
                    let new_len = state.lines()[heading_line].len();
                    let column = if cursor_col >= keyword_end {
                        (cursor_col + new_len).saturating_sub(old_len)
                    } else {
                        cursor_col
                    };
                    state.editor.set_cursor(cursor_line, column);
                }
                state.mark_dirty();
                ActionResult::Handled
            } else {
                ActionResult::Noop
            }
        }
        Action::InsertHeading => insert_heading_after(state, false),
        Action::InsertSubheading => insert_heading_after(state, true),

        // ── Text editing delegation ──
        Action::InsertChar(c) => {
            state.editor.insert_char(c);
            state.mark_dirty();
            ActionResult::Handled
        }
        Action::DeleteBack => {
            state.editor.delete_back();
            state.mark_dirty();
            ActionResult::Handled
        }
        Action::DeleteForward => {
            state.editor.delete_forward();
            state.mark_dirty();
            ActionResult::Handled
        }
        Action::DeleteWordBack => {
            state.editor.delete_word_back();
            state.mark_dirty();
            ActionResult::Handled
        }
        Action::MoveLeft => {
            let before = (state.editor.cursor_line(), state.editor.cursor_col());
            state.editor.move_left();
            keep_cursor_visible(state, before, Travel::Backward);
            ActionResult::Handled
        }
        Action::MoveRight => {
            let before = (state.editor.cursor_line(), state.editor.cursor_col());
            state.editor.move_right();
            keep_cursor_visible(state, before, Travel::Forward);
            ActionResult::Handled
        }
        Action::MoveUp => {
            let cl = state.editor.cursor_line();
            let visible = visible_lines(&state.headings, state.line_count());
            if let Some(line) = adjacent_visible_line(&visible, cl, Travel::Backward) {
                let col = state.editor.cursor_col();
                state.editor.set_cursor(line, col);
            }
            ActionResult::Handled
        }
        Action::MoveDown => {
            let cl = state.editor.cursor_line();
            let visible = visible_lines(&state.headings, state.line_count());
            if let Some(line) = adjacent_visible_line(&visible, cl, Travel::Forward) {
                let col = state.editor.cursor_col();
                state.editor.set_cursor(line, col);
            }
            ActionResult::Handled
        }
        Action::MoveHome => {
            state.editor.move_home();
            ActionResult::Handled
        }
        Action::MoveEnd => {
            state.editor.move_end();
            ActionResult::Handled
        }
    }
}

/// Direction of a cursor move through the document.
#[derive(Clone, Copy)]
enum Travel {
    Backward,
    Forward,
}

/// The visible line nearest to `line` in `travel`'s direction. `visible` is the ascending list
/// from [`visible_lines`]; `line` itself need not be in it (a cursor can rest on a hidden line
/// after a fold or an edit).
fn adjacent_visible_line(visible: &[usize], line: usize, travel: Travel) -> Option<usize> {
    match travel {
        Travel::Backward => {
            let end = visible.partition_point(|&shown| shown < line);
            end.checked_sub(1).map(|at| visible[at])
        }
        Travel::Forward => visible
            .get(visible.partition_point(|&shown| shown <= line))
            .copied(),
    }
}

/// After a left/right move that may have crossed a line break: if the cursor landed on a line a
/// fold hides, move on to the end (backward) or start (forward) of the nearest visible line, or
/// back to `before` when no visible line lies that way. Editing invisible text is never useful.
fn keep_cursor_visible(state: &mut OutlineState, before: (usize, usize), travel: Travel) {
    let (line, col) = before;
    let landed = state.editor.cursor_line();
    if landed == line {
        return;
    }
    let visible = visible_lines(&state.headings, state.line_count());
    if visible.binary_search(&landed).is_ok() {
        return;
    }
    match adjacent_visible_line(&visible, line, travel) {
        Some(target) => {
            let col = match travel {
                Travel::Backward => state.lines()[target].len(),
                Travel::Forward => 0,
            };
            state.editor.set_cursor(target, col);
        }
        None => state.editor.set_cursor(line, col),
    }
}

/// Replace the entire buffer content and rebuild index.
fn replace_buffer(state: &mut OutlineState, new_lines: &[String]) {
    let cursor_line = state.editor.cursor_line();
    let cursor_col = state.editor.cursor_col();
    load_buffer_lines(state, new_lines);
    state.editor.set_cursor(cursor_line, cursor_col);
}

/// Preserve every in-memory line while retaining `load_text`'s file terminator rule.
fn load_buffer_lines(state: &mut OutlineState, lines: &[String]) {
    let mut text = String::with_capacity(lines.iter().map(|line| line.len() + 1).sum());
    for line in lines {
        text.push_str(line);
        text.push('\n');
    }
    state.load_text(&text);
}

/// Insert a new heading after the current subtree or line.
fn insert_heading_after(state: &mut OutlineState, sub: bool) -> ActionResult {
    let current = state.current_heading_idx();
    let level = if let Some(hi) = current {
        let base = state.headings[hi.get()].level.get();
        if sub && base >= MAX_HEADING_LEVEL {
            return ActionResult::Noop;
        }
        if sub { base + 1 } else { base }
    } else {
        1
    };

    let marker = match state.syntax() {
        HeadingSyntax::Org => "*".repeat(level),
        HeadingSyntax::Markdown => "#".repeat(level),
    };

    let insert_at = if sub {
        state.editor.cursor_line() + 1
    } else {
        current.map_or(state.editor.cursor_line() + 1, |hi| {
            subtree_range(&state.headings, hi, state.line_count())
                .end
                .get()
        })
    };
    let new_line = format!("{} ", marker);

    let mut lines = state.lines().to_vec();
    lines.insert(insert_at, new_line);
    load_buffer_lines(state, &lines);
    state.editor.set_cursor(insert_at, marker.len() + 1);
    ActionResult::Handled
}
