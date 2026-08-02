//! Cache construction and raw insertion compatibility boundaries.

/// Cache budget construction failure.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CacheCreationError {
    /// Explicit budget was below the supported one-MiB minimum.
    BudgetTooSmall,
    /// MiB-to-byte conversion overflowed.
    BudgetOverflow,
}

impl std::fmt::Display for CacheCreationError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(match self {
            Self::BudgetTooSmall => "cache budget must be at least one MiB",
            Self::BudgetOverflow => "cache budget conversion overflowed",
        })
    }
}

impl std::error::Error for CacheCreationError {}

/// Raw compatibility DTO preserving historical byte and millisecond scales.
pub struct RawPutEntry<V> {
    pub key: String,
    pub data: V,
    pub size_bytes: u64,
    pub computation_millis: u64,
    pub priority: crate::item::CachePriority,
    pub observed_at: web_time::Instant,
}

impl<V> RawPutEntry<V> {
    /// Atomically validates the complete raw record into operational types.
    pub fn validate(self) -> Result<super::PutEntry<V>, RawPutEntryError<V>> {
        let reason = if self.key.is_empty() {
            Some("cache key cannot be empty")
        } else if self.size_bytes == 0 {
            Some("cache entry size_bytes must be greater than zero")
        } else {
            None
        };
        if let Some(reason) = reason {
            return Err(RawPutEntryError { reason, raw: self });
        }
        Ok(super::PutEntry {
            key: self.key,
            data: self.data,
            size: crate::ByteSize::from_bytes(self.size_bytes),
            computation_cost: std::time::Duration::from_millis(self.computation_millis),
            priority: self.priority,
            observed_at: self.observed_at,
        })
    }
}

/// Failed raw cache DTO conversion with original input retained.
pub struct RawPutEntryError<V> {
    pub reason: &'static str,
    pub raw: RawPutEntry<V>,
}
