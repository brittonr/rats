//! Bounded OpenTelemetry OTLP/JSON tracing collector and per-component
//! bottleneck aggregator for Rats.
//!
//! This crate installs a lightweight [`tracing_subscriber::Layer`] that records
//! span hierarchies with microsecond precision up to a fixed capacity bound,
//! aggregates per-span and per-component p50/p95/p99 latencies, and exports
//! both a structured bottleneck report (`rats.telemetry.component-bottlenecks.v1`)
//! and an OpenTelemetry OTLP/JSON trace (`resourceSpans -> scopeSpans -> spans`).

#![deny(clippy::all)]
#![deny(clippy::pedantic)]

use std::collections::BTreeMap;
use std::fmt;
use std::sync::{Arc, Mutex};
use std::time::{Instant, SystemTime, UNIX_EPOCH};

use serde::Serialize;
use tracing::Subscriber;
use tracing::field::{Field, Visit};
use tracing::span::{Attributes, Id};
use tracing_subscriber::Layer;
use tracing_subscriber::layer::{Context, SubscriberExt};
use tracing_subscriber::registry::LookupSpan;

/// Hard cap on recorded spans per capture session to prevent unbounded growth.
pub const MAX_RECORDED_SPANS: u32 = 262_144;

/// Schema version for the component bottleneck report.
pub const BOTTLENECK_SCHEMA: &str = "rats.telemetry.component-bottlenecks.v1";

/// One completed tracing span captured by [`ComponentTelemetryLayer`].
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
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
    pub attributes: BTreeMap<String, String>,
}

/// Aggregated latency distribution for one `(component, span_name)` pair.
#[derive(Clone, Debug, PartialEq, Serialize)]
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
#[derive(Clone, Debug, PartialEq, Serialize)]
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

#[derive(Clone, Debug)]
struct ActiveSpanTiming {
    otel_span_id: String,
    parent_otel_span_id: String,
    name: String,
    target: String,
    component: String,
    started_at: Instant,
    start_unix_nano: u64,
    attributes: BTreeMap<String, String>,
}

#[derive(Debug)]
struct TelemetryBuffer {
    origin_instant: Instant,
    origin_unix_nano: u64,
    max_spans: usize,
    next_seq: u64,
    dropped_spans: u64,
    spans: Vec<RecordedSpan>,
}

impl TelemetryBuffer {
    fn new(max_spans: u32) -> Self {
        let origin_unix_nano = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |d| u64::try_from(d.as_nanos()).unwrap_or(u64::MAX));
        let capped = max_spans.min(MAX_RECORDED_SPANS) as usize;
        Self {
            origin_instant: Instant::now(),
            origin_unix_nano,
            max_spans: capped,
            next_seq: 1,
            dropped_spans: 0,
            spans: Vec::new(),
        }
    }

    fn alloc_span_id(&mut self) -> String {
        let seq = self.next_seq;
        self.next_seq = self.next_seq.saturating_add(1);
        format!("{seq:016x}")
    }

    fn unix_nano_for(&self, instant: Instant) -> u64 {
        let delta = instant
            .checked_duration_since(self.origin_instant)
            .map_or(0, |d| u64::try_from(d.as_nanos()).unwrap_or(u64::MAX));
        self.origin_unix_nano.saturating_add(delta)
    }
}

/// Shared handle to inspect captured spans and generate OTLP/JSON or bottleneck reports.
#[derive(Clone, Debug)]
pub struct TelemetryHandle {
    service_name: String,
    trace_id: String,
    inner: Arc<Mutex<TelemetryBuffer>>,
}

impl TelemetryHandle {
    /// Returns a cloned snapshot of all recorded spans.
    #[must_use]
    pub fn snapshot_spans(&self) -> (Vec<RecordedSpan>, u64) {
        let Ok(guard) = self.inner.lock() else {
            return (Vec::new(), 0);
        };
        (guard.spans.clone(), guard.dropped_spans)
    }

    /// Clears recorded spans for a new measurement phase.
    pub fn clear(&self) {
        if let Ok(mut guard) = self.inner.lock() {
            guard.spans.clear();
            guard.dropped_spans = 0;
        }
    }

