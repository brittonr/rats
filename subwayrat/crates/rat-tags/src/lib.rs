//! Tag completion, priority cycling, and property editor widgets.

pub mod editor;
pub mod model;
pub mod priority;
pub mod property {
    pub mod editor;
}

pub type PriorityCycler = priority::Cycler;

pub use ratcore::priority::Priority;

pub fn format_priority(p: Option<Priority>) -> String {
    priority::format(p)
}

pub type PropertyAction = property::editor::Action;
pub type PropertyEditor<'a> = property::editor::Widget<'a>;
pub type PropertyEditorState = property::editor::State;
pub type PropertyStyle = property::editor::Style;

pub fn handle_property_action(state: &mut PropertyEditorState, action: PropertyAction) {
    property::editor::handle_action(state, action);
}

pub type TagAction = editor::Action;
pub type TagEditor<'a> = editor::Widget<'a>;
pub type TagEditorState = editor::State;
pub type TagStyle = editor::Style;

pub fn handle_tag_action(state: &mut TagEditorState, action: TagAction) {
    editor::handle_action(state, action);
}

pub fn format_tags(tags: &[String]) -> String {
    model::format(tags)
}

pub fn parse_tags(input: &str) -> Vec<String> {
    model::parse(input)
}

pub fn is_valid_tag(tag: &str) -> bool {
    model::is_valid(tag)
}
