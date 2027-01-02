//! Data models for captured OpenTelemetry spans and per-component bottleneck summaries.

/// Hard cap on recorded spans per capture session to prevent unbounded growth.
pub const MAX_RECORDED_SPANS: u32 = 262_144;

/// Schema version for the component bottleneck report.
pub const BOTTLENECK_SCHEMA: &str = "rats.telemetry.component-bottlenecks.v1";

/// One completed tracing span captured by [`crate::ComponentTelemetryLayer`].
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize)]
pub struct RecordedSpan {
    /// Deterministic 16-hex-char OpenTelemetry span identifier.
    pub span_id: String,
    /// Parent span identifier, or empty string for a root span.
    pub parent_span_id: String,
    /// Span name (e.g. `splat.lod_select`, `tui.widget_render`).
    pub name: String,
    /// Rust module target of the span.
    pub target: String,
    /// Logical component attribution (`component` field or derived from name/target).
    pub component: String,
    /// Start timestamp in nanoseconds since Unix epoch.
    pub start_time_unix_nano: u64,
    /// End timestamp in nanoseconds since Unix epoch.
    pub end_time_unix_nano: u64,
    /// Elapsed wall duration in nanoseconds.
    pub duration_ns: u64,
    /// Additional stringified key/value attributes captured on the span.
    pub attributes: std::collections::BTreeMap<String, String>,
}

/// Aggregated latency distribution for one `(component, span_name)` pair.
#[derive(Clone, Debug, PartialEq, serde::Serialize)]
pub struct ComponentSpanStats {
    /// Logical component name.
    pub component: String,
    /// Span name.
    pub span_name: String,
    /// Number of closed invocations.
    pub count: u64,
    /// Sum of durations in microseconds.
    pub total_us: f64,
    /// Minimum duration in microseconds.
    pub min_us: f64,
    /// Median (p50) duration in microseconds.
    pub p50_us: f64,
    /// 95th percentile duration in microseconds.
    pub p95_us: f64,
    /// 99th percentile duration in microseconds.
    pub p99_us: f64,
    /// Maximum duration in microseconds.
    pub max_us: f64,
    /// Percentage share of total recorded root wall time.
    pub share_of_root_percent: f64,
}

/// Structured per-component bottleneck summary.
#[derive(Clone, Debug, PartialEq, serde::Serialize)]
pub struct BottleneckReport {
    /// Schema identifier (`rats.telemetry.component-bottlenecks.v1`).
    pub schema: String,
    /// Logical service or benchmark suite name.
    pub service_name: String,
    /// Deterministic 32-hex-char OpenTelemetry trace identifier.
    pub trace_id: String,
    /// Number of spans recorded inside the session capacity bound.
    pub recorded_spans: usize,
    /// Number of spans dropped after hitting [`MAX_RECORDED_SPANS`].
    pub dropped_spans: u64,
    /// Sum of root-span wall durations in microseconds.
    pub total_root_us: f64,
    /// Aggregated span statistics sorted descending by `total_us`.
    pub components: Vec<ComponentSpanStats>,
}
