//! Reading positions as EPUB CFIs, the form a bookshelf's browser reader (epub.js)
//! saves them in. `epubcfi(/6/12!/4/2[chapter-4]/30/1:680)` names spine itemref 5
//! (`/12`, the package's `<spine>` being `/6`), then in that document the root
//! element's second child (`/4`, the body), its first child, that child's 15th
//! child element, and 680 UTF-16 units into its first text node.
//!
//! epub.js numbers a text step by the text nodes before it in the same element
//! (`1 + 2 × index`) rather than by the elements before it as the CFI
//! specification does; [`crate::xhtml::DocumentMap`] records steps the same way.

use std::fmt::Write as _;

use anyhow::Result;

use crate::book::Book;
use crate::doc::{Block, Chapter, Locator, TextPosition, floor_char_boundary};
use crate::xhtml::DocumentMap;

/// A point a CFI names.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Point {
    /// Index among the package's spine itemrefs (all of them, as epub.js counts).
    pub itemref: usize,
    /// Steps below the content document's root element.
    pub steps: Vec<u32>,
    /// Character offset in the final text node, in UTF-16 units.
    pub offset: u32,
}

/// Parses an `epubcfi(…)` string. A range is read as its start.
pub fn parse(cfi: &str) -> Option<Point> {
    let inner = cfi.trim().strip_prefix("epubcfi(")?.strip_suffix(')')?;
    let parts = split_outside_assertions(inner, ',');
    let joined;
    let point = match parts.as_slice() {
        [parent, start, _end] => {
            joined = format!("{parent}{start}");
            joined.as_str()
        }
        [point] => point,
        _ => return None,
    };
    let indirections = split_outside_assertions(point, '!');
    let (package, _) = steps(indirections.first()?)?;
    let item = *package.get(1)?;
    if item < 2 || item % 2 == 1 {
        return None;
    }
    let (steps, offset) = match indirections.get(1) {
        Some(path) => steps(path)?,
        None => (Vec::new(), None),
    };
    Some(Point { itemref: (item / 2 - 1) as usize, steps, offset: offset.unwrap_or(0) })
}

/// Formats a point the way epub.js does (without id assertions).
pub fn format(spine_step: u32, itemref: usize, steps: &[u32], offset: Option<u32>) -> String {
    let mut cfi = format!("epubcfi(/{spine_step}/{}", (itemref + 1) * 2);
    if !steps.is_empty() {
        cfi.push('!');
        for step in steps {
            let _ = write!(cfi, "/{step}");
        }
        if let Some(offset) = offset {
            let _ = write!(cfi, ":{offset}");
        }
    }
    cfi.push(')');
    cfi
}

/// Splits at `separator`, except inside `[…]` assertions (where `^` escapes).
fn split_outside_assertions(text: &str, separator: char) -> Vec<&str> {
    let mut parts = Vec::new();
    let (mut start, mut depth, mut escaped) = (0, 0u32, false);
    for (index, ch) in text.char_indices() {
        match ch {
            _ if escaped => escaped = false,
            '^' => escaped = true,
            '[' => depth += 1,
            ']' => depth = depth.saturating_sub(1),
            ch if ch == separator && depth == 0 => {
                parts.push(&text[start..index]);
                start = index + ch.len_utf8();
            }
            _ => {}
        }
    }
    parts.push(&text[start..]);
    parts
}

