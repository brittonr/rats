//! Functional core: tree-based flexible layout system
//!
//! This module provides a flexible, tree-based layout system that replaces
//! the hardcoded zone structure with a dynamic, user-configurable layout.

pub mod builder;
pub mod constraints;
pub mod integration;
pub mod migration;
pub mod node;
pub mod operations;
pub mod presets;
pub mod renderer;
pub mod tree;
mod wire;

pub use builder::BuilderError;
pub use builder::LayoutBuilder;
pub use constraints::{
    AspectRatio, ConstraintError, LayoutConstraints, LayoutFraction, PixelExtent, SizeConstraints, SizeValue,
};
pub use integration::FlexibleLayoutAdapter;
pub use integration::IntegrationError;
pub use integration::LegacyZoneState;
pub use migration::LayoutMigration;
pub use node::ContainerLayout;
pub use node::LayoutNode;
pub use node::NodeId;
pub use node::NodePath;
pub use node::SplitDirection;
pub use node::ZoneContent;
pub use operations::LayoutOperation;
pub use operations::LayoutOperationExecutor;
pub use operations::OperationError;
pub use operations::OperationResult;
pub use presets::CustomPresetData;
pub use presets::LayoutPreset;
pub use presets::PRESET_STORAGE_KEY_PREFIX;
pub use presets::PresetInfo;
pub use presets::PresetStorage;
pub use renderer::LayoutRenderer;
pub use renderer::Rect;
pub use renderer::RenderedLayout;
pub use renderer::SplitHandle;
pub use tree::LayoutTree;
pub use tree::TreeError;

/// Re-export commonly used types
pub mod prelude {
    pub use super::ContainerLayout;
    pub use super::LayoutBuilder;
    pub use super::LayoutConstraints;
    pub use super::LayoutNode;
    pub use super::LayoutOperation;
    pub use super::LayoutOperationExecutor;
    pub use super::LayoutRenderer;
    pub use super::LayoutTree;
    pub use super::NodeId;
    pub use super::RenderedLayout;
    pub use super::SizeConstraints;
    pub use super::SplitDirection;
    pub use super::ZoneContent;
}
