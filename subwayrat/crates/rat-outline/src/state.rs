//! Outline state: wraps Editor with heading awareness.

use rat_editor::Editor;

use crate::index::{
    HeadingIndex, HeadingInfo, OutlineLine, build_heading_index, heading_at_or_before,
};
use crate::parse::{HeadingParser, HeadingSyntax, ParsedHeading, parse_builtin_line};

/// Top-level state for the outline editor.
pub struct OutlineState {
    /// The underlying text buffer.
    pub editor: Editor,
    /// Heading index, rebuilt on buffer changes.
    pub headings: Vec<HeadingInfo>,
    /// Which parser to use.
    syntax: HeadingSyntax,
    /// Custom parser (overrides syntax if set).
    custom_parser: Option<Box<dyn HeadingParser>>,
    /// Ordered list of TODO keywords for cycling and built-in heading parsing.
    pub todo_keywords: Vec<String>,
    /// Compatibility renderer scroll input (in visible lines).
    ///
    /// New code stores this fact in [`crate::OutlineRendererState`]. Rendering
    /// reads this field but never changes it.
    pub scroll_offset: usize,
}

impl OutlineState {
    /// Create a new empty outline with org syntax.
    pub fn new() -> Self {
        Self {
            editor: Editor::new(),
            headings: Vec::new(),
            syntax: HeadingSyntax::Org,
            custom_parser: None,
            todo_keywords: vec!["TODO".into(), "IN_PROGRESS".into(), "DONE".into()],
            scroll_offset: 0,
        }
    }

    /// Create with a specific heading syntax.
    pub fn with_syntax(syntax: HeadingSyntax) -> Self {
        let mut s = Self::new();
        s.syntax = syntax;
        s
    }

    /// Use a custom heading parser.
    pub fn with_parser(parser: Box<dyn HeadingParser>) -> Self {
        let mut s = Self::new();
        s.custom_parser = Some(parser);
        s
    }

    /// Set the TODO keyword cycle list and reparse existing headings.
    pub fn set_todo_keywords(&mut self, keywords: Vec<String>) {
        if self.todo_keywords == keywords {
            return;
        }
        self.todo_keywords = keywords;
        self.rebuild_index();
    }

    /// Load text into the editor and rebuild the heading index.
    /// One final newline is omitted; earlier blank lines are preserved.
    pub fn load_text(&mut self, text: &str) {
        self.editor.clear();
        for ch in text.strip_suffix('\n').unwrap_or(text).chars() {
            self.editor.insert_char(ch);
        }
        // Reset cursor to top
        self.editor.set_cursor(0, 0);
        self.rebuild_index();
    }

    /// Get a reference to the parser in use, including configured TODO keywords.
    pub fn parser(&self) -> &dyn HeadingParser {
        self
    }

    /// Rebuild the heading index from the current buffer content.
    ///
    /// This compatibility boundary uses ordinary scoped borrows. It never
    /// stores or dereferences a raw parser pointer.
    pub fn rebuild_index(&mut self) {
        let next = build_heading_index(self.editor.content(), self.parser(), &self.headings);
        self.headings = next;
    }

    /// Complete a compatibility edit boundary by rebuilding immediately.
    ///
    /// New code should use [`crate::update`], which commits content and index
    /// facts atomically. This method does not leave an accepted dirty state.
    pub fn mark_dirty(&mut self) {
        self.rebuild_index();
    }

    /// Compatibility no-op retained for callers that previously requested a
    /// deferred rebuild. Accepted compatibility state is always indexed.
    pub fn ensure_index(&mut self) {}

    /// Find the heading position at or before the current cursor line.
    pub fn current_heading_idx(&self) -> Option<HeadingIndex> {
        heading_at_or_before(
            &self.headings,
            OutlineLine::from_zero_based(self.editor.cursor_line()),
        )
    }

    /// Total number of lines in the buffer.
    pub fn line_count(&self) -> usize {
        self.editor.line_count()
    }

    /// Buffer lines.
    pub fn lines(&self) -> &[String] {
        self.editor.content()
    }

    /// Get the heading syntax in use.
    pub fn syntax(&self) -> HeadingSyntax {
        self.syntax
    }

