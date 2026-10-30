//! Shared Iced style resolution for adapter controls.
//!
//! Every adapter draws its interactive cells through one [`ControlLook`], so
//! the visual meaning of selected, focused, disabled, emphasized, and invalid
//! is decided once from the checked theme projection. A look is resolved from
//! flags that the shared Ratcore projection already computed; it never
//! invents a state of its own.

use iced::widget::button;
use iced::{Background, Border, Color, Shadow};

use crate::theme::IcedThemeProjection;

/// Shared projection flags that select a control's look.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct ControlState {
    /// The caller-controlled selected identity.
    pub(crate) selected: bool,
    /// The roving focus or active identity.
    pub(crate) focused: bool,
    /// Activation and pointer state are unavailable.
    pub(crate) disabled: bool,
    /// A secondary marker such as today's date, drawn as an outline.
    pub(crate) emphasized: bool,
    /// The shared projection reported an invalid draft.
    pub(crate) invalid: bool,
}

/// Iced style values for one control, resolved once from the theme and its state.
#[derive(Debug, Clone, Copy)]
pub(crate) struct ControlLook {
    surface: Color,
    background: Color,
    base: Color,
    hovered: Color,
    pressed: Color,
    selected: Color,
    focus: Color,
    disabled: Color,
    invalid: Color,
    focus_width: f32,
    state: ControlState,
}

impl ControlLook {
    /// Resolves a look from the checked theme projection and shared state flags.
    pub(crate) fn new(theme: &IcedThemeProjection, state: ControlState) -> Self {
        Self {
            surface: theme.color("surface").unwrap_or_default(),
            background: theme.color("background").unwrap_or_default(),
            base: theme.interactions.base,
            hovered: theme.interactions.hovered,
            pressed: theme.interactions.pressed,
            selected: theme.interactions.selected,
            focus: theme.interactions.focused,
            disabled: theme.interactions.disabled,
            invalid: theme.interactions.invalid,
            focus_width: theme.focus_width,
            state,
        }
    }

