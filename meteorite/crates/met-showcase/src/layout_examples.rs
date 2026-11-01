//! Layout primitives that were only used implicitly before.

use dioxus::prelude::*;
use met_layout::Container;
use met_layout::Grid;
use met_layout::Sidebar;
use met_layout::Split;
use met_layout::VStack;

/// Grid, split, sidebar, and container primitives side by side.
#[component]
pub fn LayoutPrimitivesDemo() -> Element {
    rsx! {
        div {
            "data-met-showcase-component": "layout",
            VStack {
                Grid { columns: 3,
                    div { class: "met-panel", "Grid cell 1" }
                    div { class: "met-panel", "Grid cell 2" }
                    div { class: "met-panel", "Grid cell 3" }
                }
                Split {
                    first: rsx! { div { class: "met-panel", "Split first" } },
                    second: rsx! { div { class: "met-panel", "Split second" } },
                }
                Sidebar {
                    div { "Sidebar content" }
                }
                Container { max_width: "600px",
                    div { class: "met-panel", "Container keeps this column centred and bounded." }
                }
            }
        }
    }
}
