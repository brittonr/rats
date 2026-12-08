//! Offscreen mounted receipts for the Core 10 families on Iced's tiny-skia surface.
//!
//! Each scenario drives one production adapter through [`HeadlessSurface`],
//! which builds the real `UserInterface`, delivers native Iced events, draws the
//! panel with the software renderer, and reads the RGBA pixels back. The
//! receipts bind the mounted frame, the accepted frame, both frames around one
//! refused input, and the embedded font identity, so a receipt cannot pass
//! without a paint path, an accepted state change, and a refusal that preserved
//! the accepted state.
//!
//! Families without a production Iced mounted surface do not appear here. Their
//! `ratcore::headless_components` cells stay partial and name the missing
//! surface.

use iced::{Color, Element, Event, Point, Theme, mouse};
use ratcore::headless_components::{
    CoreTenFamily, MountedFamilyIcedFrames, MountedFamilyIcedReceipt, mounted_family_iced_scenario,
};

use crate::headless::{Capture, HeadlessSurface};
use crate::snapshot::embedded_font_identity;
use crate::theme::IcedThemeProjection;

/// Number of families with a mounted Iced offscreen receipt.
pub const ICED_MOUNTED_FAMILY_COUNT: usize = 6;

/// A mounted Iced scenario that did not produce a valid receipt.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MountedFamilyIcedFailure {
    /// Family whose scenario failed.
    pub family: CoreTenFamily,
    /// Bounded failure identity.
    pub code: &'static str,
}

/// One scenario result with a bounded failure code.
pub(crate) type MountedFamilyIcedResult = Result<MountedFamilyIcedReceipt, &'static str>;

/// Reusable offscreen surface for one mounted scenario.
pub(crate) struct MountedIcedRun {
    surface: HeadlessSurface,
    view_theme: IcedThemeProjection,
}

impl MountedIcedRun {
    /// Creates a checked surface and the first built-in theme projection.
    pub(crate) fn new(width: u32, height: u32) -> Result<Self, &'static str> {
        let view_theme = crate::theme::built_in_iced_themes()
            .map_err(|_| "theme-unavailable")?
            .into_iter()
            .next()
            .ok_or("theme-unavailable")?;
        let surface =
            HeadlessSurface::new(width, height, Color::WHITE).map_err(|_| "surface-unavailable")?;
        Ok(Self {
            surface,
            view_theme,
        })
    }

    /// Returns the checked theme projection the production views consume.
    pub(crate) fn theme(&self) -> &IcedThemeProjection {
        &self.view_theme
    }

    /// Lays out, draws, and reads back one view.
    pub(crate) fn render<'a, Message>(&mut self, view: impl Into<Element<'a, Message>>) -> Capture {
        self.surface.render(view, &Theme::Light)
    }

    /// Returns the BLAKE3 of the rendered RGBA frame.
    pub(crate) fn hash<'a, Message>(&mut self, view: impl Into<Element<'a, Message>>) -> String {
        self.render(view).blake3()
    }

    /// Delivers one primary press and release at `point` and returns published messages.
    pub(crate) fn press<'a, Message>(
        &mut self,
        view: impl Into<Element<'a, Message>>,
        point: Point,
    ) -> Vec<Message> {
        let press = [
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)),
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)),
        ];
        self.surface
            .dispatch(view, &press, mouse::Cursor::Available(point))
    }
}

/// Returns the closed fact list for a family with a checked Iced receipt.
pub(crate) fn closed_facts(family: CoreTenFamily) -> Result<&'static [&'static str], &'static str> {
    mounted_family_iced_scenario(family)
        .map(|scenario| scenario.facts)
        .ok_or("unknown-family")
}

/// Admits one scenario receipt with the embedded font identity.
pub(crate) fn finish_receipt(
    family: CoreTenFamily,
    facts: &[&str],
    paint_hash: &str,
    accepted_hash: &str,
    refusal_before_hash: &str,
    refusal_after_hash: &str,
) -> MountedFamilyIcedResult {
    let font = embedded_font_identity().ok_or("font-unavailable")?;
    MountedFamilyIcedReceipt::new(
        family,
        facts,
        MountedFamilyIcedFrames {
            paint_hash: paint_hash.to_string(),
            accepted_hash: accepted_hash.to_string(),
            refusal_before_hash: refusal_before_hash.to_string(),
            refusal_after_hash: refusal_after_hash.to_string(),
            font_hash: font.blake3,
        },
        &[],
        true,
    )
    .map_err(|_| "receipt-rejected")
}

/// Builds every checked mounted Iced offscreen receipt in family order.
///
/// # Errors
///
/// Returns the first family and bounded failure code when one scenario does not
/// paint, accept, refuse, or admit a receipt.
pub fn iced_mounted_family_receipts()
-> Result<Vec<MountedFamilyIcedReceipt>, MountedFamilyIcedFailure> {
    let builders: [(CoreTenFamily, MountedFamilyIcedResult); ICED_MOUNTED_FAMILY_COUNT] = [
        (
            CoreTenFamily::DialogSheet,
            crate::dialog::iced_mounted_dialog_receipt(),
        ),
        (
            CoreTenFamily::MenuContextMenuPopover,
            crate::menu::iced_mounted_menu_receipt(),
        ),
        (
            CoreTenFamily::ListboxSelectCombobox,
            crate::listbox::iced_mounted_listbox_receipt(),
        ),
        (
            CoreTenFamily::CommandPalette,
            crate::command_palette::iced_mounted_command_palette_receipt(),
        ),
        (
            CoreTenFamily::Tree,
            crate::tree::iced_mounted_tree_receipt(),
        ),
        (
            CoreTenFamily::DateTimeValidatedInputs,
            crate::date_picker::iced_mounted_date_time_receipt(),
        ),
    ];
    let mut receipts = Vec::with_capacity(ICED_MOUNTED_FAMILY_COUNT);
    for (family, result) in builders {
        receipts.push(result.map_err(|code| MountedFamilyIcedFailure { family, code })?);
    }
    Ok(receipts)
}

#[cfg(test)]
mod tests {
    use ratcore::headless_components::validate_mounted_family_iced_receipt;

    use super::*;

    #[test]
    fn every_mounted_iced_scenario_is_deterministic_and_valid() {
        let first = iced_mounted_family_receipts().expect("all six scenarios pass");
        let second = iced_mounted_family_receipts().expect("all six scenarios pass");
        assert_eq!(first.len(), ICED_MOUNTED_FAMILY_COUNT);
        assert_eq!(first, second);
        for receipt in &first {
            assert_eq!(
                validate_mounted_family_iced_receipt(receipt.family, &receipt.render()),
                None,
                "{}",
                receipt.family.label()
            );
            assert_ne!(receipt.paint_hash, receipt.accepted_hash);
            assert_eq!(receipt.refusal_before_hash, receipt.refusal_after_hash);
            let rendered = receipt.render();
            assert!(!rendered.contains("/home/"));
            assert!(!rendered.contains("/tmp/"));
        }
    }
}
