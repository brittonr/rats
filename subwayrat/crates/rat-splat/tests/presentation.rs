//! Checked `rat-image` presentation: protocol bytes, limits and fallback.

use rat_splat::{
    HalfBlockStyle, ImageProtocol, SplatFrame, SplatImageFallback, SplatImageOptions,
    SplatPresentation, SplatWidget, TerminalCellHeight, TerminalCellWidth, TerminalImageBounds,
    TerminalImageErrorCode, TerminalImageFormat, TerminalImageLimitClass, TerminalImageLimits,
    write_prepared_terminal_image,
};
use ratatui::Terminal;
use ratatui::backend::TestBackend;
use splat_core::fixture;

const CELL_WIDTH: u16 = 16;
const CELL_HEIGHT: u16 = 8;
/// Smaller than any encoded PNG frame, so the encoded-byte limit refuses it.
const REFUSED_ENCODED_BYTES: u64 = 64;

fn fixture_frame() -> SplatFrame {
    let scene = fixture::tiny_gaussians();
    let camera = splat_core::Camera::look_at([0.0, 0.0, 3.0], [0.0, 0.0, 0.0])
        .with_fov_y_degrees(50.0)
        .with_clip(0.1, 20.0);
    SplatFrame::render(&scene, &camera, CELL_WIDTH, CELL_HEIGHT).expect("renders")
}

fn bounds() -> TerminalImageBounds {
    TerminalImageBounds::new(
        TerminalCellWidth::new(CELL_WIDTH),
        TerminalCellHeight::new(CELL_HEIGHT),
    )
}

fn options(protocol: ImageProtocol) -> SplatImageOptions {
    SplatImageOptions::new(protocol, bounds(), TerminalImageLimits::conservative())
}

fn admitted_bytes(presentation: &SplatPresentation) -> Vec<u8> {
    let prepared = presentation.prepared().expect("checked protocol bytes");
    let mut bytes = Vec::new();
    write_prepared_terminal_image(&mut bytes, prepared).expect("writes prepared bytes");
    bytes
}

#[test]
fn kitty_iterm2_and_sixel_emit_checked_protocol_bytes() {
    let frame = fixture_frame();
    for (protocol, prefix, suffix, expected_rows) in [
        (
            ImageProtocol::Kitty,
            b"\x1b_Ga=T,f=100,m=0,c=16,r=8;".as_slice(),
            b"\x1b\\\n".as_slice(),
            CELL_HEIGHT,
        ),
        (
            ImageProtocol::Iterm2,
            b"\x1b]1337;File=inline=1;size=".as_slice(),
            b"\x07\n".as_slice(),
            CELL_WIDTH,
        ),
        (
            ImageProtocol::Sixel,
            b"\x1bP0;1;0q\"1;1;128;128".as_slice(),
            b"\x1b\\\n".as_slice(),
            CELL_HEIGHT,
        ),
    ] {
        let presentation = frame.present(&options(protocol));
        let prepared = presentation.prepared().expect("admitted protocol bytes");
        assert_eq!(prepared.protocol(), protocol);
        assert_eq!(prepared.source_dimensions(), Some((16, 16)));
        assert_eq!(prepared.rows().get(), expected_rows);
        let bytes = admitted_bytes(&presentation);
        assert!(
            bytes.starts_with(prefix),
            "{protocol:?} bytes did not start with the protocol header"
        );
        assert!(
            bytes.ends_with(suffix),
            "{protocol:?} bytes did not end with the protocol terminator"
        );
        assert_eq!(
            u64::try_from(bytes.len()).expect("bounded length"),
            prepared.prepared_bytes()
        );
        assert!(presentation.half_block().is_none());
        assert_eq!(
            frame.present(&options(protocol)),
            presentation,
            "presentation is deterministic for one frame and profile"
        );
    }
}

#[test]
fn terminal_without_image_protocol_falls_back_to_half_blocks() {
    let frame = fixture_frame();
    let presentation =
        frame.present(&options(ImageProtocol::None).with_half_block_style(HalfBlockStyle::Ansi256));
    assert_eq!(
        presentation.half_block(),
        Some((HalfBlockStyle::Ansi256, SplatImageFallback::NoProtocol))
    );
    assert!(presentation.prepared().is_none());

    let mut terminal = Terminal::new(TestBackend::new(CELL_WIDTH, CELL_HEIGHT)).expect("terminal");
    terminal
        .draw(|area| {
            area.render_widget(
                SplatWidget::new(frame.image()).with_style(HalfBlockStyle::Ansi256),
                area.area(),
            );
        })
        .expect("half-block fallback paints");
    assert!(
        terminal
            .backend()
            .buffer()
            .content()
            .iter()
            .any(|cell| cell.symbol() == "▀"),
        "the fallback still paints the completed frame"
    );
}

#[test]
fn refused_requests_fall_back_without_protocol_bytes() {
    let frame = fixture_frame();
    let mut values = TerminalImageLimits::conservative().values();
    values.max_encoded_bytes = REFUSED_ENCODED_BYTES;
    let limits =
        TerminalImageLimits::try_new(values, &[ImageProtocol::Kitty], &[TerminalImageFormat::Png])
            .expect("bounded profile");
    let presentation = frame.present(&SplatImageOptions::new(
        ImageProtocol::Kitty,
        bounds(),
        limits,
    ));
    assert!(presentation.prepared().is_none());
    match presentation.half_block().expect("fallback") {
        (HalfBlockStyle::TrueColor, SplatImageFallback::Rejected(error)) => {
            assert_eq!(error.code(), TerminalImageErrorCode::OversizedInput);
            assert_eq!(error.limit(), Some(TerminalImageLimitClass::EncodedBytes));
            assert_eq!(error.allowed(), Some(REFUSED_ENCODED_BYTES));
        }
        other => panic!("unexpected fallback: {other:?}"),
    }
}

#[test]
fn protocol_policy_refuses_unlisted_protocols() {
    let frame = fixture_frame();
    let limits = TerminalImageLimits::try_new(
        TerminalImageLimits::conservative().values(),
        &[ImageProtocol::Kitty],
        &[TerminalImageFormat::Png],
    )
    .expect("bounded profile");
    let presentation = frame.present(&SplatImageOptions::new(
        ImageProtocol::Sixel,
        bounds(),
        limits,
    ));
    assert!(presentation.prepared().is_none());
    match presentation.half_block().expect("fallback") {
        (_, SplatImageFallback::Rejected(error)) => {
            assert_eq!(error.code(), TerminalImageErrorCode::UnsupportedProtocol);
        }
        other => panic!("unexpected fallback: {other:?}"),
    }
}
