//! Renderer-neutral viewport, cursor, and selection logic.
//!
//! Renderers own measurement and drawing. This module owns the pure state
//! transitions that answer which logical rows are visible, where the cursor is,
//! how scroll offsets clamp, and how range selections survive collection size
//! changes.
//!
//! # Example
//!
//! ```
//! use ratcore::viewport::{Movement, ViewportState};
//!
//! let state = ViewportState::new(20, 5).unwrap().move_cursor(Movement::PageDown);
//! assert_eq!(state.cursor(), 5);
//! assert_eq!(state.visible_range().start, 1);
//! assert_eq!(state.visible_range().end, 6);
//! ```

/// Half-open visible item range.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VisibleRange {
    /// First visible item index.
    pub start: usize,
    /// One-past-last visible item index.
    pub end: usize,
}

impl VisibleRange {
    /// Creates a visible range when bounds are ordered.
    #[must_use]
    pub fn new(start: usize, end: usize) -> Self {
        debug_assert!(start <= end);
        Self { start, end }
    }

    /// Returns true when the range contains no indices.
    #[must_use]
    pub fn is_empty(self) -> bool {
        self.start == self.end
    }

    /// Returns true when `index` is inside the half-open range.
    #[must_use]
    pub fn contains(self, index: usize) -> bool {
        self.start <= index && index < self.end
    }
}

/// Inclusive logical selection endpoints.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SelectionRange {
    /// Fixed selection anchor.
    pub anchor: usize,
    /// Moving selection focus.
    pub focus: usize,
}

impl SelectionRange {
    /// Creates a validated selection range.
    ///
    /// # Errors
    ///
    /// Returns [`ViewportError::SelectionOutOfBounds`] when either endpoint is
    /// outside the collection.
    pub fn new(anchor: usize, focus: usize, item_count: usize) -> Result<Self, ViewportError> {
        if anchor >= item_count {
            return Err(ViewportError::SelectionOutOfBounds { index: anchor });
        }
        if focus >= item_count {
            return Err(ViewportError::SelectionOutOfBounds { index: focus });
        }
        Ok(Self { anchor, focus })
    }

    /// Returns the selection as a half-open normalized range.
    #[must_use]
    pub fn normalized(self) -> VisibleRange {
        let start = self.anchor.min(self.focus);
        let end = self.anchor.max(self.focus).saturating_add(1);
        VisibleRange::new(start, end)
    }

    fn clamp(self, item_count: usize) -> Option<Self> {
        if item_count == 0 {
            return None;
        }
        let last = item_count.saturating_sub(1);
        Some(Self {
            anchor: self.anchor.min(last),
            focus: self.focus.min(last),
        })
    }
}

/// Cursor movement request.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Movement {
    /// Move to the first item.
    First,
    /// Move to the last item.
    Last,
    /// Move up or left by one item.
    Previous,
    /// Move down or right by one item.
    Next,
    /// Move one page toward the start.
    PageUp,
    /// Move one page toward the end.
    PageDown,
    /// Move by an arbitrary signed delta.
    Delta(isize),
}

/// Navigation request from a renderer adapter.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NavigationRequest {
    /// Apply an enabled movement.
    Move(Movement),
    /// Reject movement because the owning widget is disabled.
    Disabled,
}

/// Renderer family consuming a viewport projection.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RendererKind {
    /// Ratatui or other terminal renderer.
    Tui,
    /// Dioxus, DOM, or other web renderer.
    Web,
}

/// Widget family consuming a viewport projection.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WidgetViewportKind {
    /// Linear list or select-list widget.
    List,
    /// Table or grid-like row viewport.
    Table,
    /// Tree or outline visible-row viewport.
    Tree,
    /// Fuzzy search result viewport.
    FuzzyResults,
    /// Command palette result viewport.
    CommandPalette,
}

/// Viewport construction and navigation error.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ViewportError {
    /// A renderer reported an empty viewport extent.
    ZeroViewportExtent,
    /// Cursor index is outside the item collection.
    CursorOutOfBounds {
        /// Invalid cursor index.
        index: usize,
    },
    /// Scroll offset is outside the item collection.
    ScrollOutOfBounds {
        /// Invalid scroll offset.
        offset: usize,
    },
    /// Anchor index is outside the item collection.
    AnchorOutOfBounds {
        /// Invalid anchor index.
        index: usize,
    },
    /// Selection endpoint is outside the item collection.
    SelectionOutOfBounds {
        /// Invalid selection endpoint.
        index: usize,
    },
    /// The owning renderer widget rejected movement because it is disabled.
    DisabledMovement,
}