    /// Builds a sorted per-component latency bottleneck report.
    #[must_use]
    pub fn bottleneck_report(&self) -> BottleneckReport {
        let (spans, dropped_spans) = self.snapshot_spans();
        let root_nanos: u128 = spans
            .iter()
            .filter(|s| s.parent_span_id.is_empty())
            .map(|s| u128::from(s.duration_ns))
            .sum();
        let total_root_us = ns_to_us_u128(root_nanos);

        let mut grouped: BTreeMap<(String, String), Vec<u64>> = BTreeMap::new();
        for span in &spans {
            grouped
                .entry((span.component.clone(), span.name.clone()))
                .or_default()
                .push(span.duration_ns);
        }

        let mut components = Vec::with_capacity(grouped.len());
        for ((component, span_name), mut durations) in grouped {
            durations.sort_unstable();
            let count = durations.len() as u64;
            let span_nanos: u128 = durations.iter().map(|d| u128::from(*d)).sum();
            let total_us = ns_to_us_u128(span_nanos);
            let min_us = ns_to_us(durations.first().copied().unwrap_or(0));
            let p50_us = ns_to_us(percentile_sorted(&durations, 50));
            let p95_us = ns_to_us(percentile_sorted(&durations, 95));
            let p99_us = ns_to_us(percentile_sorted(&durations, 99));
            let max_us = ns_to_us(durations.last().copied().unwrap_or(0));
            let share_of_root_percent = if total_root_us > 0.0 {
                (total_us / total_root_us) * 100.0
            } else {
                0.0
            };
            components.push(ComponentSpanStats {
                component,
                span_name,
                count,
                total_us: round2(total_us),
                min_us: round2(min_us),
                p50_us: round2(p50_us),
                p95_us: round2(p95_us),
                p99_us: round2(p99_us),
                max_us: round2(max_us),
                share_of_root_percent: round2(share_of_root_percent),
            });
        }

        components.sort_by(|a, b| {
            b.total_us
                .total_cmp(&a.total_us)
                .then_with(|| a.component.cmp(&b.component))
                .then_with(|| a.span_name.cmp(&b.span_name))
        });

        BottleneckReport {
            schema: BOTTLENECK_SCHEMA.to_string(),
            service_name: self.service_name.clone(),
            trace_id: self.trace_id.clone(),
            recorded_spans: spans.len(),
            dropped_spans,
            total_root_us: round2(total_root_us),
            components,
        }
    }

    /// Exports captured spans in OpenTelemetry OTLP/JSON (`ExportTraceServiceRequest`) format.
    #[must_use]
    pub fn to_otlp_json(&self) -> serde_json::Value {
        let (spans, dropped_spans) = self.snapshot_spans();
        let otlp_spans: Vec<serde_json::Value> = spans
            .into_iter()
            .map(|span| {
                let mut attrs = vec![
                    otlp_str_attr("rats.component", &span.component),
                    otlp_str_attr("code.namespace", &span.target),
                    serde_json::json!({
                        "key": "rats.duration_us",
                        "value": { "doubleValue": round2(ns_to_us(span.duration_ns)) }
                    }),
                ];
                for (k, v) in span.attributes {
                    attrs.push(otlp_str_attr(&k, &v));
                }
                let mut obj = serde_json::Map::new();
                obj.insert("traceId".to_string(), serde_json::Value::String(self.trace_id.clone()));
                obj.insert("spanId".to_string(), serde_json::Value::String(span.span_id));
                if !span.parent_span_id.is_empty() {
                    obj.insert(
                        "parentSpanId".to_string(),
                        serde_json::Value::String(span.parent_span_id),
                    );
                }
                obj.insert("name".to_string(), serde_json::Value::String(span.name));
                obj.insert("kind".to_string(), serde_json::Value::from(1_u8));
                obj.insert(
                    "startTimeUnixNano".to_string(),
                    serde_json::Value::String(span.start_time_unix_nano.to_string()),
                );
                obj.insert(
                    "endTimeUnixNano".to_string(),
                    serde_json::Value::String(span.end_time_unix_nano.to_string()),
                );
                obj.insert("attributes".to_string(), serde_json::Value::Array(attrs));
                obj.insert(
                    "status".to_string(),
                    serde_json::json!({ "code": 1 }),
                );
                serde_json::Value::Object(obj)
            })
            .collect();

        serde_json::json!({
            "resourceSpans": [{
                "resource": {
                    "attributes": [
                        otlp_str_attr("service.name", &self.service_name),
                        serde_json::json!({
                            "key": "rats.dropped_spans",
                            "value": { "intValue": dropped_spans.to_string() }
                        })
                    ]
                },
                "scopeSpans": [{
                    "scope": {
                        "name": "rats-telemetry",
                        "version": env!("CARGO_PKG_VERSION")
                    },
                    "spans": otlp_spans
                }]
            }]
        })
    }
}

