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
use rat_splat::{
    HalfBlockStyle, ImageProtocol, SplatFrame, SplatImageOptions, SplatPresentation, SplatWidget,
    TerminalCellHeight, TerminalCellWidth, TerminalImageBounds, TerminalImageLimits,
    write_prepared_terminal_image,
};
use ratatui::Frame;
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::widgets::{Paragraph, Widget};
use splat_core::orbit::{OrbitCamera, SplatCameraInput};
use splat_core::{SplatError, SplatScene, fixture};

pub(crate) const SPLAT_FIXTURE: &str = "gaussian-cloud-96";
const SPLAT_SEED: u64 = 7;
const GAUSSIAN_COUNT: usize = 96;
const SOFT_TRIANGLE_COUNT: usize = 24;
const MESH_GRID: u32 = 12;
const HELP_LINE: &str = "1/2/3 fixture   arrows/hjkl orbit   +/- zoom   r reset   q quit";
/// Protocols whose prepared bytes are hashed into the runtime receipt.
const RECEIPT_IMAGE_PROTOCOLS: [ImageProtocol; 3] = [
    ImageProtocol::Kitty,
    ImageProtocol::Iterm2,
    ImageProtocol::Sixel,
];

/// One selectable CPU fixture, covering every shared primitive family.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum SplatFixture {
    /// Seeded Gaussian cloud, the half-block blended path.
    Gaussians,
    /// Seeded soft-triangle cloud, the window-function blended path.
    SoftTriangles,
    /// Seeded opaque triangle mesh, the unsorted z-buffer path.
    Mesh,
}

impl SplatFixture {
    /// Every fixture in receipt order.
    pub(crate) const ALL: [Self; 3] = [Self::Gaussians, Self::SoftTriangles, Self::Mesh];

    /// Stable fixture identity used by the receipt and tests.
    pub(crate) const fn label(self) -> &'static str {
        match self {
            Self::Gaussians => SPLAT_FIXTURE,
            Self::SoftTriangles => "soft-triangle-cloud-24",
            Self::Mesh => "triangle-mesh-12",
        }
    }

    /// Builds the deterministic scene for this fixture.
    pub(crate) fn scene(self) -> SplatScene {
        match self {
            Self::Gaussians => fixture::gaussian_cloud(SPLAT_SEED, GAUSSIAN_COUNT),
            Self::SoftTriangles => fixture::soft_triangle_cloud(SPLAT_SEED, SOFT_TRIANGLE_COUNT),
            Self::Mesh => fixture::triangle_mesh(SPLAT_SEED, MESH_GRID),
        }
    }
}

/// One splat demo panel: scene, camera and the last completed frame.
pub(crate) struct SplatPanel {
    fixture: SplatFixture,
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
        Self::for_fixture(SplatFixture::Gaussians, cell_width, cell_height)
    }

    /// Builds one named fixture and rasterizes its first frame.
    pub(crate) fn for_fixture(
        fixture: SplatFixture,
        cell_width: u16,
        cell_height: u16,
    ) -> Result<Self, SplatError> {
        let scene = fixture.scene();
        let orbit = OrbitCamera::default();
        let frame = SplatFrame::render_orbit(&scene, &orbit, cell_width, cell_height)?;
        Ok(Self {
            fixture,
            scene,
            orbit,
            frame,
            cell_width,
            cell_height,
            renders: 1,
        })
    }

    /// Applies one demo input and re-rasterizes only when the state moved.
    pub(crate) fn apply(&mut self, input: SplatDemoInput) -> Result<bool, SplatError> {
        match input {
            SplatDemoInput::Camera(camera) => {
                if !self.orbit.apply(camera) {
                    return Ok(false);
                }
            }
            SplatDemoInput::Fixture(fixture) => {
                if fixture == self.fixture {
                    return Ok(false);
                }
                self.fixture = fixture;
                self.scene = fixture.scene();
                self.orbit = OrbitCamera::default();
            }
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

    pub(crate) const fn frame(&self) -> &SplatFrame {
        &self.frame
    }

    pub(crate) const fn renders(&self) -> u64 {
        self.renders
    }

    pub(crate) const fn fixture(&self) -> SplatFixture {
        self.fixture
    }
}

/// Typed demo input: a camera message or a fixture selection.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum SplatDemoInput {
    Camera(SplatCameraInput),
    Fixture(SplatFixture),
}

