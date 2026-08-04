use dioxus::prelude::*;
use met_hooks::BrowserPersistenceStatus;
use met_hooks::use_local_storage_checked;

const FIXTURE_KEY: &str = "rats.browser.persistence.preference.v1";
const DEFAULT_LEVEL: u8 = 3;
const UPDATED_LEVEL: u8 = 8;

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
struct LocalPreference {
    level: u8,
}

fn main() {
    dioxus::launch(app);
}

fn app() -> Element {
    let persistence = use_local_storage_checked(FIXTURE_KEY, LocalPreference { level: DEFAULT_LEVEL });
    let mut value = persistence.value;
    let status = persistence.status;
    let current = value.read().clone();
    rsx! {
        main {
            id: "storage-runtime-fixture",
            "data-storage-fixture-ready": "true",
            "data-storage-fixture-key": "frontend-local-preference-v1",
            "data-storage-fixture-value": "{current.level}",
            "data-storage-fixture-status": status_label(*status.read()),
            h1 { "Meteorite browser persistence runtime fixture" }
            output { id: "storage-runtime-status", "{status_label(*status.read())}" }
            output { id: "storage-runtime-value", "{current.level}" }
            button {
                id: "storage-runtime-update",
                onclick: move |_| value.set(LocalPreference { level: UPDATED_LEVEL }),
                "Set bounded preference"
            }
        }
    }
}

const fn status_label(status: BrowserPersistenceStatus) -> &'static str {
    match status {
        BrowserPersistenceStatus::Available => "available",
        BrowserPersistenceStatus::Missing => "missing",
        BrowserPersistenceStatus::ReadDenied => "read-denied",
        BrowserPersistenceStatus::DecodeFailed => "decode-failed",
        BrowserPersistenceStatus::WriteFailed => "write-failed",
        BrowserPersistenceStatus::Unsupported => "unsupported",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn marker_projection_is_finite_and_status_complete() {
        assert_eq!(FIXTURE_KEY, "rats.browser.persistence.preference.v1");
        assert_eq!(DEFAULT_LEVEL, 3);
        assert_eq!(UPDATED_LEVEL, 8);
        assert_eq!(status_label(BrowserPersistenceStatus::Available), "available");
        assert_eq!(status_label(BrowserPersistenceStatus::DecodeFailed), "decode-failed");
        assert_eq!(status_label(BrowserPersistenceStatus::WriteFailed), "write-failed");
    }
}
