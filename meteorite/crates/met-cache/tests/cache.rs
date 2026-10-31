const TEST_CACHE_SIZE_MEBIBYTES: u64 = 1;
const BYTES_PER_MEBIBYTE: u64 = 1_048_576;
const OVERSIZED_ENTRY_BYTES: u64 = 1_048_577;
const ENTRY_SIZE_BYTES: u64 = 4;
const REPLACEMENT_SIZE_BYTES: u64 = 2;
const COMPUTE_MILLIS: u64 = 50;
const REPLACEMENT_COMPUTE_MILLIS: u64 = 10;
const FUTURE_SECONDS: u64 = 600;
const FULL_HIT_RATE: f64 = 1.0;
const NORMAL_SCORE_FLOOR: f64 = 0.0;
const FIRST_SAMPLE_BYTE: u8 = 11;
const SECOND_SAMPLE_BYTE: u8 = 13;
const THIRD_SAMPLE_BYTE: u8 = 17;
const FOURTH_SAMPLE_BYTE: u8 = 19;
const REPLACEMENT_BYTE: u8 = 23;
const SOURCE_KEY: &str = "source";
const FIRST_TARGET_KEY: &str = "first";
const SECOND_TARGET_KEY: &str = "second";
const EXPECTED_PREDICTION_COUNT: usize = 2;
const CACHE_KEY: &str = "key";
const EMPTY_KEY_ERROR: &str = "cache key cannot be empty";
const ZERO_BYTE_ERROR: &str = "cache entry size_bytes must be greater than zero";
const AGED_SECONDS: u64 = 120;
const TWO_MEBIBYTES: u64 = 2;
const FIRST_AGED_BYTES: u64 = 500_000;
const SECOND_AGED_BYTES: u64 = 400_000;
const EVICTABLE_BYTES: u64 = 100_000;
const PROTECTED_BYTES: u64 = 800_000;
const INCOMING_BYTES: u64 = 200_000;
const REPLACED_BYTES: u64 = 400_000;
const NEIGHBOR_BYTES: u64 = 600_000;
const GROWN_REPLACEMENT_BYTES: u64 = 450_000;
const PRESSURE_ENTRY_BYTES: u64 = 500_000;
const TINY_BYTES: u64 = 10;
const GROWTH_BLOCKED_BYTES: u64 = 1_300_000;
const COUNT_ENTRY_BYTES: u64 = 100;
const BUDGET_BREAKING_BYTES: u64 = 100_000;
const FIRST_KEY: &str = "first";
const SECOND_KEY: &str = "second";
const THIRD_KEY: &str = "third";
const OVERSIZED_KEY: &str = "oversized";
const EVICTABLE_KEY: &str = "evictable";
const PROTECTED_KEY: &str = "protected";
const INCOMING_KEY: &str = "incoming";
const REPLACED_KEY: &str = "replaced";
const NEIGHBOR_KEY: &str = "neighbor";
const TINY_KEY: &str = "tiny";
const OLDEST_COUNT_KEY: &str = "key-00000";
const ACCEPTED_COUNT_KEY: &str = "accepted";
const REPLACED_COUNT_INDEX: u32 = 42;
const REPLACEMENT_COUNT_BYTES: u64 = 150;
const MODEL_STEPS: u32 = 3_000;
const MODEL_KEY_COUNT: u64 = 24;
const MODEL_MAX_ENTRY_BYTES: u64 = 1_200_000;
const MODEL_STEP_SECONDS: u64 = 15;
const MODEL_SEED: u64 = 0x5EED_CA5E_0000_0001;
const LCG_MULTIPLIER: u64 = 6_364_136_223_846_793_005;
const LCG_INCREMENT: u64 = 1_442_695_040_888_963_407;
const PRIORITY_COUNT: u64 = 4;

fn cache() -> met_cache::TieredCache<Vec<u8>> {
    met_cache::TieredCache::new(met_cache::ByteSize::from_mib(TEST_CACHE_SIZE_MEBIBYTES).unwrap()).unwrap()
}

#[test]
fn undersized_budget_is_rejected_instead_of_clamped() {
    assert!(matches!(
        met_cache::TieredCache::<Vec<u8>>::new(met_cache::ByteSize::from_bytes(1)),
        Err(met_cache::CacheCreationError::BudgetTooSmall)
    ));
}

