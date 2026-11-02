//! EPUB chapter XHTML → reflowable [`Chapter`] blocks.
//!
//! Real EPUBs are frequently not well-formed (HTML entities without a DTD,
//! unclosed `<br>`, mismatched end tags), so this is a forgiving streaming parser
//! over quick-xml rather than a strict DOM: unknown entities stay literal, unmatched
//! end tags are ignored, and a parse error never discards what was already read.

use std::borrow::Cow;
use std::collections::HashMap;

use quick_xml::events::{BytesStart, Event};
use quick_xml::escape::resolve_html5_entity;
use quick_xml::{Reader, XmlVersion};

use crate::css::{Cascade, ElementInfo};
use crate::doc::{Align, Block, Chapter, ImageBlock, InlineStyle, Span, TextBlock, TextKind};

/// Parses one chapter. `path` is the chapter's absolute, decoded archive path; it is
/// the base for relative image and style sheet references. `load` reads a style
/// sheet by absolute archive path.
///
/// Without `book_styles`, the book's presentation is ignored: its alignment (style
/// sheets, `align` attributes, `<center>`) and the bold, italic and monospace its
/// style sheets add. Headings are then centred and body text follows the reader's
/// justification. Hidden content stays hidden and preformatted text keeps its
/// whitespace either way, so blocks and positions are the same with and without.
pub fn parse_chapter(xhtml: &str, path: &str, book_styles: bool, load: impl Fn(&str) -> Option<String>) -> Chapter {
    let base = parent_dir(path);
    let styles = collect_styles(xhtml, base, &load);
    let cascade = Cascade::new(&styles);
    let mut builder = Builder::new(&cascade, base, book_styles);
    builder.run(xhtml);
    builder.finish()
}

/// Where a piece of a chapter's text came from in the XHTML document, in the terms
/// of an EPUB CFI as epub.js writes them (the browser reader of a bookshelf):
/// element steps count child elements, and a text step counts the DOM text nodes
/// before it in the same element (`1 + 2 × index`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TextRun {
    /// Block the piece starts in.
    pub block: usize,
    /// Byte offset of the piece in that block's text (0 for images and rules).
    pub byte: usize,
    /// CFI steps below the root element: even steps choose child elements, and a
    /// final odd step the text node (text runs only).
    pub steps: Vec<u32>,
    /// Offset of the piece's first character in that text node, in UTF-16 code units.
    pub offset: u32,
    /// UTF-16 length of the source text from that character on, which bounds
    /// offsets inside the piece (the block's text may be shorter: whitespace
    /// collapses).
    pub units: u32,
}

impl TextRun {
    /// Character data rather than an element (an image or a rule).
    pub fn is_text(&self) -> bool {
        self.steps.last().is_some_and(|step| step % 2 == 1)
    }
}

/// One element or text node of the document, as a CFI addresses it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Node {
    /// CFI steps below the root element.
    pub steps: Vec<u32>,
    /// Index of the first [`TextRun`] at or after the node's start (`runs.len()`
    /// when the chapter's text ends before it).
    pub run: usize,
}

/// A chapter's text mapped back to its document, for translating CFIs.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DocumentMap {
    /// Pieces of block text, in document (and reading) order.
    pub runs: Vec<TextRun>,
    /// Every element and every text node the parser read, in document order.
    pub nodes: Vec<Node>,
}

/// [`parse_chapter`], also mapping the chapter's text back to the document.
pub fn parse_chapter_mapped(
    xhtml: &str,
    path: &str,
    book_styles: bool,
    load: impl Fn(&str) -> Option<String>,
) -> (Chapter, DocumentMap) {
    let base = parent_dir(path);
    let styles = collect_styles(xhtml, base, &load);
    let cascade = Cascade::new(&styles);
    let mut builder = Builder::new(&cascade, base, book_styles);
    builder.map = Some(DocumentMap::default());
    builder.run(xhtml);
    let map = builder.map.take().unwrap_or_default();
    (builder.finish(), map)
}

/// Directory part of an absolute archive path (`/OEBPS/text/c1.xhtml` → `/OEBPS/text`).
pub fn parent_dir(path: &str) -> &str {
    path.rfind('/').map_or("", |index| &path[..index])
}

/// Resolves an `href`/`src` against `base` into an absolute, decoded archive path.
/// Returns `None` for external URLs and fragment-only references.
pub fn resolve_path(base: &str, href: &str) -> Option<String> {
    let href = href.trim();
    if href.contains("://") || href.starts_with("data:") || href.starts_with("mailto:") {
        return None;
    }
    let path = href.split(['#', '?']).next().unwrap_or_default();
    if path.is_empty() {
        return None;
    }
    let decoded = percent_decode(path);
    let mut parts: Vec<&str> = if decoded.starts_with('/') {
        Vec::new()
    } else {
        base.split('/').filter(|part| !part.is_empty()).collect()
    };
    for segment in decoded.split('/') {
        match segment {
            "" | "." => {}
            ".." => {
                parts.pop();
            }
            segment => parts.push(segment),
        }
    }
    Some(format!("/{}", parts.join("/")))
}

