use super::{accepted, model};
use crate::index::FoldState;
use crate::model::*;

#[test]
fn fold_todo_promote_and_move_are_typed_updates() {
    let original = model("* A\n** TODO Child\n* B");
    let at_child = accepted(
        &original,
        OutlineMessage::MoveCursor(CursorMove::To(CursorFacts { line: 1, column: 0 })),
    );
    let folded = accepted(&at_child, OutlineMessage::CycleVisibility);
    assert_eq!(folded.headings()[1].fold, FoldState::Folded);
    let todo = accepted(
        &folded,
        OutlineMessage::CycleTodo {
            expected_revision: folded.revision(),
        },
    );
    assert!(todo.lines()[1].contains("IN_PROGRESS"));
    let promoted = accepted(
        &todo,
        OutlineMessage::Promote {
            expected_revision: todo.revision(),
        },
    );
    assert_eq!(promoted.lines()[1], "* IN_PROGRESS Child");
    let moved = accepted(
        &promoted,
        OutlineMessage::MoveSubtreeDown {
            expected_revision: promoted.revision(),
        },
    );
    assert_eq!(moved.lines()[2], "* IN_PROGRESS Child");
}

#[test]
fn demote_eligibility_tracks_deepest_subtree_heading() {
    let parent = "*".repeat(MAX_HEADING_LEVEL - 2);
    let child = "*".repeat(MAX_HEADING_LEVEL - 1);
    let original = model(&format!("{parent} Parent\n{child} Child\n* Sibling"));

    assert!(
        project(&original, ViewportFacts::default())
            .eligible_actions
            .contains(&EligibleAction::Demote)
    );
    let demoted = accepted(
        &original,
        OutlineMessage::Demote {
            expected_revision: original.revision(),
        },
    );
    assert_eq!(demoted.headings()[0].level.get(), MAX_HEADING_LEVEL - 1);
    assert_eq!(demoted.headings()[1].level.get(), MAX_HEADING_LEVEL);

    let projection = project(&demoted, ViewportFacts::default());
    assert!(
        !projection
            .eligible_actions
            .contains(&EligibleAction::Demote)
    );
    assert!(
        projection
            .eligible_actions
            .contains(&EligibleAction::Promote)
    );
    let rejected = update(
        &demoted,
        OutlineMessage::Demote {
            expected_revision: demoted.revision(),
        },
        None,
    );
    assert_eq!(rejected.disposition, TransitionDisposition::Rejected);
    assert_eq!(
        rejected.diagnostics,
        vec![OutlineDiagnostic::InvalidStructure]
    );
    assert_eq!(rejected.model, demoted);

    let at_max_child = accepted(
        &demoted,
        OutlineMessage::MoveCursor(CursorMove::To(CursorFacts { line: 1, column: 0 })),
    );
    assert!(
        !project(&at_max_child, ViewportFacts::default())
            .eligible_actions
            .contains(&EligibleAction::Demote)
    );
}

#[test]
fn custom_todo_keywords_reindex_and_cycle_without_duplicate_prefixes() {
    for (parser, marker) in [(ParserStrategy::Org, "*"), (ParserStrategy::Markdown, "#")] {
        let original =
            OutlineModel::try_new(vec![format!("{marker} Task")], parser.clone(), None).unwrap();
        let policy = vec!["NEXT".into(), "DONE".into()];
        let mut current = accepted(&original, OutlineMessage::SetTodoKeywords(policy.clone()));
        for (line, todo) in [
            (format!("{marker} NEXT Task"), Some("NEXT")),
            (format!("{marker} DONE Task"), Some("DONE")),
            (format!("{marker} Task"), None),
        ] {
            current = accepted(
                &current,
                OutlineMessage::CycleTodo {
                    expected_revision: current.revision(),
                },
            );
            assert_eq!(current.lines()[0], line);
            assert_eq!(current.headings()[0].todo.as_deref(), todo);
            assert_eq!(current.headings()[0].title, "Task");
        }

        let existing =
            OutlineModel::try_new(vec![format!("{marker} NEXT Task")], parser.clone(), None)
                .unwrap();
        let reparsed = accepted(&existing, OutlineMessage::SetTodoKeywords(policy));
        assert_eq!(reparsed.headings()[0].todo.as_deref(), Some("NEXT"));
        assert_eq!(reparsed.headings()[0].title, "Task");
        assert_eq!(reparsed.revision(), ContentRevision::new(1));
        let fallback =
            OutlineModel::try_new(vec![format!("{marker} WAIT Task")], parser, None).unwrap();
        assert_eq!(fallback.headings()[0].todo.as_deref(), Some("WAIT"));
    }
}

