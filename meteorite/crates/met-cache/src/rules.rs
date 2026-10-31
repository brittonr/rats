//! Eviction rules and tier classification.

const DEFAULT_RECENCY_WEIGHT: f64 = 0.3;
const DEFAULT_FREQUENCY_WEIGHT: f64 = 0.3;
const DEFAULT_COMPUTE_WEIGHT: f64 = 0.3;
const DEFAULT_SIZE_WEIGHT: f64 = 0.1;
const DEFAULT_MIN_AGE_SECONDS: u64 = 60;
const EXPECTED_WEIGHT_SUM: f64 = 1.0;
const WEIGHT_SUM_TOLERANCE: f64 = 0.01;

const DEFAULT_HOT_FREQUENCY_PER_MINUTE: f64 = 5.0;
const DEFAULT_WARM_FREQUENCY_PER_MINUTE: f64 = 1.0;
const DEFAULT_COLD_AGE_SECONDS: u64 = 300;

const SECONDS_PER_HOUR: f64 = 3_600.0;
const FREQUENCY_SCORE_LIMIT_PER_MINUTE: f64 = 10.0;
const COMPUTE_SCORE_LIMIT_MILLIS: f64 = 1_000.0;
const SIZE_SCORE_LIMIT_MEBIBYTES: f64 = 10.0;
const BYTES_PER_MEBIBYTE_F64: f64 = 1_048_576.0;

const LOW_PRIORITY_MULTIPLIER: f64 = 0.5;
const NORMAL_PRIORITY_MULTIPLIER: f64 = 1.0;
const HIGH_PRIORITY_MULTIPLIER: f64 = 2.0;
const CRITICAL_PRIORITY_MULTIPLIER: f64 = 10.0;
const HOT_TIER_MULTIPLIER: f64 = 2.0;
const WARM_TIER_MULTIPLIER: f64 = 1.0;
const COLD_TIER_MULTIPLIER: f64 = 0.5;

/// Eviction policy weights.
///
/// The four weights should sum to 1.0. The `Default` implementation uses
/// 0.3/0.3/0.3/0.1 and validates the sum with a debug assertion.
#[derive(Debug, Clone)]
pub struct EvictionPolicy {
    /// Weight for recency (0.0–1.0).
    pub recency_weight: f64,
    /// Weight for frequency (0.0–1.0).
    pub frequency_weight: f64,
    /// Weight for compute time (0.0–1.0).
    pub compute_weight: f64,
    /// Weight for size (0.0–1.0).
    pub size_weight: f64,
    /// Minimum age in seconds before an entry can be evicted.
    pub min_age_seconds: u64,
}

impl Default for EvictionPolicy {
    fn default() -> Self {
        let policy = Self {
            recency_weight: DEFAULT_RECENCY_WEIGHT,
            frequency_weight: DEFAULT_FREQUENCY_WEIGHT,
            compute_weight: DEFAULT_COMPUTE_WEIGHT,
            size_weight: DEFAULT_SIZE_WEIGHT,
            min_age_seconds: DEFAULT_MIN_AGE_SECONDS,
        };
        debug_assert!(policy.is_normalized(), "eviction policy weights must sum to one");
        policy
    }
}

impl EvictionPolicy {
    fn is_normalized(&self) -> bool {
        (self.weight_sum() - EXPECTED_WEIGHT_SUM).abs() < WEIGHT_SUM_TOLERANCE
    }

    fn weight_sum(&self) -> f64 {
        self.recency_weight + self.frequency_weight + self.compute_weight + self.size_weight
    }
}

/// Thresholds for tier promotion/demotion.
#[derive(Debug, Clone)]
pub struct TierThresholds {
    /// Access frequency per minute to qualify as Hot.
    pub hot_frequency: f64,
    /// Access frequency per minute to qualify as Warm.
    pub warm_frequency: f64,
    /// Idle time in seconds before demotion to Cold.
    pub cold_age_seconds: u64,
}

impl Default for TierThresholds {
    fn default() -> Self {
        Self {
            hot_frequency: DEFAULT_HOT_FREQUENCY_PER_MINUTE,
            warm_frequency: DEFAULT_WARM_FREQUENCY_PER_MINUTE,
            cold_age_seconds: DEFAULT_COLD_AGE_SECONDS,
        }
    }
}

impl TierThresholds {
    /// Determine the appropriate tier for an entry based on its access patterns.
    pub fn determine_tier<V: Clone>(
        &self,
        entry: &crate::item::CacheEntry<V>,
        now: web_time::Instant,
    ) -> crate::item::CacheTier {
        self.classify(entry.access_frequency, entry, now)
    }

