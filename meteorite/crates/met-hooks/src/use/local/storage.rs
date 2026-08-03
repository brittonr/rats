use dioxus::prelude::*;

/// Truthful browser-storage availability and last operation status.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BrowserPersistenceStatus {
    /// Browser storage was read or written successfully.
    Available,
    /// The key had no stored value; the default is in memory until changed.
    Missing,
    /// The browser denied storage access.
    ReadDenied,
    /// Stored JSON was malformed and was not overwritten automatically.
    DecodeFailed,
    /// Serialization or browser write failed.
    WriteFailed,
    /// This target has no standalone browser storage implementation.
    Unsupported,
}

/// A Dioxus signal plus explicit persistence status.
#[derive(Clone, Copy)]
pub struct BrowserPersistenceSignal<T: 'static> {
    /// In-memory value used by the component.
    pub value: Signal<T>,
    /// Current persistence status; unsupported targets remain truthful.
    pub status: Signal<BrowserPersistenceStatus>,
}

/// Persists a signal through real browser `localStorage` on `wasm32`.
///
/// Native/non-browser targets return an in-memory signal with
/// [`BrowserPersistenceStatus::Unsupported`]. Malformed stored bytes are retained and
/// are not replaced merely by mounting the hook.
pub fn checked_signal<T>(key: &str, default: T) -> BrowserPersistenceSignal<T>
where
    T: serde::Serialize + for<'de> serde::Deserialize<'de> + Clone + PartialEq + 'static,
{
    platform_signal(key, default)
}

#[cfg(not(target_arch = "wasm32"))]
fn platform_signal<T>(key: &str, default: T) -> BrowserPersistenceSignal<T>
where
    T: serde::Serialize + for<'de> serde::Deserialize<'de> + Clone + PartialEq + 'static,
{
    let _is_valid_key = !key.trim().is_empty();
    let value = use_signal(|| default);
    let status = use_signal(|| BrowserPersistenceStatus::Unsupported);
    BrowserPersistenceSignal { value, status }
}

#[cfg(target_arch = "wasm32")]
fn platform_signal<T>(key: &str, default: T) -> BrowserPersistenceSignal<T>
where
    T: serde::Serialize + for<'de> serde::Deserialize<'de> + Clone + PartialEq + 'static,
{
    let storage_key = key.to_string();
    let initial = read_browser(&storage_key, &default);
    let initial_value = initial.value.clone();
    let initial_status = initial.status;
    let blocks_initial_write = matches!(
        initial_status,
        BrowserPersistenceStatus::Missing
            | BrowserPersistenceStatus::ReadDenied
            | BrowserPersistenceStatus::DecodeFailed
    );
    let blocked_value = blocks_initial_write.then_some(initial_value.clone());
    let value = use_signal(|| initial_value);
    let mut status = use_signal(|| initial_status);
    let mut initial_write_blocked = use_signal(|| blocks_initial_write);
    let observed = value;
    use_effect(move || {
        let current = observed.read().clone();
        if *initial_write_blocked.peek() {
            initial_write_blocked.set(false);
            if blocked_value.as_ref() == Some(&current) {
                return;
            }
        }
        let next_status = write_browser(&storage_key, &current);
        if *status.peek() != next_status {
            status.set(next_status);
        }
    });
    BrowserPersistenceSignal { value, status }
}

#[cfg(any(test, target_arch = "wasm32"))]
struct InitialValue<T> {
    value: T,
    status: BrowserPersistenceStatus,
}

#[cfg(any(test, target_arch = "wasm32"))]
fn decode_initial<T>(stored: Result<Option<String>, ()>, default: &T) -> InitialValue<T>
where
    T: for<'de> serde::Deserialize<'de> + Clone,
{
    match stored {
        Ok(Some(raw)) => match serde_json::from_str(&raw) {
            Ok(value) => InitialValue {
                value,
                status: BrowserPersistenceStatus::Available,
            },
            Err(_) => InitialValue {
                value: default.clone(),
                status: BrowserPersistenceStatus::DecodeFailed,
            },
        },
        Ok(None) => InitialValue {
            value: default.clone(),
            status: BrowserPersistenceStatus::Missing,
        },
        Err(()) => InitialValue {
            value: default.clone(),
            status: BrowserPersistenceStatus::ReadDenied,
        },
    }
}

#[cfg(target_arch = "wasm32")]
fn read_browser<T>(key: &str, default: &T) -> InitialValue<T>
where
    T: for<'de> serde::Deserialize<'de> + Clone,
{
    let Some(storage) = web_sys::window().and_then(|window| window.local_storage().ok()).flatten() else {
        return decode_initial(Err(()), default);
    };
    decode_initial(storage.get_item(key).map_err(|_| ()), default)
}

#[cfg(any(test, target_arch = "wasm32"))]
fn classify_write(encoded: Result<String, ()>, store: impl FnOnce(&str) -> bool) -> BrowserPersistenceStatus {
    match encoded {
        Ok(value) if store(&value) => BrowserPersistenceStatus::Available,
        Ok(_) | Err(()) => BrowserPersistenceStatus::WriteFailed,
    }
}

#[cfg(target_arch = "wasm32")]
fn write_browser<T: serde::Serialize>(key: &str, value: &T) -> BrowserPersistenceStatus {
    let Some(storage) = web_sys::window().and_then(|window| window.local_storage().ok()).flatten() else {
        return BrowserPersistenceStatus::WriteFailed;
    };
    classify_write(serde_json::to_string(value).map_err(|_| ()), |encoded| storage.set_item(key, encoded).is_ok())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn status_vocabulary_distinguishes_truthful_failure_classes() {
        assert_ne!(BrowserPersistenceStatus::Unsupported, BrowserPersistenceStatus::Available);
        assert_ne!(BrowserPersistenceStatus::DecodeFailed, BrowserPersistenceStatus::WriteFailed);
        assert_ne!(BrowserPersistenceStatus::Missing, BrowserPersistenceStatus::ReadDenied);
    }

    #[test]
    fn browser_codec_classifies_initial_read_missing_malformed_and_denied() {
        let read: InitialValue<u64> = decode_initial(Ok(Some("7".into())), &3);
        assert_eq!((read.value, read.status), (7, BrowserPersistenceStatus::Available));
        let missing: InitialValue<u64> = decode_initial(Ok(None), &3);
        assert_eq!((missing.value, missing.status), (3, BrowserPersistenceStatus::Missing));
        let malformed: InitialValue<u64> = decode_initial(Ok(Some("no".into())), &3);
        assert_eq!((malformed.value, malformed.status), (3, BrowserPersistenceStatus::DecodeFailed));
        let denied: InitialValue<u64> = decode_initial(Err(()), &3);
        assert_eq!((denied.value, denied.status), (3, BrowserPersistenceStatus::ReadDenied));
    }

    #[test]
    fn browser_write_classifies_success_quota_denial_and_encode_failure() {
        assert_eq!(classify_write(Ok("7".into()), |_| true), BrowserPersistenceStatus::Available);
        assert_eq!(classify_write(Ok("7".into()), |_| false), BrowserPersistenceStatus::WriteFailed);
        assert_eq!(classify_write(Err(()), |_| true), BrowserPersistenceStatus::WriteFailed);
    }
}