#[test]
fn todo_cycle_preserves_heading_spacing_priority_and_tags() {
    for (parser, marker) in [(ParserStrategy::Org, "*"), (ParserStrategy::Markdown, "#")] {
        let original = OutlineModel::try_new(
            vec![format!("{marker}  TODO  [#A] Café :tag:")],
            parser.clone(),
            None,
        )
        .unwrap();
        let mut current = original;
        for (line, todo) in [
            (
                format!("{marker}  IN_PROGRESS  [#A] Café :tag:"),
                Some("IN_PROGRESS"),
            ),
            (format!("{marker}  DONE  [#A] Café :tag:"), Some("DONE")),
            (format!("{marker}   [#A] Café :tag:"), None),
        ] {
            current = accepted(
                &current,
                OutlineMessage::CycleTodo {
                    expected_revision: current.revision(),
                },
            );
            assert_eq!(current.lines()[0], line);
            assert_eq!(current.headings()[0].todo.as_deref(), todo);
            assert_eq!(current.headings()[0].priority, Some('A'));
            assert_eq!(current.headings()[0].title, "Café");
            assert_eq!(current.headings()[0].tags, ["tag"]);
        }

        let unmarked =
            OutlineModel::try_new(vec![format!("{marker}   Draft")], parser, None).unwrap();
        let marked = accepted(
            &unmarked,
            OutlineMessage::CycleTodo {
                expected_revision: unmarked.revision(),
            },
        );
        assert_eq!(marked.lines()[0], format!("{marker}   TODO Draft"));
    }
}

#[test]
fn remaining_structure_and_global_fold_messages_are_covered() {
    let original = model("* A\n** Child\n* B");
    let folded = accepted(&original, OutlineMessage::FoldAll);
    assert!(
        folded
            .headings()
            .iter()
            .all(|heading| heading.fold == FoldState::Folded)
    );
    let unfolded = accepted(&folded, OutlineMessage::UnfoldAll);
    let at_child = accepted(
        &unfolded,
        OutlineMessage::MoveCursor(CursorMove::To(CursorFacts { line: 1, column: 0 })),
    );
    let demoted = accepted(
        &at_child,
        OutlineMessage::Demote {
            expected_revision: at_child.revision(),
        },
    );
    assert_eq!(demoted.lines()[1], "*** Child");
    let inserted = accepted(
        &demoted,
        OutlineMessage::InsertHeading {
            expected_revision: demoted.revision(),
            as_child: true,
        },
    );
    assert_eq!(inserted.lines()[2], "**** ");
    let at_last = accepted(
        &inserted,
        OutlineMessage::MoveCursor(CursorMove::To(CursorFacts { line: 3, column: 0 })),
    );
    let moved_up = accepted(
        &at_last,
        OutlineMessage::MoveSubtreeUp {
            expected_revision: at_last.revision(),
        },
    );
    assert_eq!(moved_up.lines()[0], "* B");
    let viewport = update(
        &moved_up,
        OutlineMessage::ViewportChanged(ViewportFacts {
            visible_rows: 3,
            requested_scroll: 0,
        }),
        None,
    );
    assert_eq!(viewport.disposition, TransitionDisposition::Accepted);
    assert_eq!(viewport.model, moved_up);
}

#[test]
fn invalid_promotion_is_ignored_atomically() {
    let model = model("* A\n** B");
    let transition = update(
        &model,
        OutlineMessage::Promote {
            expected_revision: model.revision(),
        },
        None,
    );
    assert_eq!(transition.disposition, TransitionDisposition::Ignored);
    assert_eq!(transition.model, model);
}

#[test]
fn stable_heading_identity_survives_subtree_move() {
    let original = model("* A\n* B");
    let first_id = original.headings()[0].id;
    let moved = accepted(
        &original,
        OutlineMessage::MoveSubtreeDown {
            expected_revision: original.revision(),
        },
    );
    assert_eq!(moved.headings()[1].title, "A");
    assert_eq!(moved.headings()[1].id, first_id);
}

#[test]
fn uneven_subtree_move_round_trip_keeps_content_cursor_and_heading_identity() {
    let original_text = "* Alpha\nα\n** Child\nnested\n\n* Beta\nβ";
    let original = model(original_text);
    let ids: Vec<_> = original
        .headings()
        .iter()
        .map(|heading| heading.id)
        .collect();

    let moved = accepted(
        &original,
        OutlineMessage::MoveSubtreeDown {
            expected_revision: original.revision(),
        },
    );
    assert_eq!(
        moved.lines().join("\n"),
        "* Beta\nβ\n* Alpha\nα\n** Child\nnested\n"
    );
    assert_eq!(moved.cursor(), CursorFacts { line: 2, column: 0 });
    assert_eq!(moved.headings()[0].id, ids[2]);
    assert_eq!(moved.headings()[1].id, ids[0]);
    assert_eq!(moved.headings()[2].id, ids[1]);

    let restored = accepted(
        &moved,
        OutlineMessage::MoveSubtreeUp {
            expected_revision: moved.revision(),
        },
    );
    assert_eq!(restored.lines().join("\n"), original_text);
    assert_eq!(restored.cursor(), CursorFacts::default());
    assert_eq!(
        restored
            .headings()
            .iter()
            .map(|heading| heading.id)
            .collect::<Vec<_>>(),
        ids
    );
}
