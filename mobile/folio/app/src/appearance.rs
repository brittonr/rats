//! The paper, ink and chrome roles from GPUI Folio. They style the shelf and
//! panels as well as the page, independently of the body text contrast setting.

use std::borrow::Cow;

use folio_engine::library::Theme;
use iced::alignment::Vertical;
use iced::font::{Font, Weight};
use iced::widget::{button, container, progress_bar, row, rule, scrollable, space, text};
use iced::{Border, Color, Element, Length, Shadow, Vector};

use crate::Message;

pub(super) const SANS: Font = Font::with_name("Fira Sans");
pub(super) const SERIF: Font = Font { weight: Weight::Bold, ..Font::with_name("Literata") };
pub(super) const TOUCH: f32 = 48.0;

/// One authored reading-theme token. `hex` is the canonical
/// `ratcore::theme_tokens` form; `value` is the same color parsed once for
/// the palette constructor. A host test pins the two together.
#[derive(Clone, Copy)]
struct Token {
    role: &'static str,
    hex: &'static str,
    value: u32,
}

/// One reading theme's role set.
struct ReadingTheme {
    theme: Theme,
    name: &'static str,
    tokens: &'static [Token],
}

const PAPER_TOKENS: &[Token] = &[
    Token { role: "page", hex: "#fbfaf7", value: 0xfbfaf7 },
    Token { role: "ink", hex: "#1f1f1f", value: 0x1f1f1f },
    Token { role: "chrome", hex: "#ffffff", value: 0xffffff },
    Token { role: "text", hex: "#1f1f1f", value: 0x1f1f1f },
    Token { role: "muted", hex: "#656463", value: 0x656463 },
    Token { role: "accent", hex: "#2f5f9e", value: 0x2f5f9e },
    Token { role: "line", hex: "#e2e0da", value: 0xe2e0da },
    Token { role: "selected", hex: "#e3ebf6", value: 0xe3ebf6 },
];

const SEPIA_TOKENS: &[Token] = &[
    Token { role: "page", hex: "#f4ecd8", value: 0xf4ecd8 },
    Token { role: "ink", hex: "#3b2f24", value: 0x3b2f24 },
    Token { role: "chrome", hex: "#faf3e3", value: 0xfaf3e3 },
    Token { role: "text", hex: "#3b2f24", value: 0x3b2f24 },
    Token { role: "muted", hex: "#6c5a47", value: 0x6c5a47 },
    Token { role: "accent", hex: "#8a4b2a", value: 0x8a4b2a },
    Token { role: "line", hex: "#dccfb2", value: 0xdccfb2 },
    Token { role: "selected", hex: "#eadcbc", value: 0xeadcbc },
];

const NIGHT_TOKENS: &[Token] = &[
    Token { role: "page", hex: "#1c1d20", value: 0x1c1d20 },
    Token { role: "ink", hex: "#d4d4d0", value: 0xd4d4d0 },
    Token { role: "chrome", hex: "#26272b", value: 0x26272b },
    Token { role: "text", hex: "#e2e2de", value: 0xe2e2de },
    Token { role: "muted", hex: "#b3b3af", value: 0xb3b3af },
    Token { role: "accent", hex: "#8fb4e8", value: 0x8fb4e8 },
    Token { role: "line", hex: "#3a3b40", value: 0x3a3b40 },
    Token { role: "selected", hex: "#34445c", value: 0x34445c },
];

const BLACK_TOKENS: &[Token] = &[
    Token { role: "page", hex: "#000000", value: 0x000000 },
    Token { role: "ink", hex: "#bdbdbd", value: 0xbdbdbd },
    Token { role: "chrome", hex: "#121212", value: 0x121212 },
    Token { role: "text", hex: "#d0d0d0", value: 0xd0d0d0 },
    Token { role: "muted", hex: "#9d9d9d", value: 0x9d9d9d },
    Token { role: "accent", hex: "#8fb4e8", value: 0x8fb4e8 },
    Token { role: "line", hex: "#2a2a2a", value: 0x2a2a2a },
    Token { role: "selected", hex: "#1f2d40", value: 0x1f2d40 },
];

