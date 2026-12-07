//! Checked Kitty image lifecycle: caller-owned IDs, delete/replace, quiet
//! responses, and opt-in Unicode placeholders.
//!
//! Allocation state is plain caller-owned data. Nothing here reads a terminal,
//! process environment, or ambient writer; the caller prepares complete
//! bounded bytes and then supplies an explicit writer.

use base64::Engine as _;
use std::fmt::Write as _;

/// Kitty quiet level that suppresses both OK and error responses.
pub const KITTY_QUIET_ALL: u8 = 2;
/// Maximum row or column value addressable by a Unicode placeholder.
pub const KITTY_PLACEHOLDER_MAX_CELLS: u16 = 255;

const KITTY_IMAGE_FORMAT_PNG: u8 = 100;
const KITTY_IMAGE_FORMAT_RGBA: u8 = 32;
const RGB_CHANNEL_MASK: u32 = 0x00FF_FFFF;
const RGB_SHIFT_GREEN: u32 = 8;
const RGB_SHIFT_BLUE: u32 = 16;
const RGB_SHIFT_HIGH_BYTE: u32 = 24;
const RGB_HIGH_BYTE_MASK: u32 = 0xFF;
const BYTE_MASK: u32 = 0xFF;

/// Combining marks used by Kitty Unicode placeholders, indexed by a cell
/// coordinate or by the most significant image-id byte.
///
/// Derived from the published `rowcolumn-diacritics.txt` table.
const KITTY_ROW_COLUMN_DIACRITICS: [u32; 256] = [
    0x0305, 0x030D, 0x030E, 0x0310, 0x0312, 0x033D, 0x033E, 0x033F, 0x0346, 0x034A, 0x034B, 0x034C,
    0x0350, 0x0351, 0x0352, 0x0357, 0x035B, 0x0363, 0x0364, 0x0365, 0x0366, 0x0367, 0x0368, 0x0369,
    0x036A, 0x036B, 0x036C, 0x036D, 0x036E, 0x036F, 0x0483, 0x0484, 0x0485, 0x0486, 0x0487, 0x0592,
    0x0593, 0x0594, 0x0595, 0x0597, 0x0598, 0x0599, 0x059C, 0x059D, 0x059E, 0x059F, 0x05A0, 0x05A1,
    0x05A8, 0x05A9, 0x05AB, 0x05AC, 0x05AF, 0x05C4, 0x0610, 0x0611, 0x0612, 0x0613, 0x0614, 0x0615,
    0x0616, 0x0617, 0x0657, 0x0658, 0x0659, 0x065A, 0x065B, 0x065D, 0x065E, 0x06D6, 0x06D7, 0x06D8,
    0x06D9, 0x06DA, 0x06DB, 0x06DC, 0x06DF, 0x06E0, 0x06E1, 0x06E2, 0x06E4, 0x06E7, 0x06E8, 0x06EB,
    0x06EC, 0x0730, 0x0732, 0x0733, 0x0735, 0x0736, 0x073A, 0x073D, 0x073F, 0x0740, 0x0741, 0x0743,
    0x0745, 0x0747, 0x0749, 0x074A, 0x07EB, 0x07EC, 0x07ED, 0x07EE, 0x07EF, 0x07F0, 0x07F1, 0x07F3,
    0x0816, 0x0817, 0x0818, 0x0819, 0x081B, 0x081C, 0x081D, 0x081E, 0x081F, 0x0820, 0x0821, 0x0822,
    0x0823, 0x0825, 0x0826, 0x0827, 0x0829, 0x082A, 0x082B, 0x082C, 0x082D, 0x0951, 0x0953, 0x0954,
    0x0F82, 0x0F83, 0x0F86, 0x0F87, 0x135D, 0x135E, 0x135F, 0x17DD, 0x193A, 0x1A17, 0x1A75, 0x1A76,
    0x1A77, 0x1A78, 0x1A79, 0x1A7A, 0x1A7B, 0x1A7C, 0x1B6B, 0x1B6D, 0x1B6E, 0x1B6F, 0x1B70, 0x1B71,
    0x1B72, 0x1B73, 0x1CD0, 0x1CD1, 0x1CD2, 0x1CDA, 0x1CDB, 0x1CE0, 0x1DC0, 0x1DC1, 0x1DC3, 0x1DC4,
    0x1DC5, 0x1DC6, 0x1DC7, 0x1DC8, 0x1DC9, 0x1DCB, 0x1DCC, 0x1DD1, 0x1DD2, 0x1DD3, 0x1DD4, 0x1DD5,
    0x1DD6, 0x1DD7, 0x1DD8, 0x1DD9, 0x1DDA, 0x1DDB, 0x1DDC, 0x1DDD, 0x1DDE, 0x1DDF, 0x1DE0, 0x1DE1,
    0x1DE2, 0x1DE3, 0x1DE4, 0x1DE5, 0x1DE6, 0x1DFE, 0x20D0, 0x20D1, 0x20D4, 0x20D5, 0x20D6, 0x20D7,
    0x20DB, 0x20DC, 0x20E1, 0x20E7, 0x20E9, 0x20F0, 0x2CEF, 0x2CF0, 0x2CF1, 0x2DE0, 0x2DE1, 0x2DE2,
    0x2DE3, 0x2DE4, 0x2DE5, 0x2DE6, 0x2DE7, 0x2DE8, 0x2DE9, 0x2DEA, 0x2DEB, 0x2DEC, 0x2DED, 0x2DEE,
    0x2DEF, 0x2DF0, 0x2DF1, 0x2DF2, 0x2DF3, 0x2DF4, 0x2DF5, 0x2DF6, 0x2DF7, 0x2DF8, 0x2DF9, 0x2DFA,
    0x2DFB, 0x2DFC, 0x2DFD, 0x2DFE, 0x2DFF, 0xA66F, 0xA67C, 0xA67D, 0xA6F0, 0xA6F1, 0xA8E0, 0xA8E1,
    0xA8E2, 0xA8E3, 0xA8E4, 0xA8E5,
];

