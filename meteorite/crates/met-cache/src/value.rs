//! Cache-owned byte-size values and conversion policy.

const BYTES_PER_MEBIBYTE: u64 = 1_048_576;

/// Byte-size conversion failure.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ByteSizeError {
    /// Mebibyte conversion overflowed the byte representation.
    Overflow,
}

impl std::fmt::Display for ByteSizeError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("byte-size conversion overflowed")
    }
}

impl std::error::Error for ByteSizeError {}

/// Cache size represented canonically in bytes.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ByteSize(u64);

impl ByteSize {
    /// Empty byte size.
    pub const ZERO: Self = Self(0);

    /// Creates an exact byte size.
    #[must_use]
    pub const fn from_bytes(bytes: u64) -> Self {
        Self(bytes)
    }

    /// Converts an exact mebibyte count to bytes.
    pub const fn from_mib(mebibytes: u64) -> Result<Self, ByteSizeError> {
        match mebibytes.checked_mul(BYTES_PER_MEBIBYTE) {
            Some(bytes) => Ok(Self(bytes)),
            None => Err(ByteSizeError::Overflow),
        }
    }

    /// Returns exact bytes.
    #[must_use]
    pub const fn bytes(self) -> u64 {
        self.0
    }

    /// Returns whether the size is zero.
    #[must_use]
    pub const fn is_zero(self) -> bool {
        self.0 == 0
    }

    /// Saturating size addition.
    #[must_use]
    pub const fn saturating_add(self, other: Self) -> Self {
        Self(self.0.saturating_add(other.0))
    }

    /// Saturating size subtraction.
    #[must_use]
    pub const fn saturating_sub(self, other: Self) -> Self {
        Self(self.0.saturating_sub(other.0))
    }

    /// Converts to mebibytes for reporting.
    #[must_use]
    pub fn as_mib_f64(self) -> f64 {
        self.0 as f64 / BYTES_PER_MEBIBYTE as f64
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exact_byte_and_mib_conversions_are_distinct() {
        assert_eq!(ByteSize::from_bytes(1).bytes(), 1);
        assert_eq!(ByteSize::from_mib(1).unwrap().bytes(), BYTES_PER_MEBIBYTE);
        assert_eq!(ByteSize::from_mib(u64::MAX), Err(ByteSizeError::Overflow));
    }

    #[test]
    fn arithmetic_saturates_at_primitive_boundaries() {
        assert_eq!(ByteSize::from_bytes(u64::MAX).saturating_add(ByteSize::from_bytes(1)).bytes(), u64::MAX);
        assert_eq!(ByteSize::ZERO.saturating_sub(ByteSize::from_bytes(1)).bytes(), 0);
    }
}