const READING_THEMES: &[ReadingTheme] = &[
    ReadingTheme { theme: Theme::Paper, name: "Paper", tokens: PAPER_TOKENS },
    ReadingTheme { theme: Theme::Sepia, name: "Sepia", tokens: SEPIA_TOKENS },
    ReadingTheme { theme: Theme::Night, name: "Night", tokens: NIGHT_TOKENS },
    ReadingTheme { theme: Theme::Black, name: "Black", tokens: BLACK_TOKENS },
];

#[derive(Clone, Copy)]
pub(super) struct Palette {
    pub page: Color,
    pub ink: Color,
    pub chrome: Color,
    pub text: Color,
    pub muted: Color,
    pub accent: Color,
    pub line: Color,
    pub selected: Color,
}

impl Palette {
    pub fn for_theme(theme: Theme) -> Self {
        let row = reading_theme(theme);
        debug_assert_eq!(row.name, theme.label());
        Self {
            page: token_color(row.tokens, "page"),
            ink: token_color(row.tokens, "ink"),
            chrome: token_color(row.tokens, "chrome"),
            text: token_color(row.tokens, "text"),
            muted: token_color(row.tokens, "muted"),
            accent: token_color(row.tokens, "accent"),
            line: token_color(row.tokens, "line"),
            selected: token_color(row.tokens, "selected"),
        }
    }

    pub fn background(self) -> container::Style {
        container::Style::default().background(self.page).color(self.text)
    }

    pub fn surface(self) -> container::Style {
        container::Style::default().background(self.chrome).color(self.text)
    }

    pub fn card(self, radius: f32) -> container::Style {
        self.surface().border(border(self.line, radius, 1.0))
    }

    pub fn sheet(self) -> container::Style {
        self.card(18.0).shadow(Shadow {
            color: Color::from_rgba(0.0, 0.0, 0.0, 0.16),
            offset: Vector::new(0.0, 4.0),
            blur_radius: 18.0,
        })
    }

    pub fn cover(self) -> container::Style {
        container::Style::default().background(self.selected).border(border(self.line, 6.0, 1.0))
    }

    pub fn button(self, kind: Control, status: button::Status) -> button::Style {
        use button::Status;
        let engaged = matches!(status, Status::Hovered | Status::Pressed);
        let (background, text_color, stroke) = match (kind, status) {
            (_, Status::Disabled) => (Some(self.page), self.muted, Color::TRANSPARENT),
            (Control::Primary, _) => {
                let fill = if engaged { mix(self.accent, self.text, 0.14) } else { self.accent };
                (Some(fill), self.page, Color::TRANSPARENT)
            }
            (Control::Selected, _) => (Some(self.selected), self.text, self.accent),
            (Control::Outline, _) => (Some(if engaged { self.selected } else { self.chrome }), self.text, self.line),
            (Control::Quiet, _) => (engaged.then_some(self.selected), self.text, Color::TRANSPARENT),
        };
        button::Style {
            background: background.map(Into::into),
            text_color,
            border: border(stroke, 10.0, f32::from(stroke != Color::TRANSPARENT)),
            ..button::Style::default()
        }
    }

    pub fn divider(self) -> rule::Style {
        rule::Style { color: self.line, radius: 0.0.into(), fill_mode: rule::FillMode::Full, snap: true }
    }
}

fn reading_theme(theme: Theme) -> &'static ReadingTheme {
    READING_THEMES
        .iter()
        .find(|row| row.theme == theme)
        .expect("every reading theme has an authored token row")
}

fn token_color(tokens: &[Token], role: &str) -> Color {
    let token = tokens
        .iter()
        .find(|token| token.role == role)
        .expect("every reading theme declares every palette role");
    debug_assert_eq!(
        ratcore::theme_tokens::contrast::parse_authored_hex(token.hex)
            .map(|rgb| (rgb.red, rgb.green, rgb.blue)),
        Some((
            (token.value >> 16) as u8,
            (token.value >> 8) as u8,
            token.value as u8
        )),
        "authored token hex must match its parsed palette value"
    );
    rgb(token.value)
}

fn rgb(value: u32) -> Color {
    Color::from_rgb8((value >> 16) as u8, (value >> 8) as u8, value as u8)
}

fn mix(from: Color, to: Color, amount: f32) -> Color {
    let lerp = |a, b| a + (b - a) * amount;
    Color::from_rgb(lerp(from.r, to.r), lerp(from.g, to.g), lerp(from.b, to.b))
}

fn border(color: Color, radius: f32, width: f32) -> Border {
    Border { color, radius: radius.into(), width }
}