#[test]
fn cache_put_get_and_stats_record_hit() {
    let observed_at = observed_at();
    let mut cache = cache();
    let data = sample_bytes();

    cache
        .put(put_request(
            CACHE_KEY,
            data.clone(),
            met_cache::ByteSize::from_bytes(ENTRY_SIZE_BYTES),
            std::time::Duration::from_millis(COMPUTE_MILLIS),
            observed_at,
        ))
        .unwrap();
    let fetched = cache.get(CACHE_KEY, None, observed_at);
    let stats = cache.stats();

    assert_eq!(fetched, Some(data));
    assert_eq!(cache.len(), 1);
    assert_eq!(stats.total_entries, 1);
    assert_eq!(stats.total_hits, 1);
    assert_eq!(stats.total_misses, 0);
    assert_eq!(stats.hit_rate, FULL_HIT_RATE);
    assert_eq!(stats.average_compute_millis, COMPUTE_MILLIS as f64);
    assert_eq!(stats.total_size.bytes(), ENTRY_SIZE_BYTES);
    assert_eq!(stats.time_saved, std::time::Duration::from_millis(COMPUTE_MILLIS));
}

#[test]
fn cache_put_rejects_empty_key_and_zero_size_atomically() {
    let observed_at = observed_at();
    let mut cache = cache();

    let empty_key_error = cache
        .put(put_request(
            "",
            sample_bytes(),
            met_cache::ByteSize::from_bytes(ENTRY_SIZE_BYTES),
            std::time::Duration::from_millis(COMPUTE_MILLIS),
            observed_at,
        ))
        .expect_err("empty key must be rejected");
    let zero_byte_error = cache
        .put(put_request(
            CACHE_KEY,
            sample_bytes(),
            met_cache::ByteSize::ZERO,
            std::time::Duration::from_millis(COMPUTE_MILLIS),
            observed_at,
        ))
        .expect_err("zero-size entries must be rejected");

    assert_eq!(empty_key_error, EMPTY_KEY_ERROR);
    assert_eq!(zero_byte_error, ZERO_BYTE_ERROR);
    assert_eq!(cache.len(), 0);
    assert_eq!(cache.current_size(), met_cache::ByteSize::ZERO);
}

#[test]
fn raw_dto_conversion_is_atomic_and_retains_invalid_input() {
    let raw = met_cache::RawPutEntry {
        key: CACHE_KEY.to_string(),
        data: sample_bytes(),
        size_bytes: 0,
        computation_millis: COMPUTE_MILLIS,
        priority: met_cache::CachePriority::Normal,
        observed_at: observed_at(),
    };
    let error = raw.validate().err().expect("zero raw size is invalid");

    assert_eq!(error.reason, ZERO_BYTE_ERROR);
    assert_eq!(error.raw.size_bytes, 0);
    assert_eq!(error.raw.computation_millis, COMPUTE_MILLIS);
}

#[test]
fn oversized_entry_returns_error_without_mutating_cache() {
    let observed_at = observed_at();
    let mut cache = cache();
    let result = cache.put(put_request(
        CACHE_KEY,
        sample_bytes(),
        met_cache::ByteSize::from_bytes(OVERSIZED_ENTRY_BYTES),
        std::time::Duration::from_millis(COMPUTE_MILLIS),
        observed_at,
    ));

    assert!(result.is_err());
    assert_eq!(cache.len(), 0);
    assert_eq!(cache.current_size(), met_cache::ByteSize::ZERO);
}

#[test]
fn replacement_and_clear_update_typed_size_counter() {
    let observed_at = observed_at();
    let mut cache = cache();

    cache
        .put(put_request(
            CACHE_KEY,
            sample_bytes(),
            met_cache::ByteSize::from_bytes(ENTRY_SIZE_BYTES),
            std::time::Duration::from_millis(COMPUTE_MILLIS),
            observed_at,
        ))
        .unwrap();
    cache
        .put(put_request(
            CACHE_KEY,
            vec![REPLACEMENT_BYTE],
            met_cache::ByteSize::from_bytes(REPLACEMENT_SIZE_BYTES),
            std::time::Duration::from_millis(REPLACEMENT_COMPUTE_MILLIS),
            observed_at,
        ))
        .unwrap();

    assert_eq!(cache.len(), 1);
    assert_eq!(cache.current_size().bytes(), REPLACEMENT_SIZE_BYTES);
    assert_eq!(cache.get(CACHE_KEY, None, observed_at), Some(vec![REPLACEMENT_BYTE]));
    cache.clear();
    assert_eq!(cache.current_size(), met_cache::ByteSize::ZERO);
}