/// A non-zero Kitty image id.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct KittyImageId(u32);

impl KittyImageId {
    /// Creates a checked image id. Zero is not an image id in the protocol.
    pub fn try_new(value: u32) -> Result<Self, crate::TerminalImageError> {
        if value == 0 {
            Err(invalid_request())
        } else {
            Ok(Self(value))
        }
    }

    /// Returns the protocol value.
    #[must_use]
    pub const fn get(self) -> u32 {
        self.0
    }
}

/// A non-zero Kitty placement id.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct KittyPlacementId(u32);

impl KittyPlacementId {
    /// Creates a checked placement id. Zero means "choose a placement" and is
    /// therefore not accepted by this lifecycle.
    pub fn try_new(value: u32) -> Result<Self, crate::TerminalImageError> {
        if value == 0 {
            Err(invalid_request())
        } else {
            Ok(Self(value))
        }
    }

    /// Returns the protocol value.
    #[must_use]
    pub const fn get(self) -> u32 {
        self.0
    }
}

/// The image/placement pair this lifecycle owns.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct KittyImageKey {
    image: KittyImageId,
    placement: KittyPlacementId,
}

impl KittyImageKey {
    /// Creates a checked key.
    pub fn try_new(image: u32, placement: u32) -> Result<Self, crate::TerminalImageError> {
        Ok(Self {
            image: KittyImageId::try_new(image)?,
            placement: KittyPlacementId::try_new(placement)?,
        })
    }

    /// Returns the image id.
    #[must_use]
    pub const fn image(self) -> KittyImageId {
        self.image
    }

    /// Returns the placement id.
    #[must_use]
    pub const fn placement(self) -> KittyPlacementId {
        self.placement
    }
}

/// Bounded monotonic ID allocation owned by the caller.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KittyIdAllocator {
    next: u32,
    limit: u32,
}

impl KittyIdAllocator {
    /// Creates an allocator whose ids stay within `1..=limit`.
    pub fn try_new(limit: u32) -> Result<Self, crate::TerminalImageError> {
        if limit == 0 {
            Err(invalid_request())
        } else {
            Ok(Self { next: 1, limit })
        }
    }

    /// Returns one unused key, or `None` when the bounded range is exhausted.
    pub fn allocate(&mut self) -> Option<KittyImageKey> {
        if self.next > self.limit {
            return None;
        }
        let value = self.next;
        self.next = self.next.checked_add(1)?;
        Some(KittyImageKey {
            image: KittyImageId(value),
            placement: KittyPlacementId(value),
        })
    }

    /// Returns the inclusive upper bound.
    #[must_use]
    pub const fn limit(self) -> u32 {
        self.limit
    }
}

