//! Tag completion, priority cycling, and property editor widgets.

pub mod editor;
pub mod model;
pub mod priority;
pub mod property_editor;

pub use priority::{PriorityCycler, format_priority};
pub use property_editor::{
    PropertyAction, PropertyEditor, PropertyEditorState, PropertyStyle, handle_property_action,
};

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
