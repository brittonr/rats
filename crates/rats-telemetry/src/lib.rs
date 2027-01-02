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

mod export;
mod layer;
mod model;

use tracing_subscriber::layer::SubscriberExt as _;

pub use layer::SpanCollector;
pub use model::{
    BOTTLENECK_SCHEMA, BottleneckReport, ComponentSpanStats, MAX_RECORDED_SPANS, RecordedSpan,
};

/// Shared handle to inspect captured spans and generate OTLP/JSON or bottleneck reports.
#[derive(Clone, Debug)]
pub struct CaptureHandle {
    service_name: String,
    trace_id: String,
    inner: std::sync::Arc<std::sync::Mutex<layer::CaptureBuffer>>,
}

impl CaptureHandle {
    /// Returns a cloned snapshot of all recorded spans.
    #[must_use]
    pub fn snapshot_spans(&self) -> (Vec<RecordedSpan>, u64) {
        let Ok(guard) = self.inner.lock() else {
            return (Vec::new(), 0);
        };
        guard.snapshot()
    }

    /// Clears recorded spans for a new measurement phase.
    pub fn clear(&self) {
        if let Ok(mut guard) = self.inner.lock() {
            guard.clear();
        }
    }

    /// Builds a sorted per-component latency bottleneck report.
    #[must_use]
    pub fn bottleneck_report(&self) -> BottleneckReport {
        let (spans, dropped_spans) = self.snapshot_spans();
        export::build_bottleneck_report(
            export::TraceIdentity {
                service_name: &self.service_name,
                trace_id: &self.trace_id,
            },
            &spans,
            dropped_spans,
        )
    }

    /// Exports captured spans in OpenTelemetry OTLP/JSON (`ExportTraceServiceRequest`) format.
    #[must_use]
    pub fn to_otlp_json(&self) -> serde_json::Value {
        let (spans, dropped_spans) = self.snapshot_spans();
        export::otlp_json(
            export::TraceIdentity {
                service_name: &self.service_name,
                trace_id: &self.trace_id,
            },
            spans,
            dropped_spans,
        )
    }
}

/// Constructs a paired [`SpanCollector`] and [`CaptureHandle`] with a capacity bound.
#[must_use]
pub fn create_capture_layer(
    service_name: impl Into<String>,
    max_spans: u32,
) -> (SpanCollector, CaptureHandle) {
    let service_name = service_name.into();
    let trace_seed = blake3::hash(service_name.as_bytes());
    let trace_id = trace_seed.to_hex()[..32].to_string();
    let inner = std::sync::Arc::new(std::sync::Mutex::new(layer::CaptureBuffer::new(max_spans)));
    let collector = SpanCollector {
        inner: std::sync::Arc::clone(&inner),
    };
    let handle = CaptureHandle {
        service_name,
        trace_id,
        inner,
    };
    (collector, handle)
}

/// Runs `f` inside a scoped `tracing` subscriber backed by [`SpanCollector`],
/// returning both the closure output and the [`CaptureHandle`].
pub fn capture_scoped<T>(
    service_name: impl Into<String>,
    max_spans: u32,
    f: impl FnOnce() -> T,
) -> (T, CaptureHandle) {
    let (collector, handle) = create_capture_layer(service_name, max_spans);
    let subscriber = tracing_subscriber::registry().with(collector);
    let output = tracing::subscriber::with_default(subscriber, f);
    (output, handle)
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
                let child = tracing::info_span!(
                    "tui.widget_render",
                    component = "rat-table",
                    rows = 2000_u64
                );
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
        let child_span = spans
            .iter()
            .find(|span| span["name"] == "tui.widget_render")
            .expect("child");
        let root_span = spans
            .iter()
            .find(|span| span["name"] == "tui.frame")
            .expect("root");
        assert_eq!(child_span["parentSpanId"], root_span["spanId"]);
        assert!(root_span.get("parentSpanId").is_none());
    }

    #[test]
    fn enforces_max_recorded_spans_bound_without_panic() {
        let ((), handle) = capture_scoped("bounded-suite", 3, || {
            for iter in 0..10_u64 {
                let span = tracing::info_span!("splat.raster", component = "splat-core", iter);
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
        assert_eq!(export::percentile_sorted(&data, 50), 50);
        assert_eq!(export::percentile_sorted(&data, 95), 100);
        assert_eq!(export::percentile_sorted(&data, 99), 100);
    }
}