#[test]
fn byte_size_conversion_is_exact_checked_and_saturating() {
    assert_eq!(met_cache::ByteSize::from_mib(1).unwrap().bytes(), BYTES_PER_MEBIBYTE);
    assert_eq!(met_cache::ByteSize::from_mib(u64::MAX), Err(met_cache::ByteSizeError::Overflow));
    assert_eq!(
        met_cache::ByteSize::from_bytes(u64::MAX).saturating_add(met_cache::ByteSize::from_bytes(1)).bytes(),
        u64::MAX
    );
}

#[test]
fn predictor_records_and_filters_transitions() {
    let mut predictor = met_cache::AccessPredictor::with_confidence_threshold(FULL_HIT_RATE);
    predictor.record_access(Some(SOURCE_KEY), FIRST_TARGET_KEY);
    predictor.record_access(Some(SOURCE_KEY), SECOND_TARGET_KEY);

    assert_eq!(predictor.pattern_count(), 1);
    assert_eq!(predictor.predict_all(SOURCE_KEY).len(), EXPECTED_PREDICTION_COUNT);
    assert!(predictor.predict_next(SOURCE_KEY).is_empty());
}

#[test]
fn equally_likely_predictions_come_back_in_key_order() {
    // Every `HashMap` has its own random seed, so an unordered tie shows up as different
    // orders across fresh predictors.
    for _ in 0..64 {
        let mut predictor = met_cache::AccessPredictor::new();
        predictor.record_access(Some(SOURCE_KEY), SECOND_TARGET_KEY);
        predictor.record_access(Some(SOURCE_KEY), FIRST_TARGET_KEY);

        let keys: Vec<String> = predictor.predict_all(SOURCE_KEY).into_iter().map(|(key, _)| key).collect();

        assert_eq!(keys, [FIRST_TARGET_KEY, SECOND_TARGET_KEY]);
    }
}

#[test]
fn score_and_tier_rules_handle_positive_and_negative_cases() {
    let observed_at = observed_at();
    let later = observed_at + std::time::Duration::from_secs(FUTURE_SECONDS);
    let policy = met_cache::EvictionPolicy::default();
    let thresholds = met_cache::TierThresholds::default();
    let mut entry = met_cache::CacheEntry::new(
        sample_bytes(),
        met_cache::ByteSize::from_bytes(ENTRY_SIZE_BYTES),
        std::time::Duration::from_millis(COMPUTE_MILLIS),
        met_cache::CachePriority::Critical,
        observed_at,
    );

    let hot_score = met_cache::calculate_eviction_score(&policy, &entry, observed_at);
    entry.access_frequency = NORMAL_SCORE_FLOOR;
    entry.tier = met_cache::CacheTier::Warm;
    let cold_tier = thresholds.determine_tier(&entry, later);

    assert!(hot_score > NORMAL_SCORE_FLOOR);
    assert_eq!(cold_tier, met_cache::CacheTier::Cold);
}

#[test]
fn rejected_put_preserves_aged_entries_and_eviction_counters() {
    let created_at = observed_at();
    let later = created_at + std::time::Duration::from_secs(AGED_SECONDS);
    let mut cache = cache();
    for (key, bytes) in [(FIRST_KEY, FIRST_AGED_BYTES), (SECOND_KEY, SECOND_AGED_BYTES)] {
        cache.put(sized_request(key, bytes, met_cache::CachePriority::Normal, created_at)).unwrap();
    }

    let rejected =
        cache.put(sized_request(OVERSIZED_KEY, OVERSIZED_ENTRY_BYTES, met_cache::CachePriority::Normal, later));

    assert!(rejected.is_err());
    assert_eq!(cache.len(), 2);
    assert_eq!(cache.current_size().bytes(), FIRST_AGED_BYTES + SECOND_AGED_BYTES);
    assert_eq!(cache.stats().total_evictions, 0);
    assert!(cache.get_entry(FIRST_KEY).is_some());
    assert!(cache.get_entry(SECOND_KEY).is_some());
}

