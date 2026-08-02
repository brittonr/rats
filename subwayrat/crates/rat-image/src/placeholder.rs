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

pub(crate) fn prepare(
    data: &[u8],
    profile: &crate::TerminalImageLimits,
) -> Result<crate::PreparedTerminalImage, crate::TerminalImageError> {
    debug_assert!(!data.is_empty());
    debug_assert!(profile.values().max_prepared_bytes > 0);
    let text = match display_size(data.len()) {
        RenderSize::Bytes(size) => format!("[Image: {size} bytes]\n"),
        RenderSize::Units(size) => {
            format!("[Image: {}.{} {}]\n", size.whole, size.tenth, size.label)
        }
    };
    crate::boundary::limits::check_output(text.len(), profile)?;
    let byte_count = u64::try_from(text.len()).map_err(|_| {
        crate::TerminalImageError::plain(crate::TerminalImageErrorCode::OutputBudgetExceeded)
    })?;
    Ok(crate::PreparedTerminalImage {
        protocol: crate::ImageProtocol::None,
        rows: crate::TerminalImageRows::new(crate::PLACEHOLDER_ROW_COUNT),
        source_format: None,
        source_width: None,
        source_height: None,
        byte_count,
        bytes: text.into_bytes(),
    })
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
    let scaled_tenths = size_bytes
        .saturating_mul(crate::DISPLAY_UNIT_TENTHS)
        .saturating_div(unit.bytes);
    UnitSize {
        whole: scaled_tenths.saturating_div(crate::DISPLAY_UNIT_TENTHS),
        tenth: scaled_tenths % crate::DISPLAY_UNIT_TENTHS,
        label: unit.label,
    }
}
