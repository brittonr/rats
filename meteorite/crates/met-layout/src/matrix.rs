use dioxus::prelude::*;

const DEFAULT_GRID_COLUMNS: u32 = 12;
const DEFAULT_GRID_GAP: &str = "var(--met-space-md)";
const GRID_CLASS: &str = "met-grid";

#[derive(Props, Clone, PartialEq)]
pub struct GridProps {
    /// Number of columns. Defaults to 12.
    #[props(default = DEFAULT_GRID_COLUMNS)]
    pub columns: u32,
    /// Gap between cells. Defaults to `var(--met-space-md)`.
    #[props(default = DEFAULT_GRID_GAP.to_string())]
    pub gap: String,
    #[props(default)]
    pub class: String,
    #[props(default)]
    pub testid: Option<&'static str>,
    pub children: Element,
}

#[component]
pub fn Grid(props: GridProps) -> Element {
    let class = grid_classes(&props.class);

    rsx! {
        div {
            class: "{class}",
            "data-testid": props.testid.unwrap_or_default(),
            style: "grid-template-columns: repeat({props.columns}, 1fr); gap: {props.gap};",
            {props.children}
        }
    }
}

fn grid_classes(extra_class: &str) -> String {
    join_classes(&[GRID_CLASS, extra_class])
}

fn join_classes(classes: &[&str]) -> String {
    classes.iter().copied().filter(|class| !class.is_empty()).collect::<Vec<_>>().join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXTRA_CLASS: &str = "consumer-grid";

    #[test]
    fn grid_classes_append_extra_class() {
        assert_eq!(grid_classes(EXTRA_CLASS), "met-grid consumer-grid");
    }

    #[test]
    fn grid_classes_omit_empty_extra_class() {
        assert_eq!(grid_classes(""), "met-grid");
    }
}