/// [`tracing_subscriber::Layer`] recording bounded span timing and component attribution.
#[derive(Clone, Debug)]
pub struct ComponentTelemetryLayer {
    inner: Arc<Mutex<TelemetryBuffer>>,
}

/// Constructs a paired [`ComponentTelemetryLayer`] and [`TelemetryHandle`] with a capacity bound.
#[must_use]
pub fn create_telemetry_layer(
    service_name: impl Into<String>,
    max_spans: u32,
) -> (ComponentTelemetryLayer, TelemetryHandle) {
    let service_name = service_name.into();
    let trace_seed = blake3::hash(service_name.as_bytes());
    let trace_id = trace_seed.to_hex()[..32].to_string();
    let inner = Arc::new(Mutex::new(TelemetryBuffer::new(max_spans)));
    let layer = ComponentTelemetryLayer {
        inner: Arc::clone(&inner),
    };
    let handle = TelemetryHandle {
        service_name,
        trace_id,
        inner,
    };
    (layer, handle)
}

/// Runs `f` inside a scoped `tracing` subscriber backed by [`ComponentTelemetryLayer`],
/// returning both the closure output and the [`TelemetryHandle`].
pub fn capture_scoped<T>(
    service_name: impl Into<String>,
    max_spans: u32,
    f: impl FnOnce() -> T,
) -> (T, TelemetryHandle) {
    let (layer, handle) = create_telemetry_layer(service_name, max_spans);
    let subscriber = tracing_subscriber::registry().with(layer);
    let output = tracing::subscriber::with_default(subscriber, f);
    (output, handle)
}

struct FieldCollector {
    attributes: BTreeMap<String, String>,
}

impl FieldCollector {
    fn new() -> Self {
        Self {
            attributes: BTreeMap::new(),
        }
    }
}

impl Visit for FieldCollector {
    fn record_debug(&mut self, field: &Field, value: &dyn fmt::Debug) {
        self.attributes
            .insert(field.name().to_string(), format!("{value:?}"));
    }

    fn record_str(&mut self, field: &Field, value: &str) {
        self.attributes
            .insert(field.name().to_string(), value.to_string());
    }

    fn record_u64(&mut self, field: &Field, value: u64) {
        self.attributes
            .insert(field.name().to_string(), value.to_string());
    }

    fn record_i64(&mut self, field: &Field, value: i64) {
        self.attributes
            .insert(field.name().to_string(), value.to_string());
    }

    fn record_bool(&mut self, field: &Field, value: bool) {
        self.attributes
            .insert(field.name().to_string(), value.to_string());
    }
}

impl<S> Layer<S> for ComponentTelemetryLayer
where
    S: Subscriber + for<'a> LookupSpan<'a>,
{
    fn on_new_span(&self, attrs: &Attributes<'_>, id: &Id, ctx: Context<'_, S>) {
        let Some(span) = ctx.span(id) else {
            return;
        };
        let parent_otel_span_id = span
            .parent()
            .and_then(|parent| {
                parent
                    .extensions()
                    .get::<ActiveSpanTiming>()
                    .map(|timing| timing.otel_span_id.clone())
            })
            .unwrap_or_default();

        let mut collector = FieldCollector::new();
        attrs.record(&mut collector);

        let name = span.name().to_string();
        let target = span.metadata().target().to_string();
        let component = collector
            .attributes
            .get("component")
            .cloned()
            .unwrap_or_else(|| derive_component(&name, &target));

        let now = Instant::now();
        let (otel_span_id, start_unix_nano) = {
            let Ok(mut guard) = self.inner.lock() else {
                return;
            };
            (guard.alloc_span_id(), guard.unix_nano_for(now))
        };

        span.extensions_mut().insert(ActiveSpanTiming {
            otel_span_id,
            parent_otel_span_id,
            name,
            target,
            component,
            started_at: now,
            start_unix_nano,
            attributes: collector.attributes,
        });
    }

    fn on_close(&self, id: Id, ctx: Context<'_, S>) {
        let Some(span) = ctx.span(&id) else {
            return;
        };
        let timing = span.extensions_mut().remove::<ActiveSpanTiming>();
        let Some(timing) = timing else {
            return;
        };
        let ended_at = Instant::now();
        let duration_ns = u64::try_from(
            ended_at
                .checked_duration_since(timing.started_at)
                .map_or(0, |d| d.as_nanos()),
        )
        .unwrap_or(u64::MAX);

        let Ok(mut guard) = self.inner.lock() else {
            return;
        };
        if guard.spans.len() >= guard.max_spans {
            guard.dropped_spans = guard.dropped_spans.saturating_add(1);
            return;
        }
        let end_unix_nano = guard.unix_nano_for(ended_at);
        guard.spans.push(RecordedSpan {
            span_id: timing.otel_span_id,
            parent_span_id: timing.parent_otel_span_id,
            name: timing.name,
            target: timing.target,
            component: timing.component,
            start_time_unix_nano: timing.start_unix_nano,
            end_time_unix_nano: end_unix_nano,
            duration_ns,
            attributes: timing.attributes,
        });
    }
}

