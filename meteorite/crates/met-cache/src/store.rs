//! Tiered cache store and mutation shell.

#[path = "store/raw.rs"]
mod raw;
pub use raw::CacheCreationError;
pub use raw::RawPutEntry;
pub use raw::RawPutEntryError;

/// Value and metadata for inserting into a [`TieredCache`].
pub struct PutEntry<V> {
    pub key: String,
    pub data: V,
    pub size: crate::ByteSize,
    pub computation_cost: std::time::Duration,
    pub priority: crate::item::CachePriority,
    pub observed_at: web_time::Instant,
}

/// Multi-tier cache with smart eviction and adaptive sizing.
pub struct TieredCache<V: Clone> {
    entries: std::collections::HashMap<String, crate::item::CacheEntry<V>>,
    eviction_policy: crate::rules::EvictionPolicy,
    max_size_bytes: std::sync::atomic::AtomicU64,
    current_size_bytes: std::sync::atomic::AtomicU64,
    stats: crate::counters::CacheStatistics,
    access_predictor: crate::forecast::AccessPredictor,
    tier_thresholds: crate::rules::TierThresholds,
    pressure_fn: Option<Box<dyn Fn() -> Option<crate::MemoryPressure>>>,
}

impl<V: Clone> TieredCache<V> {
    /// Create a cache with an explicit byte-size budget.
    pub fn new(initial_size: crate::ByteSize) -> Result<Self, CacheCreationError> {
        if initial_size.bytes() < crate::support::MIN_CACHE_SIZE_BYTES {
            return Err(CacheCreationError::BudgetTooSmall);
        }
        Ok(Self {
            entries: std::collections::HashMap::with_capacity(crate::support::INITIAL_ENTRY_CAPACITY),
            eviction_policy: crate::rules::EvictionPolicy::default(),
            max_size_bytes: std::sync::atomic::AtomicU64::new(initial_size.bytes()),
            current_size_bytes: std::sync::atomic::AtomicU64::new(0),
            stats: crate::counters::CacheStatistics::new(),
            access_predictor: crate::forecast::AccessPredictor::new(),
            tier_thresholds: crate::rules::TierThresholds::default(),
            pressure_fn: None,
        })
    }

    /// Create a cache from a compatibility budget in mebibytes.
    pub fn new_mib(initial_size_mib: u32) -> Result<Self, CacheCreationError> {
        let size =
            crate::ByteSize::from_mib(u64::from(initial_size_mib)).map_err(|_| CacheCreationError::BudgetOverflow)?;
        Self::new(size)
    }

    /// Set a custom eviction policy.
    pub fn set_eviction_policy(&mut self, policy: crate::rules::EvictionPolicy) {
        self.eviction_policy = policy;
    }

    /// Set custom tier thresholds.
    pub fn set_tier_thresholds(&mut self, thresholds: crate::rules::TierThresholds) {
        self.tier_thresholds = thresholds;
    }

    /// Set a memory pressure callback for adaptive sizing.
    pub fn set_pressure_fn(&mut self, f: impl Fn() -> Option<crate::MemoryPressure> + 'static) {
        self.pressure_fn = Some(Box::new(f));
    }

    /// Retrieve a value with access tracking.
    pub fn get(&mut self, key: &str, last_key: Option<&str>, now: web_time::Instant) -> Option<V> {
        debug_assert!(!key.is_empty(), "key cannot be empty");
        debug_assert!(self.entries.len() <= crate::support::MAX_CACHE_ENTRY_CAPACITY, "entries count exceeds maximum");

        self.access_predictor.record_access(last_key, key);
        let (data, computation_millis) = if let Some(entry) = self.entries.get_mut(key) {
            entry.record_access(now);
            let new_tier = self.tier_thresholds.determine_tier(entry, now);
            if new_tier != entry.tier {
                if new_tier < entry.tier {
                    self.stats.record_promotion();
                } else {
                    self.stats.record_demotion();
                }
                entry.tier = new_tier;
            }
            (Some(entry.get_data()), entry.computation_cost)
        } else {
            self.stats.record_miss();
            return None;
        };

        self.stats.record_hit(computation_millis);
        debug_assert!(data.is_some(), "data should be present when hit is recorded");
        data
    }

