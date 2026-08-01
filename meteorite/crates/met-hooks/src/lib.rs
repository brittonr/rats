//! Custom Dioxus hooks: debounce, throttle, breakpoint, clipboard, local storage.

pub mod r#use;

pub use r#use::command_model::{CommandDispatchResult, CommandModelBinding, CommandModelTransition, use_command_model};

pub type UseDebounce<T> = r#use::debounce::Handle<T>;

pub fn use_debounce<T: Clone + PartialEq + 'static>(initial: T) -> UseDebounce<T> {
    r#use::debounce::signal(initial)
}

pub fn use_local_storage<T>(key: &str, default: T) -> dioxus::prelude::Signal<T>
where
    T: serde::Serialize + for<'de> serde::Deserialize<'de> + Clone + 'static,
{
    r#use::local::storage::signal(key, default)
}

pub fn use_toggle(initial: bool) -> (dioxus::prelude::Signal<bool>, impl Fn()) {
    r#use::toggle::signal(initial)
}
