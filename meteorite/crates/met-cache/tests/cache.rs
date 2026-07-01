const TEST_CACHE_SIZE_MEBIBYTES: u32 = 1;
const BYTES_PER_MEBIBYTE: u64 = 1_048_576;
const OVERSIZED_ENTRY_BYTES: u64 = 1_048_577;
const ENTRY_SIZE_BYTES: u64 = 4;
const REPLACEMENT_SIZE_BYTES: u64 = 2;
const ZERO_ENTRY_SIZE_BYTES: u64 = 0;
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

#[test]
fn cache_put_get_and_stats_record_hit() {
    let observed_at = observed_at();
    let mut cache = met_cache::TieredCache::new(TEST_CACHE_SIZE_MEBIBYTES);
    let data = sample_bytes();

    cache
        .put(put_request(
            CACHE_KEY,
            data.clone(),
            FixtureEntry {
                size_bytes: ENTRY_SIZE_BYTES,
                computation_millis: COMPUTE_MILLIS,
            },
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
}

#[test]
fn cache_put_rejects_empty_key_and_zero_size() {
    let observed_at = observed_at();
    let mut cache = met_cache::TieredCache::new(TEST_CACHE_SIZE_MEBIBYTES);

    let empty_key_error = cache
        .put(put_request(
            "",
            sample_bytes(),
            FixtureEntry {
                size_bytes: ENTRY_SIZE_BYTES,
                computation_millis: COMPUTE_MILLIS,
            },
            observed_at,
        ))
        .expect_err("empty key must be rejected");
    let zero_byte_error = cache
        .put(put_request(
            CACHE_KEY,
            sample_bytes(),
            FixtureEntry {
                size_bytes: ZERO_ENTRY_SIZE_BYTES,
                computation_millis: COMPUTE_MILLIS,
            },
            observed_at,
        ))
        .expect_err("zero-size entries must be rejected");

    assert_eq!(empty_key_error, EMPTY_KEY_ERROR);
    assert_eq!(zero_byte_error, ZERO_BYTE_ERROR);
    assert_eq!(cache.len(), 0);
    assert_eq!(cache.current_size_bytes(), 0);
}

#[test]
fn oversized_entry_returns_error_without_mutating_cache() {
    let observed_at = observed_at();
    let mut cache = met_cache::TieredCache::new(TEST_CACHE_SIZE_MEBIBYTES);

    let result = cache.put(put_request(
        CACHE_KEY,
        sample_bytes(),
        FixtureEntry {
            size_bytes: OVERSIZED_ENTRY_BYTES,
            computation_millis: COMPUTE_MILLIS,
        },
        observed_at,
    ));

    assert!(result.is_err());
    assert_eq!(cache.len(), 0);
    assert_eq!(cache.current_size_bytes(), 0);
}

#[test]
fn replacement_updates_size_counter() {
    let observed_at = observed_at();
    let mut cache = met_cache::TieredCache::new(TEST_CACHE_SIZE_MEBIBYTES);

    cache
        .put(put_request(
            CACHE_KEY,
            sample_bytes(),
            FixtureEntry {
                size_bytes: ENTRY_SIZE_BYTES,
                computation_millis: COMPUTE_MILLIS,
            },
            observed_at,
        ))
        .unwrap();
    cache
        .put(put_request(
            CACHE_KEY,
            vec![REPLACEMENT_BYTE],
            FixtureEntry {
                size_bytes: REPLACEMENT_SIZE_BYTES,
                computation_millis: REPLACEMENT_COMPUTE_MILLIS,
            },
            observed_at,
        ))
        .unwrap();

    assert_eq!(cache.len(), 1);
    assert_eq!(cache.current_size_bytes(), REPLACEMENT_SIZE_BYTES);
    assert_eq!(cache.get(CACHE_KEY, None, observed_at), Some(vec![REPLACEMENT_BYTE]));
}

#[test]
fn predictor_records_and_filters_transitions() {
    let mut predictor = met_cache::AccessPredictor::with_confidence_threshold(FULL_HIT_RATE);

    predictor.record_access(Some(SOURCE_KEY), FIRST_TARGET_KEY);
    predictor.record_access(Some(SOURCE_KEY), SECOND_TARGET_KEY);
    let all_predictions = predictor.predict_all(SOURCE_KEY);
    let filtered_predictions = predictor.predict_next(SOURCE_KEY);

    assert_eq!(predictor.pattern_count(), 1);
    assert_eq!(all_predictions.len(), EXPECTED_PREDICTION_COUNT);
    assert!(filtered_predictions.is_empty());
}

#[test]
fn score_and_tier_rules_handle_positive_and_negative_cases() {
    let observed_at = observed_at();
    let later = observed_at + std::time::Duration::from_secs(FUTURE_SECONDS);
    let policy = met_cache::EvictionPolicy::default();
    let thresholds = met_cache::TierThresholds::default();
    let mut entry = met_cache::CacheEntry::new(
        sample_bytes(),
        ENTRY_SIZE_BYTES,
        COMPUTE_MILLIS,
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

struct FixtureEntry {
    size_bytes: u64,
    computation_millis: u64,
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
    entry: FixtureEntry,
    observed_at: web_time::Instant,
) -> met_cache::PutEntry<Vec<u8>> {
    met_cache::PutEntry {
        key: key.to_string(),
        data,
        size_bytes: entry.size_bytes,
        computation_millis: entry.computation_millis,
        priority: met_cache::CachePriority::Normal,
        observed_at,
    }
}

#[test]
fn byte_constants_remain_consistent() {
    assert!(OVERSIZED_ENTRY_BYTES > BYTES_PER_MEBIBYTE);
}