/// A non-empty cell rectangle for the image placement.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KittyPlacement {
    columns: crate::TerminalCellWidth,
    rows: crate::TerminalCellHeight,
}

impl KittyPlacement {
    /// Creates a checked non-empty placement.
    pub fn try_new(columns: u16, rows: u16) -> Result<Self, crate::TerminalImageError> {
        if columns == 0 || rows == 0 {
            return Err(invalid_request());
        }
        Ok(Self {
            columns: crate::TerminalCellWidth::new(columns),
            rows: crate::TerminalCellHeight::new(rows),
        })
    }

    /// Returns the column count.
    #[must_use]
    pub const fn columns(self) -> crate::TerminalCellWidth {
        self.columns
    }

    /// Returns the row count.
    #[must_use]
    pub const fn rows(self) -> crate::TerminalCellHeight {
        self.rows
    }
}

/// Image payload admitted by the Kitty lifecycle.
#[derive(Debug, Clone, Copy)]
pub enum KittyImageSource<'a> {
    /// An encoded PNG/JPEG/GIF/WebP payload transmitted as `f=100`.
    Encoded(&'a [u8]),
    /// Raw RGBA8 pixels transmitted as `f=32`.
    Rgba8 {
        /// Raw RGBA bytes, four per pixel.
        bytes: &'a [u8],
        /// Source width in pixels.
        width: u32,
        /// Source height in pixels.
        height: u32,
    },
}

/// Checked transmit input.
#[derive(Debug, Clone, Copy)]
pub struct KittyTransmitRequest<'a> {
    /// Caller-owned image/placement identity.
    pub key: KittyImageKey,
    /// Displayed cell rectangle.
    pub placement: KittyPlacement,
    /// Admitted payload.
    pub source: KittyImageSource<'a>,
    /// Create a virtual placement for Unicode placeholders.
    pub unicode_placeholder: bool,
}

/// Commands emitted by this lifecycle.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KittyCommandKind {
    /// Transmit and display an image.
    Transmit,
    /// Re-place an already transmitted image.
    Place,
    /// Delete one placement but keep image data.
    DeletePlacement,
    /// Delete image data and all its placements.
    DeleteImage,
    /// Delete then retransmit and re-place.
    Replace,
    /// Delete image data for a caller-owned cleanup set.
    Cleanup,
    /// Transmit a virtual placement and emit Unicode placeholder text.
    UnicodePlaceholder,
}

/// Complete checked Kitty bytes before any external write.
#[derive(Clone, PartialEq, Eq)]
pub struct PreparedKittyImage {
    bytes: Vec<u8>,
    byte_count: u64,
    rows: crate::TerminalImageRows,
    kind: KittyCommandKind,
}

impl std::fmt::Debug for PreparedKittyImage {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("PreparedKittyImage")
            .field("kind", &self.kind)
            .field("rows", &self.rows)
            .field("prepared_bytes", &self.byte_count)
            .finish()
    }
}

impl PreparedKittyImage {
    /// Returns the command class.
    #[must_use]
    pub const fn kind(&self) -> KittyCommandKind {
        self.kind
    }

    /// Returns the rows the placement occupies.
    #[must_use]
    pub const fn rows(&self) -> crate::TerminalImageRows {
        self.rows
    }

    /// Returns the prepared byte count.
    #[must_use]
    pub const fn prepared_bytes(&self) -> u64 {
        self.byte_count
    }

    /// Borrows the complete prepared bytes.
    #[must_use]
    pub fn bytes(&self) -> &[u8] {
        &self.bytes
    }
}

/// Prepares a checked `a=T` transmit-and-display command with `q=2`.
pub fn prepare_kitty_transmit(
    request: KittyTransmitRequest<'_>,
    profile: &crate::TerminalImageLimits,
) -> Result<PreparedKittyImage, crate::TerminalImageError> {
    validate_request(request, profile)?;
    let mut staging = Staging::new();
    transmit(&mut staging, request, request.unicode_placeholder, profile)?;
    staging.finish(
        crate::TerminalImageRows::new(request.placement.rows().get()),
        KittyCommandKind::Transmit,
        profile,
    )
}