pub fn percent_decode(text: &str) -> Cow<'_, str> {
    if !text.contains('%') {
        return Cow::Borrowed(text);
    }
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] == b'%'
            && index + 2 < bytes.len()
            && let (Some(high), Some(low)) = (hex(bytes[index + 1]), hex(bytes[index + 2]))
        {
            out.push(high << 4 | low);
            index += 3;
            continue;
        }
        out.push(bytes[index]);
        index += 1;
    }
    Cow::Owned(String::from_utf8_lossy(&out).into_owned())
}

fn hex(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}

/// Linked and embedded style sheets from `<head>`, in document order.
fn collect_styles(xhtml: &str, base: &str, load: &impl Fn(&str) -> Option<String>) -> Vec<String> {
    let mut reader = configured_reader(xhtml);
    let mut styles = Vec::new();
    let mut in_style = false;
    let mut errors = 0;
    loop {
        match reader.read_event() {
            Ok(Event::Start(element) | Event::Empty(element)) => {
                let name = local_name(&element);
                match name.as_str() {
                    "body" => break,
                    "style" => in_style = true,
                    "link" => {
                        let attributes = Attributes::read(&element);
                        let stylesheet = attributes
                            .rel
                            .split_ascii_whitespace()
                            .any(|rel| rel.eq_ignore_ascii_case("stylesheet"));
                        if stylesheet
                            && let Some(path) = resolve_path(base, &attributes.href)
                            && let Some(source) = load(&path)
                        {
                            styles.push(source);
                        }
                    }
                    _ => {}
                }
            }
            Ok(Event::End(element)) => {
                if element.local_name().as_ref().eq_ignore_ascii_case("style") {
                    in_style = false;
                }
            }
            Ok(Event::Text(text)) if in_style => styles.push(text.xml10_content().into_owned()),
            Ok(Event::CData(text)) if in_style => styles.push(text.xml10_content().into_owned()),
            Ok(Event::Eof) => break,
            Ok(_) => {}
            Err(_) => {
                errors += 1;
                if errors > MAX_ERRORS {
                    break;
                }
            }
        }
    }
    styles
}

const MAX_ERRORS: usize = 64;

fn configured_reader(xhtml: &str) -> Reader<&[u8]> {
    let mut reader = Reader::from_str(xhtml);
    let config = reader.config_mut();
    config.check_end_names = false;
    config.allow_unmatched_ends = true;
    config.allow_dangling_amp = true;
    config.check_comments = false;
    config.expand_empty_elements = false;
    config.trim_text_start = false;
    config.trim_text_end = false;
    reader
}

fn local_name(element: &BytesStart<'_>) -> String {
    element.local_name().as_ref().to_ascii_lowercase()
}

/// The attributes this parser reads, unescaped.
#[derive(Default)]
struct Attributes {
    id: String,
    name: String,
    class: String,
    style: String,
    href: String,
    src: String,
    alt: String,
    rel: String,
    epub_type: String,
    align: String,
    start: String,
    value: String,
}

impl Attributes {
    fn read(element: &BytesStart<'_>) -> Self {
        let mut attributes = Self::default();
        for attribute in element.attributes().with_checks(false).flatten() {
            let key = attribute.key.local_name().as_ref().to_ascii_lowercase();
            let slot = match key.as_str() {
                "id" => &mut attributes.id,
                "name" => &mut attributes.name,
                "class" => &mut attributes.class,
                "style" => &mut attributes.style,
                "href" => &mut attributes.href,
                "src" => &mut attributes.src,
                "alt" => &mut attributes.alt,
                "rel" => &mut attributes.rel,
                "type" => &mut attributes.epub_type,
                "align" => &mut attributes.align,
                "start" => &mut attributes.start,
                "value" => &mut attributes.value,
                _ => continue,
            };
            *slot = attribute
                .normalized_value_with(XmlVersion::Implicit1_0, 8, resolve_html5_entity)
                .map(Cow::into_owned)
                .unwrap_or_else(|_| attribute.value.to_string());
        }
        attributes
    }
}

/// Inherited formatting state of one open element.
#[derive(Clone, Copy, Debug)]
struct Computed {
    bold: bool,
    italic: bool,
    mono: bool,
    pre: bool,
    link: bool,
    sup: bool,
    sub: bool,
    svg: bool,
    align: Align,
    heading: Option<u8>,
    indent: u8,
}

impl Default for Computed {
    fn default() -> Self {
        Self {
            bold: false,
            italic: false,
            mono: false,
            pre: false,
            link: false,
            sup: false,
            sub: false,
            svg: false,
            align: Align::Auto,
            heading: None,
            indent: 0,
        }
    }
}

struct Open {
    name: String,
    computed: Computed,
    block: bool,
    /// Start of this link's text in the current block, for `<a href>`.
    link: Option<(usize, String)>,
    /// CFI step of this element among its parent's child elements (2, 4, …).
    step: u32,
}

