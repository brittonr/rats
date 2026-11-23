//! A spread owns its visible leaves. Each leaf keeps its own EPUB spine, even
//! when the other leaf belongs to a different chapter.

use std::cell::RefCell;
use std::sync::Arc;

use folio_engine::book::Book;
use folio_engine::doc::{Block, Chapter, Locator, TextKind, TextPosition};
use iced::Size;

use crate::reader_text::{Fragment, StyledText};
use crate::{BLOCK_GAP, FolioReader, Page, PageLayoutKey, PageSegment, hyphenate, reader_art};

// A current and a preview spread can together show up to four chapters.
#[derive(Default)]
pub(super) struct LayoutCache {
    pub(super) chapters: RefCell<[Option<Arc<ChapterLayout>>; 4]>,
    pub(super) illustrations: reader_art::Illustrations,
}

pub(super) struct ChapterLayout {
    spine: usize,
    pub(super) key: PageLayoutKey,
    pub(super) document: Arc<Chapter>,
    pub(super) pages: Vec<Page>,
}

impl ChapterLayout {
    pub(super) fn page_of(&self, position: TextPosition) -> usize {
        // Segments are in EPUB order. Positions in whitespace omitted between
        // split segments belong to the nearest preceding page.
        self.pages.partition_point(|page| page.start() <= position).saturating_sub(1)
    }

    pub(super) fn leaf_at(self: &Arc<Self>, position: TextPosition) -> PageLeaf {
        PageLeaf { index: self.page_of(position), layout: Arc::clone(self) }
    }
}

pub(super) struct PageLeaf {
    pub(super) layout: Arc<ChapterLayout>,
    pub(super) index: usize,
}

impl PageLeaf {
    pub(super) fn spine(&self) -> usize {
        self.layout.spine
    }

    pub(super) fn cursor(&self) -> (usize, usize) {
        (self.spine(), self.index)
    }

    pub(super) fn locator(&self) -> Locator {
        Locator { spine: self.spine(), position: self.layout.pages[self.index].start() }
    }
}

pub(super) struct Spread {
    pub(super) first: PageLeaf,
    pub(super) second: Option<PageLeaf>,
}

impl Spread {
    pub(super) fn page_label(&self, suffix: &str) -> String {
        let first = &self.first;
        let (page, pages) = (first.index + 1, first.layout.pages.len());
        match &self.second {
            Some(next) if next.spine() == first.spine() => format!("{page}–{} / {pages}{suffix}", next.index + 1),
            Some(next) => format!("Ch {}: {page} / {pages}  ·  Ch {}: {} / {}{suffix}",
                first.spine() + 1, next.spine() + 1, next.index + 1, next.layout.pages.len()),
            None => format!("{page} / {pages}{suffix}"),
        }
    }

    pub(super) fn layout(&self, spine: usize) -> Option<&ChapterLayout> {
        if self.first.spine() == spine {
            Some(&self.first.layout)
        } else {
            self.second.as_ref().filter(|leaf| leaf.spine() == spine).map(|leaf| leaf.layout.as_ref())
        }
    }

    pub(super) fn contains(&self, anchor: Locator) -> bool {
        let Some(layout) = self.layout(anchor.spine) else { return false };
        let target = (anchor.spine, layout.page_of(anchor.position));
        self.first.cursor() == target || self.second.as_ref().is_some_and(|leaf| leaf.cursor() == target)
    }
}

#[derive(Default)]
struct PageBreaker {
    pages: Vec<Page>,
    current: Page,
    height: f32,
    used: f32,
    // The first trailing heading's segment index and top within the page.
    headings: Option<(usize, f32)>,
}

impl PageBreaker {
    fn gap(&self, gap: f32) -> f32 {
        if self.current.segments.is_empty() { 0.0 } else { gap }
    }

    fn room(&self, gap: f32) -> f32 {
        self.height - self.used - self.gap(gap)
    }

    fn room_after_moving_headings(&self, gap: f32) -> Option<f32> {
        let (index, top) = self.headings?;
        // If the headings already start the page, moving them gains no room.
        (index > 0).then_some(self.height - (self.used - top) - gap)
    }

    fn move_headings(&mut self) {
        let (index, top) = self.headings.expect("headings were measured for the next page");
        let used = self.used - top;
        let mut headings = Vec::with_capacity(self.current.segments.len() - index + 1);
        headings.extend(self.current.segments.drain(index..));
        headings[0].gap_before = 0.0;
        self.new_page();
        self.current.segments = headings;
        self.used = used;
        self.headings = Some((0, 0.0));
    }