/// Re-places a transmitted image at a new cell rectangle with `a=p`.
///
/// Sending the same image and placement id again replaces the placement
/// without a delete/transmit round trip, which is the protocol's flicker-free
/// resize path.
pub fn prepare_kitty_place(
    key: KittyImageKey,
    placement: KittyPlacement,
    unicode_placeholder: bool,
    profile: &crate::TerminalImageLimits,
) -> Result<PreparedKittyImage, crate::TerminalImageError> {
    validate_placement(placement, profile)?;
    if unicode_placeholder {
        validate_placeholder_cells(placement)?;
    }
    let mut staging = Staging::new();
    let mut command = String::new();
    write!(
        command,
        "\x1b_Ga=p,q={KITTY_QUIET_ALL},i={},p={},c={},r={}",
        key.image.get(),
        key.placement.get(),
        placement.columns.get(),
        placement.rows.get()
    )
    .map_err(|_| preparation_failed())?;
    if unicode_placeholder {
        command.push_str(",U=1");
    }
    command.push_str("\x1b\\");
    staging.append(command.as_bytes(), profile)?;
    staging.finish(
        crate::TerminalImageRows::new(placement.rows().get()),
        KittyCommandKind::Place,
        profile,
    )
}

/// Deletes one placement while retaining image data.
pub fn prepare_kitty_delete_placement(
    key: KittyImageKey,
    profile: &crate::TerminalImageLimits,
) -> Result<PreparedKittyImage, crate::TerminalImageError> {
    let mut staging = Staging::new();
    let command = format!(
        "\x1b_Ga=d,d=i,q={KITTY_QUIET_ALL},i={},p={}\x1b\\",
        key.image.get(),
        key.placement.get()
    );
    staging.append(command.as_bytes(), profile)?;
    staging.finish(
        crate::TerminalImageRows::new(0),
        KittyCommandKind::DeletePlacement,
        profile,
    )
}

/// Deletes image data and every placement that referenced it.
pub fn prepare_kitty_delete_image(
    key: KittyImageKey,
    profile: &crate::TerminalImageLimits,
) -> Result<PreparedKittyImage, crate::TerminalImageError> {
    let mut staging = Staging::new();
    let command = format!(
        "\x1b_Ga=d,d=I,q={KITTY_QUIET_ALL},i={}\x1b\\",
        key.image.get()
    );
    staging.append(command.as_bytes(), profile)?;
    staging.finish(
        crate::TerminalImageRows::new(0),
        KittyCommandKind::DeleteImage,
        profile,
    )
}

/// Deletes a bounded caller-owned set of images for redraw or exit cleanup.
///
/// Duplicate image ids are emitted once; the caller owns the key set and
/// decides when cleanup is required.
pub fn prepare_kitty_cleanup(
    keys: &[KittyImageKey],
    profile: &crate::TerminalImageLimits,
) -> Result<PreparedKittyImage, crate::TerminalImageError> {
    let mut staging = Staging::new();
    let mut seen = Vec::new();
    for key in keys {
        if seen.contains(&key.image.get()) {
            continue;
        }
        seen.push(key.image.get());
        let command = format!(
            "\x1b_Ga=d,d=I,q={KITTY_QUIET_ALL},i={}\x1b\\",
            key.image.get()
        );
        staging.append(command.as_bytes(), profile)?;
    }
    staging.finish(
        crate::TerminalImageRows::new(0),
        KittyCommandKind::Cleanup,
        profile,
    )
}

/// Deletes the previous image data, then transmits and displays a replacement
/// under the same caller-owned key.
pub fn prepare_kitty_replace(
    request: KittyTransmitRequest<'_>,
    profile: &crate::TerminalImageLimits,
) -> Result<PreparedKittyImage, crate::TerminalImageError> {
    validate_request(request, profile)?;
    let mut staging = Staging::new();
    let delete = format!(
        "\x1b_Ga=d,d=I,q={KITTY_QUIET_ALL},i={}\x1b\\",
        request.key.image.get()
    );
    staging.append(delete.as_bytes(), profile)?;
    transmit(&mut staging, request, request.unicode_placeholder, profile)?;
    staging.finish(
        crate::TerminalImageRows::new(request.placement.rows().get()),
        KittyCommandKind::Replace,
        profile,
    )
}