impl Open {
    /// An element that only tracks nesting (skipped subtrees, SVG internals).
    fn plain(name: String, computed: Computed, step: u32) -> Self {
        Self { name, computed, block: false, link: None, step }
    }
}

struct List {
    ordered: bool,
    next: i64,
}

struct Builder<'c> {
    cascade: &'c Cascade<'c>,
    base: &'c str,
    /// Honour the book's presentation (see [`parse_chapter`]).
    book_styles: bool,
    chapter: Chapter,
    text: String,
    spans: Vec<Span>,
    links: Vec<(usize, usize, String)>,
    pending_space: bool,
    /// Open elements; `infos` mirrors it one-to-one for selector matching.
    stack: Vec<Open>,
    infos: Vec<ElementInfo>,
    /// Stack depth at which a hidden or non-content subtree started.
    skip_from: Option<usize>,
    lists: Vec<List>,
    pending_marker: Option<String>,
    /// Children seen so far: one entry per open element, after one for the
    /// document itself. They number CFI steps.
    children: Vec<Children>,
    /// UTF-16 units read so far in the current text node.
    node_units: u32,
    /// Collected only by [`parse_chapter_mapped`].
    map: Option<DocumentMap>,
}

/// The children of one element read so far, as the DOM and epub.js count them.
#[derive(Clone, Copy, Default)]
struct Children {
    elements: u32,
    /// Text nodes: adjacent character data and entity references form one.
    texts: u32,
    /// The last child so far is a text node that more character data continues.
    in_text: bool,
}

const VOID: &[&str] = &[
    "area", "base", "br", "col", "embed", "hr", "img", "input", "link", "meta", "param", "source",
    "track", "wbr",
];
const BLOCKS: &[&str] = &[
    "address", "article", "aside", "blockquote", "body", "caption", "center", "dd", "details",
    "dialog", "div", "dl", "dt", "fieldset", "figcaption", "figure", "footer", "form", "h1", "h2",
    "h3", "h4", "h5", "h6", "header", "hgroup", "html", "li", "main", "nav", "ol", "p", "pre",
    "section", "summary", "table", "tbody", "td", "tfoot", "th", "thead", "tr", "ul",
];
const SKIPPED: &[&str] = &["head", "script", "style", "template", "noscript", "title"];

impl<'c> Builder<'c> {
    fn new(cascade: &'c Cascade<'c>, base: &'c str, book_styles: bool) -> Self {
        Self {
            cascade,
            base,
            book_styles,
            chapter: Chapter::default(),
            text: String::new(),
            spans: Vec::new(),
            links: Vec::new(),
            pending_space: false,
            stack: Vec::new(),
            infos: Vec::new(),
            skip_from: None,
            lists: Vec::new(),
            pending_marker: None,
            children: vec![Children::default()],
            node_units: 0,
            map: None,
        }
    }

    fn run(&mut self, xhtml: &str) {
        let mut reader = configured_reader(xhtml);
        let mut errors = 0;
        loop {
            match reader.read_event() {
                Ok(Event::Start(element)) => self.start(&element, false),
                Ok(Event::Empty(element)) => self.start(&element, true),
                Ok(Event::End(element)) => {
                    let name = element.local_name().as_ref().to_ascii_lowercase();
                    self.end(&name);
                }
                Ok(Event::Text(text)) => self.push_text(&text.xml10_content()),
                Ok(Event::CData(text)) => {
                    // A CDATA section is its own node, outside the text-node count.
                    self.break_text();
                    self.push_characters(&text.xml10_content(), false);
                    self.break_text();
                }
                Ok(Event::GeneralRef(reference)) => {
                    let content = reference.xml10_content();
                    let resolved = match reference.resolve_char_ref() {
                        Ok(Some(ch)) => Cow::Owned(ch.to_string()),
                        _ => match resolve_html5_entity(&content) {
                            Some(text) => Cow::Borrowed(text),
                            None => Cow::Owned(format!("&{content};")),
                        },
                    };
                    self.push_text(&resolved);
                }
                Ok(Event::Comment(_) | Event::PI(_) | Event::Decl(_) | Event::DocType(_)) => self.break_text(),
                Ok(Event::Eof) => break,
                Err(_) => {
                    errors += 1;
                    if errors > MAX_ERRORS {
                        break;
                    }
                }
            }
        }
    }

    fn finish(mut self) -> Chapter {
        self.flush();
        self.chapter
    }

    fn skipping(&self) -> bool {
        self.skip_from.is_some()
    }

    fn top(&self) -> Computed {
        self.stack.last().map(|open| open.computed).unwrap_or_default()
    }

    /// Counts a new child element of the innermost open element; returns its CFI step.
    fn child_step(&mut self) -> u32 {
        match self.children.last_mut() {
            Some(children) => {
                children.elements += 1;
                children.in_text = false;
                children.elements * 2
            }
            None => 2,
        }
    }