/// Maps one key to a typed demo input.
pub(crate) const fn map_key(code: KeyCode) -> Option<SplatDemoInput> {
    match code {
        KeyCode::Char('1') => Some(SplatDemoInput::Fixture(SplatFixture::Gaussians)),
        KeyCode::Char('2') => Some(SplatDemoInput::Fixture(SplatFixture::SoftTriangles)),
        KeyCode::Char('3') => Some(SplatDemoInput::Fixture(SplatFixture::Mesh)),
        KeyCode::Left | KeyCode::Char('h') => {
            Some(SplatDemoInput::Camera(SplatCameraInput::Orbit {
                yaw_delta: -0.15,
                pitch_delta: 0.0,
            }))
        }
        KeyCode::Right | KeyCode::Char('l') => {
            Some(SplatDemoInput::Camera(SplatCameraInput::Orbit {
                yaw_delta: 0.15,
                pitch_delta: 0.0,
            }))
        }
        KeyCode::Up | KeyCode::Char('k') => Some(SplatDemoInput::Camera(SplatCameraInput::Orbit {
            yaw_delta: 0.0,
            pitch_delta: 0.12,
        })),
        KeyCode::Down | KeyCode::Char('j') => {
            Some(SplatDemoInput::Camera(SplatCameraInput::Orbit {
                yaw_delta: 0.0,
                pitch_delta: -0.12,
            }))
        }
        KeyCode::Char('+') | KeyCode::Char('=') => {
            Some(SplatDemoInput::Camera(SplatCameraInput::Zoom {
                factor: 0.85,
            }))
        }
        KeyCode::Char('-') | KeyCode::Char('_') => {
            Some(SplatDemoInput::Camera(SplatCameraInput::Zoom {
                factor: 1.15,
            }))
        }
        KeyCode::Char('r') | KeyCode::Char('R') => {
            Some(SplatDemoInput::Camera(SplatCameraInput::Reset))
        }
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

/// Writes a deterministic runtime receipt after drawing every fixture through
/// a real PTY. Each fixture applies the initial, orbit, zoom and reset camera
/// steps before its buffer digest is recorded.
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
    let cell_width = size.width.max(1);
    let cell_height = size.height.max(1);
    let mut records: Vec<FixtureEvidence> = Vec::with_capacity(SplatFixture::ALL.len());
    let mut renders = 0;
    for fixture in SplatFixture::ALL {
        let mut panel =
            SplatPanel::for_fixture(fixture, cell_width, cell_height).map_err(io::Error::other)?;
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
            if let Some(camera) = step {
                panel
                    .apply(SplatDemoInput::Camera(camera))
                    .map_err(io::Error::other)?;
            }
            let completed = terminal.draw(|frame| {
                frame.render_widget(
                    SplatWidget::new(panel.image()).with_style(HalfBlockStyle::TrueColor),
                    frame.area(),
                );
            })?;
            hashes.push(buffer_digest(completed.buffer));
        }
        renders += panel.renders();
        records.push(FixtureEvidence {
            fixture,
            frame_hashes: hashes,
            image_hashes: prepared_image_hashes(panel.frame(), cell_width, cell_height)?,
        });
    }
    let cleanup = execute!(terminal.backend_mut(), LeaveAlternateScreen);
    let cursor = terminal.show_cursor();
    drop(terminal);
    cleanup?;
    cursor?;

    let body = receipt_body(cell_width, cell_height, &records, renders);
    let receipt = format!(
        "{body}body_hash={}\n",
        blake3::hash(body.as_bytes()).to_hex()
    );
    let pending = output.with_extension("pending");
    std::fs::write(&pending, receipt)?;
    std::fs::rename(pending, output)
}

/// Runtime evidence for one fixture: half-block digests and prepared images.
pub(crate) struct FixtureEvidence {
    fixture: SplatFixture,
    frame_hashes: Vec<String>,
    image_hashes: Vec<(ImageProtocol, String)>,
}