/// Prepares a virtual placement (`U=1`) plus the placeholder text that displays
/// it. The text is emitted as normal Unicode cells with the image id in the
/// foreground colour, so host applications can move it like any other text.
pub fn prepare_kitty_unicode_placeholder(
    request: KittyTransmitRequest<'_>,
    profile: &crate::TerminalImageLimits,
) -> Result<PreparedKittyImage, crate::TerminalImageError> {
    validate_request(request, profile)?;
    validate_placeholder_cells(request.placement)?;
    let mut staging = Staging::new();
    // The foreground colour carries the image id and must be in effect
    // before the placeholder cells. Setting it before the transmit keeps
    // the first U+10EEEE cell adjacent to the APC.
    staging.append(placeholder_foreground(request.key)?.as_bytes(), profile)?;
    transmit(&mut staging, request, true, profile)?;
    staging.append(
        placeholder_cells(request.key, request.placement)?.as_bytes(),
        profile,
    )?;
    staging.finish(
        crate::TerminalImageRows::new(request.placement.rows().get()),
        KittyCommandKind::UnicodePlaceholder,
        profile,
    )
}

/// Writes complete prepared Kitty bytes through an explicit writer.
pub fn write_prepared_kitty_image(
    writer: &mut impl std::io::Write,
    prepared: &PreparedKittyImage,
) -> Result<crate::TerminalImageWriteOutcome, crate::TerminalImageWriteError> {
    crate::boundary::preparation::write_prepared_bytes(writer, &prepared.bytes, prepared.rows)
}

fn validate_request(
    request: KittyTransmitRequest<'_>,
    profile: &crate::TerminalImageLimits,
) -> Result<(), crate::TerminalImageError> {
    validate_placement(request.placement, profile)?;
    if !profile.admits_protocol(crate::ImageProtocol::Kitty) {
        return Err(crate::TerminalImageError::plain(
            crate::TerminalImageErrorCode::UnsupportedProtocol,
        ));
    }
    match request.source {
        KittyImageSource::Encoded(bytes) => validate_encoded_input(bytes, profile),
        KittyImageSource::Rgba8 {
            bytes,
            width,
            height,
        } => validate_rgba(bytes, width, height, profile),
    }
}

fn validate_encoded_input(
    bytes: &[u8],
    profile: &crate::TerminalImageLimits,
) -> Result<(), crate::TerminalImageError> {
    if bytes.is_empty() {
        return Err(crate::TerminalImageError::plain(
            crate::TerminalImageErrorCode::EmptyInput,
        ));
    }
    let encoded = u64::try_from(bytes.len()).map_err(|_| oversized_input())?;
    let allowed = crate::boundary::limits::values(profile).max_encoded_bytes;
    if encoded > allowed {
        return Err(crate::TerminalImageError::measured(
            crate::TerminalImageErrorCode::OversizedInput,
            crate::TerminalImageLimitClass::EncodedBytes,
            encoded,
            allowed,
        ));
    }
    crate::boundary::inspect::source(bytes, profile)?;
    Ok(())
}

fn validate_rgba(
    bytes: &[u8],
    width: u32,
    height: u32,
    profile: &crate::TerminalImageLimits,
) -> Result<(), crate::TerminalImageError> {
    let values = crate::boundary::limits::values(profile);
    if width == 0 || height == 0 {
        return Err(invalid_request());
    }
    if width > values.max_source_width {
        return Err(measured_limit(
            crate::TerminalImageLimitClass::SourceWidth,
            u64::from(width),
            u64::from(values.max_source_width),
        ));
    }
    if height > values.max_source_height {
        return Err(measured_limit(
            crate::TerminalImageLimitClass::SourceHeight,
            u64::from(height),
            u64::from(values.max_source_height),
        ));
    }
    let pixels = u64::from(width)
        .checked_mul(u64::from(height))
        .ok_or_else(invalid_request)?;
    if pixels > values.max_source_pixels {
        return Err(measured_limit(
            crate::TerminalImageLimitClass::SourcePixels,
            pixels,
            values.max_source_pixels,
        ));
    }
    let expected = pixels
        .checked_mul(crate::RGBA_BYTES_PER_PIXEL)
        .ok_or_else(invalid_request)?;
    let observed = u64::try_from(bytes.len()).map_err(|_| invalid_request())?;
    if observed != expected {
        return Err(crate::TerminalImageError::measured(
            crate::TerminalImageErrorCode::InvalidRequest,
            crate::TerminalImageLimitClass::DecodedBytes,
            observed,
            expected,
        ));
    }
    if observed > values.max_decoded_bytes {
        return Err(measured_limit(
            crate::TerminalImageLimitClass::DecodedBytes,
            observed,
            values.max_decoded_bytes,
        ));
    }
    Ok(())
}