    pub(crate) fn uses_custom_parser(&self) -> bool {
        self.custom_parser.is_some()
    }
}

impl HeadingParser for OutlineState {
    fn parse_line(&self, line: &str) -> Option<ParsedHeading> {
        if let Some(parser) = self.custom_parser.as_deref() {
            parser.parse_line(line)
        } else {
            parse_builtin_line(self.syntax, line, &self.todo_keywords)
        }
    }
}

impl Default for OutlineState {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn load_text_builds_index() {
        let mut state = OutlineState::new();
        state.load_text("* A\nbody\n** B\n");
        assert_eq!(state.headings.len(), 2);
        assert_eq!(state.headings[0].title, "A");
        assert_eq!(state.headings[1].title, "B");
    }

    #[test]
    fn load_text_omits_only_the_final_newline_after_unicode() {
        let mut state = OutlineState::new();
        state.load_text("* Étude\n** 星\n");
        assert_eq!(state.lines(), ["* Étude", "** 星"]);
        assert_eq!(state.headings.len(), 2);

        state.load_text("* Étude\n\n");
        assert_eq!(state.lines(), ["* Étude", ""]);
        assert_eq!(state.headings.len(), 1);
    }

    #[test]
    fn moving_a_subtree_preserves_the_trailing_blank_line() {
        use crate::action::{Action, ActionResult, handle_action};

        for (syntax, marker) in [(HeadingSyntax::Org, "*"), (HeadingSyntax::Markdown, "#")] {
            let mut state = OutlineState::with_syntax(syntax);
            let first = format!("{marker} First");
            let second = format!("{marker} Second");
            let third = format!("{marker} Third");
            state.load_text(&format!("{first}\n{second}\n{third}\n\n"));
            assert_eq!(
                state.lines(),
                [first.clone(), second.clone(), third.clone(), String::new()]
            );

            assert_eq!(
                handle_action(&mut state, Action::MoveSubtreeDown),
                ActionResult::Handled
            );
            assert_eq!(state.lines(), [second, first, third, String::new()]);
            assert_eq!(state.headings.len(), 3);
        }
    }

    #[test]
    fn inserting_a_heading_preserves_the_existing_blank_line() {
        use crate::action::{Action, ActionResult, handle_action};

        for (syntax, marker) in [(HeadingSyntax::Org, "*"), (HeadingSyntax::Markdown, "#")] {
            for action in [Action::InsertHeading, Action::InsertSubheading] {
                let mut state = OutlineState::with_syntax(syntax);
                let root = format!("{marker} Root");
                let same_level = action == Action::InsertHeading;
                let inserted = if action == Action::InsertSubheading {
                    format!("{marker}{marker} ")
                } else {
                    format!("{marker} ")
                };
                state.load_text(&format!("{root}\n\n"));
                assert_eq!(state.lines(), [root.clone(), String::new()]);

                assert_eq!(handle_action(&mut state, action), ActionResult::Handled);
                if same_level {
                    assert_eq!(state.lines(), [root.clone(), String::new(), inserted]);
                } else {
                    assert_eq!(state.lines(), [root.clone(), inserted, String::new()]);
                }
                assert_eq!(state.headings.len(), 2);
                assert_eq!(state.editor.cursor_line(), if same_level { 2 } else { 1 });
            }
        }
    }

