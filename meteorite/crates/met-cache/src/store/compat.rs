//! Budget construction, typed insertion errors, and raw compatibility DTOs.

const EMPTY_KEY_REASON: &str = "cache key cannot be empty";
const ZERO_SIZE_REASON: &str = "cache entry size_bytes must be greater than zero";

/// Budget construction failure.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CreationError {
    /// Explicit budget was below the supported one-MiB minimum.
    BudgetTooSmall,
    /// MiB-to-byte conversion overflowed.
    BudgetOverflow,
}

impl std::fmt::Display for CreationError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(match self {
            Self::BudgetTooSmall => "cache budget must be at least one MiB",
            Self::BudgetOverflow => "cache budget conversion overflowed",
        })
    }
}

impl std::error::Error for CreationError {}

/// Typed insertion failure for [`super::Tiered::try_put`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PutError {
    /// Key was empty.
    EmptyKey,
    /// Entry byte size was zero.
    ZeroSize,
    /// Evictable entries could not cover the required byte shortfall.
    InsufficientSpace {
        /// Bytes required to admit the entry within budget.
        needed_bytes: u64,
        /// Total bytes available across age-eligible evictable entries.
        evictable_bytes: u64,
    },
}

impl std::fmt::Display for PutError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::EmptyKey => formatter.write_str(EMPTY_KEY_REASON),
            Self::ZeroSize => formatter.write_str(ZERO_SIZE_REASON),
            Self::InsufficientSpace {
                needed_bytes,
                evictable_bytes,
            } => write!(
                formatter,
                "Could not free enough space. Needed: {needed_bytes}, Evictable: {evictable_bytes}"
            ),
        }
    }
}

impl std::error::Error for PutError {}

/// Raw compatibility DTO preserving historical byte and millisecond scales.
pub struct RawPutEntry<V> {
    pub key: String,
    pub data: V,
    pub size_bytes: u64,
    pub computation_millis: u64,
    pub priority: crate::item::Priority,
    pub observed_at: web_time::Instant,
}

impl<V> RawPutEntry<V> {
    /// Atomically validates the complete raw record into operational types.
    pub fn validate(self) -> Result<super::PutEntry<V>, RawPutEntryError<V>> {
        debug_assert!(!EMPTY_KEY_REASON.is_empty(), "empty-key diagnostic must be non-empty");
        let reason = if self.key.is_empty() {
            Some(EMPTY_KEY_REASON)
        } else if self.size_bytes == 0 {
            Some(ZERO_SIZE_REASON)
        } else {
            None
        };
        if let Some(reason) = reason {
            return Err(RawPutEntryError { reason, raw: self });
        }
        let validated = super::PutEntry {
            key: self.key,
            data: self.data,
            size: crate::ByteSize::from_bytes(self.size_bytes),
            computation_cost: std::time::Duration::from_millis(self.computation_millis),
            priority: self.priority,
            observed_at: self.observed_at,
        };
        debug_assert!(!validated.key.is_empty() && !validated.size.is_zero(), "validated entry must be non-empty");
        Ok(validated)
    }
}

/// Failed raw DTO conversion with original input retained.
pub struct RawPutEntryError<V> {
    pub reason: &'static str,
    pub raw: RawPutEntry<V>,
}
