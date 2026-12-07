//! Ratatui splat demo and PTY runtime receipt.
//!
//! The panel owns a fixture scene, an orbit camera and the last completed
//! half-block frame. Camera input re-rasterizes on the update path; drawing
//! only paints the stored frame.

use std::io::{self, IsTerminal};
use std::time::Duration;

use crossterm::cursor::{Hide, Show};
use crossterm::event::{self, Event, KeyCode, KeyEventKind};
use crossterm::execute;
use crossterm::terminal::{
    EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode,
};
use rat_splat::{HalfBlockStyle, SplatFrame, SplatWidget};
use ratatui::Frame;
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::widgets::{Paragraph, Widget};
use splat_core::orbit::{OrbitCamera, SplatCameraInput};
use splat_core::{SplatError, SplatScene, fixture};

pub(crate) const SPLAT_FIXTURE: &str = "gaussian-cloud-96";
const SPLAT_SEED: u64 = 7;
const SPLAT_COUNT: usize = 96;
const HELP_LINE: &str = "arrows/hjkl orbit   +/- zoom   r reset   q quit";

/// One splat demo panel: scene, camera and the last completed frame.
pub(crate) struct SplatPanel {
    scene: SplatScene,
    orbit: OrbitCamera,
    frame: SplatFrame,
    cell_width: u16,
    cell_height: u16,
    renders: u64,
}

impl SplatPanel {
    /// Builds the fixture and rasterizes the first frame.
    pub(crate) fn new(cell_width: u16, cell_height: u16) -> Result<Self, SplatError> {
        let scene = fixture::gaussian_cloud(SPLAT_SEED, SPLAT_COUNT);
        let orbit = OrbitCamera::default();
        let frame = SplatFrame::render_orbit(&scene, &orbit, cell_width, cell_height)?;
        Ok(Self {
            scene,
            orbit,
            frame,
            cell_width,
            cell_height,
            renders: 1,
        })
    }

    /// Applies typed camera input and re-rasterizes only when it moved.
    pub(crate) fn apply(&mut self, input: SplatCameraInput) -> Result<bool, SplatError> {
        if !self.orbit.apply(input) {
            return Ok(false);
        }
        self.frame =
            SplatFrame::render_orbit(&self.scene, &self.orbit, self.cell_width, self.cell_height)?;
        self.renders += 1;
        Ok(true)
    }

    /// Resizes the frame and re-rasterizes.
    pub(crate) fn resize(&mut self, cell_width: u16, cell_height: u16) -> Result<(), SplatError> {
        if cell_width == self.cell_width && cell_height == self.cell_height {
            return Ok(());
        }
        let frame = SplatFrame::render_orbit(&self.scene, &self.orbit, cell_width, cell_height)?;
        self.cell_width = cell_width;
        self.cell_height = cell_height;
        self.frame = frame;
        self.renders += 1;
        Ok(())
    }

    pub(crate) fn image(&self) -> &splat_core::RgbaImage {
        self.frame.image()
    }

    pub(crate) const fn renders(&self) -> u64 {
        self.renders
    }
}

/// Maps one key to a typed camera input.
pub(crate) const fn map_key(code: KeyCode) -> Option<SplatCameraInput> {
    match code {
        KeyCode::Left | KeyCode::Char('h') => Some(SplatCameraInput::Orbit {
            yaw_delta: -0.15,
            pitch_delta: 0.0,
        }),
        KeyCode::Right | KeyCode::Char('l') => Some(SplatCameraInput::Orbit {
            yaw_delta: 0.15,
            pitch_delta: 0.0,
        }),
        KeyCode::Up | KeyCode::Char('k') => Some(SplatCameraInput::Orbit {
            yaw_delta: 0.0,
            pitch_delta: 0.12,
        }),
        KeyCode::Down | KeyCode::Char('j') => Some(SplatCameraInput::Orbit {
            yaw_delta: 0.0,
            pitch_delta: -0.12,
        }),
        KeyCode::Char('+') | KeyCode::Char('=') => Some(SplatCameraInput::Zoom { factor: 0.85 }),
        KeyCode::Char('-') | KeyCode::Char('_') => Some(SplatCameraInput::Zoom { factor: 1.15 }),
        KeyCode::Char('r') | KeyCode::Char('R') => Some(SplatCameraInput::Reset),
        _ => None,
    }
}