/// Input parts for rebuilding viewport state from an owning widget.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ViewportParts {
    /// Number of logical items.
    pub item_count: usize,
    /// Logical viewport extent supplied by renderer-owned measurement.
    pub viewport_extent: usize,
    /// Cursor index supplied by widget state.
    pub cursor: usize,
    /// Scroll offset supplied by widget state.
    pub scroll_offset: usize,
    /// Optional selection anchor supplied by widget state.
    pub anchor: Option<usize>,
    /// Optional selection supplied by widget state.
    pub selection: Option<SelectionRange>,
}

/// Pure viewport state.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ViewportState {
    item_count: usize,
    viewport_extent: usize,
    cursor: usize,
    scroll_offset: usize,
    anchor: Option<usize>,
    selection: Option<SelectionRange>,
}

impl ViewportState {
    /// Creates a viewport state over `item_count` items and a non-zero extent.
    ///
    /// # Errors
    ///
    /// Returns [`ViewportError::ZeroViewportExtent`] when `viewport_extent` is zero.
    pub fn new(item_count: usize, viewport_extent: usize) -> Result<Self, ViewportError> {
        if viewport_extent == 0 {
            return Err(ViewportError::ZeroViewportExtent);
        }
        Ok(Self {
            item_count,
            viewport_extent,
            cursor: 0,
            scroll_offset: 0,
            anchor: None,
            selection: None,
        })
    }

    /// Creates a viewport state from external widget state.
    ///
    /// # Errors
    ///
    /// Returns a [`ViewportError`] when the viewport extent is zero or when
    /// cursor, scroll, anchor, or selection indices are outside the collection.
    pub fn from_parts(parts: ViewportParts) -> Result<Self, ViewportError> {
        if parts.viewport_extent == 0 {
            return Err(ViewportError::ZeroViewportExtent);
        }
        if parts.item_count == 0 {
            return Ok(Self {
                item_count: parts.item_count,
                viewport_extent: parts.viewport_extent,
                cursor: 0,
                scroll_offset: 0,
                anchor: None,
                selection: None,
            });
        }
        if parts.cursor >= parts.item_count {
            return Err(ViewportError::CursorOutOfBounds {
                index: parts.cursor,
            });
        }
        if parts.scroll_offset >= parts.item_count {
            return Err(ViewportError::ScrollOutOfBounds {
                offset: parts.scroll_offset,
            });
        }
        if let Some(anchor_index) = parts.anchor
            && anchor_index >= parts.item_count
        {
            return Err(ViewportError::AnchorOutOfBounds {
                index: anchor_index,
            });
        }
        if let Some(selection_range) = parts.selection {
            SelectionRange::new(
                selection_range.anchor,
                selection_range.focus,
                parts.item_count,
            )?;
        }
        Ok(Self {
            item_count: parts.item_count,
            viewport_extent: parts.viewport_extent,
            cursor: parts.cursor,
            scroll_offset: parts.scroll_offset,
            anchor: parts.anchor,
            selection: parts.selection,
        }
        .with_cursor_visible())
    }

    /// Returns the item count.
    #[must_use]
    pub fn item_count(&self) -> usize {
        self.item_count
    }

    /// Returns the viewport extent in logical rows/items.
    #[must_use]
    pub fn viewport_extent(&self) -> usize {
        self.viewport_extent
    }

    /// Returns the cursor index.
    #[must_use]
    pub fn cursor(&self) -> usize {
        self.cursor
    }

    /// Returns the scroll offset.
    #[must_use]
    pub fn scroll_offset(&self) -> usize {
        self.scroll_offset
    }

    /// Returns the optional anchor index.
    #[must_use]
    pub fn anchor(&self) -> Option<usize> {
        self.anchor
    }

    /// Returns the optional selection range.
    #[must_use]
    pub fn selection(&self) -> Option<SelectionRange> {
        self.selection
    }

    /// Returns the current half-open visible range.
    #[must_use]
    pub fn visible_range(&self) -> VisibleRange {
        if self.item_count == 0 {
            return VisibleRange::new(0, 0);
        }
        let start = self.scroll_offset.min(self.item_count);
        let end = start
            .saturating_add(self.viewport_extent)
            .min(self.item_count);
        VisibleRange::new(start, end)
    }

