//! Tracing subscriber layer capturing bounded span durations and hierarchy.

#[derive(Clone, Debug)]
struct ActiveSpanTiming {
    otel_span_id: String,
    parent_otel_span_id: String,
    name: String,
    target: String,
    component: String,
    started_at: std::time::Instant,
    start_unix_nano: u64,
    attributes: std::collections::BTreeMap<String, String>,
}

#[derive(Debug)]
pub(crate) struct CaptureBuffer {
    origin_instant: std::time::Instant,
    origin_unix_nano: u64,
    max_spans: usize,
    next_seq: u64,
    dropped_spans: u64,
    spans: Vec<crate::model::RecordedSpan>,
}

impl CaptureBuffer {
    pub(crate) fn new(max_spans: u32) -> Self {
        let origin_unix_nano =
            match std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH) {
                Ok(elapsed) => duration_to_nanos_u64(elapsed),
                Err(_) => 0,
            };
        let bounded = max_spans.min(crate::model::MAX_RECORDED_SPANS);
        let max_spans_count = usize::try_from(bounded).ok().unwrap_or(0);
        Self {
            origin_instant: std::time::Instant::now(),
            origin_unix_nano,
            max_spans: max_spans_count,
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

    fn unix_nano_for(&self, instant: std::time::Instant) -> u64 {
        let delta = match instant.checked_duration_since(self.origin_instant) {
            Some(elapsed) => duration_to_nanos_u64(elapsed),
            None => 0,
        };
        self.origin_unix_nano.saturating_add(delta)
    }

    pub(crate) fn snapshot(&self) -> (Vec<crate::model::RecordedSpan>, u64) {
        (self.spans.clone(), self.dropped_spans)
    }

    pub(crate) fn clear(&mut self) {
        self.spans.clear();
        self.dropped_spans = 0;
    }
}

/// [`tracing_subscriber::Layer`] recording bounded span timing and component attribution.
#[derive(Clone, Debug)]
pub struct SpanCollector {
    pub(crate) inner: std::sync::Arc<std::sync::Mutex<CaptureBuffer>>,
}

struct FieldCollector {
    attributes: std::collections::BTreeMap<String, String>,
}

impl FieldCollector {
    fn new() -> Self {
        Self {
            attributes: std::collections::BTreeMap::new(),
        }
    }
}

impl tracing::field::Visit for FieldCollector {
    fn record_debug(&mut self, field: &tracing::field::Field, value: &dyn std::fmt::Debug) {
        self.attributes
            .insert(field.name().to_string(), format!("{value:?}"));
    }

    fn record_str(&mut self, field: &tracing::field::Field, value: &str) {
        self.attributes
            .insert(field.name().to_string(), value.to_string());
    }

    fn record_u64(&mut self, field: &tracing::field::Field, value: u64) {
        self.attributes
            .insert(field.name().to_string(), value.to_string());
    }

    fn record_i64(&mut self, field: &tracing::field::Field, value: i64) {
        self.attributes
            .insert(field.name().to_string(), value.to_string());
    }

    fn record_bool(&mut self, field: &tracing::field::Field, value: bool) {
        self.attributes
            .insert(field.name().to_string(), value.to_string());
    }
}

impl<S> tracing_subscriber::Layer<S> for SpanCollector
where
    S: tracing::Subscriber + for<'a> tracing_subscriber::registry::LookupSpan<'a>,
{
    fn on_new_span(
        &self,
        attrs: &tracing::span::Attributes<'_>,
        id: &tracing::span::Id,
        ctx: tracing_subscriber::layer::Context<'_, S>,
    ) {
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
            .unwrap_or_else(|| {
                crate::export::derive_component(crate::export::SpanLabel {
                    name: &name,
                    target: &target,
                })
            });
        debug_assert!(!name.is_empty(), "tracing span name must be non-empty");
        debug_assert!(
            !component.is_empty(),
            "derived span component must be non-empty"
        );

        let now = std::time::Instant::now();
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

    fn on_close(&self, id: tracing::span::Id, ctx: tracing_subscriber::layer::Context<'_, S>) {
        let Some(span) = ctx.span(&id) else {
            return;
        };
        let timing = span.extensions_mut().remove::<ActiveSpanTiming>();
        let Some(timing) = timing else {
            return;
        };
        let ended_at = std::time::Instant::now();
        let duration_ns = match ended_at.checked_duration_since(timing.started_at) {
            Some(elapsed) => duration_to_nanos_u64(elapsed),
            None => 0,
        };

        let Ok(mut guard) = self.inner.lock() else {
            return;
        };
        if guard.spans.len() >= guard.max_spans {
            guard.dropped_spans = guard.dropped_spans.saturating_add(1);
            return;
        }
        let end_unix_nano = guard.unix_nano_for(ended_at);
        debug_assert!(
            end_unix_nano >= timing.start_unix_nano,
            "span end timestamp must not precede start"
        );
        guard.spans.push(crate::model::RecordedSpan {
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
        debug_assert!(
            guard.spans.len() <= guard.max_spans,
            "recorded spans must remain within capacity bound"
        );
    }
}

fn duration_to_nanos_u64(duration: std::time::Duration) -> u64 {
    duration
        .as_secs()
        .saturating_mul(1_000_000_000)
        .saturating_add(u64::from(duration.subsec_nanos()))
}
