//! Checked terminal image presentation for a completed splat frame.
//!
//! [`SplatFrame::present`] PNG-encodes the frame once and hands it to
//! [`rat_image::prepare_terminal_image`], so the Kitty, iTerm2 and Sixel paths
//! carry the same bounded `rat-image` limits as every other terminal image.
//! The caller supplies the detected protocol and terminal bounds: a
//! [`ImageProtocol::None`] snapshot, an encoding failure, or a request the
//! checked boundary refuses returns the half-block fallback instead of
//! protocol bytes.

use rat_image::{
    CheckedTerminalImageRequest, ImageProtocol, PreparedTerminalImage, TerminalImageBounds,
    TerminalImageError, TerminalImageLimits, prepare_terminal_image,
};

use crate::{HalfBlockStyle, SplatFrame};

/// Why a completed frame paints half-block cells instead of protocol bytes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SplatImageFallback {
    /// The caller's terminal snapshot named no image protocol.
    NoProtocol,
    /// PNG encoding failed before the checked boundary was reached.
    EncodeFailed,
    /// The checked boundary refused the request; no bytes were produced.
    Rejected(TerminalImageError),
}

/// Terminal presentation chosen for one completed frame.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SplatPresentation {
    /// Checked protocol bytes prepared by `rat-image`.
    Image(PreparedTerminalImage),
    /// Half-block cells, with the reason the image path was not used.
    HalfBlock {
        /// Colour depth for the fallback painter.
        style: HalfBlockStyle,
        /// Why the image path declined the frame.
        fallback: SplatImageFallback,
    },
}

impl SplatPresentation {
    /// The prepared image when the frame takes the protocol path.
    #[must_use]
    pub const fn prepared(&self) -> Option<&PreparedTerminalImage> {
        match self {
            Self::Image(prepared) => Some(prepared),
            Self::HalfBlock { .. } => None,
        }
    }

    /// The fallback style and reason when the frame takes the half-block path.
    #[must_use]
    pub const fn half_block(&self) -> Option<(HalfBlockStyle, SplatImageFallback)> {
        match self {
            Self::Image(_) => None,
            Self::HalfBlock { style, fallback } => Some((*style, *fallback)),
        }
    }
}

/// Caller-owned terminal facts and limits for the image path.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SplatImageOptions {
    protocol: ImageProtocol,
    bounds: TerminalImageBounds,
    limits: TerminalImageLimits,
    half_block_style: HalfBlockStyle,
}

impl SplatImageOptions {
    /// Creates options for one detected protocol, cell bound, and limit profile.
    #[must_use]
    pub fn new(
        protocol: ImageProtocol,
        bounds: TerminalImageBounds,
        limits: TerminalImageLimits,
    ) -> Self {
        Self {
            protocol,
            bounds,
            limits,
            half_block_style: HalfBlockStyle::TrueColor,
        }
    }

    /// Selects the half-block colour depth used when the image path declines.
    #[must_use]
    pub fn with_half_block_style(mut self, style: HalfBlockStyle) -> Self {
        self.half_block_style = style;
        self
    }

    fn half_block(&self, fallback: SplatImageFallback) -> SplatPresentation {
        SplatPresentation::HalfBlock {
            style: self.half_block_style,
            fallback,
        }
    }
}

impl SplatFrame {
    /// Prepares this frame for the caller-selected terminal protocol.
    ///
    /// Kitty, iTerm2 and Sixel frames are PNG-encoded and admitted by
    /// [`rat_image::prepare_terminal_image`] under `options`' limits. A
    /// [`ImageProtocol::None`] protocol, an encoding failure, or a request the
    /// limits refuse returns [`SplatPresentation::HalfBlock`]; no protocol
    /// bytes are produced on that path.
    ///
    /// Encoding and preparation run here, in the update path, so the draw path
    /// only paints or writes the completed result.
    #[must_use]
    pub fn present(&self, options: &SplatImageOptions) -> SplatPresentation {
        if options.protocol == ImageProtocol::None {
            return options.half_block(SplatImageFallback::NoProtocol);
        }
        let Ok(png) = self.encode_png() else {
            return options.half_block(SplatImageFallback::EncodeFailed);
        };
        let request = CheckedTerminalImageRequest {
            data: &png,
            protocol: options.protocol,
            bounds: options.bounds,
        };
        match prepare_terminal_image(request, &options.limits) {
            Ok(prepared) => SplatPresentation::Image(prepared),
            Err(error) => options.half_block(SplatImageFallback::Rejected(error)),
        }
    }
}