    /// Moves the cursor, clamping at collection boundaries and preserving visibility.
    #[must_use]
    pub fn move_cursor(mut self, movement: Movement) -> Self {
        self.cursor = self.moved_cursor(movement);
        self.with_cursor_visible()
    }

    /// Applies an enabled or disabled navigation request.
    ///
    /// # Errors
    ///
    /// Returns [`ViewportError::DisabledMovement`] when the owning widget has
    /// disabled navigation for the request.
    pub fn apply_navigation(self, request: NavigationRequest) -> Result<Self, ViewportError> {
        match request {
            NavigationRequest::Move(movement) => Ok(self.move_cursor(movement)),
            NavigationRequest::Disabled => Err(ViewportError::DisabledMovement),
        }
    }

    /// Starts a range selection at the current cursor.
    #[must_use]
    pub fn begin_selection(mut self) -> Self {
        if self.item_count == 0 {
            self.anchor = None;
            self.selection = None;
            return self;
        }
        self.anchor = Some(self.cursor);
        self.selection = Some(SelectionRange {
            anchor: self.cursor,
            focus: self.cursor,
        });
        self
    }

    /// Extends the selection after applying movement.
    #[must_use]
    pub fn extend_selection(mut self, movement: Movement) -> Self {
        self = self.move_cursor(movement);
        let Some(anchor) = self.anchor else {
            return self.begin_selection();
        };
        if self.item_count == 0 {
            self.selection = None;
            return self;
        }
        self.selection = Some(SelectionRange {
            anchor,
            focus: self.cursor,
        });
        self
    }

    /// Clears the anchor and active selection.
    #[must_use]
    pub fn clear_selection(mut self) -> Self {
        self.anchor = None;
        self.selection = None;
        self
    }

    /// Clamps state after the backing collection changes size.
    #[must_use]
    pub fn clamp_to_item_count(mut self, item_count: usize) -> Self {
        self.item_count = item_count;
        if item_count == 0 {
            self.cursor = 0;
            self.scroll_offset = 0;
            self.anchor = None;
            self.selection = None;
            return self;
        }
        let last = item_count.saturating_sub(1);
        self.cursor = self.cursor.min(last);
        self.scroll_offset = self.scroll_offset.min(last);
        self.anchor = self.anchor.map(|anchor| anchor.min(last));
        self.selection = self
            .selection
            .and_then(|selection| selection.clamp(item_count));
        self.with_cursor_visible()
    }

    fn moved_cursor(&self, movement: Movement) -> usize {
        if self.item_count == 0 {
            return 0;
        }
        let last = self.item_count.saturating_sub(1);
        match movement {
            Movement::First => 0,
            Movement::Last => last,
            Movement::Previous => self.cursor.saturating_sub(1),
            Movement::Next => self.cursor.saturating_add(1).min(last),
            Movement::PageUp => self.cursor.saturating_sub(self.viewport_extent),
            Movement::PageDown => self.cursor.saturating_add(self.viewport_extent).min(last),
            Movement::Delta(delta) => apply_delta(self.cursor, delta, last),
        }
    }

    fn with_cursor_visible(mut self) -> Self {
        if self.item_count == 0 {
            self.scroll_offset = 0;
            return self;
        }
        if self.cursor < self.scroll_offset {
            self.scroll_offset = self.cursor;
            return self;
        }
        let visible_end = self.scroll_offset.saturating_add(self.viewport_extent);
        if self.cursor >= visible_end {
            self.scroll_offset = self
                .cursor
                .saturating_add(1)
                .saturating_sub(self.viewport_extent);
        }
        let max_scroll = self.item_count.saturating_sub(1);
        self.scroll_offset = self.scroll_offset.min(max_scroll);
        self
    }
}

/// External renderer/widget state used to build an adapter projection.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ViewportAdapterInput {
    /// Renderer consuming the projection.
    pub renderer: RendererKind,
    /// Widget family consuming the projection.
    pub widget: WidgetViewportKind,
    /// Number of logical items.
    pub item_count: usize,
    /// Logical viewport extent supplied by renderer-owned measurement.
    pub viewport_extent: usize,
    /// Cursor index supplied by widget state.
    pub cursor: usize,
    /// Scroll offset supplied by widget state.
    pub scroll_offset: usize,
    /// Optional selection anchor supplied by widget state.
    pub anchor: Option<usize>,
    /// Optional selection supplied by widget state.
    pub selection: Option<SelectionRange>,
}