/// Prepares the completed frame for every receipt protocol and hashes the
/// admitted bytes. A refusal is an error: the receipt never records evidence
/// for an image path that did not produce bytes.
fn prepared_image_hashes(
    frame: &SplatFrame,
    cell_width: u16,
    cell_height: u16,
) -> io::Result<Vec<(ImageProtocol, String)>> {
    let bounds = TerminalImageBounds::new(
        TerminalCellWidth::new(cell_width),
        TerminalCellHeight::new(cell_height),
    );
    let limits = TerminalImageLimits::conservative();
    let mut hashes = Vec::with_capacity(RECEIPT_IMAGE_PROTOCOLS.len());
    for protocol in RECEIPT_IMAGE_PROTOCOLS {
        let options = SplatImageOptions::new(protocol, bounds, limits.clone());
        let SplatPresentation::Image(prepared) = frame.present(&options) else {
            return Err(io::Error::other(
                "checked splat image presentation fell back",
            ));
        };
        let mut bytes = Vec::new();
        write_prepared_terminal_image(&mut bytes, &prepared)
            .map_err(|error| io::Error::other(format!("prepared splat write: {error:?}")))?;
        hashes.push((protocol, blake3::hash(&bytes).to_hex().to_string()));
    }
    Ok(hashes)
}

/// Stable receipt label for one image protocol.
pub(crate) const fn protocol_label(protocol: ImageProtocol) -> &'static str {
    match protocol {
        ImageProtocol::Kitty => "kitty",
        ImageProtocol::Iterm2 => "iterm2",
        ImageProtocol::Sixel => "sixel",
        ImageProtocol::None => "none",
    }
}