    /// Tier an entry belongs to *at `now`*: its access rate decayed over the time since it
    /// was created and its idle time measured to `now`. `determine_tier` uses the rate stored
    /// at the last read, which is right for the read itself but cannot demote an entry nobody
    /// reads: its stored tier and rate never change.
    pub fn current_tier<V: Clone>(
        &self,
        entry: &crate::item::CacheEntry<V>,
        now: web_time::Instant,
    ) -> crate::item::CacheTier {
        self.classify(entry.frequency_at(now), entry, now)
    }

    fn classify<V: Clone>(
        &self,
        frequency_per_minute: f64,
        entry: &crate::item::CacheEntry<V>,
        now: web_time::Instant,
    ) -> crate::item::CacheTier {
        if frequency_per_minute >= self.hot_frequency {
            crate::item::CacheTier::Hot
        } else if frequency_per_minute >= self.warm_frequency {
            crate::item::CacheTier::Warm
        } else if now.duration_since(entry.last_access).as_secs() >= self.cold_age_seconds {
            crate::item::CacheTier::Cold
        } else {
            entry.tier
        }
    }
}

/// Calculate an eviction score for an entry.
///
/// Lower scores are evicted first. The score combines recency, frequency,
/// compute time, size, priority, and tier.
pub fn calculate_eviction_score<V: Clone>(
    policy: &EvictionPolicy,
    entry: &crate::item::CacheEntry<V>,
    now: web_time::Instant,
) -> f64 {
    let standing = EntryStanding {
        tier: entry.tier,
        frequency_per_minute: entry.access_frequency,
        now,
    };
    calculate_eviction_score_at(policy, entry, standing)
}

/// How an entry stands at the moment it is scored: its tier and access rate as of `now`.
pub(crate) struct EntryStanding {
    pub tier: crate::item::CacheTier,
    pub frequency_per_minute: f64,
    pub now: web_time::Instant,
}

/// Eviction score with the tier and access rate supplied by the caller (see
/// [`TierThresholds::current_tier`]) instead of those stored at the entry's last read.
pub(crate) fn calculate_eviction_score_at<V: Clone>(
    policy: &EvictionPolicy,
    entry: &crate::item::CacheEntry<V>,
    standing: EntryStanding,
) -> f64 {
    let EntryStanding {
        tier,
        frequency_per_minute,
        now,
    } = standing;
    debug_assert!(policy.is_normalized(), "eviction policy weights should be normalized");
    debug_assert!(!entry.size.is_zero(), "entry size should be positive");

    let age_seconds = now.duration_since(entry.last_access).as_secs() as f64;
    let recency_score = EXPECTED_WEIGHT_SUM / (EXPECTED_WEIGHT_SUM + age_seconds / SECONDS_PER_HOUR);
    let frequency_score = (frequency_per_minute / FREQUENCY_SCORE_LIMIT_PER_MINUTE).min(EXPECTED_WEIGHT_SUM);
    let compute_score =
        (entry.computation_cost.as_secs_f64() * 1_000.0 / COMPUTE_SCORE_LIMIT_MILLIS).min(EXPECTED_WEIGHT_SUM);
    let byte_fraction =
        (entry.size.bytes() as f64 / (SIZE_SCORE_LIMIT_MEBIBYTES * BYTES_PER_MEBIBYTE_F64)).min(EXPECTED_WEIGHT_SUM);
    let byte_score_factor = EXPECTED_WEIGHT_SUM - byte_fraction;

    let base_score = policy.recency_weight * recency_score
        + policy.frequency_weight * frequency_score
        + policy.compute_weight * compute_score
        + policy.size_weight * byte_score_factor;

    let score = base_score * priority_multiplier(entry.priority) * tier_multiplier(tier);
    debug_assert!(score.is_finite(), "eviction score must be finite");
    debug_assert!(score >= 0.0, "eviction score must be non-negative");
    score
}

fn priority_multiplier(priority: crate::item::CachePriority) -> f64 {
    match priority {
        crate::item::CachePriority::Low => LOW_PRIORITY_MULTIPLIER,
        crate::item::CachePriority::Normal => NORMAL_PRIORITY_MULTIPLIER,
        crate::item::CachePriority::High => HIGH_PRIORITY_MULTIPLIER,
        crate::item::CachePriority::Critical => CRITICAL_PRIORITY_MULTIPLIER,
    }
}

fn tier_multiplier(tier: crate::item::CacheTier) -> f64 {
    match tier {
        crate::item::CacheTier::Hot => HOT_TIER_MULTIPLIER,
        crate::item::CacheTier::Warm => WARM_TIER_MULTIPLIER,
        crate::item::CacheTier::Cold => COLD_TIER_MULTIPLIER,
    }
}