#[derive(Clone, Copy)]
pub(super) enum Control {
    Quiet,
    Outline,
    Selected,
    Primary,
}

pub(super) fn control<'a>(colors: Palette, kind: Control, name: impl Into<Cow<'a, str>>) -> button::Button<'a, Message> {
    button(container(text(name.into()).font(SANS).size(14)).center_y(Length::Fill)
        .align_x(iced::alignment::Horizontal::Center))
        .height(TOUCH)
        .padding([0, 12])
        .style(move |_, state| colors.button(kind, state))
}

pub(super) fn chip<'a>(colors: Palette, name: impl Into<Cow<'a, str>>, selected: bool, message: Message)
    -> button::Button<'a, Message> {
    let kind = if selected { Control::Selected } else { Control::Outline };
    control(colors, kind, name).on_press(message)
}

pub(super) fn caption<'a>(value: impl Into<Cow<'a, str>>, colors: Palette) -> text::Text<'a> {
    text(value.into()).font(SANS).size(13).color(colors.muted)
}

pub(super) fn heading<'a>(value: impl Into<Cow<'a, str>>, size: f32, colors: Palette) -> text::Text<'a> {
    text(value.into()).font(SERIF).size(size).color(colors.text)
}

pub(super) fn panel_header<'a>(title: &'static str, close: &'static str, message: Message, colors: Palette)
    -> Element<'a, Message> {
    row![heading(title, 23.0, colors), space().width(Length::Fill),
        control(colors, Control::Quiet, close).on_press(message)]
        .align_y(Vertical::Center)
        .height(60)
        .padding([0, 16])
        .into()
}

pub(super) fn progress<'a>(fraction: f32, colors: Palette) -> Element<'a, Message> {
    progress_bar(0.0..=1.0, fraction.clamp(0.0, 1.0))
        .girth(4)
        .style(move |_| progress_bar::Style {
            background: colors.line.into(),
            bar: colors.accent.into(),
            border: border(Color::TRANSPARENT, 2.0, 0.0),
        })
        .into()
}

pub(super) fn scroll<'a>(content: impl Into<Element<'a, Message>>, colors: Palette) -> scrollable::Scrollable<'a, Message> {
    scrollable(content)
        .height(Length::Fill)
        .direction(scrollable::Direction::Vertical(scrollable::Scrollbar::new().width(4).scroller_width(4)))
        .style(move |theme, state| {
            let mut style = scrollable::default(theme, state);
            style.vertical_rail.background = None;
            let amount = match state {
                scrollable::Status::Dragged { .. } => 0.72,
                scrollable::Status::Hovered { is_vertical_scrollbar_hovered: true, .. } => 0.50,
                _ => 0.12,
            };
            style.vertical_rail.scroller.background = mix(colors.line, colors.muted, amount).into();
            style.vertical_rail.scroller.border = border(Color::TRANSPARENT, 2.0, 0.0);
            style
        })
}