    fn push(&mut self, mut segment: PageSegment, height: f32, heading: bool) {
        segment.gap_before = self.gap(segment.gap_before);
        let top = self.used + segment.gap_before;
        if heading {
            self.headings.get_or_insert((self.current.segments.len(), top));
        } else {
            self.headings = None;
        }
        self.used = top + height;
        self.current.segments.push(segment);
    }

    fn new_page(&mut self) {
        if !self.current.segments.is_empty() {
            self.pages.push(std::mem::take(&mut self.current));
        }
        self.used = 0.0;
        self.headings = None;
    }
}

impl FolioReader {
    pub(super) fn compute_page_ranges(
        &self,
        blocks: &[Block],
        language: Option<&str>,
        mut image_size: impl FnMut(&str) -> Option<Size>,
    ) -> Vec<Page> {
        let width = self.column_width();
        let height = self.page_area_height();
        let settings = &self.library.settings;
        let dictionary = settings.hyphenate.then(|| hyphenate::dictionary(language.unwrap_or("en"))).flatten();
        let mut breaker = PageBreaker { height, ..PageBreaker::default() };

        for (index, block) in blocks.iter().enumerate() {
            if let Block::Text(text) = block {
                let layout = StyledText::new(text, settings, width);
                let gap = if layout.indent_first { 0.0 } else { BLOCK_GAP };
                let heading = matches!(text.kind, TextKind::Heading(_));
                let line_height = layout.line_height();
                let mut start = 0;
                loop {
                    let fit = |room| layout.fit(start, room, dictionary.as_deref());
                    let enough = |fragment: &Fragment| {
                        // Keep a title whole if possible, and start a split
                        // paragraph with two lines. Continuations start on empty pages.
                        fragment.end == text.text.len() || match text.kind {
                            TextKind::Heading(_) => false,
                            TextKind::Body => fragment.height > line_height,
                            TextKind::Preformatted => true,
                        }
                    };
                    let empty = breaker.current.segments.is_empty();
                    let fragment = match fit(breaker.room(gap)) {
                        Some(fragment) if empty || enough(&fragment) => fragment,
                        // Preserve the text in the scrollable if even one line does not fit.
                        None if empty => layout.scrollable(start, dictionary.as_deref()),
                        fallback => {
                            // Prefer two opening lines. If only one fits with the
                            // headings, move them only when they'd otherwise get none.
                            let together = breaker.room_after_moving_headings(gap).and_then(fit)
                                .filter(|fragment| enough(fragment) || (!heading && fallback.is_none()));
                            if let Some(fragment) = together {
                                breaker.move_headings();
                                fragment
                            } else if let Some(fragment) = fallback.filter(|_| {
                                breaker.headings.is_some() && text.kind == TextKind::Body
                            }) {
                                // A short page may only fit one line with its title.
                                fragment
                            } else {
                                breaker.new_page();
                                continue;
                            }
                        }
                    };
                    let end = fragment.end;
                    let complete = end == text.text.len();
                    let range = (start != 0 || !complete).then_some(start..end);
                    breaker.push(PageSegment {
                        block: index, gap_before: gap, range, hyphens: fragment.hyphens, illustration: None,
                    }, fragment.height, heading && complete);
                    if complete { break; }
                    breaker.new_page();
                    start = end;
                }
            } else {
                let (fixed, illustration) = match block {
                    Block::Image(_) if !settings.images => continue,
                    Block::Image(image) => {
                        let bounds = image_size(&image.path).map(|size| reader_art::fit(size, width, height));
                        (bounds.map_or(reader_art::ALT_HEIGHT, |size| size.height), bounds)
                    }
                    Block::Rule => (1.0, None),
                    Block::Text(_) => unreachable!(),
                };
                if !breaker.current.segments.is_empty() && fixed > breaker.room(BLOCK_GAP) {
                    if breaker.room_after_moving_headings(BLOCK_GAP).is_some_and(|room| fixed <= room) {
                        breaker.move_headings();
                    } else {
                        breaker.new_page();
                    }
                }
                breaker.push(PageSegment {
                    block: index, gap_before: BLOCK_GAP, illustration, ..PageSegment::default()
                }, fixed, false);
            }
        }

        breaker.new_page();
        if breaker.pages.is_empty() { breaker.pages.push(Page::default()); }
        breaker.pages
    }

