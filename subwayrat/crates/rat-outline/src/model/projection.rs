use crate::index::{FoldState, OutlineLine};

use super::index::current_heading_index;
use super::messages::{OutlineDiagnostic, OutlineInvalidation, ViewportFacts};
use super::structure::{can_demote_subtree, subtree_end};
use super::types::{
    ContentRevision, CursorFacts, HeadingFact, HeadingId, MAX_VISIBLE_ROWS, OutlineModel,
    ParserStrategy,
};

/// One immutable visible-line projection.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VisibleLine {
    /// Source document line.
    pub line: OutlineLine,
    /// Accepted line text.
    pub text: String,
    /// Stable heading identity when this line is a heading.
    pub heading: Option<HeadingId>,
    /// Fold state when this line is a heading.
    pub fold: Option<FoldState>,
    /// True when the accepted cursor is on this line.
    pub cursor: bool,
}

/// Logical actions eligible at the current accepted state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EligibleAction {
    /// Fold operations are available.
    Fold,
    /// TODO cycling is available.
    CycleTodo,
    /// Promotion is available.
    Promote,
    /// Demotion is available without exceeding the accepted heading depth.
    Demote,
    /// Subtree movement is available.
    MoveSubtree,
    /// A save intent can be requested.
    RequestSave,
}

/// Pure renderer-facing projection.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OutlineProjection {
    /// Accepted revision represented by this projection.
    pub revision: ContentRevision,
    /// Visible lines after fold policy.
    pub visible_lines: Vec<VisibleLine>,
    /// Accepted heading facts.
    pub headings: Vec<HeadingFact>,
    /// Accepted cursor facts.
    pub cursor: CursorFacts,
    /// Eligible logical actions.
    pub eligible_actions: Vec<EligibleAction>,
    /// Bounded renderer-owned scroll request.
    pub scroll_request: usize,
    /// Projection diagnostics.
    pub diagnostics: Vec<OutlineDiagnostic>,
    /// Logical invalidation represented by the projection.
    pub invalidation: Vec<OutlineInvalidation>,
}

/// Derives an immutable outline projection. Calling this function repeatedly
/// with equal inputs returns equal output and cannot repair model state.
#[must_use]
pub fn project(model: &OutlineModel, viewport: ViewportFacts) -> OutlineProjection {
    let all_visible = visible_line_numbers(model);
    let cursor_position = all_visible
        .iter()
        .position(|line| *line == model.cursor.line)
        .unwrap_or(0);
    let max_scroll = all_visible.len().saturating_sub(viewport.visible_rows);
    let mut scroll = viewport.requested_scroll.min(max_scroll);
    if viewport.visible_rows > 0 {
        if cursor_position < scroll {
            scroll = cursor_position;
        } else if cursor_position >= scroll.saturating_add(viewport.visible_rows) {
            scroll = cursor_position + 1 - viewport.visible_rows;
        }
    } else {
        scroll = cursor_position.min(max_scroll);
    }
    let visible_lines = all_visible
        .iter()
        .map(|line| {
            let heading = model
                .headings
                .iter()
                .find(|heading| heading.line.get() == *line);
            VisibleLine {
                line: OutlineLine::from_zero_based(*line),
                text: model.lines[*line].clone(),
                heading: heading.map(|heading| heading.id),
                fold: heading.map(|heading| heading.fold),
                cursor: *line == model.cursor.line,
            }
        })
        .collect();
    let mut eligible_actions = vec![EligibleAction::RequestSave];
    if let Some(index) = current_heading_index(model) {
        eligible_actions.push(EligibleAction::Fold);
        if !matches!(model.parser, ParserStrategy::Custom(_)) {
            eligible_actions.push(EligibleAction::CycleTodo);
            if can_demote_subtree(model, index) {
                eligible_actions.push(EligibleAction::Demote);
            }
        }
        eligible_actions.push(EligibleAction::MoveSubtree);
        if !matches!(model.parser, ParserStrategy::Custom(_))
            && model.headings[index].level.get() > 1
        {
            eligible_actions.push(EligibleAction::Promote);
        }
    }
    let diagnostics = if viewport.visible_rows > MAX_VISIBLE_ROWS {
        vec![OutlineDiagnostic::InvalidViewport]
    } else {
        Vec::new()
    };
    OutlineProjection {
        revision: model.revision,
        visible_lines,
        headings: model.headings.clone(),
        cursor: model.cursor,
        eligible_actions,
        scroll_request: scroll,
        diagnostics,
        invalidation: vec![OutlineInvalidation::Renderer],
    }
}

fn visible_line_numbers(model: &OutlineModel) -> Vec<usize> {
    let mut visible = Vec::with_capacity(model.lines.len());
    for line in 0..model.lines.len() {
        let hidden = model.headings.iter().enumerate().any(|(index, heading)| {
            if heading.line.get() >= line {
                return false;
            }
            let end = subtree_end(&model.headings, index, model.lines.len());
            if line >= end {
                return false;
            }
            match heading.fold {
                FoldState::All => false,
                FoldState::Folded => true,
                FoldState::Children => {
                    if let Some(line_heading) = model
                        .headings
                        .iter()
                        .find(|candidate| candidate.line.get() == line)
                    {
                        line_heading.level.get() != heading.level.get() + 1
                    } else {
                        let next_heading = model.headings.get(index + 1);
                        next_heading.is_some_and(|next| line >= next.line.get())
                    }
                }
            }
        });
        if !hidden {
            visible.push(line);
        }
    }
    visible
}