    #[test]
    fn insert_heading_follows_current_subtree_and_subheading_follows_current_line() {
        use crate::action::{Action, ActionResult, handle_action};

        for (syntax, marker) in [(HeadingSyntax::Org, "*"), (HeadingSyntax::Markdown, "#")] {
            let parent = format!("{marker} Parent");
            let child = format!("{marker}{marker} Child");
            let next = format!("{marker} Next");
            let text = format!("{parent}\nintro\n{child}\nchild body\n{next}");

            for cursor_line in [0, 1, 2] {
                let mut state = OutlineState::with_syntax(syntax);
                state.load_text(&text);
                state.editor.set_cursor(cursor_line, 0);
                let new_marker = if cursor_line == 2 {
                    format!("{marker}{marker}")
                } else {
                    marker.to_owned()
                };

                assert_eq!(
                    handle_action(&mut state, Action::InsertHeading),
                    ActionResult::Handled
                );
                assert_eq!(
                    state.lines(),
                    [
                        parent.clone(),
                        "intro".into(),
                        child.clone(),
                        "child body".into(),
                        format!("{new_marker} "),
                        next.clone(),
                    ]
                );
                assert_eq!(state.editor.cursor_line(), 4);
                assert_eq!(state.headings[1].title, "Child");
                assert_eq!(state.headings[2].line.get(), 4);
            }

            let mut state = OutlineState::with_syntax(syntax);
            state.load_text(&text);
            assert_eq!(
                handle_action(&mut state, Action::InsertSubheading),
                ActionResult::Handled
            );
            assert_eq!(state.lines()[1], format!("{marker}{marker} "));
            assert_eq!(state.lines()[2], "intro");
        }
    }

    #[test]
    fn current_heading_at_body() {
        let mut state = OutlineState::new();
        state.load_text("* A\nbody line\n** B\n");
        state.editor.set_cursor(1, 0); // body line
        assert_eq!(
            state.current_heading_idx(),
            Some(HeadingIndex::from_zero_based(0))
        );
    }

    #[test]
    fn vertical_cursor_moves_do_not_split_utf8_before_edit() {
        use crate::action::{Action, ActionResult, handle_action};

        let mut state = OutlineState::new();
        state.load_text("* é\nbody");
        state.editor.set_cursor(1, 3);
        assert_eq!(
            handle_action(&mut state, Action::MoveUp),
            ActionResult::Handled
        );
        assert_eq!(
            handle_action(&mut state, Action::InsertChar('x')),
            ActionResult::Handled
        );
        assert_eq!(state.lines()[0], "* xé");
        assert_eq!(state.headings[0].title, "xé");

        state.load_text("* ascii\né");
        state.editor.set_cursor(0, 1);
        assert_eq!(
            handle_action(&mut state, Action::MoveDown),
            ActionResult::Handled
        );
        assert_eq!(
            handle_action(&mut state, Action::InsertChar('x')),
            ActionResult::Handled
        );
        assert_eq!(state.lines()[1], "xé");
    }

    #[test]
    fn markdown_syntax() {
        let mut state = OutlineState::with_syntax(HeadingSyntax::Markdown);
        state.load_text("# Top\n## Sub\n");
        assert_eq!(state.headings.len(), 2);
        assert_eq!(state.headings[0].level.get(), 1);
        assert_eq!(state.headings[1].level.get(), 2);
    }

    #[test]
    fn custom_todo_keywords_remain_headings_across_compatibility_cycles() {
        use crate::action::{Action, ActionResult, handle_action};

        for (syntax, marker) in [(HeadingSyntax::Org, "*"), (HeadingSyntax::Markdown, "#")] {
            let mut state = OutlineState::with_syntax(syntax);
            state.load_text(&format!("{marker} Task"));
            state.set_todo_keywords(vec!["NEXT".into(), "DONE".into()]);

            for (line, todo) in [
                (format!("{marker} NEXT Task"), Some("NEXT")),
                (format!("{marker} DONE Task"), Some("DONE")),
                (format!("{marker} Task"), None),
            ] {
                assert_eq!(
                    handle_action(&mut state, Action::CycleTodo),
                    ActionResult::Handled
                );
                assert_eq!(state.lines()[0], line);
                assert_eq!(state.headings[0].todo.as_deref(), todo);
                assert_eq!(state.headings[0].title, "Task");
            }

            state.load_text(&format!("{marker} WAIT Task"));
            assert_eq!(state.headings[0].todo.as_deref(), Some("WAIT"));
            let mut existing = OutlineState::with_syntax(syntax);
            existing.load_text(&format!("{marker} NEXT Task"));
            assert_eq!(existing.headings[0].todo.as_deref(), None);
            existing.set_todo_keywords(vec!["NEXT".into(), "DONE".into()]);
            assert_eq!(existing.headings[0].todo.as_deref(), Some("NEXT"));
            assert_eq!(existing.headings[0].title, "Task");
            assert_eq!(
                existing
                    .parser()
                    .parse_line(&existing.lines()[0])
                    .unwrap()
                    .todo
                    .as_deref(),
                Some("NEXT")
            );
        }
    }

