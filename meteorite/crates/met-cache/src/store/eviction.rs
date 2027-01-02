//! Indexed and heap-assisted victim selection.

const INITIAL_HEAP_CAPACITY: usize = 16;

/// Max-heap candidate ordered by `(score, key)` so the highest-score kept
/// candidate sits at the top of the heap and can be shed once lower-score
/// victims cover the byte target.
#[derive(Debug)]
struct ScoredVictim<'a> {
    score: f64,
    key: &'a str,
    size_bytes: u64,
}

impl PartialEq for ScoredVictim<'_> {
    fn eq(&self, other: &Self) -> bool {
        self.score.total_cmp(&other.score) == std::cmp::Ordering::Equal && self.key == other.key
    }
}

impl Eq for ScoredVictim<'_> {}

impl PartialOrd for ScoredVictim<'_> {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for ScoredVictim<'_> {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.score.total_cmp(&other.score).then_with(|| self.key.cmp(other.key))
    }
}

pub(crate) struct BudgetContext<'a, V: Clone> {
    pub entries: &'a std::collections::HashMap<String, crate::item::Entry<V>>,
    pub creation_index: &'a std::collections::BTreeSet<(web_time::Instant, String)>,
    pub policy: &'a crate::rules::EvictionPolicy,
    pub thresholds: &'a crate::rules::TierThresholds,
    pub current_size_bytes: u64,
    pub max_size_bytes: u64,
}

/// Picks the lowest-score evictable entries until the byte shortfall plus
/// headroom is covered, using the creation-time index to skip young entries
/// and a bounded max-heap to avoid sorting non-victims.
pub(crate) fn select_byte_victims<V: Clone>(
    context: &BudgetContext<'_, V>,
    request: &super::PutEntry<V>,
) -> Result<Vec<String>, super::PutError> {
    debug_assert!(
        context.max_size_bytes >= super::support::MIN_CACHE_SIZE_BYTES,
        "budget must respect minimum cache size"
    );
    let released_bytes = context.entries.get(&request.key).map_or(0, |entry| entry.size.bytes());
    let projected_bytes = context
        .current_size_bytes
        .saturating_sub(released_bytes)
        .saturating_add(request.size.bytes());
    let shortfall_bytes = projected_bytes.saturating_sub(context.max_size_bytes);
    if shortfall_bytes == 0 {
        return Ok(Vec::new());
    }

    let headroom_bytes = context.max_size_bytes / super::support::SIZE_ADJUSTMENT_DIVISOR;
    let target_bytes = shortfall_bytes.saturating_add(headroom_bytes);
    let (heap, evictable_bytes) = collect_victim_heap(context, request, target_bytes);

    if evictable_bytes < shortfall_bytes {
        return Err(super::PutError::InsufficientSpace {
            needed_bytes: shortfall_bytes,
            evictable_bytes,
        });
    }

    let sorted = heap.into_sorted_vec();
    let mut victims = Vec::with_capacity(sorted.len());
    for candidate in sorted {
        victims.push(candidate.key.to_string());
    }
    debug_assert!(!victims.is_empty(), "non-zero shortfall requires at least one victim");
    Ok(victims)
}

/// Selects the least recently accessed entry in O(1) via the ordered LRU index
/// when inserting a new key would otherwise exceed the entry bound.
pub(crate) fn select_count_victim<V: Clone>(
    entries: &std::collections::HashMap<String, crate::item::Entry<V>>,
    lru_index: &std::collections::BTreeSet<(web_time::Instant, String)>,
    request: &super::PutEntry<V>,
    byte_victim_count: usize,
) -> Option<String> {
    let is_replacement = entries.contains_key(&request.key);
    let retained_entries = entries.len().saturating_sub(byte_victim_count);
    if is_replacement || retained_entries < super::support::MAX_CACHE_ENTRY_CAPACITY {
        return None;
    }
    debug_assert_eq!(byte_victim_count, 0, "count bound reached only without byte victims");
    lru_index.first().map(|(_, key)| key.clone())
}

fn collect_victim_heap<'a, V: Clone>(
    context: &BudgetContext<'a, V>,
    request: &super::PutEntry<V>,
    target_bytes: u64,
) -> (std::collections::BinaryHeap<ScoredVictim<'a>>, u64) {
    debug_assert!(target_bytes > 0, "victim heap collection requires a positive byte target");
    let now = request.observed_at;
    let mut heap: std::collections::BinaryHeap<ScoredVictim<'a>> =
        std::collections::BinaryHeap::with_capacity(INITIAL_HEAP_CAPACITY);
    let mut heap_bytes = 0_u64;
    let mut evictable_bytes = 0_u64;

    for (created_at, key) in context.creation_index {
        let age_seconds = now.saturating_duration_since(*created_at).as_secs();
        if age_seconds < context.policy.min_age_seconds {
            break;
        }
        if *key == request.key {
            continue;
        }
        let Some(entry) = context.entries.get(key) else {
            continue;
        };
        let size_bytes = entry.size.bytes();
        evictable_bytes = evictable_bytes.saturating_add(size_bytes);

        let standing = crate::rules::EntryStanding {
            tier: context.thresholds.current_tier(entry, now),
            frequency_per_minute: entry.frequency_at(now),
            now,
        };
        let score = crate::rules::calculate_eviction_score_at(context.policy, entry, standing);
        let candidate = ScoredVictim {
            score,
            key: key.as_str(),
            size_bytes,
        };

        let should_push = match heap.peek() {
            None => true,
            Some(_) if heap_bytes < target_bytes => true,
            Some(worst) => candidate < *worst,
        };
        if should_push {
            heap_bytes = heap_bytes.saturating_add(size_bytes);
            heap.push(candidate);
            prune_excess_victims(&mut heap, &mut heap_bytes, target_bytes);
        }
    }

    debug_assert!(heap_bytes <= evictable_bytes, "kept victim bytes cannot exceed evictable total");
    (heap, evictable_bytes)
}

fn prune_excess_victims(
    heap: &mut std::collections::BinaryHeap<ScoredVictim<'_>>,
    heap_bytes: &mut u64,
    target_bytes: u64,
) {
    let max_pops = heap.len();
    for _ in 0..max_pops {
        let can_drop = heap
            .peek()
            .is_some_and(|top| heap_bytes.saturating_sub(top.size_bytes) >= target_bytes);
        if !can_drop {
            break;
        }
        if let Some(popped) = heap.pop() {
            *heap_bytes = heap_bytes.saturating_sub(popped.size_bytes);
        }
    }
}
