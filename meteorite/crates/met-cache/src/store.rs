//! Tiered cache store and mutation shell.

#[path = "store/compat.rs"]
mod compat;
#[path = "store/eviction.rs"]
mod eviction;
#[path = "store/support.rs"]
pub(crate) mod support;

pub use compat::CreationError;
pub use compat::PutError;
pub use compat::RawPutEntry;
pub use compat::RawPutEntryError;
pub use support::MAX_CACHE_ENTRIES;

/// Value and metadata for inserting into a [`Tiered`] cache.
pub struct PutEntry<V> {
    pub key: String,
    pub data: V,
    pub size: crate::ByteSize,
    pub computation_cost: std::time::Duration,
    pub priority: crate::item::Priority,
    pub observed_at: web_time::Instant,
}

/// Multi-tier cache with indexed eviction and adaptive sizing.
pub struct Tiered<V: Clone> {
    entries: std::collections::HashMap<String, crate::item::Entry<V>>,
    lru_index: std::collections::BTreeSet<(web_time::Instant, String)>,
    creation_index: std::collections::BTreeSet<(web_time::Instant, String)>,
    eviction_policy: crate::rules::EvictionPolicy,
    max_size_bytes: u64,
    current_size_bytes: u64,
    stats: crate::counters::Statistics,
    access_predictor: crate::forecast::AccessPredictor,
    tier_thresholds: crate::rules::TierThresholds,
    pressure_fn: Option<Box<dyn Fn() -> Option<crate::MemoryPressure>>>,
}

/// Eviction decisions for one accepted insert, computed without mutating the store.
struct PutPlan {
    /// Byte budget after this request's memory-pressure adaptation.
    max_size_bytes: u64,
    /// Keys to evict, in eviction order.
    victims: Vec<String>,
}

impl<V: Clone> Tiered<V> {
    /// Create a cache with an explicit byte-size budget.
    pub fn new(initial_size: crate::ByteSize) -> Result<Self, CreationError> {
        if initial_size.bytes() < support::MIN_CACHE_SIZE_BYTES {
            return Err(CreationError::BudgetTooSmall);
        }
        Ok(Self {
            entries: std::collections::HashMap::with_capacity(support::INITIAL_ENTRY_CAPACITY),
            lru_index: std::collections::BTreeSet::new(),
            creation_index: std::collections::BTreeSet::new(),
            eviction_policy: crate::rules::EvictionPolicy::default(),
            max_size_bytes: initial_size.bytes(),
            current_size_bytes: 0,
            stats: crate::counters::Statistics::new(),
            access_predictor: crate::forecast::AccessPredictor::new(),
            tier_thresholds: crate::rules::TierThresholds::default(),
            pressure_fn: None,
        })
    }

