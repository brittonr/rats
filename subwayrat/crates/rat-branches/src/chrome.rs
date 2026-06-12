//! Shared rat-chrome helpers for branch overlays.

use rat_chrome::{OverlayAnchor, OverlayModel, OverlaySize, OverlayStyle};
use ratatui::style::{Color, Modifier, Style};

pub const POPUP_MARGIN: u16 = 4;

pub fn centered_overlay_model(width: u16, height: u16, title: impl Into<String>) -> OverlayModel {
    OverlayModel::default()
        .with_anchor(OverlayAnchor::Center)
        .with_width(OverlaySize::Fixed(width))
        .with_height(OverlaySize::Fixed(height))
        .with_clear(true)
        .with_title(title)
}

pub fn overlay_style(border: Color, title: Color) -> OverlayStyle {
    OverlayStyle::default()
        .with_border(Style::default().fg(border))
        .with_title(Style::default().fg(title).add_modifier(Modifier::BOLD))
        .with_fill(Style::default())
}

pub fn clamped_axis(available: u16, preferred: u16) -> u16 {
    preferred.min(available.saturating_sub(POPUP_MARGIN))
}

pub fn percent_axis(available: u16, percent: u16, minimum: u16) -> u16 {
    let scaled =
        ((u32::from(available) * u32::from(percent)) / u32::from(PERCENT_DENOMINATOR)) as u16;
    scaled
        .max(minimum)
        .min(available.saturating_sub(POPUP_MARGIN))
}

const PERCENT_DENOMINATOR: u16 = 100;
