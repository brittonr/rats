use crate::index::FoldState;

use super::editing::{apply_text_edit, clamp_cursor, move_cursor};
use super::index::{build_index, normalize_lines, valid_todo_keywords, validate_lines};
use super::messages::{
    OutlineDiagnostic, OutlineIntent, OutlineInvalidation, OutlineMessage, OutlineTransition,
    TransitionDisposition,
};
use super::structure::{
    adjust_current_subtree, change_current_fold, cycle_current_todo, insert_heading,
    move_current_subtree, set_all_folds,
};
use super::types::{
    ContentRevision, CustomParserCapability, MAX_VISIBLE_ROWS, OutlineModel, ParserStrategy,
};

/// Applies one typed message without renderer or application effects.
#[must_use]
pub fn update(
    model: &OutlineModel,
    message: OutlineMessage,
    custom: Option<CustomParserCapability<'_>>,
) -> OutlineTransition {
    match message {
        OutlineMessage::Edit {
            expected_revision,
            edit,
        } => update_content(model, expected_revision, custom, move |candidate| {
            apply_text_edit(candidate, edit)
        }),
        OutlineMessage::ReplaceContent {
            expected_revision,
            lines,
        } => update_content(model, expected_revision, custom, move |candidate| {
            validate_lines(&lines)?;
            candidate.lines = normalize_lines(lines);
            candidate.cursor = clamp_cursor(candidate.cursor, &candidate.lines);
            Ok(true)
        }),
        OutlineMessage::MoveCursor(movement) => move_cursor(model, movement),
        OutlineMessage::CycleVisibility => change_current_fold(model, |fold| fold.cycle()),
        OutlineMessage::FoldAll => set_all_folds(model, FoldState::Folded),
        OutlineMessage::UnfoldAll => set_all_folds(model, FoldState::All),
        OutlineMessage::CycleTodo { expected_revision } => {
            update_content(model, expected_revision, custom, cycle_current_todo)
        }
        OutlineMessage::Promote { expected_revision } => {
            update_content(model, expected_revision, custom, |candidate| {
                adjust_current_subtree(candidate, -1)
            })
        }
        OutlineMessage::Demote { expected_revision } => {
            update_content(model, expected_revision, custom, |candidate| {
                adjust_current_subtree(candidate, 1)
            })
        }
        OutlineMessage::MoveSubtreeUp { expected_revision } => {
            update_content(model, expected_revision, custom, |candidate| {
                move_current_subtree(candidate, false)
            })
        }
        OutlineMessage::MoveSubtreeDown { expected_revision } => {
            update_content(model, expected_revision, custom, |candidate| {
                move_current_subtree(candidate, true)
            })
        }
        OutlineMessage::InsertHeading {
            expected_revision,
            as_child,
        } => update_content(model, expected_revision, custom, |candidate| {
            insert_heading(candidate, as_child)
        }),
        OutlineMessage::SetParser {
            expected_revision,
            parser,
        } => {
            if let Err(diagnostic) = check_revision(model, expected_revision) {
                return OutlineTransition::rejected(model, diagnostic);
            }
            if parser == model.parser {
                return OutlineTransition::ignored(model, None);
            }
            let mut candidate = model.clone();
            candidate.parser = parser;
            finish_content_update(model, candidate, custom)
        }
        OutlineMessage::SetTodoKeywords(keywords) => {
            if !valid_todo_keywords(&keywords) {
                return OutlineTransition::rejected(model, OutlineDiagnostic::InvalidTodoPolicy);
            }
            if keywords == model.todo_keywords {
                return OutlineTransition::ignored(model, None);
            }
            let mut candidate = model.clone();
            candidate.todo_keywords = keywords;
            if matches!(model.parser, ParserStrategy::Custom(_)) {
                OutlineTransition::accepted(candidate, vec![OutlineInvalidation::Projection])
            } else {
                finish_content_update(model, candidate, None)
            }
        }
        OutlineMessage::ViewportChanged(viewport) => {
            if viewport.visible_rows > MAX_VISIBLE_ROWS {
                OutlineTransition::rejected(model, OutlineDiagnostic::InvalidViewport)
            } else {
                OutlineTransition::accepted(model.clone(), vec![OutlineInvalidation::Renderer])
            }
        }
        OutlineMessage::RequestSave => OutlineTransition {
            model: model.clone(),
            disposition: TransitionDisposition::Accepted,
            diagnostics: Vec::new(),
            invalidation: Vec::new(),
            intents: vec![OutlineIntent::SaveRequested {
                revision: model.revision,
                lines: model.lines.clone(),
            }],
        },
        OutlineMessage::Cancel => OutlineTransition::ignored(model, None),
    }
}

fn update_content<F>(
    model: &OutlineModel,
    expected_revision: ContentRevision,
    custom: Option<CustomParserCapability<'_>>,
    operation: F,
) -> OutlineTransition
where
    F: FnOnce(&mut OutlineModel) -> Result<bool, OutlineDiagnostic>,
{
    if let Err(diagnostic) = check_revision(model, expected_revision) {
        return OutlineTransition::rejected(model, diagnostic);
    }
    let mut candidate = model.clone();
    match operation(&mut candidate) {
        Ok(false) => OutlineTransition::ignored(model, None),
        Ok(true) => finish_content_update(model, candidate, custom),
        Err(diagnostic) => OutlineTransition::rejected(model, diagnostic),
    }
}

fn finish_content_update(
    previous: &OutlineModel,
    mut candidate: OutlineModel,
    custom: Option<CustomParserCapability<'_>>,
) -> OutlineTransition {
    if let Err(diagnostic) = validate_lines(&candidate.lines) {
        return OutlineTransition::rejected(previous, diagnostic);
    }
    let Some(next_revision) = previous.revision.next() else {
        return OutlineTransition::rejected(previous, OutlineDiagnostic::RevisionOverflow);
    };
    let headings = match build_index(
        &candidate.lines,
        &candidate.parser,
        custom,
        &candidate.todo_keywords,
        &previous.headings,
        &mut candidate.next_heading_id,
    ) {
        Ok(headings) => headings,
        Err(diagnostic) => return OutlineTransition::rejected(previous, diagnostic),
    };
    candidate.revision = next_revision;
    candidate.headings = headings;
    candidate.cursor = clamp_cursor(candidate.cursor, &candidate.lines);
    OutlineTransition::accepted(
        candidate,
        vec![
            OutlineInvalidation::Content,
            OutlineInvalidation::Index,
            OutlineInvalidation::Cursor,
            OutlineInvalidation::Projection,
        ],
    )
}

fn check_revision(
    model: &OutlineModel,
    expected: ContentRevision,
) -> Result<(), OutlineDiagnostic> {
    if expected == model.revision {
        Ok(())
    } else {
        Err(OutlineDiagnostic::StaleRevision {
            expected,
            actual: model.revision,
        })
    }
}