    /// Create a cache from a compatibility budget in mebibytes.
    pub fn new_mib(initial_size_mib: u32) -> Result<Self, CreationError> {
        let size = crate::ByteSize::from_mib(u64::from(initial_size_mib))
            .map_err(|_| CreationError::BudgetOverflow)?;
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

    /// Borrow a cached value without cloning or mutating access counters.
    #[must_use]
    pub fn get_ref(&self, key: &str) -> Option<&V> {
        self.entries.get(key).map(|entry| &entry.data)
    }

    /// Retrieve a value with access tracking.
    pub fn get(&mut self, key: &str, last_key: Option<&str>, now: web_time::Instant) -> Option<V> {
        #[cfg(feature = "tracing")]
        let _span = tracing::info_span!("met.cache_op", component = "met-cache", op = "get").entered();
        debug_assert!(!key.is_empty(), "key cannot be empty");
        debug_assert!(self.entries.len() <= support::MAX_CACHE_ENTRY_CAPACITY, "entries count exceeds maximum");

        self.access_predictor.record_access(last_key, key);
        let (data, computation_cost, previous_access) = if let Some(entry) = self.entries.get_mut(key) {
            let previous_access = entry.last_access;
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
            (Some(entry.get_data()), entry.computation_cost, previous_access)
        } else {
            self.stats.record_miss();
            return None;
        };

        if previous_access != now {
            let owned_key = key.to_string();
            let _ = self.lru_index.remove(&(previous_access, owned_key.clone()));
            let _ = self.lru_index.insert((now, owned_key));
        }

        self.stats.record_hit(computation_cost);
        debug_assert!(data.is_some(), "data should be present when hit is recorded");
        data
    }

    /// Store a value and metadata with typed error reporting.
    pub fn try_put(&mut self, request: PutEntry<V>) -> Result<(), PutError> {
        #[cfg(feature = "tracing")]
        let _span = tracing::info_span!("met.cache_op", component = "met-cache", op = "put").entered();
        support::validate_put(&request)?;
        debug_assert!(self.entries.len() <= support::MAX_CACHE_ENTRY_CAPACITY, "entries count exceeds maximum");

        let plan = self.plan_put(&request)?;
        self.apply_plan(plan);

        let key = request.key;
        let observed_at = request.observed_at;
        let size_bytes = request.size.bytes();
        let record = crate::item::Entry::new(
            request.data,
            request.size,
            request.computation_cost,
            request.priority,
            observed_at,
        );
        let previous = self.entries.insert(key.clone(), record);
        if let Some(previous) = previous {
            self.current_size_bytes = self.current_size_bytes.saturating_sub(previous.size.bytes());
            let _ = self.lru_index.remove(&(previous.last_access, key.clone()));
            let _ = self.creation_index.remove(&(previous.created_at, key.clone()));
        }
        self.current_size_bytes = self.current_size_bytes.saturating_add(size_bytes);
        let _ = self.lru_index.insert((observed_at, key.clone()));
        let _ = self.creation_index.insert((observed_at, key));

        debug_assert!(self.entries.len() <= support::MAX_CACHE_ENTRY_CAPACITY, "entry count still within bounds");
        debug_assert!(self.current_size_bytes <= self.max_size_bytes, "put keeps the cache within budget");
        debug_assert_eq!(self.current_size_bytes, support::entry_size_sum(&self.entries), "size counter matches entries");
        debug_assert_eq!(self.lru_index.len(), self.entries.len(), "lru index matches entries");
        debug_assert_eq!(self.creation_index.len(), self.entries.len(), "creation index matches entries");
        Ok(())
    }

    /// Store a value and metadata, formatting typed errors as strings for compatibility.
    pub fn put(&mut self, request: PutEntry<V>) -> Result<(), String> {
        self.try_put(request).map_err(|error| error.to_string())
    }

    /// Snapshot current statistics.
    pub fn stats(&self) -> crate::counters::Stats {
        debug_assert!(self.entries.len() <= support::MAX_CACHE_ENTRY_CAPACITY, "entries count exceeds maximum");

        let hits = self.stats.total_hits.load(std::sync::atomic::Ordering::Relaxed);
        let misses = self.stats.total_misses.load(std::sync::atomic::Ordering::Relaxed);
        let stats = crate::counters::Stats {
            total_entries: support::entry_count_u32(self.entries.len()),
            total_size: crate::ByteSize::from_bytes(self.current_size_bytes),
            max_size: crate::ByteSize::from_bytes(self.max_size_bytes),
            hit_rate: crate::counters::hit_rate(crate::counters::AccessTotals { hits, misses }),
            total_hits: hits,
            total_misses: misses,
            total_evictions: self.stats.total_evictions.load(std::sync::atomic::Ordering::Relaxed),
            time_saved: std::time::Duration::from_millis(
                self.stats.time_saved_ms.load(std::sync::atomic::Ordering::Relaxed),
            ),
            tier_distribution: support::tier_distribution(&self.entries),
            average_compute_millis: support::average_compute_millis(&self.entries),
            memory_efficiency: support::memory_efficiency(&self.entries, self.current_size_bytes),
        };

        debug_assert!((0.0..=1.0).contains(&stats.hit_rate), "hit rate should be normalized");
        debug_assert_eq!(stats.total_entries, support::entry_count_u32(self.entries.len()), "entry count matches");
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
        self.lru_index.clear();
        self.creation_index.clear();
        self.current_size_bytes = 0;
    }

    /// Number of cached entries.
    pub fn len(&self) -> u64 {
        support::count_as_u64(self.entries.len())
    }

    /// Whether the cache is empty.
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Current total cache size.
    pub fn current_size(&self) -> crate::ByteSize {
        crate::ByteSize::from_bytes(self.current_size_bytes)
    }

    /// Maximum cache budget.
    pub fn max_size(&self) -> crate::ByteSize {
        crate::ByteSize::from_bytes(self.max_size_bytes)
    }

    /// Direct entry access for tests and introspection.
    pub fn get_entry(&self, key: &str) -> Option<&crate::item::Entry<V>> {
        self.entries.get(key)
    }

    fn plan_put(&self, request: &PutEntry<V>) -> Result<PutPlan, PutError> {
        debug_assert!(!request.key.is_empty(), "planned key must be non-empty");
        let max_size_bytes = self.budget_after_pressure();
        let context = eviction::BudgetContext {
            entries: &self.entries,
            creation_index: &self.creation_index,
            policy: &self.eviction_policy,
            thresholds: &self.tier_thresholds,
            current_size_bytes: self.current_size_bytes,
            max_size_bytes,
        };
        let mut victims = eviction::select_byte_victims(&context, request)?;
        if let Some(oldest_key) = eviction::select_count_victim(&self.entries, &self.lru_index, request, victims.len())
        {
            victims.push(oldest_key);
        }
        debug_assert!(victims.len() <= self.entries.len(), "victims cannot exceed stored entries");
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
                self.current_size_bytes = self.current_size_bytes.saturating_sub(entry.size.bytes());
                let _ = self.lru_index.remove(&(entry.last_access, key.clone()));
                let _ = self.creation_index.remove(&(entry.created_at, key));
                self.stats.record_eviction();
            }
        }
        self.max_size_bytes = plan.max_size_bytes;
    }

    fn budget_after_pressure(&self) -> u64 {
        let current_max = self.max_size_bytes;
        let adapted_max = match self.pressure_fn.as_ref().and_then(|pressure_fn| pressure_fn()) {
            Some(pressure) => support::adjusted_max_size_bytes(current_max, pressure),
            None => current_max,
        };
        debug_assert!(adapted_max >= support::MIN_CACHE_SIZE_BYTES, "adapted max size below minimum");
        adapted_max
    }
}
