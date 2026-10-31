//! Cache entry records and tier/priority definitions.

/// Maximum number of access timestamps tracked per entry.
pub const MAX_ACCESS_PATTERN_HISTORY: u32 = 100;

const MAX_ACCESS_PATTERN_HISTORY_CAPACITY: usize = 100;
const INITIAL_ACCESS_COUNT: u32 = 1;
const INITIAL_ACCESS_FREQUENCY_PER_MINUTE: f64 = 1.0;
const SECONDS_PER_MINUTE: f64 = 60.0;

/// Hot/Warm/Cold classification for tiered caching.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum CacheTier {
    /// Frequently accessed, highest eviction resistance.
    Hot,
    /// Moderately accessed.
    Warm,
    /// Rarely accessed, lowest eviction resistance.
    Cold,
}

/// Priority levels for cache entries.
///
/// Higher priority entries are harder to evict.
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    serde::Serialize,
    serde::Deserialize
)]
pub enum CachePriority {
    Low,
    Normal,
    High,
    Critical,
}

/// Multi-factor cache entry with access tracking.
#[derive(Clone)]
pub struct CacheEntry<V: Clone> {
    /// The cached value.
    pub data: V,
    /// Validated size used for eviction decisions.
    pub size: crate::ByteSize,
    /// When this entry was created.
    pub created_at: web_time::Instant,
    /// When this entry was last accessed.
    pub last_access: web_time::Instant,
    /// Total number of accesses.
    pub access_count: u32,
    /// Access frequency (accesses per minute).
    pub access_frequency: f64,
    /// How long the value took to compute.
    pub computation_cost: std::time::Duration,
    /// User-defined priority.
    pub priority: CachePriority,
    /// Current tier classification.
    pub tier: CacheTier,
    /// Recent access timestamps, bounded by [`MAX_ACCESS_PATTERN_HISTORY`].
    pub access_pattern: std::collections::VecDeque<web_time::Instant>,
}

impl<V: Clone> CacheEntry<V> {
    /// Create a new entry. Starts in the [`CacheTier::Hot`] tier.
    pub fn new(
        data: V,
        size: crate::ByteSize,
        computation_cost: std::time::Duration,
        priority: CachePriority,
        now: web_time::Instant,
    ) -> Self {
        debug_assert!(!size.is_zero(), "cache entries must have a positive size");

        Self {
            data,
            size,
            created_at: now,
            last_access: now,
            access_count: INITIAL_ACCESS_COUNT,
            access_frequency: INITIAL_ACCESS_FREQUENCY_PER_MINUTE,
            computation_cost,
            priority,
            tier: CacheTier::Hot,
            access_pattern: std::collections::VecDeque::with_capacity(MAX_ACCESS_PATTERN_HISTORY_CAPACITY),
        }
    }

    /// Record an access, updating counters and frequency.
    pub fn record_access(&mut self, now: web_time::Instant) {
        self.last_access = now;
        self.access_count = self.access_count.saturating_add(INITIAL_ACCESS_COUNT);
        self.access_pattern.push_back(self.last_access);

        if self.access_pattern.len() > MAX_ACCESS_PATTERN_HISTORY_CAPACITY {
            self.access_pattern.pop_front();
        }

        self.access_frequency = self.frequency_at(now);
    }

    /// Accesses per minute over the entry's lifetime up to `now`.
    ///
    /// Lifetimes under one second count as one second: truncating them to zero made the rate
    /// the raw count (two reads in half a second looked like 2 per minute, below the Hot
    /// threshold) while one second later it jumped to 180 per minute.
    pub fn frequency_at(&self, now: web_time::Instant) -> f64 {
        let lifetime_seconds = now.duration_since(self.created_at).as_secs_f64().max(1.0);
        self.access_count as f64 / (lifetime_seconds / SECONDS_PER_MINUTE)
    }

    /// Clone the cached value.
    pub fn get_data(&self) -> V {
        self.data.clone()
    }
}
