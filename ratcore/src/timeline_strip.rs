//! Renderer-neutral multi-series event timeline strip model.
//!
//! Complements [`crate::scrubber::Scrubber`] with discrete revision or time
//! slots carrying typed semantic markers (for example beliefs ignited,
//! promoted, disputed, or retracted across commits).

/// Semantic visual tone for a timeline marker.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum MarkerTone {
    /// Neutral informational event.
    Neutral,
    /// Accent / highlighted transition (for example newly proposed or ignited).
    Accent,
    /// Positive / confirmed transition (for example promoted or accepted).
    Positive,
    /// Warning / tension transition (for example disputed or drifted).
    Warning,
    /// Danger / destructive transition (for example retracted or failed).
    Danger,
}

/// One counted marker category within a timeline slot.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TimelineMarker {
    /// Semantic tone of the marker.
    pub tone: MarkerTone,
    /// Number of events in this slot for `tone`.
    pub count: u32,
}

impl TimelineMarker {
    /// Creates a marker entry.
    #[must_use]
    pub const fn new(tone: MarkerTone, count: u32) -> Self {
        Self { tone, count }
    }
}

/// One discrete position along a [`TimelineStrip`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TimelineSlot {
    /// Stable slot identifier (for example a revision ID or sequence string).
    pub id: String,
    /// Short label shown in tooltips or status strips.
    pub label: String,
    /// Non-empty marker counts for this slot.
    pub markers: Vec<TimelineMarker>,
}

impl TimelineSlot {
    /// Creates a timeline slot with the given markers.
    #[must_use]
    pub fn new(
        id: impl Into<String>,
        label: impl Into<String>,
        markers: Vec<TimelineMarker>,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            markers,
        }
    }

    /// Total marker count across all tones in this slot.
    #[must_use]
    pub fn total_events(&self) -> u32 {
        self.markers
            .iter()
            .fold(0_u32, |acc, marker| acc.saturating_add(marker.count))
    }
}

/// Pure selectable timeline of annotated slots.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TimelineStrip {
    slots: Vec<TimelineSlot>,
    selected: Option<usize>,
}

impl TimelineStrip {
    /// Builds a timeline strip selecting the last slot by default when non-empty.
    #[must_use]
    pub fn new(slots: Vec<TimelineSlot>) -> Self {
        let selected = slots.len().checked_sub(1);
        Self { slots, selected }
    }

    /// Returns all slots in order.
    #[must_use]
    pub fn slots(&self) -> &[TimelineSlot] {
        &self.slots
    }

    /// Returns the number of slots.
    #[must_use]
    pub fn len(&self) -> usize {
        self.slots.len()
    }

    /// Returns `true` when there are no slots.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.slots.is_empty()
    }

    /// Returns the selected slot index, when any.
    #[must_use]
    pub const fn selected_index(&self) -> Option<usize> {
        self.selected
    }

    /// Returns the currently selected slot, when any.
    #[must_use]
    pub fn selected_slot(&self) -> Option<&TimelineSlot> {
        self.selected.and_then(|idx| self.slots.get(idx))
    }

    /// Selects `index` when it is in bounds.
    pub fn select(&mut self, index: usize) -> Option<&TimelineSlot> {
        if index < self.slots.len() {
            self.selected = Some(index);
            self.slots.get(index)
        } else {
            None
        }
    }

    /// Steps selection backward by one slot.
    pub fn step_prev(&mut self) -> Option<&TimelineSlot> {
        let current = self.selected?;
        let prev = current.checked_sub(1)?;
        self.selected = Some(prev);
        self.slots.get(prev)
    }

    /// Steps selection forward by one slot.
    pub fn step_next(&mut self) -> Option<&TimelineSlot> {
        let current = self.selected?;
        let next = current.checked_add(1)?;
        if next < self.slots.len() {
            self.selected = Some(next);
            self.slots.get(next)
        } else {
            None
        }
    }

    /// Returns the normalized `[0.0, 1.0]` scrubber fraction for `index`.
    #[must_use]
    #[allow(clippy::cast_precision_loss)]
    pub fn fraction_for(&self, index: usize) -> f32 {
        let last = self.slots.len().saturating_sub(1);
        if last == 0 {
            return 1.0;
        }
        let clamped = index.min(last);
        (clamped as f32) / (last as f32)
    }

    /// Maps a normalized `[0.0, 1.0]` scrubber fraction to the nearest slot index.
    #[must_use]
    #[allow(
        clippy::cast_precision_loss,
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss
    )]
    pub fn index_for_fraction(&self, fraction: f32) -> Option<usize> {
        let last = self.slots.len().checked_sub(1)?;
        if last == 0 {
            return Some(0);
        }
        let clamped = if fraction.is_finite() {
            fraction.clamp(0.0, 1.0)
        } else {
            0.0
        };
        let idx = (clamped * (last as f32)).round() as usize;
        Some(idx.min(last))
    }

    /// Maximum `total_events` across all slots (at least `1` for normalization).
    #[must_use]
    pub fn max_slot_events(&self) -> u32 {
        self.slots
            .iter()
            .map(TimelineSlot::total_events)
            .max()
            .unwrap_or(0)
            .max(1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fraction_roundtrip_and_stepping_are_deterministic() {
        let mut strip = TimelineStrip::new(vec![
            TimelineSlot::new(
                "seq:1",
                "r1",
                vec![TimelineMarker::new(MarkerTone::Accent, 2)],
            ),
            TimelineSlot::new(
                "seq:2",
                "r2",
                vec![TimelineMarker::new(MarkerTone::Positive, 1)],
            ),
            TimelineSlot::new(
                "seq:3",
                "r3",
                vec![
                    TimelineMarker::new(MarkerTone::Warning, 1),
                    TimelineMarker::new(MarkerTone::Danger, 2),
                ],
            ),
        ]);
        assert_eq!(strip.selected_index(), Some(2));
        assert_eq!(strip.max_slot_events(), 3);
        assert_eq!(strip.index_for_fraction(0.0), Some(0));
        assert_eq!(strip.index_for_fraction(0.5), Some(1));
        assert_eq!(strip.index_for_fraction(1.0), Some(2));
        assert_eq!(strip.step_prev().map(|s| s.id.as_str()), Some("seq:2"));
        assert_eq!(strip.step_next().map(|s| s.id.as_str()), Some("seq:3"));
    }
}
