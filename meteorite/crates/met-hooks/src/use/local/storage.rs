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
    /// Typed request: write the current value and record the result in `status`.
    ///
    /// Nothing writes on mount or render. A component issues this request after
    /// changing the value, and the outcome re-enters through `status`.
    pub persist: Callback<()>,
}

/// Persists a signal through real browser `localStorage` on `wasm32`.
///
/// Native/non-browser targets return an in-memory signal with
/// [`BrowserPersistenceStatus::Unsupported`]. Malformed stored bytes are retained:
/// mounting performs no write, and a request that still holds the default decoded
/// from a failed read does not overwrite them either.
pub fn checked_signal<T>(key: &str, default: T) -> BrowserPersistenceSignal<T>
where T: serde::Serialize + for<'de> serde::Deserialize<'de> + Clone + PartialEq + 'static {
    platform_signal(key, default)
}

#[cfg(not(target_arch = "wasm32"))]
fn platform_signal<T>(key: &str, default: T) -> BrowserPersistenceSignal<T>
where T: serde::Serialize + for<'de> serde::Deserialize<'de> + Clone + PartialEq + 'static {
    let _is_valid_key = !key.trim().is_empty();
    let value = use_signal(|| default);
    let status = use_signal(|| BrowserPersistenceStatus::Unsupported);
    let persist = Callback::new(|()| {});
    BrowserPersistenceSignal { value, status, persist }
}

#[cfg(target_arch = "wasm32")]
fn platform_signal<T>(key: &str, default: T) -> BrowserPersistenceSignal<T>
where T: serde::Serialize + for<'de> serde::Deserialize<'de> + Clone + PartialEq + 'static {
    let storage_key = key.to_string();
    let initial = read_browser(&storage_key, &default);
    let blocked = matches!(
        initial.status,
        BrowserPersistenceStatus::Missing
            | BrowserPersistenceStatus::ReadDenied
            | BrowserPersistenceStatus::DecodeFailed
    )
    .then(|| initial.value.clone());
    let value = use_signal(|| initial.value);
    let mut status = use_signal(|| initial.status);
    let observed = value;
    let mut persist_status = status;
    let persist = Callback::new(move |()| {
        let current = observed.peek().clone();
        let _ = apply_persist_request(&current, blocked.as_ref(), &mut persist_status, |payload| {
            store_browser(&storage_key, payload)
        });
    });
    BrowserPersistenceSignal { value, status, persist }
}

#[cfg(any(test, target_arch = "wasm32"))]
struct InitialValue<T> {
    value: T,
    status: BrowserPersistenceStatus,
}

#[cfg(any(test, target_arch = "wasm32"))]
fn decode_initial<T>(stored: Result<Option<String>, ()>, default: &T) -> InitialValue<T>
where T: for<'de> serde::Deserialize<'de> + Clone {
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
where T: for<'de> serde::Deserialize<'de> + Clone {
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

/// Encodes one explicit persistence request.
///
/// Returns `None` when the value still equals the default decoded from a missing,
/// denied, or malformed read: a mount plus an unchanged value never overwrites
/// stored bytes.
#[cfg(any(test, target_arch = "wasm32"))]
fn encode_request<T: serde::Serialize + PartialEq>(requested: &T, blocked: Option<&T>) -> Option<Result<String, ()>> {
    if blocked == Some(requested) {
        return None;
    }
    Some(serde_json::to_string(requested).map_err(|_| ()))
}

/// Runs one persistence request. Returns `None` when nothing was written, so a
/// request that still holds the blocked default never touches the store.
#[cfg(any(test, target_arch = "wasm32"))]
fn persist_value<T: serde::Serialize + PartialEq>(
    requested: &T,
    blocked: Option<&T>,
    store: impl FnOnce(&str) -> bool,
) -> Option<BrowserPersistenceStatus> {
    encode_request(requested, blocked).map(|encoded| classify_write(encoded, store))
}

/// Runs one typed persistence request and re-enters its result as `status` state.
#[cfg(any(test, target_arch = "wasm32"))]
fn apply_persist_request<T: serde::Serialize + PartialEq>(
    requested: &T,
    blocked: Option<&T>,
    status: &mut Signal<BrowserPersistenceStatus>,
    store: impl FnOnce(&str) -> bool,
) -> Option<BrowserPersistenceStatus> {
    let next = persist_value(requested, blocked, store)?;
    if *status.peek() != next {
        status.set(next);
    }
    Some(next)
}

#[cfg(target_arch = "wasm32")]
fn store_browser(key: &str, payload: &str) -> bool {
    web_sys::window()
        .and_then(|window| window.local_storage().ok())
        .flatten()
        .is_some_and(|storage| storage.set_item(key, payload).is_ok())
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

    #[test]
    fn a_decode_failure_keeps_its_stored_bytes_until_the_value_changes() {
        // Mounting never writes, and a request that still holds the default the
        // malformed read produced is refused, so the stored bytes survive.
        let malformed: InitialValue<u64> = decode_initial(Ok(Some("no".into())), &3);
        assert_eq!(malformed.status, BrowserPersistenceStatus::DecodeFailed);
        assert_eq!(persist_value(&malformed.value, Some(&3), |_| panic!("a decode failure wrote")), None);

        // A changed value is written explicitly and its outcome becomes status.
        assert_eq!(encode_request(&9, Some(&3)), Some(Ok("9".to_string())));
        assert_eq!(persist_value(&9, Some(&3), |payload| payload == "9"), Some(BrowserPersistenceStatus::Available));
    }

    #[test]
    fn a_missing_or_denied_read_does_not_rewrite_the_default() {
        let missing: InitialValue<u64> = decode_initial(Ok(None), &3);
        let denied: InitialValue<u64> = decode_initial(Err(()), &3);

        assert_eq!(persist_value(&missing.value, Some(&3), |_| panic!("a missing read wrote")), None);
        assert_eq!(persist_value(&denied.value, Some(&3), |_| panic!("a denied read wrote")), None);
        // With stored bytes present, the same value is persisted on request.
        let present: InitialValue<u64> = decode_initial(Ok(Some("3".into())), &3);
        assert_eq!(
            persist_value(&present.value, None, |payload| payload == "3"),
            Some(BrowserPersistenceStatus::Available)
        );
    }

    #[test]
    fn a_requested_write_re_enters_its_result_as_status_state() {
        let mut dom = VirtualDom::new(|| rsx! { div {} });
        dom.rebuild_in_place();

        dom.in_scope(ScopeId::APP, || {
            let mut status = use_signal(|| BrowserPersistenceStatus::Missing);

            let written = apply_persist_request(&9_u64, Some(&3), &mut status, |payload| payload == "9");
            assert_eq!(written, Some(BrowserPersistenceStatus::Available));
            assert_eq!(*status.peek(), BrowserPersistenceStatus::Available);

            // The blocked default requests nothing and leaves the status untouched.
            let blocked = apply_persist_request(&3_u64, Some(&3), &mut status, |_| panic!("the blocked default wrote"));
            assert_eq!(blocked, None);
            assert_eq!(*status.peek(), BrowserPersistenceStatus::Available);
        });
    }
}
