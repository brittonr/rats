//! Cache counters and immutable reports.

const SUGGESTION_CAPACITY: usize = 9;
const LOW_HIT_RATE_THRESHOLD: f64 = 0.5;
const LOW_MEMORY_EFFICIENCY_THRESHOLD: f64 = 0.1;
const COLD_RATIO_THRESHOLD: f64 = 0.5;
const PERCENT_SCALE: f64 = 100.0;
const MILLIS_PER_SECOND: u64 = 1_000;

pub struct AccessTotals {
    pub hits: u64,
    pub misses: u64,
}

/// Live atomic counters for cache operations.
///
/// All operations use `Relaxed` ordering — stats are advisory, not
/// synchronization primitives.
pub struct Statistics {
    pub total_hits: std::sync::atomic::AtomicU64,
    pub total_misses: std::sync::atomic::AtomicU64,
    pub total_evictions: std::sync::atomic::AtomicU64,
    pub bytes_saved: std::sync::atomic::AtomicU64,
    pub time_saved_ms: std::sync::atomic::AtomicU64,
    pub tier_promotions: std::sync::atomic::AtomicU64,
    pub tier_demotions: std::sync::atomic::AtomicU64,
}

impl Statistics {
    pub fn new() -> Self {
        Self {
            total_hits: std::sync::atomic::AtomicU64::new(0),
            total_misses: std::sync::atomic::AtomicU64::new(0),
            total_evictions: std::sync::atomic::AtomicU64::new(0),
            bytes_saved: std::sync::atomic::AtomicU64::new(0),
            time_saved_ms: std::sync::atomic::AtomicU64::new(0),
            tier_promotions: std::sync::atomic::AtomicU64::new(0),
            tier_demotions: std::sync::atomic::AtomicU64::new(0),
        }
    }

    pub fn record_hit(&self, time_saved: std::time::Duration) {
        self.total_hits.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let millis = time_saved
            .as_secs()
            .saturating_mul(MILLIS_PER_SECOND)
            .saturating_add(u64::from(time_saved.subsec_millis()));
        self.time_saved_ms.fetch_add(millis, std::sync::atomic::Ordering::Relaxed);
    }

    pub fn record_miss(&self) {
        self.total_misses.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    }

    pub fn record_eviction(&self) {
        self.total_evictions.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    }

    pub fn record_promotion(&self) {
        self.tier_promotions.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    }

    pub fn record_demotion(&self) {
        self.tier_demotions.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    }

    /// Current hit rate (0.0–1.0). Returns 0.0 if no accesses.
    pub fn hit_rate(&self) -> f64 {
        let hits = self.total_hits.load(std::sync::atomic::Ordering::Relaxed);
        let misses = self.total_misses.load(std::sync::atomic::Ordering::Relaxed);
        hit_rate(AccessTotals { hits, misses })
    }
}

impl Default for Statistics {
    fn default() -> Self {
        Self::new()
    }
}

/// Immutable statistics snapshot.
#[derive(Debug, Clone)]
pub struct Stats {
    pub total_entries: u32,
    pub total_size: crate::ByteSize,
    pub max_size: crate::ByteSize,
    pub hit_rate: f64,
    pub total_hits: u64,
    pub total_misses: u64,
    pub total_evictions: u64,
    pub time_saved: std::time::Duration,
    pub tier_distribution: std::collections::HashMap<String, u32>,
    pub average_compute_millis: f64,
    pub memory_efficiency: f64,
}

impl std::fmt::Display for Stats {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "Cache Stats: {} entries, {:.1}MB / {:.1}MB, Hit rate: {:.1}%, Time saved: {:.1}s",
            self.total_entries,
            self.total_size.as_mib_f64(),
            self.max_size.as_mib_f64(),
            self.hit_rate * PERCENT_SCALE,
            self.time_saved.as_secs_f64()
        )
    }
}

impl Stats {
    /// Suggest optimizations based on current stats.
    pub fn suggest_optimizations(&self) -> Vec<String> {
        debug_assert!((0.0..=1.0).contains(&self.hit_rate), "hit rate must be normalized");
        let mut suggestions = Vec::with_capacity(SUGGESTION_CAPACITY);

        if self.hit_rate < LOW_HIT_RATE_THRESHOLD {
            suggestions.push("[WARN] Low cache hit rate. Consider:".to_string());
            suggestions.push("  - Increasing cache size".to_string());
            suggestions.push("  - Adjusting eviction weights".to_string());
        }

        if self.memory_efficiency < LOW_MEMORY_EFFICIENCY_THRESHOLD {
            suggestions.push("[INFO] Low memory efficiency. Consider:".to_string());
            suggestions.push("  - Caching smaller, more frequently accessed items".to_string());
            suggestions.push("  - Using compression for large entries".to_string());
        }

        let cold_count = *self.tier_distribution.get("cold").unwrap_or(&0);
        if self.total_entries > 0 {
            let cold_ratio = cold_count as f64 / self.total_entries as f64;
            if cold_ratio > COLD_RATIO_THRESHOLD {
                suggestions.push("[COLD] Many cold entries. Consider:".to_string());
                suggestions.push("  - More aggressive eviction of cold entries".to_string());
                suggestions.push("  - Implementing disk-based cold storage".to_string());
            }
        }

        debug_assert!(suggestions.len() <= SUGGESTION_CAPACITY, "suggestions bounded by capacity");
        suggestions
    }
}

pub fn hit_rate(totals: AccessTotals) -> f64 {
    let total = totals.hits.saturating_add(totals.misses);
    if total > 0 {
        totals.hits as f64 / total as f64
    } else {
        0.0
    }
}