impl ViewportAdapterInput {
    /// Builds validated pure viewport state from adapter input.
    ///
    /// # Errors
    ///
    /// Returns a [`ViewportError`] when the adapter input contains invalid
    /// geometry, cursor, scroll, anchor, or selection data.
    pub fn into_state(self) -> Result<ViewportState, ViewportError> {
        ViewportState::from_parts(ViewportParts {
            item_count: self.item_count,
            viewport_extent: self.viewport_extent,
            cursor: self.cursor,
            scroll_offset: self.scroll_offset,
            anchor: self.anchor,
            selection: self.selection,
        })
    }
}

/// Renderer-neutral projection consumed by widget adapters.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ViewportAdapterProjection {
    /// Renderer consuming the projection.
    pub renderer: RendererKind,
    /// Widget family consuming the projection.
    pub widget: WidgetViewportKind,
    /// Cursor index after validation/navigation.
    pub cursor: usize,
    /// Scroll offset after validation/navigation.
    pub scroll_offset: usize,
    /// Visible item range after validation/navigation.
    pub visible: VisibleRange,
    /// Optional normalized selection range.
    pub selection: Option<VisibleRange>,
}

/// Builds a renderer-neutral viewport projection from external widget state.
///
/// # Errors
///
/// Returns a [`ViewportError`] when the adapter input contains invalid geometry,
/// cursor, scroll, anchor, or selection data.
pub fn project_viewport(
    input: ViewportAdapterInput,
) -> Result<ViewportAdapterProjection, ViewportError> {
    let renderer = input.renderer;
    let widget = input.widget;
    let state = input.into_state()?;
    Ok(ViewportAdapterProjection {
        renderer,
        widget,
        cursor: state.cursor(),
        scroll_offset: state.scroll_offset(),
        visible: state.visible_range(),
        selection: state.selection().map(SelectionRange::normalized),
    })
}

