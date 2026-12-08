use dioxus::prelude::*;
use met_command_palette::BrowserMountedCommandPaletteFixture;
use met_overlay::BrowserMountedMenuFixture;
use met_overlay::BrowserMountedModalFixture;
use met_overlay::BrowserMountedRecordViewsFixture;
use met_table::BrowserTableEditFixture;
use met_tree::BrowserMountedTreeFixture;
use met_widgets::BrowserAccessibilityFixture;
use met_widgets::BrowserListboxFixture;
use met_widgets::BrowserMountedBoardFixture;
use met_widgets::BrowserMountedCodeViewFixture;
use met_widgets::BrowserMountedDataTableFixture;
use met_widgets::BrowserMountedDependencyGraphFixture;
use met_widgets::BrowserMountedDiffViewFixture;
use met_widgets::BrowserMountedKnowledgeGraphFixture;
use met_widgets::BrowserMountedLogViewFixture;
use met_widgets::BrowserMountedMotionFixture;
use met_widgets::BrowserMountedNavigationRailFixture;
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
        BrowserMountedMotionFixture {}
        BrowserAccessibilityFixture {}
        BrowserListboxFixture {}
        BrowserTableEditFixture {}
        BrowserMountedTabsFixture {}
        BrowserMountedKnowledgeGraphFixture {}
        BrowserMountedNavigationRailFixture {}
        BrowserMountedDependencyGraphFixture {}
        BrowserMountedBoardFixture {}
        BrowserMountedRichIconFixture {}
        BrowserMountedDataTableFixture {}
        BrowserMountedRecordViewsFixture {}
        BrowserMountedRenderProgressFixture {}
        BrowserMountedThemeScopeFixture {}
        met_showcase::mounted_story_comparison::BrowserMountedStoryComparisonFixture {}
        BrowserMountedCodeViewFixture {}
        BrowserMountedDiffViewFixture {}
        BrowserMountedLogViewFixture {}
        BrowserMountedModalFixture {}
        BrowserMountedMenuFixture {}
        BrowserMountedCommandPaletteFixture {}
        BrowserMountedTreeFixture {}
    }
}