#[test]
fn put_fits_after_evicting_only_the_budget_shortfall() {
    let created_at = observed_at();
    let later = created_at + std::time::Duration::from_secs(AGED_SECONDS);
    let mut cache = cache();
    cache
        .put(sized_request(EVICTABLE_KEY, EVICTABLE_BYTES, met_cache::CachePriority::Normal, created_at))
        .unwrap();
    cache
        .put(sized_request(PROTECTED_KEY, PROTECTED_BYTES, met_cache::CachePriority::Normal, later))
        .unwrap();

    cache
        .put(sized_request(INCOMING_KEY, INCOMING_BYTES, met_cache::CachePriority::Normal, later))
        .expect("only 51,424 bytes of the 100,000-byte evictable entry are needed");

    assert!(cache.get_entry(EVICTABLE_KEY).is_none());
    assert!(cache.get_entry(PROTECTED_KEY).is_some());
    assert!(cache.get_entry(INCOMING_KEY).is_some());
    assert_eq!(cache.current_size().bytes(), PROTECTED_BYTES + INCOMING_BYTES);
    assert_eq!(cache.stats().total_evictions, 1);
}

#[test]
fn a_read_right_after_insert_keeps_the_entry_hot() {
    let created_at = observed_at();
    let mut cache = cache();
    cache
        .put(sized_request(FIRST_KEY, ENTRY_SIZE_BYTES, met_cache::CachePriority::Normal, created_at))
        .unwrap();

    // Two accesses within the first second are a high rate, not a drop to Warm.
    cache.get(FIRST_KEY, None, created_at + std::time::Duration::from_millis(500));

    assert_eq!(cache.get_entry(FIRST_KEY).unwrap().tier, met_cache::CacheTier::Hot);
}

#[test]
fn eviction_ranks_entries_by_how_idle_they_are_now_not_by_the_tier_of_their_last_read() {
    const IDLE_KEY: &str = "idle";
    const USED_KEY: &str = "used";
    const NEW_KEY: &str = "new";
    const MID_SECONDS: u64 = 120;
    const LATE_SECONDS: u64 = 700;
    let created_at = observed_at();
    let mut cache = cache();
    for key in [IDLE_KEY, USED_KEY] {
        cache
            .put(sized_request(key, SECOND_AGED_BYTES, met_cache::CachePriority::Normal, created_at))
            .unwrap();
    }
    // `used` is read once, `idle` never; later both have gone quiet, `idle` for longer.
    cache.get(USED_KEY, None, created_at + std::time::Duration::from_secs(MID_SECONDS));

    let late = created_at + std::time::Duration::from_secs(LATE_SECONDS);
    cache
        .put(sized_request(NEW_KEY, SECOND_AGED_BYTES, met_cache::CachePriority::Normal, late))
        .unwrap();

    assert!(cache.get_entry(IDLE_KEY).is_none(), "the entry nobody read is the one to evict");
    assert!(cache.get_entry(USED_KEY).is_some());
    assert!(cache.get_entry(NEW_KEY).is_some());
}

#[test]
fn replacing_a_key_never_evicts_it_and_stays_within_budget() {
    let created_at = observed_at();
    let later = created_at + std::time::Duration::from_secs(AGED_SECONDS);
    let mut cache = cache();
    cache
        .put(sized_request(REPLACED_KEY, REPLACED_BYTES, met_cache::CachePriority::Low, created_at))
        .unwrap();
    cache
        .put(sized_request(NEIGHBOR_KEY, NEIGHBOR_BYTES, met_cache::CachePriority::High, created_at))
        .unwrap();

    let replacement = met_cache::PutEntry {
        data: vec![REPLACEMENT_BYTE],
        ..sized_request(REPLACED_KEY, GROWN_REPLACEMENT_BYTES, met_cache::CachePriority::Low, later)
    };
    cache.put(replacement).unwrap();

    assert!(cache.current_size() <= cache.max_size());
    assert_eq!(cache.current_size().bytes(), GROWN_REPLACEMENT_BYTES);
    assert_eq!(cache.len(), 1);
    assert_eq!(cache.get_entry(REPLACED_KEY).map(|entry| entry.data.clone()), Some(vec![REPLACEMENT_BYTE]));
}

