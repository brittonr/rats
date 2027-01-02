mod common;

const REPLACEMENT_SIZE_BYTES: u64 = 2;
const REPLACEMENT_COMPUTE_MILLIS: u64 = 10;
const FUTURE_SECONDS: u64 = 600;
const FULL_HIT_RATE: f64 = 1.0;
const NORMAL_SCORE_FLOOR: f64 = 0.0;
const SOURCE_KEY: &str = "source";
const FIRST_TARGET_KEY: &str = "first";
const SECOND_TARGET_KEY: &str = "second";
const EXPECTED_PREDICTION_COUNT: usize = 2;
const CACHE_KEY: &str = "key";
const OVERSIZED_KEY: &str = "oversized";
const EMPTY_KEY_ERROR: &str = "cache key cannot be empty";
const ZERO_BYTE_ERROR: &str = "cache entry size_bytes must be greater than zero";

#[test]
fn undersized_budget_is_rejected_instead_of_clamped() {
    assert!(matches!(
        met_cache::Tiered::<Vec<u8>>::new(met_cache::ByteSize::from_bytes(1)),
        Err(met_cache::CreationError::BudgetTooSmall)
    ));
}

#[test]
fn cache_put_get_and_stats_record_hit() {
    let observed_at = web_time::Instant::now();
    let mut cache = common::try_cache().unwrap();
    let data = common::sample_bytes();

    cache
        .put(common::put_request(
            CACHE_KEY,
            data.clone(),
            met_cache::ByteSize::from_bytes(common::ENTRY_SIZE_BYTES),
            std::time::Duration::from_millis(common::COMPUTE_MILLIS),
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
    assert_eq!(stats.average_compute_millis, common::COMPUTE_MILLIS as f64);
    assert_eq!(stats.total_size.bytes(), common::ENTRY_SIZE_BYTES);
    assert_eq!(stats.time_saved, std::time::Duration::from_millis(common::COMPUTE_MILLIS));
}

#[test]
fn cache_put_rejects_empty_key_and_zero_size_atomically() {
    let observed_at = web_time::Instant::now();
    let mut cache = common::try_cache().unwrap();

    let empty_key_error = cache
        .put(common::put_request(
            "",
            common::sample_bytes(),
            met_cache::ByteSize::from_bytes(common::ENTRY_SIZE_BYTES),
            std::time::Duration::from_millis(common::COMPUTE_MILLIS),
            observed_at,
        ))
        .expect_err("empty key must be rejected");
    let zero_byte_error = cache
        .put(common::put_request(
            CACHE_KEY,
            common::sample_bytes(),
            met_cache::ByteSize::ZERO,
            std::time::Duration::from_millis(common::COMPUTE_MILLIS),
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
        data: common::sample_bytes(),
        size_bytes: 0,
        computation_millis: common::COMPUTE_MILLIS,
        priority: met_cache::Priority::Normal,
        observed_at: web_time::Instant::now(),
    };
    let error = raw.validate().err().expect("zero raw size is invalid");

    assert_eq!(error.reason, ZERO_BYTE_ERROR);
    assert_eq!(error.raw.size_bytes, 0);
    assert_eq!(error.raw.computation_millis, common::COMPUTE_MILLIS);
}

#[test]
fn oversized_entry_returns_error_without_mutating_cache() {
    let observed_at = web_time::Instant::now();
    let mut cache = common::try_cache().unwrap();
    let result = cache.put(common::put_request(
        CACHE_KEY,
        common::sample_bytes(),
        met_cache::ByteSize::from_bytes(common::OVERSIZED_ENTRY_BYTES),
        std::time::Duration::from_millis(common::COMPUTE_MILLIS),
        observed_at,
    ));

    assert!(result.is_err());
    assert_eq!(cache.len(), 0);
    assert_eq!(cache.current_size(), met_cache::ByteSize::ZERO);
}

#[test]
fn replacement_and_clear_update_typed_size_counter() {
    let observed_at = web_time::Instant::now();
    let mut cache = common::try_cache().unwrap();

    cache
        .put(common::put_request(
            CACHE_KEY,
            common::sample_bytes(),
            met_cache::ByteSize::from_bytes(common::ENTRY_SIZE_BYTES),
            std::time::Duration::from_millis(common::COMPUTE_MILLIS),
            observed_at,
        ))
        .unwrap();
    cache
        .put(common::put_request(
            CACHE_KEY,
            vec![common::REPLACEMENT_BYTE],
            met_cache::ByteSize::from_bytes(REPLACEMENT_SIZE_BYTES),
            std::time::Duration::from_millis(REPLACEMENT_COMPUTE_MILLIS),
            observed_at,
        ))
        .unwrap();

    assert_eq!(cache.len(), 1);
    assert_eq!(cache.current_size().bytes(), REPLACEMENT_SIZE_BYTES);
    assert_eq!(cache.get(CACHE_KEY, None, observed_at), Some(vec![common::REPLACEMENT_BYTE]));
    cache.clear();
    assert_eq!(cache.current_size(), met_cache::ByteSize::ZERO);
}

#[test]
fn byte_size_conversion_is_exact_checked_and_saturating() {
    assert_eq!(met_cache::ByteSize::from_mib(1).unwrap().bytes(), common::BYTES_PER_MEBIBYTE);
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
    let observed_at = web_time::Instant::now();
    let later = observed_at + std::time::Duration::from_secs(FUTURE_SECONDS);
    let policy = met_cache::EvictionPolicy::default();
    let thresholds = met_cache::TierThresholds::default();
    let mut entry = met_cache::Entry::new(
        common::sample_bytes(),
        met_cache::ByteSize::from_bytes(common::ENTRY_SIZE_BYTES),
        std::time::Duration::from_millis(common::COMPUTE_MILLIS),
        met_cache::Priority::Critical,
        observed_at,
    );

    let hot_score = met_cache::calculate_eviction_score(&policy, &entry, observed_at);
    entry.access_frequency = NORMAL_SCORE_FLOOR;
    entry.tier = met_cache::Tier::Warm;
    let cold_tier = thresholds.determine_tier(&entry, later);

    assert!(hot_score > NORMAL_SCORE_FLOOR);
    assert_eq!(cold_tier, met_cache::Tier::Cold);
}

#[test]
fn get_ref_borrows_without_cloning_or_mutating_stats() {
    let observed_at = web_time::Instant::now();
    let mut cache = common::try_cache().unwrap();
    let data = common::sample_bytes();
    cache
        .try_put(common::put_request(
            CACHE_KEY,
            data.clone(),
            met_cache::ByteSize::from_bytes(common::ENTRY_SIZE_BYTES),
            std::time::Duration::from_millis(common::COMPUTE_MILLIS),
            observed_at,
        ))
        .unwrap();

    assert_eq!(cache.get_ref(CACHE_KEY), Some(&data));
    assert_eq!(cache.get_ref("missing"), None);
    let stats = cache.stats();
    assert_eq!(stats.total_hits, 0);
    assert_eq!(stats.total_misses, 0);
}

#[test]
fn try_put_returns_typed_errors_for_invalid_and_insufficient_space_inputs() {
    let now = web_time::Instant::now();
    let mut cache = common::try_cache().unwrap();

    assert_eq!(
        cache.try_put(common::put_request(
            "",
            common::sample_bytes(),
            met_cache::ByteSize::from_bytes(common::ENTRY_SIZE_BYTES),
            std::time::Duration::from_millis(common::COMPUTE_MILLIS),
            now,
        )),
        Err(met_cache::PutError::EmptyKey)
    );
    assert_eq!(
        cache.try_put(common::put_request(
            CACHE_KEY,
            common::sample_bytes(),
            met_cache::ByteSize::ZERO,
            std::time::Duration::from_millis(common::COMPUTE_MILLIS),
            now,
        )),
        Err(met_cache::PutError::ZeroSize)
    );
    assert_eq!(
        cache.try_put(common::put_request(
            OVERSIZED_KEY,
            common::sample_bytes(),
            met_cache::ByteSize::from_bytes(common::OVERSIZED_ENTRY_BYTES),
            std::time::Duration::from_millis(common::COMPUTE_MILLIS),
            now,
        )),
        Err(met_cache::PutError::InsufficientSpace {
            needed_bytes: 1,
            evictable_bytes: 0,
        })
    );
}
