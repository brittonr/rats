//! Renderer-neutral navigable breadcrumb trail model.
//!
//! Tracks an ordered sequence of exploration hops with an active cursor,
//! back/forward traversal, deterministic truncation when branching from a prior
//! hop, and bounded window projection for narrow toolbars.

/// One item in a navigable breadcrumb trail.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BreadcrumbItem {
    /// Stable identifier for the visited target.
    pub id: String,
    /// Human-readable short label shown on the ribbon.
    pub label: String,
    /// Optional compact badge (for example a vault name or kind code).
    pub badge: Option<String>,
}

impl BreadcrumbItem {
    /// Creates a new breadcrumb item without a badge.
    #[must_use]
    pub fn new(id: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            badge: None,
        }
    }

    /// Attaches an optional compact badge to this breadcrumb item.
    #[must_use]
    pub fn with_badge(mut self, badge: impl Into<String>) -> Self {
        self.badge = Some(badge.into());
        self
    }
}

/// Bounded window projected from a [`BreadcrumbTrail`] for display.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BreadcrumbWindow<'a> {
    /// Number of leading items omitted from the visible slice.
    pub hidden_prefix: usize,
    /// Visible `(absolute_index, item)` pairs in chronological order.
    pub visible: Vec<(usize, &'a BreadcrumbItem)>,
    /// Absolute index of the active item, when any.
    pub active: Option<usize>,
}

/// Pure navigable trail of exploration hops.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct BreadcrumbTrail {
    items: Vec<BreadcrumbItem>,
    active: Option<usize>,
    max_items: usize,
}

impl BreadcrumbTrail {
    /// Default maximum number of retained hops.
    pub const DEFAULT_MAX_ITEMS: usize = 64;

    /// Creates an empty trail bounded to `max_items` (clamped to at least `1`).
    #[must_use]
    pub const fn with_capacity_limit(max_items: usize) -> Self {
        let limit = if max_items == 0 { 1 } else { max_items };
        Self {
            items: Vec::new(),
            active: None,
            max_items: limit,
        }
    }

    /// Creates an empty trail with [`Self::DEFAULT_MAX_ITEMS`].
    #[must_use]
    pub const fn new() -> Self {
        Self::with_capacity_limit(Self::DEFAULT_MAX_ITEMS)
    }

    /// Returns all retained items in order.
    #[must_use]
    pub fn items(&self) -> &[BreadcrumbItem] {
        &self.items
    }

    /// Returns the number of retained items.
    #[must_use]
    pub fn len(&self) -> usize {
        self.items.len()
    }

    /// Returns `true` when no items have been recorded.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    /// Returns the active item's index, when the trail is non-empty.
    #[must_use]
    pub const fn active_index(&self) -> Option<usize> {
        self.active
    }

    /// Returns the currently active item, when any.
    #[must_use]
    pub fn active_item(&self) -> Option<&BreadcrumbItem> {
        self.active.and_then(|idx| self.items.get(idx))
    }

    /// Appends a new hop after the current active cursor.
    ///
    /// If the active item already has the same `id`, its label and badge are
    /// refreshed in place without adding a duplicate adjacent hop. If the
    /// cursor was positioned earlier in the trail, forward history after the
    /// cursor is trimmed before pushing.
    pub fn push(&mut self, item: BreadcrumbItem) -> usize {
        if let Some(current) = self.active {
            if self.items.get(current).is_some_and(|cur| cur.id == item.id) {
                if let Some(slot) = self.items.get_mut(current) {
                    *slot = item;
                }
                return current;
            }
            self.items.truncate(current.saturating_add(1));
        }
        let limit = if self.max_items == 0 {
            Self::DEFAULT_MAX_ITEMS
        } else {
            self.max_items
        };
        self.items.push(item);
        if self.items.len() > limit {
            let overflow = self.items.len().saturating_sub(limit);
            self.items.drain(0..overflow);
        }
        let last = self.items.len().saturating_sub(1);
        self.active = Some(last);
        last
    }

    /// Moves the active cursor to `index` if it is in bounds.
    pub fn select(&mut self, index: usize) -> Option<&BreadcrumbItem> {
        if index < self.items.len() {
            self.active = Some(index);
            self.items.get(index)
        } else {
            None
        }
    }

    /// Steps backward one hop if possible.
    pub fn back(&mut self) -> Option<&BreadcrumbItem> {
        let current = self.active?;
        let prev = current.checked_sub(1)?;
        self.active = Some(prev);
        self.items.get(prev)
    }

    /// Steps forward one hop if possible.
    pub fn forward(&mut self) -> Option<&BreadcrumbItem> {
        let current = self.active?;
        let next = current.checked_add(1)?;
        if next < self.items.len() {
            self.active = Some(next);
            self.items.get(next)
        } else {
            None
        }
    }

    /// Clears all items and resets the cursor.
    pub fn clear(&mut self) {
        self.items.clear();
        self.active = None;
    }

    /// Projects at most `max_visible` trailing items around the active cursor.
    #[must_use]
    pub fn window(&self, max_visible: usize) -> BreadcrumbWindow<'_> {
        if self.items.is_empty() || max_visible == 0 {
            return BreadcrumbWindow {
                hidden_prefix: 0,
                visible: Vec::new(),
                active: self.active,
            };
        }
        let len = self.items.len();
        let count = max_visible.min(len);
        let start = match self.active {
            Some(act) if act.saturating_add(1) <= count => 0,
            Some(act) => act
                .saturating_add(1)
                .saturating_sub(count)
                .min(len.saturating_sub(count)),
            None => len.saturating_sub(count),
        };
        let visible = self.items[start..start.saturating_add(count)]
            .iter()
            .enumerate()
            .map(|(offset, item)| (start.saturating_add(offset), item))
            .collect();
        BreadcrumbWindow {
            hidden_prefix: start,
            visible,
            active: self.active,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn push_dedupes_adjacent_and_truncates_on_branch() {
        let mut trail = BreadcrumbTrail::new();
        trail.push(BreadcrumbItem::new("doc:1", "Note 1").with_badge("rsi"));
        trail.push(BreadcrumbItem::new("doc:1", "Note 1 Updated"));
        assert_eq!(trail.len(), 1);
        assert_eq!(
            trail.active_item().map(|i| i.label.as_str()),
            Some("Note 1 Updated")
        );

        trail.push(BreadcrumbItem::new("doc:2", "Note 2"));
        trail.push(BreadcrumbItem::new("doc:3", "Note 3"));
        assert_eq!(trail.len(), 3);
        assert_eq!(trail.back().map(|i| i.id.as_str()), Some("doc:2"));
        trail.push(BreadcrumbItem::new("doc:4", "Branch Note"));
        assert_eq!(trail.len(), 3);
        assert_eq!(trail.active_index(), Some(2));
        assert_eq!(trail.items()[2].id, "doc:4");
    }

    #[test]
    fn window_respects_max_visible_and_capacity_bound() {
        let mut trail = BreadcrumbTrail::with_capacity_limit(4);
        for idx in 0..6 {
            trail.push(BreadcrumbItem::new(format!("id:{idx}"), format!("H{idx}")));
        }
        assert_eq!(trail.len(), 4);
        assert_eq!(trail.items()[0].id, "id:2");

        let win = trail.window(2);
        assert_eq!(win.hidden_prefix, 2);
        assert_eq!(win.visible.len(), 2);
        assert_eq!(win.visible[0].0, 2);
        assert_eq!(win.visible[1].1.id, "id:5");
    }
}