#[test]
fn memory_pressure_budget_is_enforced_by_the_put_that_observes_it() {
    let created_at = observed_at();
    let later = created_at + std::time::Duration::from_secs(AGED_SECONDS);
    let mut cache: met_cache::TieredCache<Vec<u8>> =
        met_cache::TieredCache::new(met_cache::ByteSize::from_mib(TWO_MEBIBYTES).unwrap()).unwrap();
    for key in [FIRST_KEY, SECOND_KEY, THIRD_KEY] {
        cache
            .put(sized_request(key, PRESSURE_ENTRY_BYTES, met_cache::CachePriority::Normal, created_at))
            .unwrap();
    }
    cache.set_pressure_fn(|| Some(met_cache::MemoryPressure::Critical));

    cache.put(sized_request(TINY_KEY, TINY_BYTES, met_cache::CachePriority::Normal, later)).unwrap();

    assert_eq!(cache.max_size().bytes(), BYTES_PER_MEBIBYTE);
    assert!(cache.current_size() <= cache.max_size());
    assert!(cache.get_entry(TINY_KEY).is_some());
}

#[test]
fn rejected_put_leaves_the_adaptive_budget_unchanged() {
    let mut cache = cache();
    cache.set_pressure_fn(|| Some(met_cache::MemoryPressure::Low));

    let rejected =
        cache.put(sized_request(OVERSIZED_KEY, GROWTH_BLOCKED_BYTES, met_cache::CachePriority::Normal, observed_at()));

    assert!(rejected.is_err());
    assert_eq!(cache.max_size().bytes(), BYTES_PER_MEBIBYTE);
    cache
        .put(sized_request(TINY_KEY, TINY_BYTES, met_cache::CachePriority::Normal, observed_at()))
        .unwrap();
    assert!(cache.max_size().bytes() > BYTES_PER_MEBIBYTE);
}

#[test]
fn rejected_put_does_not_evict_for_the_entry_count_bound() {
    let created_at = observed_at();
    let mut cache = count_bound_cache(created_at);
    let full = u64::from(met_cache::MAX_CACHE_ENTRIES);
    let now = created_at + std::time::Duration::from_millis(full);

    let rejected =
        cache.put(sized_request(OVERSIZED_KEY, BUDGET_BREAKING_BYTES, met_cache::CachePriority::Normal, now));

    assert!(rejected.is_err());
    assert_eq!(cache.len(), full);
    assert_eq!(cache.stats().total_evictions, 0);
    cache
        .put(sized_request(ACCEPTED_COUNT_KEY, COUNT_ENTRY_BYTES, met_cache::CachePriority::Normal, now))
        .unwrap();
    assert_eq!(cache.len(), full);
    assert!(cache.get_entry(OLDEST_COUNT_KEY).is_none());
    assert!(cache.get_entry(ACCEPTED_COUNT_KEY).is_some());
    assert_eq!(cache.stats().total_evictions, 1);
}

#[test]
fn replacing_a_key_at_the_entry_bound_evicts_nothing() {
    let created_at = observed_at();
    let mut cache = count_bound_cache(created_at);
    let full = u64::from(met_cache::MAX_CACHE_ENTRIES);
    let now = created_at + std::time::Duration::from_millis(full);
    let replaced_key = count_key(REPLACED_COUNT_INDEX);

    cache
        .put(sized_request(&replaced_key, REPLACEMENT_COUNT_BYTES, met_cache::CachePriority::Normal, now))
        .unwrap();

    assert_eq!(cache.len(), full);
    assert_eq!(cache.stats().total_evictions, 0);
    assert!(cache.get_entry(OLDEST_COUNT_KEY).is_some());
    assert_eq!(cache.get_entry(&replaced_key).map(|entry| entry.size.bytes()), Some(REPLACEMENT_COUNT_BYTES));
}