    pub(super) fn chapter_layout(&self, book: &Book, cache: &LayoutCache, spine: usize)
        -> anyhow::Result<Arc<ChapterLayout>>
    {
        let key = self.page_layout_key();
        let mut entries = cache.chapters.borrow_mut();
        let hit = entries.iter().position(|slot| slot.as_ref().is_some_and(|layout| layout.spine == spine));
        let slot = hit.unwrap_or(entries.len() - 1);
        let layout = if let Some(layout) = hit.and_then(|i| entries[i].as_ref()).filter(|layout| layout.key == key) {
            Arc::clone(layout)
        } else {
            let document = match hit.and_then(|i| entries[i].as_ref()) {
                Some(layout) if layout.key.book_styles == key.book_styles => Arc::clone(&layout.document),
                _ => Arc::new(book.chapter(spine, key.book_styles)?),
            };
            let pages = self.compute_page_ranges(&document.blocks, book.language.as_deref(), |path| {
                cache.illustrations.size(book, path)
            });
            Arc::new(ChapterLayout { spine, key, document, pages })
        };
        entries[..=slot].rotate_right(1);
        entries[0] = Some(Arc::clone(&layout));
        Ok(layout)
    }

    fn adjacent_leaf(&self, book: &Book, cache: &LayoutCache, leaf: &PageLeaf, forward: bool)
        -> anyhow::Result<Option<PageLeaf>>
    {
        let index = if forward {
            (leaf.index + 1 < leaf.layout.pages.len()).then_some(leaf.index + 1)
        } else {
            leaf.index.checked_sub(1)
        };
        if let Some(index) = index {
            return Ok(Some(PageLeaf { index, layout: Arc::clone(&leaf.layout) }));
        }
        let spine = if forward {
            (leaf.spine() + 1 < book.spine.len()).then_some(leaf.spine() + 1)
        } else {
            leaf.spine().checked_sub(1)
        };
        let Some(spine) = spine else { return Ok(None) };
        let layout = self.chapter_layout(book, cache, spine)?;
        let index = if forward { 0 } else { layout.pages.len() - 1 };
        Ok(Some(PageLeaf { index, layout }))
    }

    pub(super) fn spread_from(&self, book: &Book, cache: &LayoutCache, first: PageLeaf) -> Spread {
        let second = if self.page_step() == 2 {
            match self.adjacent_leaf(book, cache, &first, true) {
                Ok(leaf) => leaf,
                Err(error) => {
                    // Keep a readable leaf open. Next will surface this error
                    // if the reader tries to enter the broken chapter.
                    log::warn!("cannot show facing page: {error}");
                    None
                }
            }
        } else {
            None
        };
        Spread { first, second }
    }

    pub(super) fn plan_turn(&self, forward: bool) -> anyhow::Result<Option<Spread>> {
        let Some(open) = &self.open else { return Ok(None) };
        let book = &open.book;
        let cache = &open.layouts;
        let spread = &open.spread;
        if forward {
            let last = spread.second.as_ref().unwrap_or(&spread.first);
            return Ok(self.adjacent_leaf(book, cache, last, true)?
                .map(|first| self.spread_from(book, cache, first)));
        }
        let Some(previous) = self.adjacent_leaf(book, cache, &spread.first, false)? else { return Ok(None) };
        if self.page_step() == 2
            && let Some(first) = self.adjacent_leaf(book, cache, &previous, false)?
        {
            Ok(Some(Spread { first, second: Some(previous) }))
        } else {
            // A jump can start a spread on the second page of a book. Going
            // back shows just the first page instead of repeating the second.
            Ok(Some(Spread { first: previous, second: None }))
        }
    }

    pub(super) fn place_locator(&mut self, anchor: Locator) -> bool {
        let Some(open) = &self.open else { return false };
        let layout = match self.chapter_layout(&open.book, &open.layouts, anchor.spine) {
            Ok(layout) => layout,
            Err(error) => {
                self.status = format!("cannot read chapter: {error}");
                return false;
            }
        };
        let spread = self.spread_from(&open.book, &open.layouts, layout.leaf_at(anchor.position));
        self.open.as_mut().expect("book is open").spread = spread;
        true
    }
}
