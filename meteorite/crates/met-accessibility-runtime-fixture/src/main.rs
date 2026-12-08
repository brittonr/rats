use dioxus::prelude::*;
use met_overlay::BrowserMountedRecordViewsFixture;
use met_table::BrowserTableEditFixture;
use met_widgets::BrowserAccessibilityFixture;
use met_widgets::BrowserListboxFixture;
use met_widgets::BrowserMountedCodeViewFixture;
use met_widgets::BrowserMountedDataTableFixture;
use met_widgets::BrowserMountedDiffViewFixture;
use met_widgets::BrowserMountedKnowledgeGraphFixture;
use met_widgets::BrowserMountedLogViewFixture;
use met_widgets::BrowserMountedMotionFixture;
use met_widgets::BrowserMountedRenderProgressFixture;
use met_widgets::BrowserMountedRichIconFixture;
use met_widgets::BrowserMountedTabsFixture;
use met_widgets::BrowserMountedThemeScopeFixture;

fn main() {
    dioxus::launch(app);
}

fn app() -> Element {
    let mut activated = use_signal(|| false);
    rsx! {
        button {
            "data-portability-interaction": "activate",
            onclick: move |_| activated.set(true),
            "Activate portability fixture"
        }
        output { "data-portability-status": "true", if activated() { "activated" } else { "idle" } }
        BrowserAccessibilityFixture {}
        BrowserListboxFixture {}
        BrowserTableEditFixture {}
        BrowserMountedTabsFixture {}
        BrowserMountedKnowledgeGraphFixture {}
        BrowserMountedRichIconFixture {}
        BrowserMountedDataTableFixture {}
        BrowserMountedRecordViewsFixture {}
        BrowserMountedRenderProgressFixture {}
        BrowserMountedThemeScopeFixture {}
        met_showcase::mounted_story_comparison::BrowserMountedStoryComparisonFixture {}
        BrowserMountedMotionFixture {}
        BrowserMountedCodeViewFixture {}
        BrowserMountedDiffViewFixture {}
        BrowserMountedLogViewFixture {}
    }
}