    /// Store a value and metadata.
    pub fn put(&mut self, request: PutEntry<V>) -> Result<(), String> {
        crate::support::validate_put(&request)?;
        debug_assert!(self.entries.len() <= crate::support::MAX_CACHE_ENTRY_CAPACITY, "entries count exceeds maximum");

        let is_existing_key = self.entries.contains_key(&request.key);
        if !is_existing_key && self.entries.len() >= crate::support::MAX_CACHE_ENTRY_CAPACITY {
            self.evict_oldest_entry()?;
        }

        let additional_bytes = self.additional_bytes_needed(&request);
        self.evict_if_needed(additional_bytes, request.observed_at)?;
        self.adapt_cache_size();

        let record = crate::item::CacheEntry::new(
            request.data,
            request.size,
            request.computation_cost,
            request.priority,
            request.observed_at,
        );
        let previous = self.entries.insert(request.key, record);
        if let Some(previous) = previous {
            self.current_size_bytes.fetch_sub(previous.size.bytes(), std::sync::atomic::Ordering::Relaxed);
        }
        self.current_size_bytes.fetch_add(request.size.bytes(), std::sync::atomic::Ordering::Relaxed);

        debug_assert!(
            self.entries.len() <= crate::support::MAX_CACHE_ENTRY_CAPACITY,
            "entry count still within bounds"
        );
        debug_assert_eq!(
            self.current_size().bytes(),
            crate::support::entry_size_sum(&self.entries),
            "size counter matches entries"
        );
        Ok(())
    }

    /// Snapshot current statistics.
    pub fn stats(&self) -> crate::counters::CacheStats {
        debug_assert!(self.entries.len() <= crate::support::MAX_CACHE_ENTRY_CAPACITY, "entries count exceeds maximum");

        let hits = self.stats.total_hits.load(std::sync::atomic::Ordering::Relaxed);
        let misses = self.stats.total_misses.load(std::sync::atomic::Ordering::Relaxed);
        let stats = crate::counters::CacheStats {
            total_entries: crate::support::entry_count_u32(self.entries.len()),
            total_size: crate::ByteSize::from_bytes(self.current_size_bytes.load(std::sync::atomic::Ordering::Relaxed)),
            max_size: crate::ByteSize::from_bytes(self.max_size_bytes.load(std::sync::atomic::Ordering::Relaxed)),
            hit_rate: crate::counters::hit_rate(crate::counters::AccessTotals { hits, misses }),
            total_hits: hits,
            total_misses: misses,
            total_evictions: self.stats.total_evictions.load(std::sync::atomic::Ordering::Relaxed),
            time_saved: std::time::Duration::from_millis(
                self.stats.time_saved_ms.load(std::sync::atomic::Ordering::Relaxed),
            ),
            tier_distribution: crate::support::tier_distribution(&self.entries),
            average_compute_millis: crate::support::average_compute_millis(&self.entries),
            memory_efficiency: crate::support::memory_efficiency(&self.entries, self.current_size().bytes()),
        };

        debug_assert!((0.0..=1.0).contains(&stats.hit_rate), "hit rate should be normalized");
        debug_assert_eq!(
            stats.total_entries,
            crate::support::entry_count_u32(self.entries.len()),
            "entry count matches"
        );
        stats
    }

    /// Suggest optimizations based on current statistics.
    pub fn suggest_optimizations(&self) -> Vec<String> {
        self.stats().suggest_optimizations()
    }

    /// Predict next likely keys given the current key.
    pub fn predict_next(&self, current: &str) -> Vec<(String, f64)> {
        self.access_predictor.predict_next(current)
    }

    /// Remove all entries.
    pub fn clear(&mut self) {
        self.entries.clear();
        self.current_size_bytes.store(0, std::sync::atomic::Ordering::Relaxed);
    }

    /// Number of cached entries.
    pub fn len(&self) -> u64 {
        crate::support::count_as_u64(self.entries.len())
    }

    /// Whether the cache is empty.
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Current total cache size.
    pub fn current_size(&self) -> crate::ByteSize {
        crate::ByteSize::from_bytes(self.current_size_bytes.load(std::sync::atomic::Ordering::Relaxed))
    }

    /// Maximum cache budget.
    pub fn max_size(&self) -> crate::ByteSize {
        crate::ByteSize::from_bytes(self.max_size_bytes.load(std::sync::atomic::Ordering::Relaxed))
    }

