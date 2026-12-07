//! Half-block splat panel rendered through the Ratzilla showcase.
//!
//! The panel owns a deterministic fixture scene, an orbit camera and the last
//! completed frame. The draw path only paints the stored frame; camera input
//! re-rasterizes before the next draw, so the browser event loop never
//! rasterizes inside a paint.

use rat_splat::{SplatFrame, SplatWidget};
use ratatui::Frame;
use ratatui::layout::{Constraint, Layout};
use ratatui::style::Style;
use ratatui::text::Line;
use ratatui::widgets::{Block, Paragraph};
use splat_core::SplatScene;
use splat_core::fixture;
use splat_core::orbit::{OrbitCamera, SplatCameraInput};

/// Stable fixture identity shown in the panel header.
pub const SPLAT_FIXTURE: &str = "gaussian-cloud-96";
const SPLAT_SEED: u64 = 7;
const SPLAT_COUNT: usize = 96;
/// Cell grid the panel rasterizes; the widget scales it to the available area.
pub const PANEL_CELLS: (u16, u16) = (80, 22);
const HEADER_HEIGHT: u16 = 2;
const FOOTER_HEIGHT: u16 = 1;
const HELP: &str = "arrows/hjkl orbit   +/- zoom   r reset";

/// One splat panel: scene, camera and the last completed half-block frame.
#[derive(Clone, Debug, PartialEq)]
pub struct SplatPanel {
    scene: SplatScene,
    orbit: OrbitCamera,
    frame: SplatFrame,
    cell_width: u16,
    cell_height: u16,
}

// The panel only holds the finite fixture scene and an orbit camera whose
// fields are clamped to finite values, so its `PartialEq` is an equivalence
// over every value this type can hold. The showcase state derives `Eq`.
impl Eq for SplatPanel {}

impl Default for SplatPanel {
    fn default() -> Self {
        Self::new(PANEL_CELLS.0, PANEL_CELLS.1)
    }
}

impl SplatPanel {
    /// Builds the fixture and rasterizes the first frame.
    #[must_use]
    pub fn new(cell_width: u16, cell_height: u16) -> Self {
        let scene = fixture::gaussian_cloud(SPLAT_SEED, SPLAT_COUNT);
        let orbit = OrbitCamera::default();
        let frame = SplatFrame::render_orbit(&scene, &orbit, cell_width, cell_height)
            .unwrap_or_else(|_| blank_frame(cell_width, cell_height));
        Self {
            scene,
            orbit,
            frame,
            cell_width,
            cell_height,
        }
    }

    /// Applies one typed camera input and re-rasterizes when it moved.
    ///
    /// # Errors
    ///
    /// Propagates raster errors from `splat-core`; the previous frame is kept.
    pub fn apply(&mut self, input: SplatCameraInput) -> Result<bool, splat_core::SplatError> {
        if !self.orbit.apply(input) {
            return Ok(false);
        }
        let frame =
            SplatFrame::render_orbit(&self.scene, &self.orbit, self.cell_width, self.cell_height)?;
        self.frame = frame;
        Ok(true)
    }

    /// The completed frame painted by the draw path.
    #[must_use]
    pub const fn frame(&self) -> &SplatFrame {
        &self.frame
    }

    /// Stable fixture identity.
    #[must_use]
    pub const fn fixture(&self) -> &'static str {
        SPLAT_FIXTURE
    }
}

fn blank_frame(cell_width: u16, cell_height: u16) -> SplatFrame {
    let width = u32::from(cell_width.max(1));
    let height = u32::from(cell_height.max(1)) * 2;
    let pixels = vec![0_u8; width as usize * height as usize * 4];
    splat_core::RgbaImage::from_rgba(width, height, pixels).map_or_else(
        || SplatFrame::from_image(empty_image()),
        SplatFrame::from_image,
    )
}

fn empty_image() -> splat_core::RgbaImage {
    splat_core::RgbaImage::from_rgba(1, 1, vec![0; 4]).expect("one RGBA pixel")
}

