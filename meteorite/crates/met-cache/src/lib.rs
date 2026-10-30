//! Multi-tier cache with smart eviction, access prediction, and adaptive sizing.
//!
//! `met-cache` is a generic in-memory caching library that provides:
//!
//! - **Multi-factor eviction scoring** — weighted combination of recency, frequency, computation
//!   time, and entry size determines what gets evicted first
//! - **Hot/Warm/Cold tiering** — entries are classified by access patterns and tier status
//!   influences eviction priority
//! - **Access pattern prediction** — Markov chain predictor learns key transition patterns for
//!   prefetch hints
//! - **Adaptive sizing** — optional memory pressure callback lets the cache grow or shrink based on
//!   system conditions
//! - **Atomic, budget-bound admission** — `put` plans eviction before mutating, so a rejected entry
//!   never evicts anything, and an accepted one leaves the cache within its byte and entry budgets
//! - **Comprehensive statistics** — atomic hit/miss/eviction counters with optimization suggestions
//!
//! The cache is generic over the value type `V: Clone`. Keys are `String`.
//!
//! # Example
//!
//! ```
//! use met_cache::{ByteSize, CachePriority, PutEntry, TieredCache};
//! use std::time::Duration;
//! use web_time::Instant;
//!
//! let mut cache: TieredCache<Vec<u8>> =
//!     TieredCache::new(ByteSize::from_mib(100).unwrap()).unwrap();
//!
//! let data = vec![1u8, 2, 3, 4];
//! let now = Instant::now();
//!
//! cache.put(PutEntry {
//!     key: "key1".into(),
//!     data,
//!     size: ByteSize::from_bytes(4),
//!     computation_cost: Duration::from_millis(50),
//!     priority: CachePriority::Normal,
//!     observed_at: now,
//! }).unwrap();
//!
//! if let Some(value) = cache.get("key1", None, now) {
//!     assert_eq!(value, vec![1, 2, 3, 4]);
//! }
//!
//! let stats = cache.stats();
//! println!("{stats}"); // "Cache Stats: 1 entries, ..."
//! ```
//!
//! # Adaptive Sizing
//!
//! Wire in memory pressure feedback to let the cache resize itself:
//!
//! ```
//! use met_cache::{ByteSize, MemoryPressure, TieredCache};
//!
//! let mut cache: TieredCache<String> =
//!     TieredCache::new(ByteSize::from_mib(100).unwrap()).unwrap();
//! cache.set_pressure_fn(|| {
//!     // Your system memory check here
//!     Some(MemoryPressure::Low)
//! });
//! ```

mod counters;
mod forecast;
mod item;
mod rules;
mod store;
mod support;
mod value;

pub mod cache {
    pub use crate::store::CacheCreationError;
    pub use crate::store::PutEntry;
    pub use crate::store::RawPutEntry;
    pub use crate::store::RawPutEntryError;
    pub use crate::store::TieredCache;
    pub use crate::support::MAX_CACHE_ENTRIES;
}

pub mod entry {
    pub use crate::item::CacheEntry;
    pub use crate::item::CachePriority;
    pub use crate::item::CacheTier;
    pub use crate::item::MAX_ACCESS_PATTERN_HISTORY;
}

pub mod eviction {
    pub use crate::rules::EvictionPolicy;
    pub use crate::rules::TierThresholds;
    pub use crate::rules::calculate_eviction_score;
}

pub mod predictor {
    pub use crate::forecast::AccessPredictor;
    pub use crate::forecast::MAX_PREDICTOR_PATTERNS;
    pub use crate::forecast::MAX_TRANSITIONS_PER_KEY;
}

pub mod statistics {
    pub use crate::counters::CacheStatistics;
    pub use crate::counters::CacheStats;
}

pub use cache::CacheCreationError;
pub use cache::MAX_CACHE_ENTRIES;
pub use cache::PutEntry;
pub use cache::RawPutEntry;
pub use cache::RawPutEntryError;
pub use cache::TieredCache;
pub use entry::CacheEntry;
pub use entry::CachePriority;
pub use entry::CacheTier;
pub use entry::MAX_ACCESS_PATTERN_HISTORY;
pub use eviction::EvictionPolicy;
pub use eviction::TierThresholds;
pub use eviction::calculate_eviction_score;
pub use predictor::AccessPredictor;
pub use predictor::MAX_PREDICTOR_PATTERNS;
pub use predictor::MAX_TRANSITIONS_PER_KEY;
pub use statistics::CacheStatistics;
pub use statistics::CacheStats;
pub use value::ByteSize;
pub use value::ByteSizeError;

/// Memory pressure levels for adaptive cache sizing.
///
/// When provided via [`TieredCache::set_pressure_fn`], the cache adjusts its
/// maximum size on each accepted [`TieredCache::put`], and that put evicts down to the adjusted
/// size. A rejected put leaves the maximum size unchanged:
///
/// - `Low` — grow 10%
/// - `Medium` — hold steady
/// - `High` — shrink 10%
/// - `Critical` — shrink 50%
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MemoryPressure {
    Low,
    Medium,
    High,
    Critical,
}
