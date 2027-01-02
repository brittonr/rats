//! Caller-owned byte transport with short-write and interruption handling.

use std::io::Write;

/// Error returned after a writer has observed a prepared frame.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WriteError {
    code: crate::types::ErrorCode,
    bytes_written: u64,
}

impl WriteError {
    /// Returns the stable writer failure class.
    #[must_use]
    pub const fn code(self) -> crate::types::ErrorCode {
        self.code
    }

    /// Returns the exact number of bytes accepted by the writer.
    #[must_use]
    pub const fn bytes_written(self) -> u64 {
        self.bytes_written
    }

    /// Returns whether the external protocol may have observed a partial frame.
    #[must_use]
    pub const fn may_be_partial(self) -> bool {
        self.bytes_written != 0
    }
}

/// Successful writer result.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WriteOutcome {
    /// Exact bytes accepted by the writer.
    pub bytes_written: u64,
}

pub(crate) fn write_prepared(
    writer: &mut impl Write,
    prepared: &crate::types::PreparedFrames,
) -> Result<WriteOutcome, WriteError> {
    let total_bytes = prepared.bytes.len();
    assert!(u64::try_from(total_bytes).ok() == Some(prepared.byte_count));
    let mut written_count = 0usize;
    let mut written_bytes = 0u64;
    while written_count < total_bytes {
        let remaining_slice = &prepared.bytes[written_count..];
        match writer.write(remaining_slice) {
            Ok(0) => return Err(write_error(written_bytes)),
            Ok(count) => {
                if count > total_bytes.saturating_sub(written_count) {
                    return Err(write_error(written_bytes));
                }
                written_count = written_count
                    .checked_add(count)
                    .ok_or_else(|| write_error(written_bytes))?;
                let count_u64 = u64::try_from(count).map_err(|_| write_error(written_bytes))?;
                written_bytes = written_bytes
                    .checked_add(count_u64)
                    .ok_or_else(|| write_error(written_bytes))?;
            }
            Err(error) if error.kind() == std::io::ErrorKind::Interrupted => {}
            Err(_) => return Err(write_error(written_bytes)),
        }
    }
    assert_eq!(written_bytes, prepared.byte_count);
    if writer.flush().is_err() {
        return Err(write_error(written_bytes));
    }
    Ok(WriteOutcome {
        bytes_written: written_bytes,
    })
}

const fn write_error(bytes_written: u64) -> WriteError {
    WriteError {
        code: crate::types::ErrorCode::WriterFailed,
        bytes_written,
    }
}
