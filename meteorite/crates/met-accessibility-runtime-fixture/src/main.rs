use dioxus::prelude::*;
use met_widgets::BrowserAccessibilityFixture;

fn main() {
    dioxus::launch(app);
}

fn app() -> Element {
    rsx! { BrowserAccessibilityFixture {} }
}
