//! Executable headless-component checklist, inventory, and Core 10 registry.

mod adapter_rail;
mod adoption;
mod checklist;
mod conformance;
mod date_picker;
mod families;
mod listbox;
mod menu_dialog;
mod mounted;
mod mounted_family;
#[path = "selection/core.rs"]
mod selection;
mod time_input;
mod tree_interaction;

pub use adapter_rail::*;
pub use adoption::*;
pub use checklist::*;
pub use conformance::*;
pub use date_picker::*;
pub use families::*;
pub use listbox::*;
pub use menu_dialog::*;
pub use mounted::*;
pub use mounted_family::*;
pub use selection::*;
pub use time_input::*;
pub use tree_interaction::*;

#[cfg(test)]
mod tests;
