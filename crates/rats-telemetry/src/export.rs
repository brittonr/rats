//! Aggregation and OpenTelemetry OTLP/JSON export helpers.

use crate::model;

/// Named string attribute for OTLP/JSON export.
#[derive(Clone, Copy)]
pub(crate) struct OtlpStringAttr<'a> {
    pub(crate) key: &'a str,
    pub(crate) value: &'a str,
}

/// Named span metadata pair for component derivation.
#[derive(Clone, Copy)]
pub(crate) struct SpanLabel<'a> {
    pub(crate) name: &'a str,
    pub(crate) target: &'a str,
}

/// Builds a sorted per-component bottleneck summary from recorded spans.
#[must_use]
pub(crate) fn build_bottleneck_report(
    service_name: &str,
    trace_id: &str,
    spans: &[model::RecordedSpan],
    dropped_spans: u64,
) -> model::BottleneckReport {
    debug_assert!(!service_name.is_empty(), "service name must be non-empty");
    debug_assert!(!trace_id.is_empty(), "trace id must be non-empty");

    let root_nanos: u128 = spans
        .iter()
        .filter(|span| span.parent_span_id.is_empty())
        .map(|span| u128::from(span.duration_ns))
        .sum();
    let total_root_us = nanos_u128_to_us(root_nanos);

    let mut grouped: std::collections::BTreeMap<(String, String), Vec<u64>> =
        std::collections::BTreeMap::new();
    for span in spans {
        grouped
            .entry((span.component.clone(), span.name.clone()))
            .or_default()
            .push(span.duration_ns);
    }

    let mut components = Vec::with_capacity(grouped.len());
    for ((component, span_name), mut durations) in grouped {
        durations.sort_unstable();
        let count = durations.len() as u64;
        let span_nanos: u128 = durations.iter().map(|duration| u128::from(*duration)).sum();
        let total_us = nanos_u128_to_us(span_nanos);
        let min_us = nanos_u64_to_us(durations.first().copied().unwrap_or(0));
        let p50_us = nanos_u64_to_us(percentile_sorted(&durations, 50));
        let p95_us = nanos_u64_to_us(percentile_sorted(&durations, 95));
        let p99_us = nanos_u64_to_us(percentile_sorted(&durations, 99));
        let max_us = nanos_u64_to_us(durations.last().copied().unwrap_or(0));
        let share_of_root_percent = if total_root_us > 0.0 {
            (total_us / total_root_us) * 100.0
        } else {
            0.0
        };
        components.push(model::ComponentSpanStats {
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

    components.sort_by(|left, right| {
        right
            .total_us
            .total_cmp(&left.total_us)
            .then_with(|| left.component.cmp(&right.component))
            .then_with(|| left.span_name.cmp(&right.span_name))
    });

    model::BottleneckReport {
        schema: model::BOTTLENECK_SCHEMA.to_string(),
        service_name: service_name.to_string(),
        trace_id: trace_id.to_string(),
        recorded_spans: spans.len(),
        dropped_spans,
        total_root_us: round2(total_root_us),
        components,
    }
}

/// Exports recorded spans in OpenTelemetry OTLP/JSON (`ExportTraceServiceRequest`) format.
#[must_use]
pub(crate) fn export_otlp_json(
    service_name: &str,
    trace_id: &str,
    spans: Vec<model::RecordedSpan>,
    dropped_spans: u64,
) -> serde_json::Value {
    debug_assert!(!service_name.is_empty(), "service name must be non-empty");
    debug_assert!(!trace_id.is_empty(), "trace id must be non-empty");

    let otlp_spans: Vec<serde_json::Value> = spans
        .into_iter()
        .map(|span| {
            let mut attrs = vec![
                otlp_string_attr(OtlpStringAttr {
                    key: "rats.component",
                    value: &span.component,
                }),
                otlp_string_attr(OtlpStringAttr {
                    key: "code.namespace",
                    value: &span.target,
                }),
                serde_json::json!({
                    "key": "rats.duration_us",
                    "value": { "doubleValue": round2(nanos_u64_to_us(span.duration_ns)) }
                }),
            ];
            for (key, value) in span.attributes {
                attrs.push(otlp_string_attr(OtlpStringAttr {
                    key: &key,
                    value: &value,
                }));
            }
            let mut obj = serde_json::Map::new();
            obj.insert(
                "traceId".to_string(),
                serde_json::Value::String(trace_id.to_string()),
            );
            obj.insert(
                "spanId".to_string(),
                serde_json::Value::String(span.span_id),
            );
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
            obj.insert("status".to_string(), serde_json::json!({ "code": 1 }));
            serde_json::Value::Object(obj)
        })
        .collect();

    serde_json::json!({
        "resourceSpans": [{
            "resource": {
                "attributes": [
                    otlp_string_attr(OtlpStringAttr {
                        key: "service.name",
                        value: service_name,
                    }),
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

pub(crate) fn derive_component(label: SpanLabel<'_>) -> String {
    if let Some((prefix, _)) = label.name.split_once('.') {
        return prefix.to_string();
    }
    label
        .target
        .split("::")
        .next()
        .unwrap_or("unknown")
        .to_string()
}

pub(crate) fn percentile_sorted(sorted: &[u64], pct: usize) -> u64 {
    if sorted.is_empty() {
        return 0;
    }
    let idx = sorted
        .len()
        .saturating_mul(pct)
        .div_ceil(100)
        .saturating_sub(1)
        .min(sorted.len().saturating_sub(1));
    sorted[idx]
}

fn otlp_string_attr(attr: OtlpStringAttr<'_>) -> serde_json::Value {
    serde_json::json!({
        "key": attr.key,
        "value": { "stringValue": attr.value }
    })
}

fn nanos_u64_to_us(nanos: u64) -> f64 {
    nanos_u128_to_us(u128::from(nanos))
}

fn nanos_u128_to_us(nanos: u128) -> f64 {
    let whole_us = nanos / 1_000;
    let frac_ns = (nanos % 1_000) as u16;
    let hi = u32::try_from((whole_us >> 32) & u128::from(u32::MAX)).ok();
    let lo = u32::try_from(whole_us & u128::from(u32::MAX)).ok();
    match (hi, lo) {
        (Some(high_bits), Some(low_bits)) => {
            (f64::from(high_bits) * 4_294_967_296.0)
                + f64::from(low_bits)
                + (f64::from(frac_ns) / 1_000.0)
        }
        _ => f64::MAX,
    }
}

fn round2(value: f64) -> f64 {
    (value * 100.0).round() / 100.0
}