    #[test]
    fn todo_cycle_preserves_heading_spacing_and_does_not_duplicate_keyword() {
        use crate::action::{Action, ActionResult, handle_action};

        for (syntax, marker) in [(HeadingSyntax::Org, "*"), (HeadingSyntax::Markdown, "#")] {
            let mut state = OutlineState::with_syntax(syntax);
            state.load_text(&format!("{marker}  TODO  [#A] Café :tag:"));
            assert_eq!(state.headings[0].todo.as_deref(), Some("TODO"));

            assert_eq!(
                handle_action(&mut state, Action::CycleTodo),
                ActionResult::Handled
            );
            assert_eq!(
                state.lines()[0],
                format!("{marker}  IN_PROGRESS  [#A] Café :tag:")
            );
            assert_eq!(state.headings[0].todo.as_deref(), Some("IN_PROGRESS"));
            assert_eq!(state.headings[0].title, "Café");

            state.load_text(&format!("{marker} \tTODO  Task"));
            assert_eq!(state.headings[0].todo.as_deref(), Some("TODO"));
            assert_eq!(
                handle_action(&mut state, Action::CycleTodo),
                ActionResult::Handled
            );
            assert_eq!(state.lines()[0], format!("{marker} \tIN_PROGRESS  Task"));
            assert_eq!(state.headings[0].title, "Task");
        }
    }

    #[test]
    fn cycling_todo_keeps_the_cursor_on_a_valid_place_in_the_rewritten_line() {
        use crate::action::{Action, ActionResult, handle_action};

        // The cursor at the end of "* IN_PROGRESS Task" (byte 18): cycling shortens the line to
        // "* DONE Task" (11 bytes) and the next edit used to panic on the stale column.
        let mut state = OutlineState::new();
        state.load_text("* IN_PROGRESS Task");
        handle_action(&mut state, Action::MoveEnd);
        assert_eq!(
            handle_action(&mut state, Action::CycleTodo),
            ActionResult::Handled
        );
        assert_eq!(state.lines()[0], "* DONE Task");

        assert_eq!(
            handle_action(&mut state, Action::InsertChar('!')),
            ActionResult::Handled
        );
        assert_eq!(state.lines()[0], "* DONE Task!");

        // A column inside multi-byte text stays on a character boundary: byte 9 of
        // "* IN_PROGRESS aé" is the start of "é" after the shortening to "* DONE aé".
        let mut state = OutlineState::new();
        state.load_text("* IN_PROGRESS aé");
        state.editor.set_cursor(0, 15); // before the "é"
        assert_eq!(
            handle_action(&mut state, Action::CycleTodo),
            ActionResult::Handled
        );
        assert_eq!(
            handle_action(&mut state, Action::InsertChar('!')),
            ActionResult::Handled
        );
        assert_eq!(state.lines()[0], "* DONE a!é");
    }

    #[test]
    fn custom_parser_compatibility_marker_edits_leave_text_and_index_untouched() {
        use crate::action::{Action, ActionResult, handle_action};

        struct BangParser;
        impl HeadingParser for BangParser {
            fn parse_line(&self, line: &str) -> Option<ParsedHeading> {
                let level = line.bytes().take_while(|&byte| byte == b'!').count();
                if level == 0 {
                    return None;
                }
                let title = line.get(level..)?.strip_prefix(' ')?;
                Some(ParsedHeading {
                    level,
                    todo: None,
                    priority: None,
                    tags: Vec::new(),
                    title: title.into(),
                })
            }
        }

        for (text, action) in [
            ("!! Child", Action::Promote),
            ("! Parent", Action::Demote),
            ("! Parent", Action::CycleTodo),
            ("! Parent", Action::InsertHeading),
            ("! Parent", Action::InsertSubheading),
        ] {
            let mut state = OutlineState::with_parser(Box::new(BangParser));
            state.load_text(text);
            assert_eq!(
                handle_action(&mut state, action.clone()),
                ActionResult::Noop,
                "{action:?}"
            );
            assert_eq!(state.lines(), [text], "{action:?}");
            assert_eq!(state.headings.len(), 1, "{action:?}");
            assert_eq!(
                state.headings[0].title,
                text.trim_start_matches('!').trim(),
                "{action:?}"
            );
        }

        let mut state = OutlineState::with_parser(Box::new(BangParser));
        state.load_text("! First\n! Second");
        assert_eq!(
            handle_action(&mut state, Action::MoveSubtreeDown),
            ActionResult::Handled
        );
        assert_eq!(state.lines(), ["! Second", "! First"]);
        assert_eq!(state.headings.len(), 2);
    }