    /// Ends the current text node: what follows in this element starts a new one.
    fn break_text(&mut self) {
        if let Some(children) = self.children.last_mut() {
            children.in_text = false;
        }
    }

    /// CFI steps of the innermost open element, below the root element.
    fn element_steps(&self) -> Vec<u32> {
        self.stack.iter().skip(1).map(|open| open.step).collect()
    }

    /// Notes a node starting here, the child of the innermost open element with CFI step `step`.
    fn node(&mut self, step: u32) {
        if self.map.is_none() {
            return;
        }
        let mut steps = self.element_steps();
        steps.push(step);
        if let Some(map) = &mut self.map {
            map.nodes.push(Node { steps, run: map.runs.len() });
        }
    }

    /// Records an image or a rule (`step` is its own element step) as the next block.
    fn element_run(&mut self, step: u32) {
        if self.map.is_none() {
            return;
        }
        let mut steps = self.element_steps();
        steps.push(step);
        let block = self.chapter.blocks.len();
        if let Some(map) = &mut self.map {
            map.runs.push(TextRun { block, byte: 0, steps, offset: 0, units: 0 });
        }
    }

    fn start(&mut self, element: &BytesStart<'_>, empty: bool) {
        let name = local_name(element);
        let void = empty || VOID.contains(&name.as_str());
        let step = self.child_step();
        self.node(step);
        if self.skipping() {
            if !void {
                self.push_open(Open::plain(name, Computed::default(), step), ElementInfo::default());
            }
            return;
        }
        let attributes = Attributes::read(element);
        let anchor_name = if name == "a" { attributes.name.as_str() } else { "" };
        for id in [attributes.id.as_str(), anchor_name] {
            if !id.is_empty() {
                let index = self.chapter.blocks.len();
                self.chapter.anchors.entry(id.to_string()).or_insert(index);
            }
        }

        let parent = self.top();
        if parent.svg {
            // Only raster images inside SVG wrappers (typical cover pages) are content.
            if name == "image" {
                self.image(&attributes.href, &attributes.alt, step);
            }
            if !void {
                self.push_open(Open::plain(name, parent, step), ElementInfo::default());
            }
            return;
        }
        if SKIPPED.contains(&name.as_str()) {
            if !void {
                let depth = self.stack.len();
                self.push_open(Open::plain(name, parent, step), ElementInfo::default());
                self.skip_from = Some(depth);
            }
            return;
        }

        self.infos.push(ElementInfo {
            name: name.clone(),
            id: attributes.id,
            class: attributes.class,
            epub_type: attributes.epub_type,
        });
        let style = (!attributes.style.is_empty()).then_some(attributes.style.as_str());
        let declared = self.cascade.declared(&self.infos, style);
        let info = self.infos.pop().unwrap_or_default();

        let mut computed = parent;
        match name.as_str() {
            "b" | "strong" | "th" | "dt" => computed.bold = true,
            "i" | "em" | "cite" | "dfn" | "var" | "address" => computed.italic = true,
            "code" | "tt" | "kbd" | "samp" => computed.mono = true,
            "pre" | "listing" | "xmp" => {
                computed.pre = true;
                computed.mono = true;
            }
            "blockquote" | "dd" => computed.indent = computed.indent.saturating_add(1),
            "ul" | "ol" => computed.indent = computed.indent.saturating_add(1),
            "sup" => computed.sup = true,
            "sub" => computed.sub = true,
            "center" if self.book_styles => computed.align = Align::Center,
            "svg" => computed.svg = true,
            "a" if !attributes.href.is_empty() => computed.link = true,
            heading @ ("h1" | "h2" | "h3" | "h4" | "h5" | "h6") => {
                computed.heading = heading[1..].parse().ok();
                computed.bold = true;
            }
            _ => {}
        }
        if self.book_styles {
            match attributes.align.to_ascii_lowercase().as_str() {
                "center" => computed.align = Align::Center,
                "right" => computed.align = Align::End,
                "left" => computed.align = Align::Start,
                "justify" => computed.align = Align::Justify,
                _ => {}
            }
            if let Some(bold) = declared.bold {
                computed.bold = bold;
            }
            if let Some(italic) = declared.italic {
                computed.italic = italic;
            }
            if let Some(mono) = declared.mono {
                computed.mono = mono;
            }
            if let Some(align) = declared.align {
                computed.align = align;
            }
        }
        // Content, not presentation: kept without the book's styles too.
        if let Some(pre) = declared.pre {
            computed.pre = pre;
        }

        if declared.hidden {
            if !void {
                let depth = self.stack.len();
                self.push_open(Open::plain(name, computed, step), info);
                self.skip_from = Some(depth);
            }
            return;
        }

        let block = BLOCKS.contains(&name.as_str());
        if block {
            self.flush();
        }
        match name.as_str() {
            "br" => self.hard_break(),
            "hr" => {
                self.flush();
                self.element_run(step);
                self.chapter.blocks.push(Block::Rule);
            }
            "img" => self.image(&attributes.src, &attributes.alt, step),
            "image" => self.image(&attributes.href, &attributes.alt, step),
            "ul" | "ol" => {
                self.pending_marker = None;
                let ordered = name == "ol";
                let next = attributes.start.trim().parse().unwrap_or(1);
                self.lists.push(List { ordered, next });
            }
            "li" => {
                let depth = self.lists.len();
                if let Some(list) = self.lists.last_mut() {
                    if let Ok(value) = attributes.value.trim().parse() {
                        list.next = value;
                    }
                    self.pending_marker = Some(if list.ordered {
                        let marker = format!("{}.", list.next);
                        list.next += 1;
                        marker
                    } else {
                        ["•", "◦", "▪"][(depth.saturating_sub(1)) % 3].to_string()
                    });
                } else {
                    self.pending_marker = Some("•".to_string());
                }
            }
            _ => {}
        }
        if !void {
            let link = (name == "a" && !attributes.href.is_empty())
                .then(|| (self.text.len(), attributes.href.clone()));
            self.push_open(Open { name, computed, block, link, step }, info);
        }
    }

