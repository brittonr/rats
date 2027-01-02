use crate::parse::{HeadingParser, ParsedHeading};

use super::*;

mod structure;

pub(super) fn model(text: &str) -> OutlineModel {
    OutlineModel::try_new(
        text.lines().map(str::to_string).collect(),
        ParserStrategy::Org,
        None,
    )
    .unwrap()
}

pub(super) fn accepted(model: &OutlineModel, message: OutlineMessage) -> OutlineModel {
    let transition = update(model, message, None);
    assert_eq!(transition.disposition, TransitionDisposition::Accepted);
    transition.model
}

#[test]
fn initialization_binds_revision_content_and_index() {
    let model = model("* A\nbody\n** B");
    assert_eq!(model.revision(), ContentRevision::new(0));
    assert_eq!(model.headings().len(), 2);
    assert_eq!(model.headings()[1].line.get(), 2);
}

#[test]
fn accepted_edit_advances_revision_and_rebuilds_index() {
    let model = model("body");
    let model = accepted(
        &model,
        OutlineMessage::ReplaceContent {
            expected_revision: model.revision(),
            lines: vec!["* Added".into()],
        },
    );
    assert_eq!(model.revision(), ContentRevision::new(1));
    assert_eq!(model.headings().len(), 1);
    assert_eq!(model.headings()[0].title, "Added");
}

#[test]
fn stale_edit_preserves_complete_model() {
    let model = model("* A");
    let transition = update(
        &model,
        OutlineMessage::Edit {
            expected_revision: ContentRevision::new(7),
            edit: TextEdit::Insert('x'),
        },
        None,
    );
    assert_eq!(transition.disposition, TransitionDisposition::Rejected);
    assert_eq!(transition.model, model);
    assert!(matches!(
        transition.diagnostics.as_slice(),
        [OutlineDiagnostic::StaleRevision { .. }]
    ));
}

struct BangParser;

impl HeadingParser for BangParser {
    fn parse_line(&self, line: &str) -> Option<ParsedHeading> {
        let level = line.bytes().take_while(|&byte| byte == b'!').count();
        if level == 0 {
            return None;
        }
        line.get(level..)?
            .strip_prefix(' ')
            .map(|title| ParsedHeading {
                level,
                todo: None,
                priority: None,
                tags: Vec::new(),
                title: title.into(),
            })
    }
}

struct ZeroLevelParser;

impl HeadingParser for ZeroLevelParser {
    fn parse_line(&self, _line: &str) -> Option<ParsedHeading> {
        Some(ParsedHeading {
            level: 0,
            todo: None,
            priority: None,
            tags: Vec::new(),
            title: "invalid".into(),
        })
    }
}

#[test]
fn matching_custom_parser_is_scoped_and_accepted() {
    let model = model("! Custom");
    let identity = ParserIdentity::new("bang", 1);
    let transition = update(
        &model,
        OutlineMessage::SetParser {
            expected_revision: model.revision(),
            parser: ParserStrategy::Custom(identity.clone()),
        },
        Some(CustomParserCapability {
            identity: &identity,
            parser: &BangParser,
        }),
    );
    assert_eq!(transition.disposition, TransitionDisposition::Accepted);
    assert_eq!(transition.model.revision(), ContentRevision::new(1));
    assert_eq!(transition.model.headings()[0].title, "Custom");
    assert_eq!(transition.model.parser(), &ParserStrategy::Custom(identity));
}

#[test]
fn custom_parser_rejects_todo_marker_edits_and_hides_unsupported_actions() {
    let identity = ParserIdentity::new("bang", 1);
    let model = OutlineModel::try_new(
        vec!["! Custom".into()],
        ParserStrategy::Custom(identity.clone()),
        Some(CustomParserCapability {
            identity: &identity,
            parser: &BangParser,
        }),
    )
    .unwrap();
    let transition = update(
        &model,
        OutlineMessage::CycleTodo {
            expected_revision: model.revision(),
        },
        Some(CustomParserCapability {
            identity: &identity,
            parser: &BangParser,
        }),
    );
    assert_eq!(transition.disposition, TransitionDisposition::Rejected);
    assert_eq!(
        transition.diagnostics,
        vec![OutlineDiagnostic::InvalidStructure]
    );
    assert_eq!(transition.model, model);

    let projection = project(
        &model,
        ViewportFacts {
            visible_rows: 5,
            ..ViewportFacts::default()
        },
    );
    assert!(
        !projection
            .eligible_actions
            .contains(&EligibleAction::CycleTodo)
    );
    assert!(
        !projection
            .eligible_actions
            .contains(&EligibleAction::Demote)
    );
    assert!(
        projection
            .eligible_actions
            .contains(&EligibleAction::MoveSubtree)
    );

    let nested = OutlineModel::try_new(
        vec!["! Parent".into(), "!! Child".into()],
        ParserStrategy::Custom(identity.clone()),
        Some(CustomParserCapability {
            identity: &identity,
            parser: &BangParser,
        }),
    )
    .unwrap();
    let nested = accepted(
        &nested,
        OutlineMessage::MoveCursor(CursorMove::To(CursorFacts { line: 1, column: 0 })),
    );
    let projection = project(&nested, ViewportFacts::default());
    assert!(
        !projection
            .eligible_actions
            .contains(&EligibleAction::Promote)
    );
}