/// `/4/2[id]/30/1:680` → `([4, 2, 30, 1], Some(680))`. Temporal and spatial
/// offsets (`~`, `@`) end the path; they never apply to text.
fn steps(path: &str) -> Option<(Vec<u32>, Option<u32>)> {
    let mut chars = path.chars().peekable();
    let (mut steps, mut offset) = (Vec::new(), None);
    let number = |chars: &mut std::iter::Peekable<std::str::Chars<'_>>| -> Option<u32> {
        let mut value: Option<u32> = None;
        while let Some(digit) = chars.peek().and_then(|ch| ch.to_digit(10)) {
            value = Some(value.unwrap_or(0).checked_mul(10)?.checked_add(digit)?);
            chars.next();
        }
        value
    };
    let skip_assertion = |chars: &mut std::iter::Peekable<std::str::Chars<'_>>| {
        if chars.peek() != Some(&'[') {
            return;
        }
        let mut escaped = false;
        for ch in chars.by_ref() {
            match ch {
                _ if escaped => escaped = false,
                '^' => escaped = true,
                ']' => break,
                _ => {}
            }
        }
    };
    while let Some(ch) = chars.next() {
        match ch {
            '/' if offset.is_none() => {
                steps.push(number(&mut chars)?);
                skip_assertion(&mut chars);
            }
            ':' if offset.is_none() => {
                offset = Some(number(&mut chars)?);
                skip_assertion(&mut chars);
            }
            '~' | '@' => break,
            _ => return None,
        }
    }
    (!steps.is_empty()).then_some((steps, offset))
}

fn block_text(chapter: &Chapter, block: usize) -> &str {
    match chapter.blocks.get(block) {
        Some(Block::Text(text)) => &text.text,
        _ => "",
    }
}

fn utf16_len(text: &str) -> u32 {
    text.chars().map(|ch| ch.len_utf16() as u32).sum()
}

/// Byte index in `text` after at most `units` UTF-16 units.
fn byte_after_units(text: &str, units: u32) -> usize {
    let mut counted = 0;
    for (index, ch) in text.char_indices() {
        counted += ch.len_utf16() as u32;
        if counted > units {
            return index;
        }
    }
    text.len()
}

/// End of the text run `index` in its block: where the next run of the block starts.
fn run_end(chapter: &Chapter, map: &DocumentMap, index: usize) -> usize {
    let run = &map.runs[index];
    let text = block_text(chapter, run.block);
    map.runs
        .get(index + 1)
        .filter(|next| next.block == run.block && next.byte >= run.byte)
        .map_or(text.len(), |next| next.byte)
        .min(text.len())
}

/// The chapter position a point names. A point in text Folio shows maps to that
/// character (as closely as collapsed whitespace allows); a point on an element,
/// or on text Folio does not show, maps to the next text Folio shows. A point in
/// a node the parser never saw falls back to its nearest known ancestor.
pub fn locate(chapter: &Chapter, map: &DocumentMap, steps: &[u32], offset: u32) -> TextPosition {
    let mut wanted = steps;
    while !wanted.is_empty() {
        if let Some(node) = map.nodes.iter().find(|node| node.steps == wanted) {
            let exact_text = wanted.len() == steps.len() && steps.last().is_some_and(|step| step % 2 == 1);
            if exact_text {
                let inside = (node.run..map.runs.len())
                    .take_while(|&index| map.runs[index].steps == steps)
                    .filter(|&index| map.runs[index].offset <= offset)
                    .last();
                if let Some(index) = inside {
                    let run = &map.runs[index];
                    let end = run_end(chapter, map, index).max(run.byte);
                    let text = block_text(chapter, run.block);
                    let byte = run.byte + byte_after_units(&text[run.byte..end], offset - run.offset);
                    return TextPosition { block: run.block, offset: floor_char_boundary(text, byte) };
                }
            }
            return match map.runs.get(node.run) {
                Some(run) => TextPosition { block: run.block, offset: run.byte },
                // Nothing Folio shows follows: the chapter's last block.
                None => TextPosition { block: chapter.blocks.len().saturating_sub(1), offset: 0 },
            };
        }
        wanted = &wanted[..wanted.len() - 1];
    }
    TextPosition::default()
}

