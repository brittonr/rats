pub fn prepare_terminal_image(
    request: super::CheckedTerminalImageRequest<'_>,
    profile: &super::TerminalImageLimits,
) -> Result<super::PreparedTerminalImage, super::TerminalImageError> {
    validate_request(request, profile)?;
    debug_assert!(!request.data.is_empty());
    debug_assert!(profile.values.max_prepared_bytes > 0);
    if request.protocol == crate::ImageProtocol::None {
        return crate::placeholder::prepare(request.data, profile);
    }
    let source = super::inspect::source(request.data, profile)?;
    let (bytes, rows) = match request.protocol {
        crate::ImageProtocol::Kitty => {
            crate::kitty::prepare(request.data, request.bounds, profile)?
        }
        crate::ImageProtocol::Iterm2 => {
            crate::kitty::prepare_iterm2(request.data, request.bounds, profile)?
        }
        crate::ImageProtocol::Sixel => {
            crate::sixel::prepare(request.data, request.bounds, profile, source)?
        }
        crate::ImageProtocol::None => return crate::placeholder::prepare(request.data, profile),
    };
    super::limits::check_output(bytes.len(), profile)?;
    let byte_count = u64::try_from(bytes.len()).map_err(|_| output_budget())?;
    Ok(super::PreparedTerminalImage {
        protocol: request.protocol,
        rows,
        source_format: Some(source.format),
        source_width: Some(source.width),
        source_height: Some(source.height),
        byte_count,
        bytes,
    })
}

pub fn write_prepared_terminal_image(
    writer: &mut impl std::io::Write,
    prepared: &super::PreparedTerminalImage,
) -> Result<super::TerminalImageWriteOutcome, super::TerminalImageWriteError> {
    debug_assert_eq!(
        u64::try_from(prepared.bytes.len()).ok(),
        Some(prepared.byte_count)
    );
    debug_assert!(prepared.byte_count <= 134_217_728);
    write_prepared_bytes(writer, &prepared.bytes, prepared.rows)
}

pub(crate) fn write_prepared_bytes(
    writer: &mut impl std::io::Write,
    bytes: &[u8],
    rows: crate::TerminalImageRows,
) -> Result<super::TerminalImageWriteOutcome, super::TerminalImageWriteError> {
    let mut written = 0usize;
    let mut written_bytes = 0u64;
    while written < bytes.len() {
        match writer.write(&bytes[written..]) {
            Ok(0) => return Err(write_error(written_bytes)),
            Ok(count) => {
                written = written.saturating_add(count);
                let count_bytes = u64::try_from(count).map_err(|_| write_error(written_bytes))?;
                written_bytes = written_bytes
                    .checked_add(count_bytes)
                    .ok_or_else(|| write_error(written_bytes))?;
            }
            Err(error) if error.kind() == std::io::ErrorKind::Interrupted => continue,
            Err(_) => return Err(write_error(written_bytes)),
        }
    }
    if writer.flush().is_err() {
        return Err(write_error(written_bytes));
    }
    Ok(super::TerminalImageWriteOutcome {
        rows,
        bytes_written: written_bytes,
    })
}
const fn write_error(bytes_written: u64) -> super::TerminalImageWriteError {
    super::TerminalImageWriteError {
        code: super::TerminalImageErrorCode::WriterFailed,
        bytes_written,
    }
}

fn validate_request(
    request: super::CheckedTerminalImageRequest<'_>,
    profile: &super::TerminalImageLimits,
) -> Result<(), super::TerminalImageError> {
    debug_assert!(profile.values.max_encoded_bytes > 0);
    debug_assert!(profile.values.max_terminal_cells > 0);
    if request.data.is_empty() {
        return Err(super::TerminalImageError::plain(
            super::TerminalImageErrorCode::EmptyInput,
        ));
    }
    let encoded_bytes = u64::try_from(request.data.len()).map_err(|_| oversized_input())?;
    if encoded_bytes > profile.values.max_encoded_bytes {
        return Err(super::TerminalImageError::measured(
            super::TerminalImageErrorCode::OversizedInput,
            super::TerminalImageLimitClass::EncodedBytes,
            encoded_bytes,
            profile.values.max_encoded_bytes,
        ));
    }
    if !profile.admits_protocol(request.protocol) {
        return Err(super::TerminalImageError::plain(
            super::TerminalImageErrorCode::UnsupportedProtocol,
        ));
    }
    validate_terminal_bounds(request.bounds, profile)
}
fn validate_terminal_bounds(
    bounds: crate::TerminalImageBounds,
    profile: &super::TerminalImageLimits,
) -> Result<(), super::TerminalImageError> {
    debug_assert!(profile.values.max_terminal_width > 0);
    debug_assert!(profile.values.max_terminal_height > 0);
    let width = bounds.max_width.get();
    let height = bounds.max_height.get();
    if width == 0 || height == 0 {
        return Err(invalid_request());
    }
    request_over(
        LimitMeasure {
            observed: u64::from(width),
            allowed: u64::from(profile.values.max_terminal_width),
        },
        super::TerminalImageLimitClass::TerminalWidth,
    )?;
    request_over(
        LimitMeasure {
            observed: u64::from(height),
            allowed: u64::from(profile.values.max_terminal_height),
        },
        super::TerminalImageLimitClass::TerminalHeight,
    )?;
    let cells = u64::from(width)
        .checked_mul(u64::from(height))
        .ok_or_else(invalid_request)?;
    request_over(
        LimitMeasure {
            observed: cells,
            allowed: profile.values.max_terminal_cells,
        },
        super::TerminalImageLimitClass::TerminalCells,
    )
}
#[derive(Debug, Clone, Copy)]
struct LimitMeasure {
    observed: u64,
    allowed: u64,
}
fn request_over(
    measure: LimitMeasure,
    class: super::TerminalImageLimitClass,
) -> Result<(), super::TerminalImageError> {
    if measure.observed > measure.allowed {
        Err(super::TerminalImageError::measured(
            super::TerminalImageErrorCode::InvalidRequest,
            class,
            measure.observed,
            measure.allowed,
        ))
    } else {
        Ok(())
    }
}
const fn output_budget() -> super::TerminalImageError {
    super::TerminalImageError::plain(super::TerminalImageErrorCode::OutputBudgetExceeded)
}
const fn oversized_input() -> super::TerminalImageError {
    super::TerminalImageError::plain(super::TerminalImageErrorCode::OversizedInput)
}
const fn invalid_request() -> super::TerminalImageError {
    super::TerminalImageError::plain(super::TerminalImageErrorCode::InvalidRequest)
}
