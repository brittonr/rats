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

/// Eviction decisions for one accepted [`TieredCache::put`], computed without mutating the cache.
struct PutPlan {
    /// Byte budget after this request's memory-pressure adaptation.
    max_size_bytes: u64,
    /// Keys to evict, in eviction order.
    victims: Vec<String>,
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
        #[cfg(feature = "tracing")]
        let _span = tracing::info_span!("met.cache_op", component = "met-cache", op = "get").entered();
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
    ///
    /// Eviction is planned before anything changes, so a rejected request leaves the entries, size
    /// accounting, statistics, and adaptive budget exactly as they were. A replaced key is never an
    /// eviction candidate because the replacement releases its own bytes. After `Ok`, the cache is
    /// within the byte budget as adapted by the memory-pressure callback for this request, and within
    /// [`MAX_CACHE_ENTRIES`](crate::MAX_CACHE_ENTRIES).
    ///
    /// # Errors
    ///
    /// Returns an error for an empty key or a zero size, or when entries old enough to evict cannot
    /// free the bytes the request needs.
    pub fn put(&mut self, request: PutEntry<V>) -> Result<(), String> {
        #[cfg(feature = "tracing")]
        let _span = tracing::info_span!("met.cache_op", component = "met-cache", op = "put").entered();
        crate::support::validate_put(&request)?;
        debug_assert!(self.entries.len() <= crate::support::MAX_CACHE_ENTRY_CAPACITY, "entries count exceeds maximum");

        let plan = self.plan_put(&request)?;
        self.apply_plan(plan);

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
        debug_assert!(self.current_size().bytes() <= self.max_size().bytes(), "put keeps the cache within budget");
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

    fn plan_put(&self, request: &PutEntry<V>) -> Result<PutPlan, String> {
        let max_size_bytes = self.budget_after_pressure();
        let mut victims = self.select_byte_victims(request, max_size_bytes)?;
        if let Some(oldest_key) = self.count_victim(request, &victims) {
            victims.push(oldest_key);
        }
        Ok(PutPlan {
            max_size_bytes,
            victims,
        })
    }

    fn apply_plan(&mut self, plan: PutPlan) {
        for key in plan.victims {
            let removed = self.entries.remove(&key);
            debug_assert!(removed.is_some(), "planned eviction victim must exist");
            if let Some(entry) = removed {
                self.current_size_bytes.fetch_sub(entry.size.bytes(), std::sync::atomic::Ordering::Relaxed);
                self.stats.record_eviction();
            }
        }
        self.max_size_bytes.store(plan.max_size_bytes, std::sync::atomic::Ordering::Relaxed);
    }

    fn budget_after_pressure(&self) -> u64 {
        let current_max = self.max_size_bytes.load(std::sync::atomic::Ordering::Relaxed);
        let adapted_max = match self.pressure_fn.as_ref().and_then(|pressure_fn| pressure_fn()) {
            Some(pressure) => crate::support::adjusted_max_size_bytes(current_max, pressure),
            None => current_max,
        };
        debug_assert!(adapted_max >= crate::support::MIN_CACHE_SIZE_BYTES, "adapted max size below minimum");
        adapted_max
    }

    /// Picks the lowest-score evictable entries until the byte shortfall plus headroom is covered.
    ///
    /// The shortfall is the amount by which the cache would exceed `max_size_bytes` after the request
    /// replaces any existing entry with its key. Fails without choosing victims when every evictable
    /// entry together cannot cover it.
    fn select_byte_victims(&self, request: &PutEntry<V>, max_size_bytes: u64) -> Result<Vec<String>, String> {
        let released_bytes = self.entries.get(&request.key).map_or(0, |entry| entry.size.bytes());
        let projected_bytes =
            self.current_size().bytes().saturating_sub(released_bytes).saturating_add(request.size.bytes());
        let shortfall_bytes = projected_bytes.saturating_sub(max_size_bytes);
        if shortfall_bytes == 0 {
            return Ok(Vec::new());
        }

        let target_bytes = shortfall_bytes.saturating_add(max_size_bytes / crate::support::SIZE_ADJUSTMENT_DIVISOR);
        let mut freed_bytes = 0_u64;
        let mut victims = Vec::new();
        for (key, _score, size_bytes) in self.eviction_candidates(request) {
            if freed_bytes >= target_bytes {
                break;
            }
            freed_bytes = freed_bytes.saturating_add(size_bytes);
            victims.push(key.clone());
        }
        if freed_bytes < shortfall_bytes {
            return Err(format!("Could not free enough space. Needed: {shortfall_bytes}, Evictable: {freed_bytes}"));
        }
        Ok(victims)
    }

    /// Entries old enough to evict, lowest score first, excluding the key being replaced.
    fn eviction_candidates(&self, request: &PutEntry<V>) -> Vec<(&String, f64, u64)> {
        let now = request.observed_at;
        let mut candidates = Vec::with_capacity(self.entries.len());
        for (key, entry) in &self.entries {
            let is_old_enough = now.duration_since(entry.created_at).as_secs() >= self.eviction_policy.min_age_seconds;
            if *key != request.key && is_old_enough {
                // Score each entry as it stands now: a tier and rate stored at its last read
                // would keep an entry nobody reads Hot for ever.
                let standing = crate::rules::EntryStanding {
                    tier: self.tier_thresholds.current_tier(entry, now),
                    frequency_per_minute: entry.frequency_at(now),
                    now,
                };
                let score = crate::rules::calculate_eviction_score_at(&self.eviction_policy, entry, standing);
                candidates.push((key, score, entry.size.bytes()));
            }
        }
        candidates.sort_by(|left, right| left.1.total_cmp(&right.1).then_with(|| left.0.cmp(right.0)));
        candidates
    }

    /// The least recently accessed entry, when a new key would otherwise exceed the entry bound.
    fn count_victim(&self, request: &PutEntry<V>, byte_victims: &[String]) -> Option<String> {
        let is_replacement = self.entries.contains_key(&request.key);
        let retained_entries = self.entries.len().saturating_sub(byte_victims.len());
        if is_replacement || retained_entries < crate::support::MAX_CACHE_ENTRY_CAPACITY {
            return None;
        }
        debug_assert!(byte_victims.is_empty(), "a full cache reaches the entry bound only without byte victims");
        self.entries
            .iter()
            .min_by(|left, right| left.1.last_access.cmp(&right.1.last_access).then_with(|| left.0.cmp(right.0)))
            .map(|(key, _entry)| key.clone())
    }
}