fn validate_placement(
    placement: KittyPlacement,
    profile: &crate::TerminalImageLimits,
) -> Result<(), crate::TerminalImageError> {
    let values = crate::boundary::limits::values(profile);
    let columns = u64::from(placement.columns.get());
    let rows = u64::from(placement.rows.get());
    if columns > u64::from(values.max_terminal_width) {
        return Err(measured_limit(
            crate::TerminalImageLimitClass::TerminalWidth,
            columns,
            u64::from(values.max_terminal_width),
        ));
    }
    if rows > u64::from(values.max_terminal_height) {
        return Err(measured_limit(
            crate::TerminalImageLimitClass::TerminalHeight,
            rows,
            u64::from(values.max_terminal_height),
        ));
    }
    let cells = columns.checked_mul(rows).ok_or_else(invalid_request)?;
    if cells > values.max_terminal_cells {
        return Err(measured_limit(
            crate::TerminalImageLimitClass::TerminalCells,
            cells,
            values.max_terminal_cells,
        ));
    }
    Ok(())
}

fn validate_placeholder_cells(placement: KittyPlacement) -> Result<(), crate::TerminalImageError> {
    if placement.columns.get() > KITTY_PLACEHOLDER_MAX_CELLS {
        return Err(measured_limit(
            crate::TerminalImageLimitClass::TerminalWidth,
            u64::from(placement.columns.get()),
            u64::from(KITTY_PLACEHOLDER_MAX_CELLS),
        ));
    }
    if placement.rows.get() > KITTY_PLACEHOLDER_MAX_CELLS {
        return Err(measured_limit(
            crate::TerminalImageLimitClass::TerminalHeight,
            u64::from(placement.rows.get()),
            u64::from(KITTY_PLACEHOLDER_MAX_CELLS),
        ));
    }
    Ok(())
}

fn transmit(
    staging: &mut Staging,
    request: KittyTransmitRequest<'_>,
    unicode_placeholder: bool,
    profile: &crate::TerminalImageLimits,
) -> Result<(), crate::TerminalImageError> {
    let (payload, format, dimensions) = match request.source {
        KittyImageSource::Encoded(bytes) => (bytes, KITTY_IMAGE_FORMAT_PNG, None),
        KittyImageSource::Rgba8 {
            bytes,
            width,
            height,
        } => (bytes, KITTY_IMAGE_FORMAT_RGBA, Some((width, height))),
    };
    let encoded = base64::engine::general_purpose::STANDARD.encode(payload);
    let chunk_count = encoded.len().div_ceil(crate::KITTY_CHUNK_BYTES);
    let chunk_count_u64 = u64::try_from(chunk_count).map_err(|_| output_budget())?;
    let values = crate::boundary::limits::values(profile);
    if chunk_count_u64 > values.max_chunks {
        return Err(crate::TerminalImageError::measured(
            crate::TerminalImageErrorCode::OutputBudgetExceeded,
            crate::TerminalImageLimitClass::Chunks,
            chunk_count_u64,
            values.max_chunks,
        ));
    }
    for (chunk_index, chunk) in encoded
        .as_bytes()
        .chunks(crate::KITTY_CHUNK_BYTES)
        .enumerate()
    {
        let next_chunk = chunk_index.saturating_add(1);
        let more = if next_chunk < chunk_count {
            crate::KITTY_MAY_CONTINUE
        } else {
            crate::KITTY_FINAL_CHUNK
        };
        let mut header = String::new();
        if chunk_index == 0 {
            write!(
                header,
                "\x1b_Ga=T,q={KITTY_QUIET_ALL},i={},p={},f={format}",
                request.key.image.get(),
                request.key.placement.get()
            )
            .map_err(|_| preparation_failed())?;
            if let Some((width, height)) = dimensions {
                write!(header, ",s={width},v={height}").map_err(|_| preparation_failed())?;
            }
            write!(
                header,
                ",c={},r={}",
                request.placement.columns.get(),
                request.placement.rows.get()
            )
            .map_err(|_| preparation_failed())?;
            if unicode_placeholder {
                header.push_str(",U=1");
            }
            write!(header, ",m={more};").map_err(|_| preparation_failed())?;
        } else {
            write!(header, "\x1b_Gm={more};").map_err(|_| preparation_failed())?;
        }
        staging.append(header.as_bytes(), profile)?;
        staging.append(chunk, profile)?;
        staging.append(b"\x1b\\", profile)?;
    }
    // A virtual placement (`U=1`) is not displayed and does not advance the
    // cursor. The placeholder cells that follow must start in the cursor
    // cell, so no line break may separate the command from that text.
    if !unicode_placeholder {
        staging.append(b"\n", profile)?;
    }
    Ok(())
}