/// Runs the interactive splat demo until `q` or Escape.
pub(crate) fn run_interactive() -> io::Result<()> {
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen, Hide)?;
    let primary = run_demo(&mut stdout);
    let cleanup = execute!(stdout, LeaveAlternateScreen, Show).and(disable_raw_mode());
    primary.and(cleanup)
}

fn run_demo(stdout: &mut io::Stdout) -> io::Result<()> {
    let backend = ratatui::backend::CrosstermBackend::new(stdout);
    let mut terminal = ratatui::Terminal::new(backend)?;
    let mut panel = SplatPanel::new(
        terminal.size()?.width,
        terminal.size()?.height.saturating_sub(1),
    )
    .map_err(io::Error::other)?;
    loop {
        let size = terminal.size()?;
        panel
            .resize(size.width, size.height.saturating_sub(1))
            .map_err(io::Error::other)?;
        terminal.draw(|frame| {
            let area = frame.area();
            let help_height = u16::from(area.height > 1);
            let canvas = Rect {
                height: area.height - help_height,
                ..area
            };
            frame.render_widget(SplatWidget::new(panel.image()), canvas);
            if help_height > 0 {
                let help = Rect {
                    y: area.y + canvas.height,
                    height: 1,
                    ..area
                };
                frame.render_widget(Paragraph::new(HELP_LINE), help);
            }
        })?;
        if !event::poll(Duration::from_millis(200))? {
            continue;
        }
        let Event::Key(key) = event::read()? else {
            continue;
        };
        if key.kind != KeyEventKind::Press {
            continue;
        }
        if matches!(key.code, KeyCode::Char('q') | KeyCode::Esc) {
            return Ok(());
        }
        if let Some(input) = map_key(key.code) {
            let _ = panel.apply(input);
        }
    }
}

/// Writes a deterministic runtime receipt after drawing the panel through a
/// real PTY. The camera steps are initial, orbit, zoom and reset.
pub(crate) fn write_terminal_receipt(output: std::path::PathBuf) -> io::Result<()> {
    if !io::stdout().is_terminal() {
        return Err(io::Error::other("Splat runtime receipt requires a PTY"));
    }
    if output.exists() {
        std::fs::remove_file(&output)?;
    }
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen)?;
    let backend = ratatui::backend::CrosstermBackend::new(stdout);
    let mut terminal = ratatui::Terminal::new(backend)?;
    let size = terminal.size()?;
    let cell_height = size.height.max(1);
    let mut panel = SplatPanel::new(size.width.max(1), cell_height).map_err(io::Error::other)?;
    let mut hashes = Vec::with_capacity(4);
    for step in [
        None,
        Some(SplatCameraInput::Orbit {
            yaw_delta: -0.35,
            pitch_delta: 0.12,
        }),
        Some(SplatCameraInput::Zoom { factor: 0.8 }),
        Some(SplatCameraInput::Reset),
    ] {
        if let Some(input) = step {
            panel.apply(input).map_err(io::Error::other)?;
        }
        let completed = terminal.draw(|frame| {
            frame.render_widget(
                SplatWidget::new(panel.image()).with_style(HalfBlockStyle::TrueColor),
                frame.area(),
            );
        })?;
        hashes.push(buffer_digest(completed.buffer));
    }
    let cleanup = execute!(terminal.backend_mut(), LeaveAlternateScreen);
    let cursor = terminal.show_cursor();
    drop(terminal);
    cleanup?;
    cursor?;

    let body = receipt_body(size.width.max(1), cell_height, &hashes, panel.renders());
    let receipt = format!(
        "{body}body_hash={}\n",
        blake3::hash(body.as_bytes()).to_hex()
    );
    let pending = output.with_extension("pending");
    std::fs::write(&pending, receipt)?;
    std::fs::rename(pending, output)
}