/// Maps a physical key label to the shared typed camera input.
///
/// The Ratzilla adapter converts `KeyCode` to the same labels used by the
/// native showcase, so both surfaces share one mapping.
#[must_use]
pub const fn map_key_label(label: &str) -> Option<SplatCameraInput> {
    match label.as_bytes() {
        b"ArrowLeft" | b"h" => Some(SplatCameraInput::Orbit {
            yaw_delta: -0.15,
            pitch_delta: 0.0,
        }),
        b"ArrowRight" | b"l" => Some(SplatCameraInput::Orbit {
            yaw_delta: 0.15,
            pitch_delta: 0.0,
        }),
        b"ArrowUp" | b"k" => Some(SplatCameraInput::Orbit {
            yaw_delta: 0.0,
            pitch_delta: 0.12,
        }),
        b"ArrowDown" | b"j" => Some(SplatCameraInput::Orbit {
            yaw_delta: 0.0,
            pitch_delta: -0.12,
        }),
        b"+" | b"=" => Some(SplatCameraInput::Zoom { factor: 0.85 }),
        b"-" | b"_" => Some(SplatCameraInput::Zoom { factor: 1.15 }),
        b"r" | b"R" => Some(SplatCameraInput::Reset),
        _ => None,
    }
}

/// Whether the standalone browser entry point requested the splat view.
#[must_use]
pub fn requested_in_search(search: &str) -> bool {
    search
        .trim_start_matches('?')
        .split('&')
        .any(|pair| pair == "view=splat")
}

/// Renders the splat view: header, half-block frame and key help.
pub fn render_view(frame: &mut Frame<'_>, panel: &SplatPanel) {
    let area = frame.area();
    if area.width == 0 || area.height == 0 {
        return;
    }
    let rows = Layout::vertical([
        Constraint::Length(HEADER_HEIGHT),
        Constraint::Min(1),
        Constraint::Length(FOOTER_HEIGHT),
    ])
    .split(area);
    let header = format!(
        "Ratzilla splat — fixture={} primitives={} path=half-block",
        panel.fixture(),
        SPLAT_COUNT
    );
    frame.render_widget(
        Paragraph::new(header).block(Block::bordered().title("Splat")),
        rows[0],
    );
    frame.render_widget(
        SplatWidget::new(panel.frame().image()).with_style(rat_splat::HalfBlockStyle::TrueColor),
        rows[1],
    );
    frame.render_widget(
        Paragraph::new(Line::from(HELP)).style(Style::default()),
        rows[2],
    );
}

#[cfg(test)]
mod tests {
    use ratatui::Terminal;
    use ratatui::backend::TestBackend;

    use super::*;

    fn render_to_buffer(panel: &SplatPanel, width: u16, height: u16) -> ratatui::buffer::Buffer {
        let backend = TestBackend::new(width, height);
        let mut terminal = Terminal::new(backend).expect("terminal");
        terminal
            .draw(|frame| render_view(frame, panel))
            .expect("draw");
        terminal.backend().buffer().clone()
    }

    #[test]
    fn the_ratzilla_view_paints_truecolor_half_blocks() {
        let panel = SplatPanel::default();
        let buffer = render_to_buffer(&panel, 80, 24);
        let mut blocks = 0;
        for cell in buffer.content() {
            if cell.symbol() == "▀" {
                blocks += 1;
                assert!(
                    matches!(cell.fg, ratatui::style::Color::Rgb(..)),
                    "half-block foreground is true color"
                );
                assert!(
                    matches!(cell.bg, ratatui::style::Color::Rgb(..)),
                    "half-block background is true color"
                );
            }
        }
        assert!(blocks > 100, "expected a painted panel, saw {blocks}");
    }

    #[test]
    fn the_ratzilla_view_is_byte_stable_for_a_fixed_camera_and_size() {
        let panel = SplatPanel::default();
        let first = render_to_buffer(&panel, 80, 24);
        let second = render_to_buffer(&panel, 80, 24);
        assert_eq!(first, second);
    }

    #[test]
    fn orbit_and_reset_change_and_restore_the_ratzilla_buffer() {
        let mut panel = SplatPanel::default();
        let initial = render_to_buffer(&panel, 80, 24);
        assert!(
            panel
                .apply(map_key_label("ArrowLeft").expect("orbit"))
                .expect("applies")
        );
        let orbited = render_to_buffer(&panel, 80, 24);
        assert_ne!(initial, orbited);
        assert!(
            panel
                .apply(map_key_label("r").expect("reset"))
                .expect("applies")
        );
        assert_eq!(initial, render_to_buffer(&panel, 80, 24));
    }

    #[test]
    fn key_labels_map_to_shared_camera_messages() {
        assert!(map_key_label("ArrowLeft").is_some());
        assert!(map_key_label("+").is_some());
        assert!(map_key_label("r").is_some());
        assert!(map_key_label("q").is_none());
    }

    #[test]
    fn only_the_view_splat_query_requests_the_splat_view() {
        assert!(requested_in_search("?view=splat"));
        assert!(requested_in_search("view=splat&x=1"));
        assert!(!requested_in_search("?view=gallery"));
        assert!(!requested_in_search(""));
    }
}
