//! Knuth-Liang hyphenation dictionaries, chosen from a book's `dc:language`.
//!
//! Folio compiles in only the pattern sets it may distribute in a closed app.
//! The `hyphenation` crate's `embed_all` feature also embeds GPL, LGPL and
//! unlicensed patterns (`cs`, `hy`, `id`, `lv`, `mk`, `ro`, `sk`, `sr-cyrl`),
//! so the dictionaries are vendored instead: `assets/hyphenation/` holds the
//! crate's `*.standard.bincode` files for every other language, copied
//! unchanged, with each pattern file's licence in `assets/hyphenation/NOTICE.txt`
//! (see the sibling `epub-gpui` `scripts/vendor-hyphenation.py`).

use std::collections::{HashMap, VecDeque};
use std::sync::{Arc, LazyLock, RwLock};

use hyphenation::{Hyphenator, Language, Load as _, Standard};
use iced::advanced::graphics::text::paragraph::Paragraph;
use iced::advanced::text::{Paragraph as _, Span, Text};

macro_rules! bundled {
    ($($code:literal),* $(,)?) => {
        &[$((
            $code,
            include_bytes!(concat!(
                "../assets/hyphenation/",
                $code,
                ".standard.bincode"
            ))
            .as_slice(),
        )),*]
    };
}

/// Language code and serialized [`Standard`] dictionary of every vetted language.
static BUNDLED: &[(&str, &[u8])] = bundled![
    "af", "as", "be", "bg", "bn", "ca", "cop", "cu", "cy", "da", "de-1901", "de-1996", "de-ch-1901",
    "el-monoton", "el-polyton", "en-gb", "en-us", "eo", "es", "et", "eu", "fi", "fi-x-school", "fr",
    "fur", "ga", "gl", "grc", "gu", "hi", "hr", "hsb", "hu", "ia", "is", "it", "ka", "kmr", "kn",
    "la", "la-x-classic", "la-x-liturgic", "lt", "ml", "mn-cyrl", "mr", "mul-ethi", "nb", "nl",
    "nn", "oc", "or", "pa", "pi", "pl", "pms", "pt", "rm", "ru", "sa", "sh-cyrl", "sh-latn", "sl",
    "sq", "sv", "ta", "te", "th", "tk", "tr", "uk", "zh-latn-pinyin",
];

#[derive(Default)]
struct CacheInner {
    entries: HashMap<Language, Arc<Standard>>,
    order: VecDeque<Language>,
}

/// Bounded, read-optimized cache of deserialized Knuth-Liang dictionaries.
///
/// Concurrent page layouts take only a shared read lock on cache hits; misses
/// deserialize outside any lock and double-check under the write lock before
/// inserting (evicting the oldest language if the capacity bound is reached).
pub(crate) struct HyphenationCache {
    max_entries: usize,
    inner: RwLock<CacheInner>,
}

impl HyphenationCache {
    /// Creates a cache bounded to `max_entries` resident dictionaries.
    #[must_use]
    pub(crate) fn with_capacity(max_entries: usize) -> Self {
        Self {
            max_entries: max_entries.max(1),
            inner: RwLock::new(CacheInner::default()),
        }
    }

    /// Returns the shared dictionary for a BCP 47 tag, loading and caching it on miss.
    pub(crate) fn get(&self, tag: &str) -> Option<Arc<Standard>> {
        let language = language(tag)?;
        {
            let guard = self.inner.read().unwrap_or_else(|poisoned| poisoned.into_inner());
            if let Some(dictionary) = guard.entries.get(&language) {
                return Some(dictionary.clone());
            }
        }
        let Some(&(_, mut bytes)) = BUNDLED.iter().find(|(code, _)| *code == language.code()) else {
            log::info!("no bundled hyphenation patterns for {language}");
            return None;
        };
        let loaded = match Standard::from_reader(language, &mut bytes) {
            Ok(dictionary) => Arc::new(dictionary),
            Err(error) => {
                log::warn!("unreadable hyphenation patterns for {language}: {error}");
                return None;
            }
        };
        let mut guard = self.inner.write().unwrap_or_else(|poisoned| poisoned.into_inner());
        if let Some(existing) = guard.entries.get(&language) {
            return Some(existing.clone());
        }
        while guard.entries.len() >= self.max_entries {
            if let Some(evicted) = guard.order.pop_front() {
                guard.entries.remove(&evicted);
            } else {
                break;
            }
        }
        guard.entries.insert(language, loaded.clone());
        guard.order.push_back(language);
        Some(loaded)
    }