/// The CFI steps (and text offset) of a chapter position: the piece of text it
/// falls in, or the image or rule it is on.
pub fn point_of(chapter: &Chapter, map: &DocumentMap, position: TextPosition) -> (Vec<u32>, Option<u32>) {
    let at_or_before =
        map.runs.iter().rposition(|run| (run.block, run.byte) <= (position.block, position.offset)).or_else(|| {
            // Before the first piece: the first piece.
            (!map.runs.is_empty()).then_some(0)
        });
    let Some(index) = at_or_before else { return (Vec::new(), None) };
    let run = &map.runs[index];
    if !run.is_text() {
        return (run.steps.clone(), None);
    }
    let into = if run.block == position.block {
        let text = block_text(chapter, run.block);
        let end = position.offset.clamp(run.byte, run_end(chapter, map, index).max(run.byte));
        utf16_len(&text[run.byte..floor_char_boundary(text, end)]).min(run.units)
    } else {
        0
    };
    (run.steps.clone(), Some(run.offset + into))
}

/// A Folio locator for a CFI saved elsewhere; without a usable CFI, the start of
/// the chapter `href` names (relative to the package document, as epub.js
/// reports it).
pub fn locator_for(book: &Book, cfi: Option<&str>, href: Option<&str>) -> Option<Locator> {
    if let Some(point) = cfi.and_then(parse)
        && let Some(spine) = book.spine.iter().position(|item| item.itemref == point.itemref)
    {
        let (chapter, map) = book.chapter_mapped(spine).ok()?;
        let position = locate(&chapter, &map, &point.steps, point.offset);
        return Some(Locator { spine, position });
    }
    let href = href?.split('#').next()?;
    let spine = book.spine.iter().position(|item| item.href == href)?;
    Some(Locator { spine, position: TextPosition::default() })
}

/// The CFI and chapter href of a Folio locator, as epub.js would save them.
pub fn cfi_for(book: &Book, locator: Locator) -> Result<(String, String)> {
    let item = book.spine.get(locator.spine).ok_or_else(|| anyhow::anyhow!("chapter out of range"))?;
    let (chapter, map) = book.chapter_mapped(locator.spine)?;
    let (steps, offset) = point_of(&chapter, &map, locator.position);
    Ok((format(book.spine_step, item.itemref, &steps, offset), item.href.clone()))
}

