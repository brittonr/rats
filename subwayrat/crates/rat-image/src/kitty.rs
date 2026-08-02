use base64::Engine as _;
use std::fmt::Write as _;

pub(crate) fn prepare(
    data: &[u8],
    bounds: crate::TerminalImageBounds,
    profile: &crate::TerminalImageLimits,
) -> Result<(Vec<u8>, crate::TerminalImageRows), crate::TerminalImageError> {
    debug_assert!(!data.is_empty());
    debug_assert!(bounds.max_width.get() > 0);
    let encoded_len = base64_length(data.len())?;
    let chunk_count = encoded_len.div_ceil(crate::KITTY_CHUNK_BYTES);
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
    let encoded = base64::engine::general_purpose::STANDARD.encode(data);
    let mut output = StagedBytes::new();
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
                "\x1b_Ga=T,f=100,m={more},c={},r={};",
                bounds.max_width.get(),
                bounds.max_height.get()
            )
            .map_err(|_| preparation_failed())?;
        } else {
            write!(header, "\x1b_Gm={more};").map_err(|_| preparation_failed())?;
        }
        output.append(header.as_bytes(), profile)?;
        output.append(chunk, profile)?;
        output.append(b"\x1b\\", profile)?;
    }
    output.append(b"\n", profile)?;
    Ok((
        output.finish(),
        crate::TerminalImageRows::new(bounds.max_height.get()),
    ))
}

pub(crate) fn prepare_iterm2(
    data: &[u8],
    bounds: crate::TerminalImageBounds,
    profile: &crate::TerminalImageLimits,
) -> Result<(Vec<u8>, crate::TerminalImageRows), crate::TerminalImageError> {
    debug_assert!(!data.is_empty());
    debug_assert!(bounds.max_width.get() > 0);
    let encoded_len = base64_length(data.len())?;
    let mut header = String::new();
    write!(
        header,
        "\x1b]1337;File=inline=1;size={};width={}:",
        data.len(),
        bounds.max_width.get()
    )
    .map_err(|_| preparation_failed())?;
    let estimated = header
        .len()
        .checked_add(encoded_len)
        .and_then(|value| value.checked_add(2))
        .ok_or_else(output_budget)?;
    crate::boundary::limits::check_output(estimated, profile)?;
    let encoded = base64::engine::general_purpose::STANDARD.encode(data);
    let mut output = Vec::with_capacity(estimated);
    output.extend_from_slice(header.as_bytes());
    output.extend_from_slice(encoded.as_bytes());
    output.extend_from_slice(b"\x07\n");
    Ok((output, estimated_iterm_rows(bounds.max_width)))
}

struct StagedBytes(Vec<u8>);
impl StagedBytes {
    const fn new() -> Self {
        Self(Vec::new())
    }
    fn append(
        &mut self,
        bytes: &[u8],
        profile: &crate::TerminalImageLimits,
    ) -> Result<(), crate::TerminalImageError> {
        let next = self
            .0
            .len()
            .checked_add(bytes.len())
            .ok_or_else(output_budget)?;
        crate::boundary::limits::check_output(next, profile)?;
        self.0.extend_from_slice(bytes);
        Ok(())
    }
    fn finish(self) -> Vec<u8> {
        self.0
    }
}
fn base64_length(input_bytes: usize) -> Result<usize, crate::TerminalImageError> {
    input_bytes
        .checked_add(2)
        .and_then(|value| value.checked_div(3))
        .and_then(|value| value.checked_mul(4))
        .ok_or_else(output_budget)
}
fn estimated_iterm_rows(width: crate::TerminalCellWidth) -> crate::TerminalImageRows {
    let rows = width.get().max(crate::PLACEHOLDER_ROW_COUNT);
    crate::TerminalImageRows::new(rows.min(crate::ITERM_MAX_ESTIMATED_ROWS))
}
const fn output_budget() -> crate::TerminalImageError {
    crate::TerminalImageError::plain(crate::TerminalImageErrorCode::OutputBudgetExceeded)
}
const fn preparation_failed() -> crate::TerminalImageError {
    crate::TerminalImageError::plain(crate::TerminalImageErrorCode::PreparationFailed)
}