    fn push_open(&mut self, open: Open, info: ElementInfo) {
        self.stack.push(open);
        self.infos.push(info);
        self.children.push(Children::default());
    }

    fn end(&mut self, name: &str) {
        if VOID.contains(&name) {
            return;
        }
        let Some(index) = self.stack.iter().rposition(|open| open.name == name) else {
            return;
        };
        while self.stack.len() > index {
            let Some(open) = self.stack.pop() else { break };
            self.infos.pop();
            self.children.truncate(self.stack.len() + 1);
            self.break_text();
            let depth = self.stack.len();
            if let Some(skip_from) = self.skip_from {
                // Everything popped while skipping is inside (or is) the skipped subtree.
                if depth <= skip_from {
                    self.skip_from = None;
                }
                continue;
            }
            if let Some((start, href)) = open.link
                && self.text.len() > start
            {
                self.links.push((start, self.text.len(), href));
            }
            if open.block {
                self.flush_with(open.computed);
            }
            if open.name == "ul" || open.name == "ol" {
                self.lists.pop();
                self.pending_marker = None;
            }
        }
    }

    fn inline_style(&self) -> InlineStyle {
        let top = self.top();
        InlineStyle { bold: top.bold, italic: top.italic, mono: top.mono, link: top.link }
    }

    fn push_styled(&mut self, text: &str, style: InlineStyle) {
        if text.is_empty() {
            return;
        }
        match self.spans.last_mut() {
            Some(last) if last.style == style => last.len += text.len(),
            _ => self.spans.push(Span { len: text.len(), style }),
        }
        self.text.push_str(text);
    }

    /// Character data of a text node.
    fn push_text(&mut self, raw: &str) {
        self.push_characters(raw, true);
    }

    /// Character data; `node` when it belongs to a DOM text node (as opposed to CDATA).
    fn push_characters(&mut self, raw: &str, node: bool) {
        if self.skipping() || self.top().svg {
            return;
        }
        let mut text_step = None;
        if node && let Some(children) = self.children.last_mut() {
            let started = !children.in_text;
            if started {
                children.texts += 1;
                children.in_text = true;
            }
            let step = children.texts * 2 - 1;
            if started {
                self.node_units = 0;
                self.node(step);
            }
            text_step = Some(step);
        }
        let computed = self.top();
        let style = self.inline_style();
        let mut buffer = String::with_capacity(raw.len());
        // UTF-16 offset in `raw` of the first character that reaches the block.
        let mut units = 0u32;
        let mut first = None;
        for ch in raw.chars() {
            let before = units;
            units += ch.len_utf16() as u32;
            if computed.pre {
                match ch {
                    '\u{ad}' | '\r' => {}
                    '\t' => buffer.push_str("    "),
                    // HTML drops a newline that directly opens a `pre` block.
                    '\n' if buffer.is_empty() && self.text.is_empty() => {}
                    ch => buffer.push(ch),
                }
                if first.is_none() && !buffer.is_empty() {
                    first = Some(before);
                }
                continue;
            }
            match ch {
                // Soft hyphens would render as stray hyphens; GPUI does not hyphenate.
                '\u{ad}' => {}
                // Collapsible whitespace is emitted lazily, only before more content,
                // so blocks never end (or start a line) with a space.
                ' ' | '\t' | '\n' | '\r' | '\u{c}' => {
                    let last = buffer.chars().next_back().or_else(|| self.text.chars().next_back());
                    if last.is_some_and(|last| last != '\n') {
                        self.pending_space = true;
                    }
                }
                ch => {
                    if std::mem::take(&mut self.pending_space) {
                        if buffer.is_empty() {
                            // A space between two runs belongs to the run before it.
                            let previous = self.spans.last().map_or(style, |span| span.style);
                            self.push_styled(" ", previous);
                        } else {
                            buffer.push(' ');
                        }
                    }
                    buffer.push(if computed.sup {
                        superscript(ch)
                    } else if computed.sub {
                        subscript(ch)
                    } else {
                        ch
                    });
                    first.get_or_insert(before);
                }
            }
        }
        if let Some(first) = first
            && !buffer.is_empty()
            && self.map.is_some()
        {
            let mut steps = self.element_steps();
            let (offset, length) = match text_step {
                Some(step) => {
                    steps.push(step);
                    (self.node_units + first, units - first)
                }
                // CDATA is addressed by its element only.
                None => (0, 0),
            };
            let run = TextRun { block: self.chapter.blocks.len(), byte: self.text.len(), steps, offset, units: length };
            if let Some(map) = &mut self.map {
                map.runs.push(run);
            }
        }
        if node {
            self.node_units += units;
        }
        self.push_styled(&buffer, style);
    }