pub(crate) fn receipt_body(
    width: u16,
    height: u16,
    records: &[FixtureEvidence],
    renders: u64,
) -> String {
    let fixtures = records
        .iter()
        .map(|record| record.fixture.label())
        .collect::<Vec<_>>()
        .join(",");
    let mut hashes = String::new();
    for record in records {
        hashes.push_str(&format!(
            "fixture_hashes={}:{}\n",
            record.fixture.label(),
            record.frame_hashes.join(",")
        ));
    }
    let mut prepared = String::new();
    for record in records {
        let images = record
            .image_hashes
            .iter()
            .map(|(protocol, hash)| format!("{}:{hash}", protocol_label(*protocol)))
            .collect::<Vec<_>>()
            .join(",");
        prepared.push_str(&format!(
            "fixture_prepared={}:{images}\n",
            record.fixture.label()
        ));
    }
    format!(
        "schema=rats.splat-terminal-runtime.v2\ntarget=subwayrat.linux-pty\nadapter=rat-showcase.splat.v2\nfixtures={fixtures}\ncell_size={width}x{height}\npixel_size={width}x{}\ncamera_steps=initial,orbit-left,zoom-in,reset\n{hashes}renders={renders}\nprotocol=half-block-truecolor\nimage_path=rat-image-checked\nimage_bounds={width}x{height}c\nimage_protocols=kitty,iterm2,sixel\nimage_limits=conservative\nimage_fallback=none-protocol-or-refused\n{prepared}rendering=update-path\nblended=front-to-back-alpha\nopaque=z-buffer-unsorted\ncleanup=pass\nevidence_grade=mounted-terminal-runtime\nvisual_grade=approximate-or-static\n",
        u32::from(height).saturating_mul(2),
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
                .apply(SplatDemoInput::Camera(SplatCameraInput::Zoom {
                    factor: 1.0
                }))
                .expect("applies")
        );
        assert_eq!(panel.renders(), 1);
        assert!(
            panel
                .apply(SplatDemoInput::Camera(SplatCameraInput::Orbit {
                    yaw_delta: 0.3,
                    pitch_delta: 0.1,
                }))
                .expect("applies")
        );
        assert_eq!(panel.renders(), 2);
        panel.resize(24, 12).expect("same size");
        assert_eq!(panel.renders(), 2);
        panel.resize(30, 14).expect("resizes");
        assert_eq!(panel.renders(), 3);
        assert!(
            panel
                .apply(SplatDemoInput::Camera(SplatCameraInput::Reset))
                .expect("applies")
        );
        assert_eq!(panel.renders(), 4);
    }

    #[test]
    fn fixture_switch_resets_the_camera_and_rerenders() {
        let mut panel = SplatPanel::new(24, 12).expect("panel");
        assert_eq!(panel.fixture(), SplatFixture::Gaussians);
        assert!(
            !panel
                .apply(SplatDemoInput::Fixture(SplatFixture::Gaussians))
                .expect("same fixture is a no-op")
        );
        assert_eq!(panel.renders(), 1);
        assert!(
            panel
                .apply(SplatDemoInput::Camera(SplatCameraInput::Orbit {
                    yaw_delta: 0.4,
                    pitch_delta: 0.2,
                }))
                .expect("orbits")
        );
        let blended = panel.image().clone();
        assert!(
            panel
                .apply(SplatDemoInput::Fixture(SplatFixture::Mesh))
                .expect("switches")
        );
        assert_eq!(panel.fixture(), SplatFixture::Mesh);
        assert_eq!(panel.renders(), 3);
        assert_ne!(panel.image(), &blended);
        for fixture in SplatFixture::ALL {
            assert!(!fixture.scene().is_empty());
        }
    }

    #[test]
    fn key_map_covers_fixtures_orbit_zoom_and_reset() {
        assert!(matches!(
            map_key(KeyCode::Char('3')),
            Some(SplatDemoInput::Fixture(SplatFixture::Mesh))
        ));
        assert!(matches!(
            map_key(KeyCode::Left),
            Some(SplatDemoInput::Camera(SplatCameraInput::Orbit { yaw_delta, .. }))
                if yaw_delta < 0.0
        ));
        assert!(matches!(
            map_key(KeyCode::Char('+')),
            Some(SplatDemoInput::Camera(SplatCameraInput::Zoom { factor })) if factor < 1.0
        ));
        assert!(matches!(
            map_key(KeyCode::Char('r')),
            Some(SplatDemoInput::Camera(SplatCameraInput::Reset))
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
        let records = SplatFixture::ALL
            .into_iter()
            .map(|fixture| FixtureEvidence {
                fixture,
                frame_hashes: vec![
                    "a".to_owned(),
                    "b".to_owned(),
                    "c".to_owned(),
                    "d".to_owned(),
                ],
                image_hashes: RECEIPT_IMAGE_PROTOCOLS
                    .into_iter()
                    .map(|protocol| (protocol, "e".repeat(64)))
                    .collect(),
            })
            .collect::<Vec<_>>();
        let body = receipt_body(80, 24, &records, 12);
        assert!(body.contains("schema=rats.splat-terminal-runtime.v2"));
        assert!(body.contains("cell_size=80x24"));
        assert!(body.contains("pixel_size=80x48"));
        assert!(
            body.contains("fixtures=gaussian-cloud-96,soft-triangle-cloud-24,triangle-mesh-12")
        );
        assert!(body.contains("fixture_hashes=gaussian-cloud-96:a,b,c,d"));
        assert!(body.contains("fixture_hashes=soft-triangle-cloud-24:a,b,c,d"));
        assert!(body.contains("fixture_hashes=triangle-mesh-12:a,b,c,d"));
        assert!(body.contains("renders=12"));
        assert!(body.contains("protocol=half-block-truecolor"));
        assert!(body.contains("image_path=rat-image-checked"));
        assert!(body.contains("image_bounds=80x24c"));
        assert!(body.contains("image_protocols=kitty,iterm2,sixel"));
        assert!(body.contains("image_limits=conservative"));
        assert!(body.contains("image_fallback=none-protocol-or-refused"));
        assert!(body.contains(&format!(
            "fixture_prepared=gaussian-cloud-96:kitty:{},iterm2:{},sixel:{}",
            "e".repeat(64),
            "e".repeat(64),
            "e".repeat(64)
        )));
        assert!(body.contains("opaque=z-buffer-unsorted"));
    }

    #[test]
    fn receipt_protocol_labels_are_stable() {
        assert_eq!(protocol_label(ImageProtocol::Kitty), "kitty");
        assert_eq!(protocol_label(ImageProtocol::Iterm2), "iterm2");
        assert_eq!(protocol_label(ImageProtocol::Sixel), "sixel");
        assert_eq!(protocol_label(ImageProtocol::None), "none");
        assert_eq!(
            RECEIPT_IMAGE_PROTOCOLS
                .map(protocol_label)
                .as_slice()
                .join(","),
            "kitty,iterm2,sixel"
        );
    }
}