fn placeholder_foreground(key: KittyImageKey) -> Result<String, crate::TerminalImageError> {
    let id = key.image.get();
    let low = id & RGB_CHANNEL_MASK;
    let mut text = String::new();
    write!(
        text,
        "\x1b[38;2;{};{};{}m",
        low & BYTE_MASK,
        (low >> RGB_SHIFT_GREEN) & BYTE_MASK,
        (low >> RGB_SHIFT_BLUE) & BYTE_MASK
    )
    .map_err(|_| preparation_failed())?;
    Ok(text)
}

fn placeholder_cells(
    key: KittyImageKey,
    placement: KittyPlacement,
) -> Result<String, crate::TerminalImageError> {
    let id = key.image.get();
    let high = (id >> RGB_SHIFT_HIGH_BYTE) & RGB_HIGH_BYTE_MASK;
    let mut text = String::new();
    for row in 0..placement.rows.get() {
        for column in 0..placement.columns.get() {
            text.push('\u{10EEEE}');
            push_diacritic(&mut text, row)?;
            push_diacritic(&mut text, column)?;
            if high != 0 {
                let high_value = u16::try_from(high).unwrap_or(0);
                push_diacritic(&mut text, high_value)?;
            }
        }
        if row.saturating_add(1) < placement.rows.get() {
            text.push_str("\r\n");
        }
    }
    text.push_str("\x1b[39m");
    Ok(text)
}

fn push_diacritic(text: &mut String, value: u16) -> Result<(), crate::TerminalImageError> {
    let index = usize::from(value);
    let codepoint = KITTY_ROW_COLUMN_DIACRITICS
        .get(index)
        .copied()
        .ok_or_else(invalid_request)?;
    let character = char::from_u32(codepoint).ok_or_else(preparation_failed)?;
    text.push(character);
    Ok(())
}

struct Staging {
    bytes: Vec<u8>,
}

impl Staging {
    const fn new() -> Self {
        Self { bytes: Vec::new() }
    }

    fn append(
        &mut self,
        bytes: &[u8],
        profile: &crate::TerminalImageLimits,
    ) -> Result<(), crate::TerminalImageError> {
        let next = self
            .bytes
            .len()
            .checked_add(bytes.len())
            .ok_or_else(output_budget)?;
        crate::boundary::limits::check_output(next, profile)?;
        self.bytes.extend_from_slice(bytes);
        Ok(())
    }

    fn finish(
        self,
        rows: crate::TerminalImageRows,
        kind: KittyCommandKind,
        profile: &crate::TerminalImageLimits,
    ) -> Result<PreparedKittyImage, crate::TerminalImageError> {
        crate::boundary::limits::check_output(self.bytes.len(), profile)?;
        let byte_count = u64::try_from(self.bytes.len()).map_err(|_| output_budget())?;
        Ok(PreparedKittyImage {
            bytes: self.bytes,
            byte_count,
            rows,
            kind,
        })
    }
}

const fn invalid_request() -> crate::TerminalImageError {
    crate::TerminalImageError::plain(crate::TerminalImageErrorCode::InvalidRequest)
}

const fn output_budget() -> crate::TerminalImageError {
    crate::TerminalImageError::plain(crate::TerminalImageErrorCode::OutputBudgetExceeded)
}

const fn preparation_failed() -> crate::TerminalImageError {
    crate::TerminalImageError::plain(crate::TerminalImageErrorCode::PreparationFailed)
}

const fn oversized_input() -> crate::TerminalImageError {
    crate::TerminalImageError::plain(crate::TerminalImageErrorCode::OversizedInput)
}

const fn measured_limit(
    limit: crate::TerminalImageLimitClass,
    observed: u64,
    allowed: u64,
) -> crate::TerminalImageError {
    crate::TerminalImageError::measured(
        crate::TerminalImageErrorCode::InvalidRequest,
        limit,
        observed,
        allowed,
    )
}