    fn hard_break(&mut self) {
        self.pending_space = false;
        if !self.text.is_empty() && !self.text.ends_with('\n') {
            let style = self.inline_style();
            self.push_styled("\n", style);
        }
    }

    fn image(&mut self, src: &str, alt: &str, step: u32) {
        let Some(path) = resolve_path(self.base, src) else { return };
        self.flush();
        self.element_run(step);
        self.chapter.blocks.push(Block::Image(ImageBlock { path, alt: alt.trim().to_string() }));
    }

    fn flush(&mut self) {
        let computed = self.top();
        self.flush_with(computed);
    }

    /// Ends the current text block, formatted as `computed` (the closing block element).
    fn flush_with(&mut self, computed: Computed) {
        self.pending_space = false;
        let trimmed = self.text.trim_end_matches([' ', '\n']).len();
        self.truncate(trimmed);
        if self.text.is_empty() {
            self.spans.clear();
            self.links.clear();
            return;
        }
        // Links still open continue in the next block from its start.
        for open in &mut self.stack {
            if let Some((start, _)) = &mut open.link {
                *start = 0;
            }
        }
        let kind = if let Some(level) = computed.heading {
            TextKind::Heading(level)
        } else if computed.pre {
            TextKind::Preformatted
        } else {
            TextKind::Body
        };
        let align = match kind {
            // Folio's own style: chapter headings centred, like a printed book.
            TextKind::Heading(_) if !self.book_styles => Align::Center,
            _ => computed.align,
        };
        let marker = self.pending_marker.take();
        let continues = kind == TextKind::Body
            && marker.is_none()
            && matches!(computed.align, Align::Auto | Align::Justify | Align::Start)
            && matches!(
                self.chapter.blocks.last(),
                Some(Block::Text(previous))
                    if previous.kind == TextKind::Body
                        && previous.marker.is_none()
                        && previous.indent == computed.indent
                        && matches!(previous.align, Align::Auto | Align::Justify | Align::Start)
            );
        let text = std::mem::take(&mut self.text);
        let spans = std::mem::take(&mut self.spans);
        let links = std::mem::take(&mut self.links);
        self.chapter.blocks.push(Block::Text(TextBlock {
            text,
            spans,
            kind,
            align,
            indent: computed.indent,
            marker,
            continues,
            links,
        }));
    }

    fn truncate(&mut self, len: usize) {
        if len >= self.text.len() {
            return;
        }
        self.text.truncate(len);
        let mut covered = 0;
        self.spans.retain_mut(|span| {
            if covered >= len {
                return false;
            }
            span.len = span.len.min(len - covered);
            covered += span.len;
            true
        });
        for link in &mut self.links {
            link.1 = link.1.min(len);
        }
        self.links.retain(|link| link.0 < link.1);
    }
}

fn superscript(ch: char) -> char {
    match ch {
        '0' => '⁰',
        '1' => '¹',
        '2' => '²',
        '3' => '³',
        '4' => '⁴',
        '5' => '⁵',
        '6' => '⁶',
        '7' => '⁷',
        '8' => '⁸',
        '9' => '⁹',
        '+' => '⁺',
        '-' | '−' => '⁻',
        '(' => '⁽',
        ')' => '⁾',
        other => other,
    }
}

fn subscript(ch: char) -> char {
    match ch {
        '0'..='9' => char::from_u32(0x2080 + (ch as u32 - '0' as u32)).unwrap_or(ch),
        '+' => '₊',
        '-' | '−' => '₋',
        '(' => '₍',
        ')' => '₎',
        other => other,
    }
}

