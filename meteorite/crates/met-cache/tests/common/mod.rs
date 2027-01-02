#![allow(dead_code)]

pub const TEST_CACHE_SIZE_MEBIBYTES: u64 = 1;
pub const BYTES_PER_MEBIBYTE: u64 = 1_048_576;
pub const OVERSIZED_ENTRY_BYTES: u64 = 1_048_577;
pub const ENTRY_SIZE_BYTES: u64 = 4;
pub const COMPUTE_MILLIS: u64 = 50;
pub const FIRST_SAMPLE_BYTE: u8 = 11;
pub const SECOND_SAMPLE_BYTE: u8 = 13;
pub const THIRD_SAMPLE_BYTE: u8 = 17;
pub const FOURTH_SAMPLE_BYTE: u8 = 19;
pub const REPLACEMENT_BYTE: u8 = 23;

pub fn try_cache() -> Result<met_cache::Tiered<Vec<u8>>, met_cache::CreationError> {
    let budget = met_cache::ByteSize::from_mib(TEST_CACHE_SIZE_MEBIBYTES)
        .map_err(|_| met_cache::CreationError::BudgetOverflow)?;
    met_cache::Tiered::new(budget)
}

pub fn sample_bytes() -> Vec<u8> {
    vec![FIRST_SAMPLE_BYTE, SECOND_SAMPLE_BYTE, THIRD_SAMPLE_BYTE, FOURTH_SAMPLE_BYTE]
}

pub fn put_request(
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
        priority: met_cache::Priority::Normal,
        observed_at,
    }
}

pub fn sized_request(
    key: &str,
    bytes: u64,
    priority: met_cache::Priority,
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