fn derive_component(span_name: &str, target: &str) -> String {
    if let Some((prefix, _)) = span_name.split_once('.') {
        return prefix.to_string();
    }
    target
        .split("::")
        .next()
        .unwrap_or("unknown")
        .to_string()
}

fn otlp_str_attr(key: &str, value: &str) -> serde_json::Value {
    serde_json::json!({
        "key": key,
        "value": { "stringValue": value }
    })
}

fn percentile_sorted(sorted: &[u64], pct: usize) -> u64 {
    if sorted.is_empty() {
        return 0;
    }
    let idx = (sorted.len().saturating_mul(pct))
        .div_ceil(100)
        .saturating_sub(1)
        .min(sorted.len().saturating_sub(1));
    sorted[idx]
}

fn ns_to_us(ns: u64) -> f64 {
    let whole_us = f64::from(u32::try_from(ns / 1_000).unwrap_or(u32::MAX));
    let frac_ns = f64::from(u16::try_from(ns % 1_000).unwrap_or(999));
    whole_us + (frac_ns / 1_000.0)
}

fn ns_to_us_u128(ns: u128) -> f64 {
    let whole_us = u64::try_from(ns / 1_000).unwrap_or(u64::MAX);
    let frac_ns = f64::from(u16::try_from(ns % 1_000).unwrap_or(999));
    let hi = f64::from(u32::try_from(whole_us >> 32).unwrap_or(u32::MAX)) * 4_294_967_296.0;
    let lo = f64::from(u32::try_from(whole_us & 0xffff_ffff).unwrap_or(u32::MAX));
    hi + lo + (frac_ns / 1_000.0)
}

fn round2(value: f64) -> f64 {
    (value * 100.0).round() / 100.0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn captures_parent_child_spans_and_exports_valid_otlp_json() {
        let ((), handle) = capture_scoped("rats-test-suite", 64, || {
            let root = tracing::info_span!("tui.frame", component = "rat-table");
            let _root_guard = root.enter();
            {
                let child = tracing::info_span!("tui.widget_render", component = "rat-table", rows = 2000_u64);
                let _child_guard = child.enter();
                std::hint::black_box(1_u64 + 1_u64);
            }
        });

        let report = handle.bottleneck_report();
        assert_eq!(report.schema, BOTTLENECK_SCHEMA);
        assert_eq!(report.recorded_spans, 2);
        assert_eq!(report.dropped_spans, 0);
        assert_eq!(report.components.len(), 2);

        let otlp = handle.to_otlp_json();
        let spans = otlp["resourceSpans"][0]["scopeSpans"][0]["spans"]
            .as_array()
            .expect("otlp spans array");
        assert_eq!(spans.len(), 2);
        // Child closed before root and links to root via parentSpanId.
        let child_span = spans.iter().find(|s| s["name"] == "tui.widget_render").expect("child");
        let root_span = spans.iter().find(|s| s["name"] == "tui.frame").expect("root");
        assert_eq!(child_span["parentSpanId"], root_span["spanId"]);
        assert!(root_span.get("parentSpanId").is_none());
    }

    #[test]
    fn enforces_max_recorded_spans_bound_without_panic() {
        let ((), handle) = capture_scoped("bounded-suite", 3, || {
            for i in 0..10_u64 {
                let span = tracing::info_span!("splat.raster", component = "splat-core", iter = i);
                let _guard = span.enter();
            }
        });

        let report = handle.bottleneck_report();
        assert_eq!(report.recorded_spans, 3);
        assert_eq!(report.dropped_spans, 7);
    }

    #[test]
    fn computes_percentiles_deterministically() {
        let data = [10, 20, 30, 40, 50, 60, 70, 80, 90, 100];
        assert_eq!(percentile_sorted(&data, 50), 50);
        assert_eq!(percentile_sorted(&data, 95), 100);
        assert_eq!(percentile_sorted(&data, 99), 100);
    }
}