    /// Direct entry access for tests and introspection.
    pub fn get_entry(&self, key: &str) -> Option<&crate::item::CacheEntry<V>> {
        self.entries.get(key)
    }

    fn additional_bytes_needed(&self, request: &PutEntry<V>) -> u64 {
        let existing_size_bytes = self.entries.get(&request.key).map_or(0, |entry| entry.size.bytes());
        request.size.bytes().saturating_sub(existing_size_bytes)
    }

    fn evict_if_needed(&mut self, needed_bytes: u64, now: web_time::Instant) -> Result<(), String> {
        debug_assert!(self.max_size().bytes() >= crate::support::MIN_CACHE_SIZE_BYTES, "max_size_bytes below minimum");

        let max_size_bytes = self.max_size_bytes.load(std::sync::atomic::Ordering::Relaxed);
        let current_size_bytes = self.current_size_bytes.load(std::sync::atomic::Ordering::Relaxed);
        let initial_entries = self.entries.len();
        if current_size_bytes.saturating_add(needed_bytes) <= max_size_bytes {
            return Ok(());
        }

        let mut candidates = Vec::with_capacity(self.entries.len());
        for (key, entry) in &self.entries {
            if now.duration_since(entry.created_at).as_secs() >= self.eviction_policy.min_age_seconds {
                candidates.push((
                    key.clone(),
                    crate::rules::calculate_eviction_score(&self.eviction_policy, entry, now),
                    entry.size.bytes(),
                ));
            }
        }
        candidates.sort_by(|left, right| left.1.total_cmp(&right.1));

        let mut freed_bytes = 0_u64;
        let target_bytes = needed_bytes.saturating_add(max_size_bytes / crate::support::SIZE_ADJUSTMENT_DIVISOR);
        for (key, _score, size_bytes) in candidates {
            if freed_bytes >= target_bytes {
                break;
            }
            if self.entries.remove(&key).is_some() {
                freed_bytes = freed_bytes.saturating_add(size_bytes);
                self.current_size_bytes.fetch_sub(size_bytes, std::sync::atomic::Ordering::Relaxed);
                self.stats.record_eviction();
            }
        }

        debug_assert!(self.entries.len() <= initial_entries, "entry count should not increase during eviction");
        debug_assert!(
            freed_bytes == 0 || self.current_size().bytes() < current_size_bytes,
            "size should decrease if entries were freed"
        );
        if freed_bytes < needed_bytes {
            Err(format!("Could not free enough space. Needed: {needed_bytes}, Freed: {freed_bytes}"))
        } else {
            Ok(())
        }
    }

    fn evict_oldest_entry(&mut self) -> Result<(), String> {
        debug_assert!(self.entries.len() <= crate::support::MAX_CACHE_ENTRY_CAPACITY, "entries count exceeds maximum");

        let initial_count = self.entries.len();
        let initial_size = self.current_size().bytes();
        let oldest_key = self.entries.iter().min_by_key(|(_, entry)| entry.last_access).map(|(key, _)| key.clone());
        let Some(key) = oldest_key else {
            debug_assert!(self.entries.is_empty(), "if no oldest key found, cache should be empty");
            return Ok(());
        };
        let Some(entry) = self.entries.remove(&key) else {
            return Err("Failed to remove oldest entry".to_string());
        };

        self.current_size_bytes.fetch_sub(entry.size.bytes(), std::sync::atomic::Ordering::Relaxed);
        self.stats.record_eviction();
        debug_assert!(self.entries.len() < initial_count, "entry count should decrease");
        debug_assert!(self.current_size().bytes() < initial_size, "size should decrease");
        Ok(())
    }

    fn adapt_cache_size(&mut self) {
        debug_assert!(
            self.max_size().bytes() >= crate::support::MIN_CACHE_SIZE_BYTES,
            "max size below minimum cache size"
        );

        let pressure = self.pressure_fn.as_ref().and_then(|pressure_fn| pressure_fn());
        let Some(pressure) = pressure else { return };
        let current_max = self.max_size_bytes.load(std::sync::atomic::Ordering::Relaxed);
        let new_max = crate::support::adjusted_max_size_bytes(current_max, pressure);
        self.max_size_bytes.store(new_max, std::sync::atomic::Ordering::Relaxed);
        debug_assert!(
            self.max_size().bytes() >= crate::support::MIN_CACHE_SIZE_BYTES,
            "new max size still above minimum"
        );
    }
}