    #[cfg(test)]
    fn len(&self) -> usize {
        self.inner
            .read()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .entries
            .len()
    }
}

static CACHE: LazyLock<HyphenationCache> =
    LazyLock::new(|| HyphenationCache::with_capacity(BUNDLED.len()));

/// The dictionary for a BCP 47 tag, deserialized once per process.
///
/// Returns `None` for a language whose patterns are not bundled; callers should
/// then leave the text unhyphenated rather than substitute another language's
/// patterns. Shared through [`Arc`], so per-page lookups neither deserialize
/// again nor leak a dictionary.
pub(super) fn dictionary(tag: &str) -> Option<Arc<Standard>> {
    CACHE.get(tag)
}

/// Maps a book's language tag onto the pattern sets the crate names.
///
/// `dc:language` is free-form: tags differ in case and separator, and often
/// carry a region or script the patterns do not distinguish.
fn language(tag: &str) -> Option<Language> {
    let tag = tag.trim().to_ascii_lowercase().replace('_', "-");
    if let Some(language) = Language::try_from_code(&tag) {
        return Some(language);
    }
    let primary = tag.split('-').next()?;
    let code = match primary {
        "en" if tag == "en" || tag.starts_with("en-us") => "en-us",
        "en" => "en-gb",
        "de" => "de-1996",
        "el" => "el-monoton",
        "mn" => "mn-cyrl",
        "sr" => "sr-cyrl",
        "nb" | "no" => "nb",
        other => other,
    };
    Language::try_from_code(code)
}

/// Probe dictionary breaks with an invisible separator, then keep hyphens only
/// where the final styled text breaks immediately after the visible dash.
/// Iced paints U+00AD even when it doesn't wrap there. Neither spelling nor
/// sentence offsets should depend on the width of a page.
pub(super) fn line_hyphens<Link>(
    dictionary: &Standard,
    source: &str,
    spans: &[Span<'_, Link>],
    spec: Text<()>,
) -> Vec<usize> {
    const OPPORTUNITY: &str = "\u{200b}";
    let mut possible = Vec::new();
    // Paragraph indent and list markers are prepended to the first source span.
    let displayed: usize = spans.iter().map(|span| span.text.len()).sum();
    let Some(mut base) = displayed.checked_sub(source.len()) else {
        return possible;
    };
    for chunk in source.split_inclusive(|c: char| !c.is_alphabetic()) {
        let word = chunk.trim_end_matches(|c: char| !c.is_alphabetic());
        if word.len() > 4 {
            possible.extend(dictionary.hyphenate(word).breaks.into_iter().map(|byte| base + byte));
        }
        base += chunk.len();
    }
    if possible.is_empty() {
        return possible;
    }

    let opportunities = wrapped_starts(spans, &possible, OPPORTUNITY, spec);
    let mut chosen: Vec<_> = possible.into_iter().enumerate()
        .filter_map(|(i, offset)| {
            let right = offset + (i + 1) * OPPORTUNITY.len();
            opportunities.binary_search(&right).is_ok().then_some(offset)
        })
        .collect();
    // A dash can change the fit. Remove breaks which don't survive shaping the
    // actual output, and check the remaining placements together once more.
    for _ in 0..2 {
        if chosen.is_empty() {
            return chosen;
        }
        let wrapped = wrapped_starts(spans, &chosen, "-", spec);
        let count = chosen.len();
        let mut i = 0;
        chosen.retain(|offset| {
            i += 1;
            wrapped.binary_search(&(offset + i)).is_ok()
        });
        if chosen.len() == count {
            return chosen;
        }
    }
    Vec::new()
}

fn wrapped_starts<Link>(
    spans: &[Span<'_, Link>],
    offsets: &[usize],
    mark: &str,
    spec: Text<()>,
) -> Vec<usize> {
    let mut probe: Vec<Span<'_>> = spans.iter().map(|span| {
        let mut probe = Span::new(span.text.as_ref());
        probe.font = span.font;
        probe.size = span.size;
        probe.line_height = span.line_height;
        probe
    }).collect();
    insert_marks(&mut probe, offsets, mark);
    let paragraph = Paragraph::with_spans(spec.with_content(probe.as_slice()));
    let mut source = probe.iter().flat_map(|span| span.text.chars());
    let mut base = 0;
    let mut wrapped = Vec::new();
    for line in &paragraph.buffer().lines {
        if !line.text().chars().all(|c| source.next() == Some(c)) {
            // If the renderer transforms logical lines, offsets aren't comparable.
            return Vec::new();
        }
        if let Some(layout) = line.layout_opt() {
            for pair in layout.windows(2) {
                if let Some(right) = pair[1].glyphs.iter().map(|glyph| glyph.start).min()
                    && pair[0].glyphs.iter().any(|glyph| glyph.start + mark.len() < right)
                    && line.text()[..right].ends_with(mark)
                {
                    wrapped.push(base + right);
                }
            }
        }
        base += line.text().len() + source.next().map_or(0, char::len_utf8);
    }
    wrapped.sort_unstable();
    wrapped
}