pub(crate) fn receipt_body(width: u16, height: u16, hashes: &[String], renders: u64) -> String {
    format!(
        "schema=rats.splat-terminal-runtime.v1\ntarget=subwayrat.linux-pty\nadapter=rat-showcase.splat.v1\nfixture={SPLAT_FIXTURE}\ncell_size={width}x{height}\npixel_size={width}x{}\ncamera_steps=initial,orbit-left,zoom-in,reset\nframe_hashes={}\nrenders={renders}\nprotocol=half-block-truecolor\nrendering=update-path\ncleanup=pass\nevidence_grade=mounted-terminal-runtime\nvisual_grade=approximate-or-static\n",
        u32::from(height).saturating_mul(2),
        hashes.join(","),
    )
}

/// Hashes the rendered cells: symbol plus foreground and background colours.
pub(crate) fn buffer_digest(buffer: &Buffer) -> String {
    use std::fmt::Write as _;
    let mut text = String::new();
    for cell in buffer.content() {
        let _ = write!(text, "{}:{:?}:{:?}|", cell.symbol(), cell.fg, cell.bg);
    }
    blake3::hash(text.as_bytes()).to_hex().to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn panel_rerenders_only_on_camera_change() {
        let mut panel = SplatPanel::new(24, 12).expect("panel");
        assert_eq!(panel.renders(), 1);
        assert!(
            !panel
                .apply(SplatCameraInput::Zoom { factor: 1.0 })
                .expect("applies")
        );
        assert_eq!(panel.renders(), 1);
        assert!(
            panel
                .apply(SplatCameraInput::Orbit {
                    yaw_delta: 0.3,
                    pitch_delta: 0.1,
                })
                .expect("applies")
        );
        assert_eq!(panel.renders(), 2);
        panel.resize(24, 12).expect("same size");
        assert_eq!(panel.renders(), 2);
        panel.resize(30, 14).expect("resizes");
        assert_eq!(panel.renders(), 3);
        assert!(panel.apply(SplatCameraInput::Reset).expect("applies"));
        assert_eq!(panel.renders(), 4);
    }

    #[test]
    fn key_map_covers_orbit_zoom_and_reset() {
        assert!(matches!(
            map_key(KeyCode::Left),
            Some(SplatCameraInput::Orbit { yaw_delta, .. }) if yaw_delta < 0.0
        ));
        assert!(matches!(
            map_key(KeyCode::Char('+')),
            Some(SplatCameraInput::Zoom { factor }) if factor < 1.0
        ));
        assert!(matches!(
            map_key(KeyCode::Char('r')),
            Some(SplatCameraInput::Reset)
        ));
        assert!(map_key(KeyCode::Char('q')).is_none());
    }

    #[test]
    fn buffer_digest_is_stable_and_colour_sensitive() {
        let mut buffer = Buffer::empty(Rect::new(0, 0, 4, 2));
        buffer.set_string(
            0,
            0,
            "▀",
            ratatui::style::Style::default().fg(ratatui::style::Color::Rgb(10, 20, 30)),
        );
        let first = buffer_digest(&buffer);
        let second = buffer_digest(&buffer);
        assert_eq!(first, second);
        buffer.set_string(
            0,
            0,
            "▀",
            ratatui::style::Style::default().fg(ratatui::style::Color::Rgb(11, 20, 30)),
        );
        assert_ne!(first, buffer_digest(&buffer));
    }

    #[test]
    fn receipt_body_records_the_frames() {
        let hashes = vec![
            "a".to_owned(),
            "b".to_owned(),
            "c".to_owned(),
            "d".to_owned(),
        ];
        let body = receipt_body(80, 24, &hashes, 4);
        assert!(body.contains("schema=rats.splat-terminal-runtime.v1"));
        assert!(body.contains("cell_size=80x24"));
        assert!(body.contains("pixel_size=80x48"));
        assert!(body.contains("frame_hashes=a,b,c,d"));
        assert!(body.contains("renders=4"));
        assert!(body.contains("protocol=half-block-truecolor"));
    }
}