/// Anchor lookup used when following links and table-of-contents fragments.
pub fn anchor_block(anchors: &HashMap<String, usize>, fragment: Option<&str>) -> Option<usize> {
    fragment.and_then(|fragment| anchors.get(&*percent_decode(fragment)).copied())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(body: &str) -> Chapter {
        parse_with_css(body, "")
    }

    fn parse_with_css(body: &str, css: &str) -> Chapter {
        parse_styled(body, css, true)
    }

    fn parse_styled(body: &str, css: &str, book_styles: bool) -> Chapter {
        let xhtml = format!(
            "<?xml version=\"1.0\"?><!DOCTYPE html><html xmlns=\"http://www.w3.org/1999/xhtml\">\
             <head><title>Ignored title</title><link rel=\"stylesheet\" href=\"../css/book.css\"/>\
             <style>.inline-hidden {{ display: none }}</style><script>var x = 1;</script></head>\
             <body>{body}</body></html>"
        );
        let css = css.to_string();
        parse_chapter(&xhtml, "/OEBPS/text/c1.xhtml", book_styles, |path| {
            (path == "/OEBPS/css/book.css").then(|| css.clone())
        })
    }

    fn text(block: &Block) -> &TextBlock {
        match block {
            Block::Text(text) => text,
            other => panic!("expected text, got {other:?}"),
        }
    }

    fn styled(block: &TextBlock) -> Vec<(&str, InlineStyle)> {
        let mut offset = 0;
        block
            .spans
            .iter()
            .map(|span| {
                let part = &block.text[offset..offset + span.len];
                offset += span.len;
                (part, span.style)
            })
            .collect()
    }

    #[test]
    fn without_book_styles_presentation_goes_and_content_stays() {
        let css = "p.right { text-align: right } .slanted { font-style: italic } .shout { font-weight: bold } \
                   .code { font-family: monospace } .gone { display: none } .verse { white-space: pre }";
        let body = "<h2 style=\"text-align: left\">Chapter One</h2><center>Dedication</center>\
                    <p class=\"right\" align=\"right\">Signed, <span class=\"slanted\">the author</span> \
                    <span class=\"shout\">now</span> <span class=\"code\">x</span> <em>truly</em></p>\
                    <p>Kept<span class=\"gone\"> hidden</span></p><p class=\"verse\">two  spaces</p>";
        let styled_chapter = parse_styled(body, css, true);
        let plain = parse_styled(body, css, false);
        // Same blocks with the same text: positions saved in either mode stay valid.
        let texts = |chapter: &Chapter| chapter.blocks.iter().map(|block| text(block).text.clone()).collect::<Vec<_>>();
        assert_eq!(texts(&styled_chapter), texts(&plain));
        assert_eq!(texts(&plain), ["Chapter One", "Dedication", "Signed, the author now x truly", "Kept", "two  spaces"]);

        let aligns = |chapter: &Chapter| chapter.blocks.iter().map(|block| text(block).align).collect::<Vec<_>>();
        assert_eq!(aligns(&styled_chapter)[..3], [Align::Start, Align::Center, Align::End]);
        assert_eq!(aligns(&plain)[..3], [Align::Center, Align::Auto, Align::Auto], "headings centred, the rest Folio's");

        let signed = |chapter: &Chapter| {
            let block = text(&chapter.blocks[2]);
            styled(block).into_iter().map(|(part, style)| (part.trim().to_string(), style)).collect::<Vec<_>>()
        };
        let with_styles = signed(&styled_chapter);
        assert!(with_styles.iter().any(|(part, style)| part == "the author" && style.italic), "{with_styles:?}");
        assert!(with_styles.iter().any(|(part, style)| part == "now" && style.bold), "{with_styles:?}");
        assert!(with_styles.iter().any(|(part, style)| part == "x" && style.mono), "{with_styles:?}");
        let without = signed(&plain);
        assert!(without.iter().all(|(part, style)| !style.bold && !style.mono && (part == "truly") == style.italic));
        assert_eq!(text(&plain.blocks[4]).kind, TextKind::Preformatted);
    }

    #[test]
    fn collapses_whitespace_and_keeps_inline_styles() {
        let chapter = parse(
            "<p>\n  It was  the <em>best</em>\n of <b>times,</b><br/>it was\tthe worst&nbsp;of&#8230; \
             co&shy;operation &mdash; &unknown; </p>",
        );
        assert_eq!(chapter.blocks.len(), 1, "head, title, style and script are not content");
        let block = text(&chapter.blocks[0]);
        assert_eq!(
            block.text,
            "It was the best of times,\nit was the worst\u{a0}of… cooperation — &unknown;"
        );
        let italic = InlineStyle { italic: true, ..InlineStyle::default() };
        let bold = InlineStyle { bold: true, ..InlineStyle::default() };
        let parts = styled(block);
        // Collapsed spaces join the run before them; only the words matter visually.
        let has = |word: &str, style: InlineStyle| {
            parts.iter().any(|(part, part_style)| part.trim() == word && *part_style == style)
        };
        assert!(has("best", italic), "{parts:?}");
        assert!(has("times,", bold), "{parts:?}");
        assert_eq!(block.spans.iter().map(|span| span.len).sum::<usize>(), block.text.len());
    }

    #[test]
    fn survives_malformed_markup() {
        // Unclosed <p>, stray </span>, an unclosed <br>, and a mismatched </i>.
        let chapter = parse("<p>One <i>two</span> three</i><br>four<p>five</b> six</p><div>seven");
        let texts: Vec<&str> = chapter.blocks.iter().map(|block| text(block).text.as_str()).collect();
        assert_eq!(texts, ["One two three\nfour", "five six", "seven"]);
    }

    #[test]
    fn headings_lists_quotes_and_paragraph_continuation() {
        let chapter = parse(
            "<h2>Chapter <br/>One</h2><p>First.</p><p>Second.</p>\
             <blockquote><p>Quoted.</p></blockquote>\
             <ol start=\"3\"><li>three</li><li>four<ul><li>nested</li></ul></li></ol>",
        );
        let blocks: Vec<&TextBlock> = chapter.blocks.iter().map(text).collect();
        assert_eq!(blocks[0].kind, TextKind::Heading(2));
        assert_eq!(blocks[0].text, "Chapter\nOne");
        assert!(!blocks[1].continues, "a paragraph after a heading is not indented");
        assert!(blocks[2].continues);
        assert_eq!((blocks[3].text.as_str(), blocks[3].indent), ("Quoted.", 1));
        assert!(!blocks[3].continues, "a change of indent starts a new run");
        assert_eq!(blocks[4].marker.as_deref(), Some("3."));
        assert_eq!(blocks[5].marker.as_deref(), Some("4."));
        assert_eq!(blocks[5].text, "four");
        assert_eq!((blocks[6].marker.as_deref(), blocks[6].indent), (Some("◦"), 2));
    }

    #[test]
    fn images_resolve_against_the_chapter_and_svg_text_is_ignored() {
        let chapter = parse(
            "<div><img src=\"../images/fig%201.png\" alt=\" Map \"/></div>\
             <svg xmlns:xlink=\"http://www.w3.org/1999/xlink\"><g><text>not content</text>\
             <image xlink:href=\"/OEBPS/images/cover.jpg\"/></g></svg><p>after</p>",
        );
        assert_eq!(
            chapter.blocks[0],
            Block::Image(ImageBlock { path: "/OEBPS/images/fig 1.png".into(), alt: "Map".into() })
        );
        assert_eq!(
            chapter.blocks[1],
            Block::Image(ImageBlock { path: "/OEBPS/images/cover.jpg".into(), alt: String::new() })
        );
        assert_eq!(text(&chapter.blocks[2]).text, "after");
        assert_eq!(chapter.blocks.len(), 3);
    }

    #[test]
    fn publisher_css_hides_and_formats_content() {
        let chapter = parse_with_css(
            "<p class=\"center\">Centered<span class=\"pagenum\">[Pg 7]</span></p>\
             <p>Visible<span class=\"inline-hidden\">hidden</span> <span class=\"it\">slanted</span></p>\
             <pre>  keep\n    this</pre>",
            ".center { text-align: center } .pagenum { position: absolute } .it { font-style: italic }",
        );
        let first = text(&chapter.blocks[0]);
        assert_eq!((first.text.as_str(), first.align), ("Centered", Align::Center));
        let second = text(&chapter.blocks[1]);
        assert_eq!(second.text, "Visible slanted");
        assert!(styled(second).iter().any(|(part, style)| *part == "slanted" && style.italic));
        let pre = text(&chapter.blocks[2]);
        assert_eq!((pre.kind, pre.text.as_str()), (TextKind::Preformatted, "  keep\n    this"));
    }

    #[test]
    fn anchors_links_and_superscripts() {
        let chapter = parse(
            "<section id=\"start\"><p>Intro</p></section>\
             <p id=\"para\">See note<a href=\"notes.xhtml#n1\"><sup>12</sup></a> here.</p>\
             <p><a name=\"legacy\"></a>Old anchor</p>",
        );
        assert_eq!(chapter.anchors.get("start"), Some(&0));
        assert_eq!(chapter.anchors.get("para"), Some(&1));
        assert_eq!(chapter.anchors.get("legacy"), Some(&2));
        let note = text(&chapter.blocks[1]);
        assert_eq!(note.text, "See note¹² here.");
        let (start, end, href) = &note.links[0];
        assert_eq!((&note.text[*start..*end], href.as_str()), ("¹²", "notes.xhtml#n1"));
        assert_eq!(anchor_block(&chapter.anchors, Some("para")), Some(1));
    }

    #[test]
    fn resolves_relative_paths() {
        assert_eq!(resolve_path("/OEBPS/text", "../img/a.png").as_deref(), Some("/OEBPS/img/a.png"));
        assert_eq!(resolve_path("/OEBPS/text", "./b.xhtml#x").as_deref(), Some("/OEBPS/text/b.xhtml"));
        assert_eq!(resolve_path("/OEBPS", "/root.css").as_deref(), Some("/root.css"));
        assert_eq!(resolve_path("", "a%20b.xhtml").as_deref(), Some("/a b.xhtml"));
        assert_eq!(resolve_path("/OEBPS", "#only-fragment"), None);
        assert_eq!(resolve_path("/OEBPS", "https://example.com/x.png"), None);
    }
}
