//! Layout primitives for Dioxus: stack, grid, container, sidebar, split pane.

mod flow;
mod matrix;
mod panes;
mod rail;
mod surface;
mod wrapper;

pub mod container {
    pub use super::wrapper::Container;
    pub use super::wrapper::ContainerProps;
}

pub mod grid {
    pub use super::matrix::Grid;
    pub use super::matrix::GridProps;
}

pub mod panel {
    pub use super::surface::Panel;
    pub use super::surface::PanelProps;
}

pub mod sidebar {
    pub use super::rail::Sidebar;
    pub use super::rail::SidebarProps;
}

pub mod split {
    pub use super::panes::Split;
    pub use super::panes::SplitDirection;
    pub use super::panes::SplitProps;
}

pub mod stack {
    pub use super::flow::HStack;
    pub use super::flow::StackProps;
    pub use super::flow::VStack;
}

pub use flow::HStack;
pub use flow::VStack;
pub use matrix::Grid;
pub use panes::Split;
pub use rail::Sidebar;
pub use surface::Panel;
pub use wrapper::Container;
