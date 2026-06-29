use base64::Engine;
use std::io::Write;

pub(crate) fn render(
    data: &[u8],
    bounds: crate::TerminalImageBounds,
) -> std::io::Result<crate::TerminalImageRows> {
    debug_assert!(!data.is_empty());
    let encoded = base64::engine::general_purpose::STANDARD.encode(data);
    let encoded_bytes = encoded.as_bytes();
    debug_assert!(!encoded_bytes.is_empty());

    let chunk_count = encoded_bytes.len().div_ceil(crate::KITTY_CHUNK_BYTES);
    let mut tty = crate::open_tty()?;
    for (chunk_index, chunk) in encoded_bytes.chunks(crate::KITTY_CHUNK_BYTES).enumerate() {
        let chunk_number = chunk_index.saturating_add(usize::from(crate::PLACEHOLDER_ROW_COUNT));
        let more = if chunk_number < chunk_count {
            crate::KITTY_MAY_CONTINUE
        } else {
            crate::KITTY_FINAL_CHUNK
        };
        write_chunk(&mut tty, chunk_index, more, bounds, chunk)?;
    }

    writeln!(tty)?;
    tty.flush()?;
    Ok(crate::TerminalImageRows::new(bounds.max_height.get()))
}

fn write_chunk(
    tty: &mut dyn std::io::Write,
    chunk_index: usize,
    more: u8,
    bounds: crate::TerminalImageBounds,
    chunk: &[u8],
) -> std::io::Result<()> {
    debug_assert!(more == crate::KITTY_MAY_CONTINUE || more == crate::KITTY_FINAL_CHUNK);
    if chunk_index == 0 {
        write!(
            tty,
            "\x1b_Ga=T,f=100,m={more},c={columns},r={rows};",
            columns = bounds.max_width.get(),
            rows = bounds.max_height.get(),
        )?;
    } else {
        write!(tty, "\x1b_Gm={more};")?;
    }
    tty.write_all(chunk)?;
    tty.write_all(b"\x1b\\")?;
    Ok(())
}

pub(crate) fn render_iterm2(
    data: &[u8],
    bounds: crate::TerminalImageBounds,
) -> std::io::Result<crate::TerminalImageRows> {
    debug_assert!(!data.is_empty());
    let encoded = base64::engine::general_purpose::STANDARD.encode(data);
    let mut tty = crate::open_tty()?;

    write!(
        tty,
        "\x1b]1337;File=inline=1;size={size};width={width}:{encoded}\x07",
        size = data.len(),
        width = bounds.max_width.get(),
    )?;
    writeln!(tty)?;
    tty.flush()?;

    Ok(estimated_iterm_rows(bounds.max_width))
}

fn estimated_iterm_rows(width: crate::TerminalCellWidth) -> crate::TerminalImageRows {
    let rows = width.get().max(crate::PLACEHOLDER_ROW_COUNT);
    crate::TerminalImageRows::new(rows.min(crate::ITERM_MAX_ESTIMATED_ROWS))
}
