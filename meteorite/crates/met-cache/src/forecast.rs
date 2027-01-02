//! Bounded Markov-chain access forecasting.

/// Maximum number of unique source keys tracked.
pub const MAX_PREDICTOR_PATTERNS: u32 = 1_000;
/// Maximum number of transitions stored per source key.
pub const MAX_TRANSITIONS_PER_KEY: u32 = 100;

const MAX_PREDICTOR_PATTERN_CAPACITY: usize = 1_000;
const MAX_TRANSITION_CAPACITY: usize = 100;
const INITIAL_PATTERN_CAPACITY: usize = 64;
const INITIAL_TRANSITION_CAPACITY: usize = 16;
const DEFAULT_CONFIDENCE_THRESHOLD: f64 = 0.7;
const MIN_CONFIDENCE_THRESHOLD: f64 = 0.0;
const MAX_CONFIDENCE_THRESHOLD: f64 = 1.0;

type TransitionCounts = std::collections::HashMap<String, u32>;
type PatternMap = std::collections::HashMap<String, TransitionCounts>;

/// Markov-chain access predictor.
pub struct AccessPredictor {
    /// from_key → (to_key → count)
    patterns: PatternMap,
    /// Minimum confidence (0.0–1.0) for a prediction to be returned.
    confidence_threshold: f64,
}

impl AccessPredictor {
    /// Create a predictor with the default confidence threshold.
    pub fn new() -> Self {
        Self {
            patterns: std::collections::HashMap::with_capacity(INITIAL_PATTERN_CAPACITY),
            confidence_threshold: DEFAULT_CONFIDENCE_THRESHOLD,
        }
    }

    /// Create a predictor with a custom confidence threshold, clamped to 0.0–1.0.
    pub fn with_confidence_threshold(threshold: f64) -> Self {
        Self {
            patterns: std::collections::HashMap::with_capacity(INITIAL_PATTERN_CAPACITY),
            confidence_threshold: threshold.clamp(MIN_CONFIDENCE_THRESHOLD, MAX_CONFIDENCE_THRESHOLD),
        }
    }

    /// Record a transition from `from` to `to`.
    pub fn record_access(&mut self, from: Option<&str>, to: &str) {
        let Some(from_key) = from else { return };

        if !self.patterns.contains_key(from_key) && self.patterns.len() >= MAX_PREDICTOR_PATTERN_CAPACITY {
            return;
        }

        let transitions = self
            .patterns
            .entry(from_key.to_string())
            .or_insert_with(|| std::collections::HashMap::with_capacity(INITIAL_TRANSITION_CAPACITY));

        if !transitions.contains_key(to) && transitions.len() >= MAX_TRANSITION_CAPACITY {
            return;
        }

        let next_count = transitions.get(to).copied().unwrap_or_default().saturating_add(1);
        transitions.insert(to.to_string(), next_count);
    }

    /// Predict next likely keys given `current`.
    pub fn predict_next(&self, current: &str) -> Vec<(String, f64)> {
        self.predictions(current, true)
    }

    /// Return all predictions for `current`, ignoring the confidence threshold.
    pub fn predict_all(&self, current: &str) -> Vec<(String, f64)> {
        self.predictions(current, false)
    }

    /// Clear all recorded patterns.
    pub fn clear(&mut self) {
        self.patterns.clear();
    }

    /// Number of unique source keys being tracked.
    pub fn pattern_count(&self) -> u64 {
        count_as_u64(self.patterns.len())
    }

    fn predictions(&self, current: &str, should_filter: bool) -> Vec<(String, f64)> {
        debug_assert!(
            (MIN_CONFIDENCE_THRESHOLD..=MAX_CONFIDENCE_THRESHOLD).contains(&self.confidence_threshold),
            "confidence threshold must stay within [0.0, 1.0]"
        );
        let Some(transitions) = self.patterns.get(current) else {
            return Vec::new();
        };

        let total = transitions.values().copied().fold(0_u32, u32::saturating_add);
        if total == 0 {
            return Vec::new();
        }

        let threshold = if should_filter {
            self.confidence_threshold
        } else {
            MIN_CONFIDENCE_THRESHOLD
        };

        let mut predictions: Vec<_> = transitions
            .iter()
            .map(|(next, count)| (next.clone(), *count as f64 / total as f64))
            .filter(|(_, confidence)| *confidence >= threshold)
            .collect();

        // Most likely first; equally likely targets by key, because `transitions` is a
        // `HashMap` and its iteration order differs between instances and runs.
        predictions.sort_by(|a, b| b.1.total_cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
        debug_assert!(predictions.len() <= MAX_TRANSITION_CAPACITY, "predictions bounded per key");
        predictions
    }
}

impl Default for AccessPredictor {
    fn default() -> Self {
        Self::new()
    }
}

fn count_as_u64(count: usize) -> u64 {
    if let Ok(value) = u64::try_from(count) {
        return value;
    }
    u64::from(MAX_PREDICTOR_PATTERNS)
}
