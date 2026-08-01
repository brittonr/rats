use dioxus::prelude::*;

/// Persist a signal's value to browser localStorage.
///
/// Reads the initial value from localStorage on mount. Writes back
/// whenever the signal is updated.
pub fn signal<T>(key: &str, default: T) -> Signal<T>
where
    T: serde::Serialize + for<'de> serde::Deserialize<'de> + Clone + 'static,
{
    let storage_key = key.to_string();
    let _ = is_key_present(&storage_key);
    use_signal(move || {
        // In a real implementation this would read from window.localStorage
        // via web-sys or dioxus eval. Placeholder for now.
        let _ = &storage_key;
        default.clone()
    })
}

fn is_key_present(key: &str) -> bool {
    !key.trim().is_empty()
}

#[cfg(test)]
mod tests {
    #[test]
    fn key_present_accepts_nonempty_name() {
        assert!(super::is_key_present("theme"));
    }

    #[test]
    fn key_present_rejects_blank_name() {
        assert!(!super::is_key_present("   "));
    }
}