#[test]
fn malformed_custom_parser_fails_closed() {
    let model = model("* A");
    let identity = ParserIdentity::new("zero", 1);
    let transition = update(
        &model,
        OutlineMessage::SetParser {
            expected_revision: model.revision(),
            parser: ParserStrategy::Custom(identity.clone()),
        },
        Some(CustomParserCapability {
            identity: &identity,
            parser: &ZeroLevelParser,
        }),
    );
    assert_eq!(transition.disposition, TransitionDisposition::Rejected);
    assert_eq!(transition.model, model);
    assert_eq!(
        transition.diagnostics,
        vec![OutlineDiagnostic::MalformedParserOutput]
    );
}

#[test]
fn custom_parser_identity_must_match() {
    let model = model("* A");
    let stored = ParserIdentity::new("custom", 2);
    let supplied = ParserIdentity::new("custom", 1);
    let transition = update(
        &model,
        OutlineMessage::SetParser {
            expected_revision: model.revision(),
            parser: ParserStrategy::Custom(stored),
        },
        Some(CustomParserCapability {
            identity: &supplied,
            parser: &ZeroLevelParser,
        }),
    );
    assert_eq!(transition.disposition, TransitionDisposition::Rejected);
    assert_eq!(transition.model, model);
    assert_eq!(
        transition.diagnostics,
        vec![OutlineDiagnostic::CustomParserUnavailable]
    );
}

#[test]
fn replacement_clamps_cursor_and_empty_content() {
    let model = accepted(
        &model("* A\nbody"),
        OutlineMessage::MoveCursor(CursorMove::To(CursorFacts { line: 1, column: 4 })),
    );
    let model = accepted(
        &model,
        OutlineMessage::ReplaceContent {
            expected_revision: model.revision(),
            lines: Vec::new(),
        },
    );
    assert_eq!(model.lines(), &[String::new()]);
    assert_eq!(model.cursor(), CursorFacts::default());
}

#[test]
fn projection_is_deterministic_and_immutable() {
    let model = model("* A\nbody\n** B\nchild");
    let folded = accepted(&model, OutlineMessage::CycleVisibility);
    let before = folded.clone();
    let viewport = ViewportFacts {
        visible_rows: 2,
        requested_scroll: 99,
    };
    let first = project(&folded, viewport);
    let second = project(&folded, viewport);
    assert_eq!(first, second);
    assert_eq!(folded, before);
    assert_eq!(first.visible_lines.len(), 1);
    assert_eq!(first.visible_lines[0].text, "* A");
}

#[test]
fn narrow_and_invalid_viewports_do_not_mutate_model() {
    let model = model("* A\nbody");
    let before = model.clone();
    let narrow = project(
        &model,
        ViewportFacts {
            visible_rows: 0,
            requested_scroll: usize::MAX,
        },
    );
    assert_eq!(model, before);
    assert_eq!(narrow.scroll_request, 0);
    let invalid = project(
        &model,
        ViewportFacts {
            visible_rows: MAX_VISIBLE_ROWS + 1,
            requested_scroll: 0,
        },
    );
    assert_eq!(
        invalid.diagnostics,
        vec![OutlineDiagnostic::InvalidViewport]
    );
}

#[test]
fn save_is_only_a_revision_bound_intent_and_cancel_is_a_noop() {
    let model = model("* A");
    let transition = update(&model, OutlineMessage::RequestSave, None);
    assert_eq!(transition.disposition, TransitionDisposition::Accepted);
    assert_eq!(transition.model, model);
    assert_eq!(transition.intents.len(), 1);

    let cancelled = update(&model, OutlineMessage::Cancel, None);
    assert_eq!(cancelled.disposition, TransitionDisposition::Ignored);
    assert_eq!(cancelled.model, model);
    assert!(cancelled.intents.is_empty());
}

#[test]
fn newline_forward_delete_and_word_delete_are_atomic() {
    let original = model("alpha beta");
    let split = accepted(
        &original,
        OutlineMessage::Edit {
            expected_revision: original.revision(),
            edit: TextEdit::Insert('\n'),
        },
    );
    assert_eq!(split.lines(), &[String::new(), "alpha beta".into()]);
    let at_first = accepted(&split, OutlineMessage::MoveCursor(CursorMove::Up));
    let joined = accepted(
        &at_first,
        OutlineMessage::Edit {
            expected_revision: at_first.revision(),
            edit: TextEdit::DeleteForward,
        },
    );
    let at_end = accepted(&joined, OutlineMessage::MoveCursor(CursorMove::End));
    let deleted = accepted(
        &at_end,
        OutlineMessage::Edit {
            expected_revision: at_end.revision(),
            edit: TextEdit::DeleteWordBackward,
        },
    );
    assert_eq!(deleted.lines()[0], "alpha ");
}

#[test]
fn utf8_edits_keep_cursor_on_boundaries() {
    let model = accepted(
        &model(""),
        OutlineMessage::Edit {
            expected_revision: ContentRevision::new(0),
            edit: TextEdit::Insert('é'),
        },
    );
    assert_eq!(model.cursor().column, 2);
    let model = accepted(
        &model,
        OutlineMessage::Edit {
            expected_revision: model.revision(),
            edit: TextEdit::DeleteBackward,
        },
    );
    assert_eq!(model.lines()[0], "");
    assert_eq!(model.cursor().column, 0);
}
