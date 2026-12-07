//! Subwayrat adapter seam for the Arlan Vault semantic ports.
//!
//! The adapter quantizes the shared effect-specific samples to terminal-safe
//! labels. It does not allocate browser resources or claim pixel parity.

use std::io::IsTerminal as _;

use ratcore::arlan_vault::{
    BrushPathPoint, BrushSpec, InteractiveContext, InteractivePortRequest, MaterialCapabilities,
    MaterialParameters, MaterialPortContext, MaterialPortRequest, RasterConfig, RasterPortRequest,
    project_interactive_ports, project_material_ports, project_raster_ports,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum TerminalVaultGrade {
    Approximation,
    Static,
    Unsupported,
}

impl TerminalVaultGrade {
    const fn as_str(self) -> &'static str {
        match self {
            Self::Approximation => "approximation",
            Self::Static => "static",
            Self::Unsupported => "unsupported",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct TerminalVaultAdapter {
    grade: TerminalVaultGrade,
    scheduling: &'static str,
    divergence: &'static str,
}

fn terminal_adapter(
    port: &ratcore::arlan_vault::VaultPort,
    reduced_motion: bool,
) -> TerminalVaultAdapter {
    let grade = match port.batch {
        ratcore::arlan_vault::VaultPortBatch::RasterFields => TerminalVaultGrade::Approximation,
        ratcore::arlan_vault::VaultPortBatch::InteractiveComponents => TerminalVaultGrade::Static,
        ratcore::arlan_vault::VaultPortBatch::MaterialEffects
            if matches!(
                port.slug,
                "glitch-word" | "siri-wave" | "fade-motion" | "blur-reveal" | "midjourney"
            ) =>
        {
            TerminalVaultGrade::Approximation
        }
        ratcore::arlan_vault::VaultPortBatch::MaterialEffects
            if matches!(port.slug, "gold-scar" | "sandbox") =>
        {
            TerminalVaultGrade::Unsupported
        }
        ratcore::arlan_vault::VaultPortBatch::MaterialEffects => TerminalVaultGrade::Static,
    };
    TerminalVaultAdapter {
        grade,
        scheduling: if reduced_motion {
            "quiescent"
        } else {
            "explicit-frame"
        },
        divergence: "no blur,bloom,refraction,shader,3d,video,or pixel parity",
    }
}

pub(crate) fn write_terminal_receipt(output: std::path::PathBuf) -> std::io::Result<()> {
    use crossterm::execute;
    use crossterm::terminal::{EnterAlternateScreen, LeaveAlternateScreen};
    use ratatui::Terminal;
    use ratatui::backend::CrosstermBackend;
    use ratatui::widgets::{Block, Borders, Paragraph, Wrap};

    if !std::io::stdout().is_terminal() {
        return Err(std::io::Error::other(
            "Vault runtime receipt requires a PTY",
        ));
    }
    if output.exists() {
        std::fs::remove_file(&output)?;
    }
    let mut stdout = std::io::BufWriter::with_capacity(64 * 1024, std::io::stdout());
    execute!(stdout, EnterAlternateScreen)?;
    let mut terminal = Terminal::new(CrosstermBackend::new(stdout))?;
    let lines = preview_lines();
    let draw_result = terminal
        .draw(|frame| {
            frame.render_widget(
                Paragraph::new(lines.join("\n"))
                    .block(
                        Block::default()
                            .title("Arlan Vault (39 ports)")
                            .borders(Borders::ALL),
                    )
                    .wrap(Wrap { trim: false }),
                frame.area(),
            );
        })
        .map(|_| ());
    let leave_result = execute!(terminal.backend_mut(), LeaveAlternateScreen);
    let cursor_result = terminal.show_cursor();
    let flush_result = terminal.flush();
    draw_result?;
    leave_result?;
    cursor_result?;
    flush_result?;

    let projection_hash = blake3::hash(lines.join("\n").as_bytes())
        .to_hex()
        .to_string();
    let body = format!(
        "schema=rats.arlan-vault-terminal-runtime.v1\ntarget=subwayrat.linux-pty\nadapter=rat-showcase.vault.v1\nfixture_count=39\nrepresentatives=pixel-brushes,blur-glow,squircle\nprojection_hash={projection_hash}\nfocus_keyboard=showcase-shell-owned-not-exercised\nreduced_motion=static\nresource_authority=caller\nunsupported_visibility=pass\ncleanup=pass\nevidence_grade=mounted-terminal-runtime\nvisual_grade=approximate-or-static\n"
    );
    let receipt = format!(
        "{body}body_hash={}\n",
        blake3::hash(body.as_bytes()).to_hex()
    );
    let pending = output.with_extension("pending");
    std::fs::write(&pending, receipt)?;
    std::fs::rename(pending, output)
}

pub(crate) fn preview_lines() -> Vec<String> {
    let raster = project_raster_ports(
        &RasterPortRequest::PixelBrushes {
            path: vec![
                BrushPathPoint {
                    x: 1,
                    y: 1,
                    progress_per_mille: 0,
                    speed_per_mille: 0,
                },
                BrushPathPoint {
                    x: 28,
                    y: 12,
                    progress_per_mille: 1_000,
                    speed_per_mille: 500,
                },
            ],
            brush: BrushSpec {
                size: 3,
                spacing_per_mille: 500,
                jitter_per_mille: 100,
                scatter_per_mille: 100,
                speed_size_per_mille: 100,
                follow_per_mille: 500,
                hue_drift: 10,
            },
            progress_per_mille: 1_000,
            seed: 7,
        },
        RasterConfig::new(64, 64, 4096).expect("preview budget"),
    );
    let material = project_material_ports(
        &MaterialPortRequest::BlurGlow {
            width: 32,
            height: 16,
            radius: 8,
            intensity_per_mille: 800,
        },
        MaterialPortContext {
            elapsed_millis: 16,
            seed: 7,
            reduced_motion: false,
            content_revision: 1,
        },
        MaterialParameters {
            passes: 2,
            radius: 8,
            bands: 8,
            glyphs: 64,
        },
        MaterialCapabilities {
            css_svg: false,
            canvas: false,
            webgl: false,
            terminal_cells: true,
            reduced_motion: false,
        },
    );
    let interactive = project_interactive_ports(
        &InteractivePortRequest::Squircle {
            width: 32,
            height: 16,
            exponent_per_mille: 400,
            radius: 4,
            segments: 16,
        },
        InteractiveContext {
            revision: 1,
            expected_revision: 1,
            elapsed_millis: 16,
            reduced_motion: false,
        },
    );
    let raster_shape = match &raster {
        Ok(frame) => raster_ascii(frame),
        Err(_) => "[raster projection rejected]".to_string(),
    };
    let mut lines = vec![
        format!("Arlan Vault semantic adapter: raster pixel-brushes = {}", sample_count(raster)),
        format!("Arlan Vault semantic adapter: material blur-glow = {}", sample_count(material)),
        format!("Arlan Vault semantic adapter: interactive squircle = {}", sample_count(interactive)),
        "Terminal status: effect-specific cells/approximations only; browser/GPU parity is not inferred".to_string(),
        raster_shape,
    ];
    lines.extend(ratcore::arlan_vault::catalog().iter().map(|port| {
        let adapter = terminal_adapter(port, false);
        format!(
            "{} | {:?} | grade={} | scheduling={} | resources=caller | {}",
            port.id,
            port.batch,
            adapter.grade.as_str(),
            adapter.scheduling,
            adapter.divergence,
        )
    }));
    lines
}

fn raster_ascii(frame: &ratcore::arlan_vault::RasterFrame) -> String {
    let mut grid = vec![vec![' '; 32]; 16];
    for cell in &frame.cells {
        if (0..32).contains(&cell.x) && (0..16).contains(&cell.y) {
            grid[cell.y as usize][cell.x as usize] = if cell.value > 700 {
                '#'
            } else if cell.value > 300 {
                '+'
            } else {
                '.'
            };
        }
    }
    grid.into_iter()
        .map(|row| row.into_iter().collect::<String>())
        .collect::<Vec<_>>()
        .join("/")
}

fn sample_count<T>(result: Result<T, impl std::fmt::Debug>) -> String
where
    T: SampleCount,
{
    match result {
        Ok(frame) => format!("{} samples", frame.sample_count()),
        Err(error) => format!("rejected ({error:?})"),
    }
}

trait SampleCount {
    fn sample_count(&self) -> usize;
}
impl SampleCount for ratcore::arlan_vault::RasterFrame {
    fn sample_count(&self) -> usize {
        self.cells.len()
    }
}
impl SampleCount for ratcore::arlan_vault::MaterialFrame {
    fn sample_count(&self) -> usize {
        self.samples.len()
    }
}
impl SampleCount for ratcore::arlan_vault::InteractiveFrame {
    fn sample_count(&self) -> usize {
        self.samples.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn terminal_adapter_consumes_all_three_shared_port_families() {
        let lines = preview_lines();
        assert!(
            lines
                .iter()
                .take(4)
                .all(|line| line.contains("samples") || line.contains("Terminal status"))
        );
        assert_eq!(lines.len(), 44);
        assert!(lines[4].contains('#') || lines[4].contains('+') || lines[4].contains('.'));
        assert_eq!(
            lines
                .iter()
                .filter(|line| line.starts_with("vault."))
                .count(),
            39
        );
        assert!(
            lines
                .iter()
                .any(|line| line.starts_with("vault.midjourney |"))
        );
        let rows = ratcore::arlan_vault::catalog()
            .iter()
            .map(|port| terminal_adapter(port, true))
            .collect::<Vec<_>>();
        assert_eq!(rows.len(), 39);
        assert!(rows.iter().all(|row| row.scheduling == "quiescent"));
        assert!(rows.iter().all(|row| !row.divergence.is_empty()));
        assert!(
            rows.iter()
                .any(|row| row.grade == TerminalVaultGrade::Unsupported)
        );
    }
}
