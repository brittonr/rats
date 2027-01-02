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
//! - **Atomic, budget-bound admission** — `try_put` / `put` plans eviction before mutating, so a
//!   rejected entry never evicts anything, and an accepted one leaves the cache within its byte
//!   and entry budgets
//! - **Comprehensive statistics** — atomic hit/miss/eviction counters with optimization suggestions
//!
//! The cache is generic over the value type `V: Clone`. Keys are `String`.
//!
//! # Example
//!
//! ```
//! use met_cache::{ByteSize, Priority, PutEntry, Tiered};
//! use std::time::Duration;
//! use web_time::Instant;
//!
//! let mut cache: Tiered<Vec<u8>> =
//!     Tiered::new(ByteSize::from_mib(100).unwrap()).unwrap();
//!
//! let data = vec![1u8, 2, 3, 4];
//! let now = Instant::now();
//!
//! cache.try_put(PutEntry {
//!     key: "key1".into(),
//!     data,
//!     size: ByteSize::from_bytes(4),
//!     computation_cost: Duration::from_millis(50),
//!     priority: Priority::Normal,
//!     observed_at: now,
//! }).unwrap();
//!
//! assert_eq!(cache.get_ref("key1"), Some(&vec![1, 2, 3, 4]));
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
//! use met_cache::{ByteSize, MemoryPressure, Tiered};
//!
//! let mut cache: Tiered<String> =
//!     Tiered::new(ByteSize::from_mib(100).unwrap()).unwrap();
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
mod value;

pub mod cache {
    pub use crate::store::CreationError;
    pub use crate::store::MAX_CACHE_ENTRIES;
    pub use crate::store::PutEntry;
    pub use crate::store::PutError;
    pub use crate::store::RawPutEntry;
    pub use crate::store::RawPutEntryError;
    pub use crate::store::Tiered;
}

pub mod entry {
    pub use crate::item::Entry;
    pub use crate::item::MAX_ACCESS_PATTERN_HISTORY;
    pub use crate::item::Priority;
    pub use crate::item::Tier;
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
    pub use crate::counters::Statistics;
    pub use crate::counters::Stats;
}

pub use cache::CreationError;
pub use cache::MAX_CACHE_ENTRIES;
pub use cache::PutEntry;
pub use cache::PutError;
pub use cache::RawPutEntry;
pub use cache::RawPutEntryError;
pub use cache::Tiered;
pub use entry::Entry;
pub use entry::MAX_ACCESS_PATTERN_HISTORY;
pub use entry::Priority;
pub use entry::Tier;
pub use eviction::EvictionPolicy;
pub use eviction::TierThresholds;
pub use eviction::calculate_eviction_score;
pub use predictor::AccessPredictor;
pub use predictor::MAX_PREDICTOR_PATTERNS;
pub use predictor::MAX_TRANSITIONS_PER_KEY;
pub use statistics::Statistics;
pub use statistics::Stats;
pub use value::ByteSize;
pub use value::ByteSizeError;

/// Memory pressure levels for adaptive cache sizing.
///
/// When provided via [`Tiered::set_pressure_fn`], the cache adjusts its
/// maximum size on each accepted [`Tiered::try_put`] / [`Tiered::put`], and that put evicts down to
/// the adjusted size. A rejected put leaves the maximum size unchanged:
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
