//! Functional core: dock zone types and management
//!
//! This module handles dock zones where panels can be placed and managed.

use ratcore::docking::DockInsertionIndex;
use ratcore::docking::PanelId;
use serde::Deserialize;
use serde::Serialize;

use super::position::DockPosition;
use super::position::DockSize;

/// A zone where panels can be docked
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DockZone {
    pub position: DockPosition,
    #[serde(with = "crate::wire_v1::panel_ids")]
    pub panels: Vec<PanelId>,
    #[serde(with = "crate::wire_v1::optional_panel_id")]
    pub active_panel: Option<PanelId>,
    pub size: DockSize,
}

impl DockZone {
    /// Create a new dock zone
    pub fn new(position: DockPosition, size: DockSize) -> Self {
        Self {
            position,
            panels: Vec::new(),
            active_panel: None,
            size,
        }
    }

    /// Add a panel to this zone
    pub fn add_panel(&mut self, panel_id: PanelId) {
        debug_assert!(!panel_id.is_empty());
        if !self.panels.contains(&panel_id) {
            self.panels.push(panel_id.clone());
            // Set as active if it's the first panel
            if self.active_panel.is_none() {
                self.active_panel = Some(panel_id);
            }
        }
        debug_assert!(!self.panels.is_empty());
    }

    /// Remove a panel from this zone
    pub fn remove_panel(&mut self, panel_id: &PanelId) -> bool {
        if let Some(pos) = self.panels.iter().position(|p| p == panel_id) {
            self.panels.remove(pos);

            // Update active panel if removed
            if self.active_panel.as_ref() == Some(panel_id) {
                self.active_panel = self.panels.first().cloned();
            }
            true
        } else {
            false
        }
    }

    /// Set the active panel
    pub fn set_active_panel(&mut self, panel_id: PanelId) -> bool {
        if self.panels.contains(&panel_id) {
            self.active_panel = Some(panel_id);
            true
        } else {
            false
        }
    }

    /// Get the active panel ID
    pub fn get_active_panel(&self) -> Option<&PanelId> {
        self.active_panel.as_ref()
    }

    /// Check if zone is empty
    pub fn is_empty(&self) -> bool {
        self.panels.is_empty()
    }

    /// Get panel count
    pub fn panel_count(&self) -> usize {
        self.panels.len()
    }

    /// Check if panel exists in zone
    pub fn contains_panel(&self, panel_id: &PanelId) -> bool {
        self.panels.iter().any(|p| p == panel_id)
    }

    /// Get index of panel in zone
    pub fn get_panel_index(&self, panel_id: &PanelId) -> Option<DockInsertionIndex> {
        self.panels
            .iter()
            .position(|panel| panel == panel_id)
            .and_then(|index| u64::try_from(index).ok())
            .map(DockInsertionIndex::new)
    }

    /// Insert panel at specific index
    pub fn insert_panel(&mut self, panel_id: PanelId, index: DockInsertionIndex) {
        debug_assert!(!panel_id.is_empty());
        let initial_count = self.panels.len();
        if !self.panels.contains(&panel_id) {
            let panel_count = u64::try_from(self.panels.len()).unwrap_or(u64::MAX);
            let insert_index = usize::try_from(index.clamped_for_len(panel_count)).unwrap_or(self.panels.len());
            self.panels.insert(insert_index, panel_id.clone());

            // Set as active if it's the first panel
            if self.active_panel.is_none() {
                self.active_panel = Some(panel_id);
            }
        }
        debug_assert!(self.panels.len() >= initial_count);
    }

    /// Move panel to different index within zone
    pub fn move_panel(&mut self, panel_id: &PanelId, new_index: DockInsertionIndex) -> bool {
        if let Some(current_index) = self.get_panel_index(panel_id) {
            let Ok(current_index) = usize::try_from(current_index.get()) else {
                return false;
            };
            let panel = self.panels.remove(current_index);
            let panel_count = u64::try_from(self.panels.len()).unwrap_or(u64::MAX);
            let insert_index = usize::try_from(new_index.clamped_for_len(panel_count)).unwrap_or(self.panels.len());
            self.panels.insert(insert_index, panel);
            true
        } else {
            false
        }
    }
}