#[cfg(not(target_os = "android"))]
pub(super) fn input_style(colors: Palette, status: iced::widget::text_input::Status) -> iced::widget::text_input::Style {
    use iced::widget::text_input::{Status, Style};
    let stroke = match status { Status::Focused { .. } => colors.accent, _ => colors.line };
    Style {
        background: colors.chrome.into(),
        border: border(stroke, 10.0, 1.0),
        icon: colors.muted,
        placeholder: colors.muted,
        value: colors.text,
        selection: colors.selected,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::contrast_color;
    use folio_engine::library::TextContrast;
    use ratcore::theme_tokens::ThemeIssue;
    use ratcore::theme_tokens::contrast::{
        AuthoredColorToken, ContrastPair, DeclaredContrastLevel, parse_authored_hex,
        validate_authored_contrast,
    };

    /// Declared floor for each Folio text-contrast level. `Low` is the
    /// deliberate subdued-body level at the non-text minimum; `Normal` keeps
    /// body text at the WCAG AA normal-text floor; `High` and `Highest` meet
    /// AAA.
    const LEVELS: [(TextContrast, &str, f64); 4] = [
        (TextContrast::Low, "low", 3.0),
        (TextContrast::Normal, "normal", 4.5),
        (TextContrast::High, "high", 7.0),
        (TextContrast::Highest, "highest", 7.0),
    ];

    /// Shelf, chrome, and control pairs checked once at the normal level.
    const UI_PAIRS: &[(&str, &str)] = &[
        ("text", "page"),
        ("text", "chrome"),
        ("muted", "page"),
        ("muted", "chrome"),
        ("text", "selected"),
        ("muted", "selected"),
        ("page", "accent"),
    ];

    fn token_value(tokens: &[Token], role: &str) -> u32 {
        tokens
            .iter()
            .find(|token| token.role == role)
            .map(|token| token.value)
            .expect("the palette declares every role")
    }

    fn channel(value: f32) -> u8 {
        (value.clamp(0.0, 1.0) * 255.0).round() as u8
    }

    fn effective_ink(tokens: &[Token], contrast: TextContrast) -> String {
        let ink = rgb(token_value(tokens, "ink"));
        let page = rgb(token_value(tokens, "page"));
        let color = contrast_color(ink, page, contrast);
        format!("#{:02x}{:02x}{:02x}", channel(color.r), channel(color.g), channel(color.b))
    }

    /// Runs the shared validator for every Folio text-contrast level.
    fn validate(name: &str, tokens: &[Token]) -> Vec<ThemeIssue> {
        let mut issues = Vec::new();
        for (contrast, level, floor) in LEVELS {
            let resolved_ink = effective_ink(tokens, contrast);
            let resolved = tokens
                .iter()
                .map(|token| {
                    let hex = if token.role == "ink" { resolved_ink.as_str() } else { token.hex };
                    AuthoredColorToken::new(token.role, hex)
                })
                .collect::<Vec<_>>();
            let mut pairs = vec![ContrastPair::new("ink", "page")];
            if contrast == TextContrast::Normal {
                pairs.extend(UI_PAIRS.iter().map(|(foreground, background)| {
                    ContrastPair::new(foreground, background)
                }));
            }
            let report = validate_authored_contrast(
                name,
                DeclaredContrastLevel::new(level, floor),
                &resolved,
                &pairs,
            );
            issues.extend(report.issues);
        }
        issues
    }

    #[test]
    fn shipped_reading_themes_pass_ratcore_contrast_at_every_text_level() {
        for row in READING_THEMES {
            let issues = validate(row.name, row.tokens);
            assert!(
                issues.is_empty(),
                "{} must pass every declared level: {issues:?}",
                row.name
            );
        }
    }

    #[test]
    fn authored_tokens_match_the_palette_values() {
        for row in READING_THEMES {
            for token in row.tokens {
                let parsed = parse_authored_hex(token.hex).expect("authored token parses");
                let value = token.value;
                assert_eq!(
                    (parsed.red, parsed.green, parsed.blue),
                    ((value >> 16) as u8, (value >> 8) as u8, value as u8),
                    "{} `{}` hex {} diverged from value {value:#06x}",
                    row.name,
                    token.role,
                    token.hex
                );
            }
        }
    }

    #[test]
    fn a_lowered_sepia_ink_fails_naming_theme_level_pair_and_ratio() {
        let mut tokens = SEPIA_TOKENS.to_vec();
        let ink = tokens
            .iter_mut()
            .find(|token| token.role == "ink")
            .expect("Sepia declares ink");
        *ink = Token { role: "ink", hex: "#7a6a55", value: 0x7a6a55 };
        let issues = validate("Sepia", &tokens);
        let issue = issues
            .iter()
            .find(|issue| issue.subject == "Sepia/normal/ink-on-page")
            .expect("the lowered body ink must be reported by theme, level, and pair");
        assert_eq!(issue.code, ratcore::theme_tokens::ThemeIssueCode::InsufficientContrast);
        assert!(
            issue.message.contains("4.44") && issue.message.contains("4.50"),
            "the diagnostic must carry the measured and required ratios: {}",
            issue.message
        );
        assert!(
            issue.message.contains("normal"),
            "the diagnostic must name the level: {}",
            issue.message
        );
    }

    #[test]
    fn the_palette_constructor_reads_the_authored_rows() {
        for row in READING_THEMES {
            let colors = Palette::for_theme(row.theme);
            assert_eq!(colors.page, rgb(token_value(row.tokens, "page")));
            assert_eq!(colors.ink, rgb(token_value(row.tokens, "ink")));
            assert_eq!(colors.selected, rgb(token_value(row.tokens, "selected")));
        }
    }
}
