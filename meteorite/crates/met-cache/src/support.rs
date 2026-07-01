//! Pure capacity, sizing, validation, and report helpers.

/// Maximum number of entries (hard bound regardless of byte budget).
pub const MAX_CACHE_ENTRIES: u32 = 10_000;

pub(crate) const MAX_CACHE_ENTRY_CAPACITY: usize = 10_000;
pub(crate) const INITIAL_ENTRY_CAPACITY: usize = 64;
pub(crate) const MIN_CACHE_SIZE_BYTES: u64 = 1_048_576;
pub(crate) const SIZE_ADJUSTMENT_DIVISOR: u64 = 10;

const BYTES_PER_MEBIBYTE: u64 = 1_048_576;
const CRITICAL_PRESSURE_DIVISOR: u64 = 2;
const EMPTY_KEY_ERROR: &str = "cache key cannot be empty";
const ZERO_SIZE_ERROR: &str = "cache entry size_bytes must be greater than zero";
const TIER_DISTRIBUTION_CAPACITY: usize = 3;
const HOT_TIER_LABEL: &str = "hot";
const WARM_TIER_LABEL: &str = "warm";
const COLD_TIER_LABEL: &str = "cold";

pub(crate) fn validate_put<V>(request: &crate::store::PutEntry<V>) -> Result<(), String> {
    if request.key.is_empty() {
        return Err(EMPTY_KEY_ERROR.to_string());
    }
    if request.size_bytes == 0 {
        return Err(ZERO_SIZE_ERROR.to_string());
    }
    Ok(())
}

pub(crate) fn adjusted_max_size_bytes(current_max: u64, pressure: crate::MemoryPressure) -> u64 {
    match pressure {
        crate::MemoryPressure::Low => current_max.saturating_add(current_max / SIZE_ADJUSTMENT_DIVISOR),
        crate::MemoryPressure::Medium => current_max,
        crate::MemoryPressure::High => {
            current_max.saturating_sub(current_max / SIZE_ADJUSTMENT_DIVISOR).max(MIN_CACHE_SIZE_BYTES)
        }
        crate::MemoryPressure::Critical => (current_max / CRITICAL_PRESSURE_DIVISOR).max(MIN_CACHE_SIZE_BYTES),
    }
}

pub(crate) fn mebibytes_to_bytes(size_mb: u32) -> u64 {
    u64::from(size_mb).saturating_mul(BYTES_PER_MEBIBYTE)
}

pub(crate) fn entry_count_u32(count: usize) -> u32 {
    match u32::try_from(count) {
        Ok(value) => value,
        Err(_) => MAX_CACHE_ENTRIES,
    }
}

pub(crate) fn count_as_u64(count: usize) -> u64 {
    match u64::try_from(count) {
        Ok(value) => value,
        Err(_) => u64::MAX,
    }
}

pub(crate) fn tier_distribution<V: Clone>(
    entries: &std::collections::HashMap<String, crate::item::CacheEntry<V>>,
) -> std::collections::HashMap<String, u32> {
    let mut distribution = empty_tier_distribution();
    for entry in entries.values() {
        increment_tier(&mut distribution, tier_label(entry.tier));
    }

    let total_distributed = distribution.values().copied().fold(0_u32, u32::saturating_add);
    debug_assert_eq!(total_distributed, entry_count_u32(entries.len()), "all entries are distributed");
    distribution
}

pub(crate) fn average_compute_millis<V: Clone>(
    entries: &std::collections::HashMap<String, crate::item::CacheEntry<V>>,
) -> f64 {
    if entries.is_empty() {
        return 0.0;
    }
    let total = entries.values().map(|entry| entry.computation_cost_ms).fold(0_u64, u64::saturating_add);
    total as f64 / entries.len() as f64
}

pub(crate) fn memory_efficiency<V: Clone>(
    entries: &std::collections::HashMap<String, crate::item::CacheEntry<V>>,
    current_size_bytes: u64,
) -> f64 {
    let total_value = entries
        .values()
        .map(|entry| entry.computation_cost_ms as f64 * entry.access_count as f64)
        .sum::<f64>();
    let total_bytes = current_size_bytes as f64;
    if total_bytes > 0.0 {
        total_value / total_bytes
    } else {
        0.0
    }
}

pub(crate) fn entry_size_sum<V: Clone>(entries: &std::collections::HashMap<String, crate::item::CacheEntry<V>>) -> u64 {
    entries.values().map(|entry| entry.size_bytes).fold(0_u64, u64::saturating_add)
}

fn empty_tier_distribution() -> std::collections::HashMap<String, u32> {
    let mut distribution = std::collections::HashMap::with_capacity(TIER_DISTRIBUTION_CAPACITY);
    distribution.insert(HOT_TIER_LABEL.to_string(), 0);
    distribution.insert(WARM_TIER_LABEL.to_string(), 0);
    distribution.insert(COLD_TIER_LABEL.to_string(), 0);
    distribution
}

fn increment_tier(distribution: &mut std::collections::HashMap<String, u32>, label: &str) {
    let count = distribution.entry(label.to_string()).or_insert(0);
    *count = count.saturating_add(1);
}

fn tier_label(tier: crate::item::CacheTier) -> &'static str {
    match tier {
        crate::item::CacheTier::Hot => HOT_TIER_LABEL,
        crate::item::CacheTier::Warm => WARM_TIER_LABEL,
        crate::item::CacheTier::Cold => COLD_TIER_LABEL,
    }
}