    /// Selected controls fill with the selected accent. Focus draws a ring that
    /// always reserves its width so focus never shifts layout, and an
    /// emphasized control draws the same outline in the base accent. Disabled
    /// controls ignore pointer state, and an invalid draft recolors its text.
    pub(crate) fn style(self, status: button::Status) -> button::Style {
        let state = self.state;
        let (background, mut text_color) = if state.selected {
            (self.selected, self.background)
        } else if state.disabled {
            (self.surface, self.disabled)
        } else {
            let accent = match status {
                button::Status::Hovered => self.hovered,
                button::Status::Pressed => self.pressed,
                button::Status::Active | button::Status::Disabled => self.base,
            };
            (self.surface, accent)
        };
        if state.invalid && !state.selected && !state.disabled {
            text_color = self.invalid;
        }
        let border_color = if state.focused {
            self.focus
        } else if state.emphasized {
            self.base
        } else {
            Color::TRANSPARENT
        };
        button::Style {
            background: Some(Background::Color(background)),
            text_color,
            border: Border {
                color: border_color,
                width: self.focus_width,
                radius: 0.0.into(),
            },
            shadow: Shadow::default(),
            snap: false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::built_in_iced_themes;

    fn theme() -> IcedThemeProjection {
        built_in_iced_themes().expect("built-in themes")[0].clone()
    }

    fn style(state: ControlState, status: button::Status) -> button::Style {
        ControlLook::new(&theme(), state).style(status)
    }

    fn fill(style: &button::Style) -> Color {
        match style.background {
            Some(Background::Color(color)) => color,
            ref other => panic!("controls fill with a plain color, found {other:?}"),
        }
    }

    fn assert_distinct(group: &str, colors: &[Color]) {
        for (left, first) in colors.iter().enumerate() {
            for (right, second) in colors.iter().enumerate().skip(left + 1) {
                assert_ne!(
                    first, second,
                    "{group}: colors {left} and {right} must differ"
                );
            }
        }
    }

    /// Each assertion below tells two colors apart, so those colors must differ in the
    /// theme or the assertion would pass vacuously. Only the groups a rule actually
    /// distinguishes are checked: `hovered` and `selected` may legitimately be equal.
    #[test]
    fn the_colors_each_rule_distinguishes_are_distinct_in_the_theme() {
        let theme = theme();
        let i = theme.interactions;
        let surface = theme.color("surface").unwrap_or_default();
        let background = theme.color("background").unwrap_or_default();
        assert_distinct("pointer accents", &[i.base, i.hovered, i.pressed]);
        assert_distinct("border colors", &[Color::TRANSPARENT, i.focused, i.base]);
        assert_distinct(
            "text colors",
            &[
                i.invalid, i.base, i.hovered, i.pressed, i.disabled, background,
            ],
        );
        assert_distinct("fills", &[i.selected, surface]);
    }

    #[test]
    fn a_plain_control_takes_its_accent_from_the_pointer_status() {
        let theme = theme();
        let plain = ControlState::default();
        for (status, accent) in [
            (button::Status::Active, theme.interactions.base),
            (button::Status::Hovered, theme.interactions.hovered),
            (button::Status::Pressed, theme.interactions.pressed),
        ] {
            let drawn = style(plain, status);
            assert_eq!(drawn.text_color, accent, "{status:?}");
            assert_eq!(fill(&drawn), theme.color("surface").unwrap_or_default());
        }
    }

    #[test]
    fn a_selected_control_fills_with_the_selected_accent_and_ignores_the_pointer() {
        let theme = theme();
        let selected = ControlState {
            selected: true,
            ..ControlState::default()
        };
        for status in [
            button::Status::Active,
            button::Status::Hovered,
            button::Status::Pressed,
        ] {
            let drawn = style(selected, status);
            assert_eq!(fill(&drawn), theme.interactions.selected, "{status:?}");
            assert_eq!(
                drawn.text_color,
                theme.color("background").unwrap_or_default(),
                "{status:?}"
            );
        }
    }

    #[test]
    fn a_disabled_control_ignores_the_pointer() {
        let theme = theme();
        let disabled = ControlState {
            disabled: true,
            ..ControlState::default()
        };
        for status in [
            button::Status::Active,
            button::Status::Hovered,
            button::Status::Pressed,
            button::Status::Disabled,
        ] {
            assert_eq!(
                style(disabled, status).text_color,
                theme.interactions.disabled,
                "{status:?}"
            );
        }
    }

    #[test]
    fn an_invalid_draft_recolors_its_text_unless_it_is_selected_or_disabled() {
        let theme = theme();
        let invalid = ControlState {
            invalid: true,
            ..ControlState::default()
        };
        for status in [
            button::Status::Active,
            button::Status::Hovered,
            button::Status::Pressed,
        ] {
            assert_eq!(
                style(invalid, status).text_color,
                theme.interactions.invalid,
                "{status:?}"
            );
        }
        let selected = ControlState {
            selected: true,
            ..invalid
        };
        assert_ne!(
            style(selected, button::Status::Active).text_color,
            theme.interactions.invalid,
            "selection keeps its inverted text"
        );
        let disabled = ControlState {
            disabled: true,
            ..invalid
        };
        assert_eq!(
            style(disabled, button::Status::Active).text_color,
            theme.interactions.disabled,
            "a disabled control stays muted"
        );
    }

    #[test]
    fn focus_draws_the_ring_emphasis_draws_the_base_outline_and_width_is_reserved() {
        let theme = theme();
        let cases = [
            (ControlState::default(), Color::TRANSPARENT),
            (
                ControlState {
                    focused: true,
                    ..ControlState::default()
                },
                theme.interactions.focused,
            ),
            (
                ControlState {
                    emphasized: true,
                    ..ControlState::default()
                },
                theme.interactions.base,
            ),
            (
                ControlState {
                    focused: true,
                    emphasized: true,
                    ..ControlState::default()
                },
                theme.interactions.focused,
            ),
        ];
        for (state, color) in cases {
            let drawn = style(state, button::Status::Active);
            assert_eq!(drawn.border.color, color, "{state:?}");
            assert_eq!(
                drawn.border.width, theme.focus_width,
                "focus never shifts layout: {state:?}"
            );
        }
    }
}