/// Offsets are into the concatenated spans, independent of highlighting.
/// Insert at the left span's end when a mark lands on a style/hit boundary.
pub(super) fn insert_marks<Link>(spans: &mut [Span<'_, Link>], mut offsets: &[usize], mark: &str) {
    let mut base = 0;
    for span in spans {
        if offsets.is_empty() {
            break;
        }
        let end = base + span.text.len();
        let count = offsets.partition_point(|&offset| offset <= end);
        if count != 0 {
            let mut decorated = String::with_capacity(span.text.len() + count * mark.len());
            let mut left = 0;
            for &offset in &offsets[..count] {
                let right = offset - base;
                decorated.push_str(&span.text[left..right]);
                decorated.push_str(mark);
                left = right;
            }
            decorated.push_str(&span.text[left..]);
            span.text = decorated.into();
            offsets = &offsets[count..];
        }
        base = end;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn discretionary_hyphens_only_appear_at_line_wraps() {
        use iced::advanced::text::{Alignment, LineHeight, Shaping, Wrapping};
        use iced::{Font, Pixels, Size, alignment};

        iced::advanced::graphics::text::font_system().write().unwrap()
            .load_font(include_bytes!("../assets/fonts/Literata-Regular.ttf").as_slice().into());
        let font = Font::with_name("Literata");
        let dictionary = dictionary("en-US").unwrap();
        let source = "Café lanterns cast extraordinary reflections.";
        let boundary = source.find("ordinary").unwrap();
        let spans = [Span::<()>::new(&source[..boundary]), Span::new(&source[boundary..])];
        let wide = Text {
            content: (),
            bounds: Size::new(600.0, f32::INFINITY),
            size: Pixels(22.0),
            line_height: LineHeight::Relative(1.3),
            font,
            align_x: Alignment::Justified,
            align_y: alignment::Vertical::Top,
            shaping: Shaping::Advanced,
            wrapping: Wrapping::Word,
        };
        assert!(line_hyphens(&dictionary, source, &spans, wide).is_empty());

        let mut found_break = false;
        for width in (110..260).step_by(5) {
            let spec = Text { bounds: Size::new(width as f32, f32::INFINITY), ..wide };
            let offsets = line_hyphens(&dictionary, source, &spans, spec);
            if offsets.is_empty() { continue; }
            found_break = true;
            let mut displayed = spans.clone();
            insert_marks(&mut displayed, &offsets, "-");
            let paragraph = Paragraph::with_spans(spec.with_content(displayed.as_slice()));
            let mut line_ends = paragraph.buffer().layout_runs().filter_map(|run| {
                run.glyphs.iter().map(|glyph| glyph.end).max()
            });
            for (index, offset) in offsets.iter().enumerate() {
                let end = offset + index + 1;
                assert!(line_ends.any(|line_end| line_end == end), "hyphen inside a line at {width}px");
            }
            let painted: String = displayed.iter().map(|span| span.text.as_ref()).collect();
            assert_eq!(painted.replace('-', ""), source);
        }
        assert!(found_break, "the same words do hyphenate when wrapped");
    }

    #[test]
    fn english_tags_select_their_own_pattern_sets() {
        let us = dictionary("en-US").expect("vendored en-us patterns");
        let gb = dictionary("en-GB").expect("vendored en-gb patterns");
        assert_eq!(us.language(), Language::EnglishUS);
        assert_eq!(gb.language(), Language::EnglishGB);
        assert!(!us.hyphenate("extraordinary").breaks.is_empty());
        let default = dictionary("en").expect("en falls back to en-us");
        assert!(!default.hyphenate("extraordinary").breaks.is_empty());
        assert_eq!(dictionary("en_AU").map(|d| d.language()), Some(Language::EnglishGB));
    }

    #[test]
    fn dictionaries_are_shared_not_leaked_per_page() {
        let first = dictionary("en-US").expect("vendored en-us patterns");
        let second = dictionary("en-us").expect("case-insensitive lookup");
        assert!(Arc::ptr_eq(&first, &second));
    }

    #[test]
    fn copyleft_pattern_sets_are_not_hyphenated() {
        // Czech and Serbian books still open; they are simply not hyphenated,
        // because their only pattern sets are GPL-licensed and not vendored.
        assert!(dictionary("cs").is_none());
        assert!(dictionary("sr").is_none());
        assert!(dictionary("sr-Cyrl").is_none());
        assert!(dictionary("hy").is_none());
    }

    #[test]
    fn unknown_tags_fall_back_to_no_patterns() {
        assert!(dictionary("x-klingon").is_none());
        assert!(dictionary("").is_none());
    }

    #[test]
    fn hyphenation_cache_enforces_capacity_and_shares_resident_dictionaries() {
        let cache = HyphenationCache::with_capacity(2);
        let en = cache.get("en-US").expect("en-us");
        let en_again = cache.get("en-us").expect("en-us cached");
        assert!(Arc::ptr_eq(&en, &en_again));
        assert_eq!(cache.len(), 1);

        // Unbundled languages never consume cache capacity.
        assert!(cache.get("cs").is_none());
        assert_eq!(cache.len(), 1);

        let fr = cache.get("fr").expect("fr");
        assert_eq!(cache.len(), 2);

        // Loading a third language evicts the oldest entry (en-US), keeping len == 2.
        let _de = cache.get("de").expect("de");
        assert_eq!(cache.len(), 2);
        // `fr` is still resident and shared.
        assert!(Arc::ptr_eq(&fr, &cache.get("fr").expect("fr cached")));
    }

    #[test]
    fn every_bundled_dictionary_matches_its_header() {
        let directory = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/hyphenation");
        let mut on_disk: Vec<String> = std::fs::read_dir(&directory)
            .expect("vendored dictionaries")
            .filter_map(|entry| {
                entry
                    .ok()?
                    .file_name()
                    .to_str()?
                    .strip_suffix(".standard.bincode")
                    .map(String::from)
            })
            .collect();
        on_disk.sort();
        let mut listed: Vec<String> = BUNDLED.iter().map(|(code, _)| code.to_string()).collect();
        listed.sort();
        assert_eq!(listed, on_disk, "BUNDLED must list exactly the vendored files");
        for &(code, mut bytes) in BUNDLED {
            let language = Language::try_from_code(code)
                .unwrap_or_else(|| panic!("{code} is not a hyphenation language"));
            let dictionary = Standard::from_reader(language, &mut bytes)
                .unwrap_or_else(|error| panic!("{code}: {error}"));
            assert_eq!(dictionary.language(), language, "{code}");
        }
    }
}
