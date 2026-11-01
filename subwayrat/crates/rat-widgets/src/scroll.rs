//! Shared scroll anchoring for TUI panels.
//!
//! A panel stores what its viewport follows and resolves the offset for one
//! draw from that, so drawing never writes the value it draws from.

/// What a scrollable panel's viewport follows.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum ScrollAnchor {
    /// Keep the selected row inside the drawn rows.
    #[default]
    Selection,
    /// Keep the offset the caller or an action set.
    Offset,
    /// Keep the end of the content at the bottom.
    Bottom,
}

impl ScrollAnchor {
    /// First row one draw of `height` rows over `rows` rows starts from.
    ///
    /// Pure: callers pass the model's fields and get the offset for this draw
    /// without changing anything.
    #[must_use]
    pub fn resolve(self, selected: usize, offset: usize, rows: usize, height: usize) -> usize {
        let max_offset = rows.saturating_sub(height);
        let anchored = match self {
            Self::Selection => {
                if selected < offset {
                    selected
                } else if height > 0 && selected >= offset.saturating_add(height) {
                    selected.saturating_sub(height - 1)
                } else {
                    offset
                }
            }
            Self::Offset => offset,
            Self::Bottom => max_offset,
        };
        anchored.min(max_offset)
    }
}