fn apply_delta(cursor: usize, delta: isize, last: usize) -> usize {
    if delta.is_negative() {
        cursor.saturating_sub(delta.unsigned_abs())
    } else {
        cursor.saturating_add(delta.unsigned_abs()).min(last)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EMPTY_COUNT: usize = 0;
    const SINGLE_COUNT: usize = 1;
    const NORMAL_COUNT: usize = 10;
    const SHRUNK_COUNT: usize = 3;
    const VIEWPORT_SMALL: usize = 4;
    const VIEWPORT_LARGE: usize = 20;
    const START_INDEX: usize = 0;
    const SECOND_INDEX: usize = 1;
    const THIRD_INDEX: usize = 2;
    const FIFTH_INDEX: usize = 4;
    const SIXTH_INDEX: usize = 5;
    const LAST_NORMAL_INDEX: usize = 9;
    const OUT_OF_BOUNDS_INDEX: usize = 99;

    #[test]
    fn visible_range_handles_empty_single_normal_and_oversized() {
        let empty = ViewportState::new(EMPTY_COUNT, VIEWPORT_SMALL).unwrap();
        assert_eq!(empty.visible_range(), VisibleRange::new(0, 0));
        let single = ViewportState::new(SINGLE_COUNT, VIEWPORT_SMALL).unwrap();
        assert_eq!(single.visible_range(), VisibleRange::new(0, 1));
        let normal = ViewportState::new(NORMAL_COUNT, VIEWPORT_SMALL).unwrap();
        assert_eq!(normal.visible_range(), VisibleRange::new(0, VIEWPORT_SMALL));
        let too_large = ViewportState::new(NORMAL_COUNT, VIEWPORT_LARGE).unwrap();
        assert_eq!(
            too_large.visible_range(),
            VisibleRange::new(0, NORMAL_COUNT)
        );
    }

    #[test]
    fn navigation_clamps_and_keeps_cursor_visible() {
        let state = ViewportState::new(NORMAL_COUNT, VIEWPORT_SMALL)
            .unwrap()
            .move_cursor(Movement::Previous);
        assert_eq!(state.cursor(), START_INDEX);
        assert_eq!(state.scroll_offset(), START_INDEX);
        let state = state.move_cursor(Movement::PageDown);
        assert_eq!(state.cursor(), FIFTH_INDEX);
        assert_eq!(
            state.visible_range(),
            VisibleRange::new(SECOND_INDEX, SIXTH_INDEX)
        );
        let state = state
            .move_cursor(Movement::Last)
            .move_cursor(Movement::Next);
        assert_eq!(state.cursor(), LAST_NORMAL_INDEX);
        assert!(state.visible_range().contains(LAST_NORMAL_INDEX));
    }

    #[test]
    fn selection_extends_and_clamps_after_shrink() {
        let state = ViewportState::new(NORMAL_COUNT, VIEWPORT_SMALL)
            .unwrap()
            .move_cursor(Movement::Delta(THIRD_INDEX.try_into().unwrap()))
            .begin_selection()
            .extend_selection(Movement::PageDown);
        assert_eq!(
            state.selection().unwrap().normalized(),
            VisibleRange::new(THIRD_INDEX, 7)
        );
        let shrunk = state.clamp_to_item_count(SHRUNK_COUNT);
        assert_eq!(shrunk.cursor(), THIRD_INDEX);
        assert_eq!(
            shrunk.selection().unwrap().normalized(),
            VisibleRange::new(THIRD_INDEX, SHRUNK_COUNT)
        );
    }

    #[test]
    fn malformed_ranges_and_geometry_are_rejected() {
        assert_eq!(
            ViewportState::new(NORMAL_COUNT, 0),
            Err(ViewportError::ZeroViewportExtent)
        );
        assert_eq!(
            ViewportState::from_parts(ViewportParts {
                item_count: NORMAL_COUNT,
                viewport_extent: VIEWPORT_SMALL,
                cursor: OUT_OF_BOUNDS_INDEX,
                scroll_offset: START_INDEX,
                anchor: None,
                selection: None,
            }),
            Err(ViewportError::CursorOutOfBounds {
                index: OUT_OF_BOUNDS_INDEX,
            })
        );
        assert_eq!(
            SelectionRange::new(START_INDEX, OUT_OF_BOUNDS_INDEX, NORMAL_COUNT),
            Err(ViewportError::SelectionOutOfBounds {
                index: OUT_OF_BOUNDS_INDEX,
            })
        );
    }

    #[test]
    fn disabled_navigation_fails_without_mutating_state() {
        let state = ViewportState::new(NORMAL_COUNT, VIEWPORT_SMALL).unwrap();
        assert_eq!(
            state.apply_navigation(NavigationRequest::Disabled),
            Err(ViewportError::DisabledMovement)
        );
    }

    #[test]
    fn tui_and_web_adapter_projection_share_logic() {
        let selection = SelectionRange::new(SECOND_INDEX, THIRD_INDEX, NORMAL_COUNT).unwrap();
        let tui = project_viewport(ViewportAdapterInput {
            renderer: RendererKind::Tui,
            widget: WidgetViewportKind::List,
            item_count: NORMAL_COUNT,
            viewport_extent: VIEWPORT_SMALL,
            cursor: FIFTH_INDEX,
            scroll_offset: START_INDEX,
            anchor: Some(SECOND_INDEX),
            selection: Some(selection),
        })
        .unwrap();
        let web = project_viewport(ViewportAdapterInput {
            renderer: RendererKind::Web,
            widget: WidgetViewportKind::List,
            item_count: NORMAL_COUNT,
            viewport_extent: VIEWPORT_SMALL,
            cursor: FIFTH_INDEX,
            scroll_offset: START_INDEX,
            anchor: Some(SECOND_INDEX),
            selection: Some(selection),
        })
        .unwrap();
        assert_eq!(tui.cursor, web.cursor);
        assert_eq!(tui.scroll_offset, web.scroll_offset);
        assert_eq!(tui.visible, web.visible);
        assert_eq!(tui.selection, web.selection);
        assert_eq!(tui.visible, VisibleRange::new(SECOND_INDEX, SIXTH_INDEX));
    }

    #[test]
    fn zero_sized_adapter_input_is_rejected() {
        let result = project_viewport(ViewportAdapterInput {
            renderer: RendererKind::Tui,
            widget: WidgetViewportKind::CommandPalette,
            item_count: NORMAL_COUNT,
            viewport_extent: 0,
            cursor: START_INDEX,
            scroll_offset: START_INDEX,
            anchor: None,
            selection: None,
        });
        assert_eq!(result, Err(ViewportError::ZeroViewportExtent));
    }
}
