//! Theme tokens injected into Typst documents and fences.
//!
//! The generated prelude is applied *before* the caller's Typst source, so a
//! document or fence that sets `text.fill` or `page.fill` itself overrides the
//! injected values. The no-colour recipe is monochrome: black text on a white
//! page. It emits only achromatic `rgb(…)` values and never invents a
//! second colour path for markdown fences.

use std::fmt::Write as _;

/// An 8-bit sRGB colour supplied by a terminal theme.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rgb {
    /// Red channel.
    pub red: u8,
    /// Green channel.
    pub green: u8,
    /// Blue channel.
    pub blue: u8,
}

impl Rgb {
    /// Opaque black.
    pub const BLACK: Self = Self {
        red: 0,
        green: 0,
        blue: 0,
    };
    /// Opaque white.
    pub const WHITE: Self = Self {
        red: u8::MAX,
        green: u8::MAX,
        blue: u8::MAX,
    };

    /// Creates an sRGB colour.
    #[must_use]
    pub const fn new(red: u8, green: u8, blue: u8) -> Self {
        Self { red, green, blue }
    }

    /// Whether this colour has distinct channels.
    #[must_use]
    pub const fn is_chromatic(self) -> bool {
        self.red != self.green || self.green != self.blue
    }
}

/// Page and text colours for generated Typst previews.
///
/// `None` leaves the corresponding Typst default in place. The default theme
/// injects nothing at all.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Theme {
    /// Text fill injected via `#set text(fill: …)`.
    pub text: Option<Rgb>,
    /// Page fill injected via `#set page(fill: …)`.
    pub page: Option<Rgb>,
}

impl Theme {
    /// Black text on a white page, the documented monochrome recipe.
    #[must_use]
    pub const fn monochrome() -> Self {
        Self {
            text: Some(Rgb::BLACK),
            page: Some(Rgb::WHITE),
        }
    }

    /// Returns the effective theme for a colour policy.
    ///
    /// `NO_COLOR` (or an equivalent caller capability) must be resolved by the
    /// application shell and passed as `no_color`; this keeps ambient process
    /// environment reads out of the reusable renderer.
    #[must_use]
    pub const fn effective(self, no_color: bool) -> Self {
        if no_color { Self::monochrome() } else { self }
    }

    /// Whether either effective token is chromatic.
    #[must_use]
    pub fn is_chromatic(self, no_color: bool) -> bool {
        let effective = self.effective(no_color);
        effective.text.is_some_and(Rgb::is_chromatic)
            || effective.page.is_some_and(Rgb::is_chromatic)
    }

    /// Builds the Typst prelude, including the trailing newline for every
    /// emitted rule.
    ///
    /// When `auto_page` is set, the page is sized to its content with the
    /// shared markdown-fence margin.
    #[must_use]
    pub fn prelude(self, no_color: bool, auto_page: bool) -> String {
        let effective = self.effective(no_color);
        let mut prelude = String::new();
        if auto_page {
            prelude.push_str("#set page(width: auto, height: auto, margin: 4pt)\n");
        }
        if let Some(page) = effective.page {
            writeln!(
                prelude,
                "#set page(fill: rgb({}, {}, {}))",
                page.red, page.green, page.blue
            )
            .expect("writing to a String cannot fail");
        }
        if let Some(text) = effective.text {
            writeln!(
                prelude,
                "#set text(fill: rgb({}, {}, {}))",
                text.red, text.green, text.blue
            )
            .expect("writing to a String cannot fail");
        }
        prelude
    }
}

#[cfg(test)]
mod tests {
    use super::{Rgb, Theme};

    const RED: Rgb = Rgb::new(255, 0, 0);

    #[test]
    fn no_color_replaces_chromatic_tokens_with_monochrome() {
        let theme = Theme {
            text: Some(RED),
            page: Some(Rgb::new(0, 0, 255)),
        };

        assert!(theme.is_chromatic(false));
        assert!(!theme.is_chromatic(true));

        let prelude = theme.prelude(true, false);
        assert!(prelude.contains("#set text(fill: rgb(0, 0, 0))"));
        assert!(prelude.contains("#set page(fill: rgb(255, 255, 255))"));
        assert!(!prelude.contains("rgb(255, 0, 0)"));
        assert!(!prelude.contains("rgb(0, 0, 255)"));
    }

    #[test]
    fn auto_page_precedes_theme_fills() {
        let prelude = Theme::monochrome().prelude(false, true);
        let page = prelude
            .find("#set page(width: auto")
            .expect("auto page rule");
        let fill = prelude.find("#set page(fill:").expect("page fill rule");

        assert!(page < fill);
    }
}