    #[test]
    fn fold_cycle_and_scroll_round_trip_preserve_structure() {
        use crate::action::{Action, handle_action};
        use crate::index::FoldState;
        let mut state = OutlineState::new();
        state.load_text("* A\nbody\n** B\nbody2\n* C\nbody3");
        assert_eq!(state.headings.len(), 3);

        // Cursor at heading 0 (A); fold it and verify structure is preserved.
        state.editor.set_cursor(0, 0);
        assert_eq!(
            state.current_heading_idx(),
            Some(HeadingIndex::from_zero_based(0))
        );
        assert_eq!(
            handle_action(&mut state, Action::CycleVisibility),
            crate::action::ActionResult::Handled
        );
        assert_eq!(state.headings[0].fold, FoldState::Folded);

        // Scroll offset is a renderer-local value; a round trip keeps structure.
        state.scroll_offset = 2;
        state.ensure_index();
        assert_eq!(state.headings.len(), 3);
        assert_eq!(state.headings[0].line.get(), 0);
        assert_eq!(state.headings[1].line.get(), 2);
        assert_eq!(state.headings[2].line.get(), 4);
        assert_eq!(state.headings[0].level.get(), 1);
        assert_eq!(state.headings[1].level.get(), 2);
        assert_eq!(state.headings[2].level.get(), 1);
    }

    #[test]
    fn a_fold_follows_its_heading_when_a_subtree_moves() {
        use crate::action::{Action, ActionResult, handle_action};
        use crate::index::FoldState;
        let mut state = OutlineState::new();
        state.load_text("* A\nbody-a\n* B\nbody-b");
        state.editor.set_cursor(0, 0);
        handle_action(&mut state, Action::CycleVisibility);
        assert_eq!(state.headings[0].fold, FoldState::Folded);

        assert_eq!(
            handle_action(&mut state, Action::MoveSubtreeDown),
            ActionResult::Handled
        );

        assert_eq!(state.lines()[0], "* B");
        let folds: Vec<_> = state
            .headings
            .iter()
            .map(|heading| (heading.title.as_str(), heading.fold))
            .collect();
        assert_eq!(folds, [("B", FoldState::All), ("A", FoldState::Folded)]);
    }

    #[test]
    fn an_edit_that_shifts_lines_keeps_each_fold_on_its_own_heading() {
        use crate::action::{Action, handle_action};
        use crate::index::FoldState;
        let mut state = OutlineState::new();
        state.load_text("* A\n* B\n* C");
        state.editor.set_cursor(2, 0);
        handle_action(&mut state, Action::CycleVisibility); // fold C

        // A new line after A pushes B and C down by one.
        state.editor.set_cursor(0, 3);
        handle_action(&mut state, Action::InsertChar('\n'));

        let folds: Vec<_> = state
            .headings
            .iter()
            .map(|heading| (heading.title.as_str(), heading.fold))
            .collect();
        assert_eq!(
            folds,
            [
                ("A", FoldState::All),
                ("B", FoldState::All),
                ("C", FoldState::Folded)
            ]
        );
    }

    #[test]
    fn vertical_moves_skip_the_lines_a_fold_hides() {
        use crate::action::{Action, handle_action};
        let mut state = OutlineState::new();
        state.load_text("* A\nbody\n* B");
        state.editor.set_cursor(0, 0);
        handle_action(&mut state, Action::CycleVisibility); // fold A: hides "body"

        handle_action(&mut state, Action::MoveDown);
        assert_eq!(state.editor.cursor_line(), 2, "B, not the hidden body line");

        handle_action(&mut state, Action::MoveUp);
        assert_eq!(state.editor.cursor_line(), 0);
    }