/// Book-wide progress at `locator`, by reading weight (as the reader computes it).
pub fn progress(book: &Book, locator: Locator) -> f32 {
    let (mut before, mut total) = (0usize, 0usize);
    for spine in 0..book.spine.len() {
        let chapter = book.chapter(spine, true).unwrap_or_default();
        let weight = chapter.weight();
        if spine < locator.spine {
            before += weight;
        } else if spine == locator.spine {
            before += chapter.weight_before(locator.position);
        }
        total += weight;
    }
    (before as f32 / total.max(1) as f32).clamp(0., 1.)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::xhtml::parse_chapter_mapped;

    /// Laid out like a Standard Ebooks chapter, with the cases epub.js numbers
    /// differently from the CFI specification.
    const CHAPTER: &str = "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n\
        <html xmlns=\"http://www.w3.org/1999/xhtml\">\n\
        \t<head>\n\t\t<title>IV</title>\n\t</head>\n\
        \t<body>\n\
        \t\t<section id=\"chapter-4\">\n\
        \t\t\t<h2>IV</h2>\n\
        \t\t\t<p>When Jane and Elizabeth were alone&#8230; the former</p>\n\
        \t\t\t<p>Bingley <i>was</i> sure of being liked.</p>\n\
        \t\t\t<p><i>Mrs.</i><b>Hurst</b> and her sister.</p>\n\
        \t\t\t<p style=\"display: none\">Never shown.</p>\n\
        \t\t\t<img src=\"map.png\" alt=\"\"/>\n\
        \t\t\t<p>“Quoted” text.</p>\n\
        \t\t</section>\n\
        \t</body>\n\
        </html>";

    fn mapped() -> (Chapter, DocumentMap) {
        parse_chapter_mapped(CHAPTER, "/epub/text/chapter-4.xhtml", true, |_| None)
    }

    fn text(chapter: &Chapter, block: usize) -> &str {
        block_text(chapter, block)
    }

    #[test]
    fn parses_the_cfis_epub_js_writes() {
        let point = parse("epubcfi(/6/12!/4/2[chapter-4]/30/1:680)").expect("a point");
        assert_eq!(point, Point { itemref: 5, steps: vec![4, 2, 30, 1], offset: 680 });
        let title = parse("epubcfi(/6/2!/4/2[titlepage]/4/3:0)").expect("a point");
        assert_eq!((title.itemref, title.steps, title.offset), (0, vec![4, 2, 4, 3], 0));
        // Ranges are read as their start; escaped brackets inside assertions are skipped.
        let range = parse("epubcfi(/6/4[c^]1]!/4/2,/1:3,/1:9)").expect("a range");
        assert_eq!((range.itemref, range.steps, range.offset), (1, vec![4, 2, 1], 3));
        assert_eq!(parse("epubcfi(/6/14)").map(|point| (point.itemref, point.steps.len())), Some((6, 0)));
        for broken in ["", "epubcfi()", "epubcfi(/6/3!/4)", "epubcfi(/6!/4)", "/6/12!/4", "epubcfi(/6/12!/4/x)"] {
            assert_eq!(parse(broken), None, "{broken}");
        }
        assert_eq!(format(6, 5, &[4, 2, 30, 1], Some(680)), "epubcfi(/6/12!/4/2/30/1:680)");
        assert_eq!(format(6, 0, &[4, 2, 18], None), "epubcfi(/6/2!/4/2/18)");
    }

    #[test]
    fn steps_count_elements_and_text_nodes_as_epub_js_does() {
        let (chapter, map) = mapped();
        let run = |needle: &str| {
            let run = map
                .runs
                .iter()
                .find(|run| text(&chapter, run.block)[run.byte..].starts_with(needle))
                .unwrap_or_else(|| panic!("no run for {needle}"));
            (run.steps.clone(), run.offset)
        };
        // body is /4 (head is /2); the section is its first child element.
        assert_eq!(run("IV"), (vec![4, 2, 2, 1], 0));
        assert_eq!(run("When Jane"), (vec![4, 2, 4, 1], 0));
        // An entity reference continues its text node.
        assert_eq!(run("… the former"), (vec![4, 2, 4, 1], "When Jane and Elizabeth were alone".len() as u32));
        assert_eq!(run("was"), (vec![4, 2, 6, 2, 1], 0));
        // The text after <i> is the paragraph's second text node; its leading space collapses.
        assert_eq!(run("sure of"), (vec![4, 2, 6, 3], 1));
        // No text before <i> and <b>: the trailing text is the first text node, /1.
        assert_eq!(run("Mrs."), (vec![4, 2, 8, 2, 1], 0));
        assert_eq!(run("Hurst"), (vec![4, 2, 8, 4, 1], 0));
        assert_eq!(run("and her sister"), (vec![4, 2, 8, 1], 1));
        // The hidden paragraph still counts as an element: the image is /12.
        let image = map.runs.iter().find(|run| !run.is_text()).expect("the image");
        assert_eq!(image.steps, vec![4, 2, 12]);
        assert!(matches!(chapter.blocks[image.block], Block::Image(_)));
        assert_eq!(run("“Quoted”"), (vec![4, 2, 14, 1], 0));
    }

    #[test]
    fn points_map_to_chapter_positions_and_back() {
        let (chapter, map) = mapped();
        let find = |needle: &str| {
            (0..chapter.blocks.len())
                .find_map(|block| {
                    text(&chapter, block).find(needle).map(|offset| TextPosition { block, offset })
                })
                .unwrap_or_else(|| panic!("no {needle}"))
        };
        // Inside a text node: the character it names.
        assert_eq!(locate(&chapter, &map, &[4, 2, 4, 1], 5), find("Jane and"));
        assert_eq!(locate(&chapter, &map, &[4, 2, 6, 3], 6), find("of being"));
        assert_eq!(locate(&chapter, &map, &[4, 2, 8, 1], 5), find("her sister"));
        // Past the entity reference, in the same node: 34 units of "When … alone",
        // one for "…" (three bytes here), one for the space.
        assert_eq!(locate(&chapter, &map, &[4, 2, 4, 1], 36), find("the former"));
        // An element, or whitespace between paragraphs: the next text shown.
        assert_eq!(locate(&chapter, &map, &[4, 2, 6], 0), find("Bingley"));
        assert_eq!(locate(&chapter, &map, &[4, 2, 7], 0), find("Mrs."));
        // Hidden content: the next text shown. An image: the image.
        assert_eq!(locate(&chapter, &map, &[4, 2, 10, 1], 3), TextPosition { block: 4, offset: 0 });
        assert!(matches!(chapter.blocks[locate(&chapter, &map, &[4, 2, 10, 1], 3).block], Block::Image(_)));
        // An unknown child falls back to its parent; an unknown chapter part to the start.
        assert_eq!(locate(&chapter, &map, &[4, 2, 40, 1], 9), find("IV"));
        assert_eq!(locate(&chapter, &map, &[8, 2], 0), TextPosition::default());

        // Back again: every position names its own text node and offset.
        for (needle, steps, offset) in [
            ("Jane and", vec![4, 2, 4, 1], 5),
            ("of being", vec![4, 2, 6, 3], 6),
            ("her sister", vec![4, 2, 8, 1], 5),
            ("Quoted", vec![4, 2, 14, 1], 1),
        ] {
            assert_eq!(point_of(&chapter, &map, find(needle)), (steps, Some(offset)), "{needle}");
        }
        let image = TextPosition { block: 4, offset: 0 };
        assert_eq!(point_of(&chapter, &map, image), (vec![4, 2, 12], None));
        // A round trip through a CFI lands where it started.
        for needle in ["Elizabeth", "liked", "Hurst", "sister", "text."] {
            let (steps, offset) = point_of(&chapter, &map, find(needle));
            assert_eq!(locate(&chapter, &map, &steps, offset.unwrap_or(0)), find(needle), "{needle}");
        }
    }

    #[test]
    fn whole_books_round_trip_through_cfis() {
        let root = crate::book::tests::temp_dir("cfi-book");
        let path = crate::book::tests::write_sample_epub(&root);
        let book = Book::open(&path).expect("sample book");
        assert_eq!(book.spine_step, 6);
        let hrefs: Vec<&str> = book.spine.iter().map(|item| item.href.as_str()).collect();
        assert_eq!(hrefs, ["text/chapter%201.xhtml", "text/c2.xhtml"]);
        // "Fi|rst paragraph.": the second block, the body's second child.
        let locator = Locator { spine: 0, position: TextPosition { block: 1, offset: 2 } };
        let (cfi, href) = cfi_for(&book, locator).expect("a CFI");
        assert_eq!(cfi, "epubcfi(/6/2!/4/4/1:2)");
        assert_eq!(href, "text/chapter%201.xhtml");
        assert_eq!(locator_for(&book, Some(&cfi), None), Some(locator));
        // Without a usable CFI, the chapter its href names.
        assert_eq!(
            locator_for(&book, Some("not a cfi"), Some("text/c2.xhtml#part")),
            Some(Locator { spine: 1, position: TextPosition::default() })
        );
        assert_eq!(locator_for(&book, None, Some("missing.xhtml")), None);
        let progress = progress(&book, locator);
        assert!(progress > 0. && progress < 1., "{progress}");
        let _ = std::fs::remove_dir_all(root);
    }
}
