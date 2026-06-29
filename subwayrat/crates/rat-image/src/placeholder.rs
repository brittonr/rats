use std::io::Write;

const UNIT_LABEL_KIB: &str = "KiB";
const UNIT_LABEL_MIB: &str = "MiB";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct DisplayUnit {
    bytes: usize,
    label: &'static str,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct UnitSize {
    whole: usize,
    tenth: usize,
    label: &'static str,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum RenderSize {
    Bytes(usize),
    Units(UnitSize),
}

pub(crate) fn render(data: &[u8]) -> std::io::Result<crate::TerminalImageRows> {
    let mut tty = crate::open_tty()?;
    match display_size(data.len()) {
        RenderSize::Bytes(size_bytes) => {
            writeln!(tty, "[Image: {size_bytes} bytes]")?;
        }
        RenderSize::Units(size) => {
            writeln!(
                tty,
                "[Image: {whole}.{tenth} {label}]",
                whole = size.whole,
                tenth = size.tenth,
                label = size.label,
            )?;
        }
    }
    tty.flush()?;
    Ok(crate::TerminalImageRows::new(crate::PLACEHOLDER_ROW_COUNT))
}

fn display_size(size_bytes: usize) -> RenderSize {
    if size_bytes >= crate::BYTES_PER_MIB {
        RenderSize::Units(unit_size(
            size_bytes,
            DisplayUnit {
                bytes: crate::BYTES_PER_MIB,
                label: UNIT_LABEL_MIB,
            },
        ))
    } else if size_bytes >= crate::BYTES_PER_KIB {
        RenderSize::Units(unit_size(
            size_bytes,
            DisplayUnit {
                bytes: crate::BYTES_PER_KIB,
                label: UNIT_LABEL_KIB,
            },
        ))
    } else {
        RenderSize::Bytes(size_bytes)
    }
}

fn unit_size(size_bytes: usize, unit: DisplayUnit) -> UnitSize {
    debug_assert!(unit.bytes > 0);
    let scaled_tenths = size_bytes
        .saturating_mul(crate::DISPLAY_UNIT_TENTHS)
        .saturating_div(unit.bytes);
    UnitSize {
        whole: scaled_tenths.saturating_div(crate::DISPLAY_UNIT_TENTHS),
        tenth: scaled_tenths % crate::DISPLAY_UNIT_TENTHS,
        label: unit.label,
    }
}