    #[test]
    fn moves_across_a_line_break_do_not_stop_on_a_hidden_line() {
        use crate::action::{Action, handle_action};
        let at = |state: &OutlineState| (state.editor.cursor_line(), state.editor.cursor_col());
        let mut state = OutlineState::new();
        state.load_text("* A\nbody\n* B");
        state.editor.set_cursor(0, 0);
        handle_action(&mut state, Action::CycleVisibility); // fold A: hides "body"

        state.editor.set_cursor(2, 0);
        handle_action(&mut state, Action::MoveLeft);
        assert_eq!(
            at(&state),
            (0, 3),
            "end of the folded heading, not the hidden body"
        );

        handle_action(&mut state, Action::MoveRight);
        assert_eq!(at(&state), (2, 0));

        // Nothing visible beyond the last heading: the move stays put instead of hiding the cursor.
        let mut state = OutlineState::new();
        state.load_text("* A\nbody");
        state.editor.set_cursor(0, 0);
        handle_action(&mut state, Action::CycleVisibility);
        state.editor.set_cursor(0, 3);
        handle_action(&mut state, Action::MoveRight);
        assert_eq!(at(&state), (0, 3));
        handle_action(&mut state, Action::MoveDown);
        assert_eq!(at(&state), (0, 3));
    }

    #[test]
    fn promote_at_level_one_rejected_through_state() {
        use crate::action::{Action, handle_action};
        let mut state = OutlineState::new();
        state.load_text("* Top\n** Child\n");
        state.editor.set_cursor(0, 0);
        assert_eq!(
            handle_action(&mut state, Action::Promote),
            crate::action::ActionResult::Noop
        );
        assert_eq!(state.lines()[0], "* Top");
    }

    #[test]
    fn demote_rejects_subtree_with_max_depth_descendant() {
        use crate::action::{Action, ActionResult, handle_action};
        use crate::model::MAX_HEADING_LEVEL;

        for (syntax, marker) in [(HeadingSyntax::Org, "*"), (HeadingSyntax::Markdown, "#")] {
            let parent = marker.repeat(MAX_HEADING_LEVEL - 1);
            let child = marker.repeat(MAX_HEADING_LEVEL);
            let text = format!("{parent} Parent\n{child} Child\n{marker} Other");
            let mut state = OutlineState::with_syntax(syntax);
            state.load_text(&text);
            state.editor.set_cursor(0, 0);

            assert_eq!(
                handle_action(&mut state, Action::Demote),
                ActionResult::Noop
            );
            assert_eq!(state.lines().join("\n"), text);
            assert_eq!(state.headings.len(), 3);
            assert_eq!(state.headings[0].level.get(), MAX_HEADING_LEVEL - 1);
            assert_eq!(state.headings[1].level.get(), MAX_HEADING_LEVEL);
        }
    }

    #[test]
    fn insert_subheading_rejects_max_depth_but_same_level_sibling_remains_available() {
        use crate::action::{Action, ActionResult, handle_action};
        use crate::model::MAX_HEADING_LEVEL;

        for (syntax, marker) in [(HeadingSyntax::Org, "*"), (HeadingSyntax::Markdown, "#")] {
            let max_marker = marker.repeat(MAX_HEADING_LEVEL);
            let text = format!("{max_marker} Max\nbody");
            let mut state = OutlineState::with_syntax(syntax);
            state.load_text(&text);
            state.editor.set_cursor(0, 0);

            assert_eq!(
                handle_action(&mut state, Action::InsertSubheading),
                ActionResult::Noop
            );
            assert_eq!(state.lines().join("\n"), text);
            assert_eq!(state.headings.len(), 1);

            assert_eq!(
                handle_action(&mut state, Action::InsertHeading),
                ActionResult::Handled
            );
            assert_eq!(state.lines().join("\n"), format!("{text}\n{max_marker} "));
            assert_eq!(state.headings.len(), 2);
            assert_eq!(state.headings[1].level.get(), MAX_HEADING_LEVEL);
        }
    }
}
