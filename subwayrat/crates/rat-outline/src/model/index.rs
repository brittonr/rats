use crate::index::{FoldState, HeadingLevel, OutlineLine};
use crate::parse::{
    HeadingParser, HeadingSyntax, MarkdownParser, OrgParser, ParsedHeading, parse_builtin_line,
};

use super::messages::OutlineDiagnostic;
use super::types::{
    CustomParserCapability, HeadingFact, HeadingId, MAX_HEADING_LEVEL, MAX_OUTLINE_HEADINGS,
    MAX_OUTLINE_LINE_BYTES, MAX_OUTLINE_LINES, MAX_TODO_KEYWORD_BYTES, MAX_TODO_KEYWORDS,
    OutlineModel, ParserStrategy,
};

pub(super) fn validate_lines(lines: &[String]) -> Result<(), OutlineDiagnostic> {
    if lines.len() > MAX_OUTLINE_LINES
        || lines.iter().any(|line| {
            line.len() > MAX_OUTLINE_LINE_BYTES || line.contains('\n') || line.contains('\r')
        })
    {
        Err(OutlineDiagnostic::ContentLimitExceeded)
    } else {
        Ok(())
    }
}

pub(super) fn normalize_lines(mut lines: Vec<String>) -> Vec<String> {
    if lines.is_empty() {
        lines.push(String::new());
    }
    lines
}

pub(super) fn valid_todo_keywords(keywords: &[String]) -> bool {
    keywords.len() <= MAX_TODO_KEYWORDS
        && keywords.iter().all(|keyword| {
            !keyword.is_empty()
                && keyword.len() <= MAX_TODO_KEYWORD_BYTES
                && !keyword.chars().any(char::is_whitespace)
        })
}

fn parser_for<'a>(
    strategy: &ParserStrategy,
    custom: Option<&'a CustomParserCapability<'a>>,
) -> Result<&'a dyn HeadingParser, OutlineDiagnostic> {
    static ORG: OrgParser = OrgParser;
    static MARKDOWN: MarkdownParser = MarkdownParser;
    match strategy {
        ParserStrategy::Org => Ok(&ORG),
        ParserStrategy::Markdown => Ok(&MARKDOWN),
        ParserStrategy::Custom(identity) => custom
            .filter(|capability| capability.identity == identity)
            .map(|capability| capability.parser)
            .ok_or(OutlineDiagnostic::CustomParserUnavailable),
    }
}

pub(super) fn build_index(
    lines: &[String],
    strategy: &ParserStrategy,
    custom: Option<CustomParserCapability<'_>>,
    todo_keywords: &[String],
    previous: &[HeadingFact],
    next_heading_id: &mut u64,
) -> Result<Vec<HeadingFact>, OutlineDiagnostic> {
    let parser = parser_for(strategy, custom.as_ref())?;
    let mut parsed = Vec::new();
    for (line_number, line) in lines.iter().enumerate() {
        let heading = match strategy {
            ParserStrategy::Org => parse_builtin_line(HeadingSyntax::Org, line, todo_keywords),
            ParserStrategy::Markdown => {
                parse_builtin_line(HeadingSyntax::Markdown, line, todo_keywords)
            }
            ParserStrategy::Custom(_) => parser.parse_line(line),
        };
        if let Some(heading) = heading {
            if heading.level == 0 || heading.level > MAX_HEADING_LEVEL {
                return Err(OutlineDiagnostic::MalformedParserOutput);
            }
            if parsed.len() == MAX_OUTLINE_HEADINGS {
                return Err(OutlineDiagnostic::MalformedParserOutput);
            }
            parsed.push((line_number, heading));
        }
    }

    let mut used = vec![false; previous.len()];
    let mut result = Vec::with_capacity(parsed.len());
    for (line_number, heading) in parsed {
        let matching = previous
            .iter()
            .enumerate()
            .position(|(index, old)| {
                !used[index]
                    && old.level.get() == heading.level
                    && old.title == heading.title
                    && old.todo == heading.todo
                    && old.priority == heading.priority
                    && old.tags == heading.tags
            })
            .or_else(|| {
                previous.iter().enumerate().position(|(index, old)| {
                    !used[index]
                        && old.line.get() == line_number
                        && old.level.get() == heading.level
                })
            });
        let (id, fold) = if let Some(index) = matching {
            used[index] = true;
            (previous[index].id, previous[index].fold)
        } else {
            let id = HeadingId(*next_heading_id);
            *next_heading_id = next_heading_id
                .checked_add(1)
                .ok_or(OutlineDiagnostic::MalformedParserOutput)?;
            (id, FoldState::All)
        };
        result.push(heading_fact(id, fold, line_number, heading)?);
    }
    Ok(result)
}

fn heading_fact(
    id: HeadingId,
    fold: FoldState,
    line: usize,
    parsed: ParsedHeading,
) -> Result<HeadingFact, OutlineDiagnostic> {
    let level = HeadingLevel::try_from(parsed.level)
        .map_err(|_| OutlineDiagnostic::MalformedParserOutput)?;
    Ok(HeadingFact {
        id,
        line: OutlineLine::from_zero_based(line),
        level,
        fold,
        todo: parsed.todo,
        priority: parsed.priority,
        tags: parsed.tags,
        title: parsed.title,
    })
}

pub(super) fn current_heading_index(model: &OutlineModel) -> Option<usize> {
    match model
        .headings
        .binary_search_by_key(&model.cursor.line, |heading| heading.line.get())
    {
        Ok(index) => Some(index),
        Err(0) => None,
        Err(index) => Some(index - 1),
    }
}