#[test]
fn deterministic_put_sequences_stay_within_budget_and_reject_atomically() {
    let priorities = [
        met_cache::CachePriority::Low,
        met_cache::CachePriority::Normal,
        met_cache::CachePriority::High,
        met_cache::CachePriority::Critical,
    ];
    let created_at = observed_at();
    let mut cache = cache();
    let mut seed = MODEL_SEED;
    let mut accepted = 0_u32;
    let mut rejected = 0_u32;
    for step in 0..MODEL_STEPS {
        seed = seed.wrapping_mul(LCG_MULTIPLIER).wrapping_add(LCG_INCREMENT);
        let key = format!("model-{}", (seed >> 33) % MODEL_KEY_COUNT);
        let bytes = (seed >> 11) % MODEL_MAX_ENTRY_BYTES + 1;
        let priority = priorities[usize::try_from((seed >> 7) % PRIORITY_COUNT).unwrap()];
        let now = created_at + std::time::Duration::from_secs(u64::from(step) * MODEL_STEP_SECONDS);
        let before = model_snapshot(&cache);

        match cache.put(sized_request(&key, bytes, priority, now)) {
            Ok(()) => {
                accepted += 1;
                assert!(cache.current_size() <= cache.max_size(), "step {step} exceeded the budget");
                assert_eq!(cache.get_entry(&key).map(|entry| entry.size.bytes()), Some(bytes));
                let after = model_snapshot(&cache);
                assert_eq!(after.current_bytes, after.accounted_bytes, "step {step} desynchronized byte accounting");
            }
            Err(_) => {
                rejected += 1;
                assert_eq!(model_snapshot(&cache), before, "step {step} rejected a put but changed the cache");
            }
        }
    }
    assert!(accepted > 0 && rejected > 0, "sequence must exercise both outcomes: {accepted}/{rejected}");
    assert!(cache.stats().total_evictions > 0);
}

fn observed_at() -> web_time::Instant {
    web_time::Instant::now()
}

fn sample_bytes() -> Vec<u8> {
    vec![
        FIRST_SAMPLE_BYTE,
        SECOND_SAMPLE_BYTE,
        THIRD_SAMPLE_BYTE,
        FOURTH_SAMPLE_BYTE,
    ]
}

fn put_request(
    key: &str,
    data: Vec<u8>,
    size: met_cache::ByteSize,
    computation_cost: std::time::Duration,
    observed_at: web_time::Instant,
) -> met_cache::PutEntry<Vec<u8>> {
    met_cache::PutEntry {
        key: key.to_string(),
        data,
        size,
        computation_cost,
        priority: met_cache::CachePriority::Normal,
        observed_at,
    }
}

fn sized_request(
    key: &str,
    bytes: u64,
    priority: met_cache::CachePriority,
    observed_at: web_time::Instant,
) -> met_cache::PutEntry<Vec<u8>> {
    met_cache::PutEntry {
        priority,
        ..put_request(
            key,
            sample_bytes(),
            met_cache::ByteSize::from_bytes(bytes),
            std::time::Duration::from_millis(COMPUTE_MILLIS),
            observed_at,
        )
    }
}

fn count_key(index: u32) -> String {
    format!("key-{index:05}")
}

fn count_bound_cache(created_at: web_time::Instant) -> met_cache::TieredCache<Vec<u8>> {
    let mut cache = cache();
    for index in 0..met_cache::MAX_CACHE_ENTRIES {
        let observed_at = created_at + std::time::Duration::from_millis(u64::from(index));
        let request =
            sized_request(&count_key(index), COUNT_ENTRY_BYTES, met_cache::CachePriority::Normal, observed_at);
        cache.put(request).unwrap();
    }
    cache
}

#[derive(Debug, PartialEq, Eq)]
struct ModelSnapshot {
    entries: u64,
    current_bytes: u64,
    accounted_bytes: u64,
    evictions: u64,
    sizes: Vec<Option<u64>>,
}

fn model_snapshot(cache: &met_cache::TieredCache<Vec<u8>>) -> ModelSnapshot {
    let sizes: Vec<Option<u64>> = (0..MODEL_KEY_COUNT)
        .map(|index| cache.get_entry(&format!("model-{index}")).map(|entry| entry.size.bytes()))
        .collect();
    ModelSnapshot {
        entries: cache.len(),
        current_bytes: cache.current_size().bytes(),
        accounted_bytes: sizes.iter().flatten().sum(),
        evictions: cache.stats().total_evictions,
        sizes,
    }
}
