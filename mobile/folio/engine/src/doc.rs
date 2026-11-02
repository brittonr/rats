//! Reflowable document model: what one EPUB spine item becomes after XHTML parsing.
//!
//! Positions inside a chapter are `(block, byte offset into the block's text)`. They
//! survive font, size and screen changes, so reading progress is stored as positions
//! and never as page numbers.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

/// Inline formatting that survives reflow. Publisher font sizes are not kept:
/// one paragraph is shaped at one size.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct InlineStyle {
    pub bold: bool,
    pub italic: bool,
    pub mono: bool,
    pub link: bool,
}

/// A run of `len` bytes of a block's text sharing one style.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Span {
    pub len: usize,
    pub style: InlineStyle,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TextKind {
    Body,
    /// `h1`..`h6`.
    Heading(u8),
    /// `pre` or `white-space: pre`: whitespace is kept and lines are not justified.
    Preformatted,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Align {
    /// No explicit alignment: body text follows the reader's justify setting.
    Auto,
    Start,
    Center,
    End,
    Justify,
}

#[derive(Clone, Debug, PartialEq)]
pub struct TextBlock {
    /// Text with collapsed whitespace; `\n` marks a hard line break (`<br>`).
    pub text: String,
    /// Contiguous style runs covering all of `text`.
    pub spans: Vec<Span>,
    pub kind: TextKind,
    pub align: Align,
    /// Nesting depth of block quotes and lists.
    pub indent: u8,
    /// List marker painted in the margin of the first line.
    pub marker: Option<String>,
    /// A body paragraph that directly follows another one (book-style first-line indent).
    pub continues: bool,
    /// Link targets for link spans, as `(byte range start, end, href)`.
    pub links: Vec<(usize, usize, String)>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ImageBlock {
    /// Absolute, percent-decoded archive path (for example `/OEBPS/images/map.jpg`).
    pub path: String,
    pub alt: String,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Block {
    Text(TextBlock),
    Image(ImageBlock),
    /// `<hr>`.
    Rule,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Chapter {
    pub blocks: Vec<Block>,
    /// Element `id` → index of the block that starts at (or contains) that element.
    pub anchors: HashMap<String, usize>,
}

impl Chapter {
    /// Reading weight used for book-wide progress. Images and rules count as a short line.
    pub fn weight(&self) -> usize {
        self.blocks.iter().map(Block::weight).sum()
    }

    /// Weight of everything before `position`.
    pub fn weight_before(&self, position: TextPosition) -> usize {
        let mut total = 0;
        for (index, block) in self.blocks.iter().enumerate() {
            if index == position.block {
                if let Block::Text(text) = block {
                    total += position.offset.min(text.text.len());
                }
                return total;
            }
            total += block.weight();
        }
        total
    }

    /// The position at `weight` units into the chapter (inverse of [`Self::weight_before`]).
    pub fn position_at_weight(&self, weight: usize) -> TextPosition {
        let mut remaining = weight;
        for (index, block) in self.blocks.iter().enumerate() {
            let block_weight = block.weight();
            if remaining < block_weight {
                let offset = match block {
                    Block::Text(text) => floor_char_boundary(&text.text, remaining),
                    _ => 0,
                };
                return TextPosition { block: index, offset };
            }
            remaining -= block_weight;
        }
        TextPosition { block: self.blocks.len().saturating_sub(1), offset: 0 }
    }
}

impl Block {
    pub fn weight(&self) -> usize {
        match self {
            Block::Text(text) => text.text.len().max(1),
            Block::Image(_) | Block::Rule => 40,
        }
    }
}

/// A reflow-stable position inside one chapter.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct TextPosition {
    pub block: usize,
    pub offset: usize,
}

/// A reflow-stable position inside a book.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct Locator {
    pub spine: usize,
    pub position: TextPosition,
}

pub fn floor_char_boundary(text: &str, index: usize) -> usize {
    if index >= text.len() {
        return text.len();
    }
    let mut index = index;
    while !text.is_char_boundary(index) {
        index -= 1;
    }
    index
}

#[cfg(test)]
mod tests {
    use super::*;

    fn paragraph(text: &str) -> Block {
        Block::Text(TextBlock {
            text: text.to_string(),
            spans: vec![Span { len: text.len(), style: InlineStyle::default() }],
            kind: TextKind::Body,
            align: Align::Auto,
            indent: 0,
            marker: None,
            continues: false,
            links: Vec::new(),
        })
    }

    #[test]
    fn weight_round_trips_through_positions() {
        let chapter = Chapter {
            blocks: vec![paragraph("abcd"), Block::Rule, paragraph("héllo")],
            anchors: HashMap::new(),
        };
        assert_eq!(chapter.weight(), 4 + 40 + 6);
        let position = TextPosition { block: 2, offset: 3 };
        let weight = chapter.weight_before(position);
        assert_eq!(weight, 44 + 3);
        assert_eq!(chapter.position_at_weight(weight), position);
        // A weight inside a multi-byte character lands on its start.
        assert_eq!(
            chapter.position_at_weight(44 + 2),
            TextPosition { block: 2, offset: 1 }
        );
        // Past the end clamps to the last block.
        assert_eq!(chapter.position_at_weight(10_000).block, 2);
    }
}
