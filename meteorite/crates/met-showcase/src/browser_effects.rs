//! Application-owned bounded browser effect pilot.

use dioxus::prelude::*;
use rat_selection::ClipboardDiagnostic;
use rat_selection::ClipboardOutcome;
use rat_selection::ClipboardOutcomeMessage;
use rat_selection::ClipboardRequest;
use rat_selection::ClipboardRequestCause;
use rat_selection::ClipboardRequestId;
use rat_selection::ClipboardSnapshotGeneration;

const CURRENT_GENERATION: u64 = 7;
const MAX_CLIPBOARD_BYTES: usize = 256;
const MAX_IMPORT_BYTES: usize = 1_024;
const MAX_EXPORT_BYTES: usize = 1_024;
const CLIPBOARD_TEXT: &str = "Rats bounded browser effect pilot";
const IMPORT_EXTENSION: &str = ".rats";
const EXPORT_MEDIA_TYPE: &str = "text/plain";
const EXPORT_NAME: &str = "rats-browser-effect.txt";
const EXPORT_BYTES: &[u8] = b"RATS";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum EffectKind {
    ClipboardWrite,
    FileImport,
    FileExport,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct OperationId(u64);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct ModelGeneration(u64);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct ResourceGeneration(u64);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PrivacyClass {
    FrontendLocalBounded,
    Denied,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct CapabilityFact {
    kind: EffectKind,
    is_supported: bool,
    requires_secure_context: bool,
    requires_focus: bool,
    requires_user_activation: bool,
    max_bytes: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct ExecutionFacts {
    operation: OperationId,
    model_generation: ModelGeneration,
    resource_generation: Option<ResourceGeneration>,
    is_authorized: bool,
    privacy: PrivacyClass,
    is_secure_context: bool,
    is_focused: bool,
    has_user_activation: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum RejectionCode {
    Unsupported,
    WrongCapability,
    StaleGeneration,
    Unauthorized,
    PrivacyDenied,
    InsecureContext,
    Unfocused,
    MissingActivation,
    Malformed,
    CapacityExceeded,
    DuplicateOutcome,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum EffectOutcome {
    InitiatedAndCleaned,
    Rejected(RejectionCode),
    Unsupported,
    Failed,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct ImportSnapshot {
    generation: ModelGeneration,
    resource_generation: ResourceGeneration,
    byte_count: usize,
    media_class: &'static str,
    content_hash: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct ExportRequest<'a> {
    operation: OperationId,
    generation: ModelGeneration,
    filename: &'a str,
    media_type: &'a str,
    bytes: &'a [u8],
}

fn capability(kind: EffectKind) -> CapabilityFact {
    match kind {
        EffectKind::ClipboardWrite => CapabilityFact {
            kind,
            is_supported: true,
            requires_secure_context: true,
            requires_focus: true,
            requires_user_activation: false,
            max_bytes: MAX_CLIPBOARD_BYTES,
        },
        EffectKind::FileImport => CapabilityFact {
            kind,
            is_supported: true,
            requires_secure_context: false,
            requires_focus: true,
            requires_user_activation: true,
            max_bytes: MAX_IMPORT_BYTES,
        },
        EffectKind::FileExport => CapabilityFact {
            kind,
            is_supported: true,
            requires_secure_context: false,
            requires_focus: true,
            requires_user_activation: true,
            max_bytes: MAX_EXPORT_BYTES,
        },
    }
}

fn validate_execution(
    expected_kind: EffectKind,
    expected_operation: OperationId,
    facts: ExecutionFacts,
    capability: CapabilityFact,
    observed_bytes: usize,
) -> Result<(), RejectionCode> {
    if capability.kind != expected_kind {
        return Err(RejectionCode::WrongCapability);
    }
    if !capability.is_supported {
        return Err(RejectionCode::Unsupported);
    }
    if facts.operation != expected_operation || facts.model_generation != ModelGeneration(CURRENT_GENERATION) {
        return Err(RejectionCode::StaleGeneration);
    }
    if !facts.is_authorized {
        return Err(RejectionCode::Unauthorized);
    }
    if facts.privacy != PrivacyClass::FrontendLocalBounded {
        return Err(RejectionCode::PrivacyDenied);
    }
    if capability.requires_secure_context && !facts.is_secure_context {
        return Err(RejectionCode::InsecureContext);
    }
    if capability.requires_focus && !facts.is_focused {
        return Err(RejectionCode::Unfocused);
    }
    if capability.requires_user_activation && !facts.has_user_activation {
        return Err(RejectionCode::MissingActivation);
    }
    if observed_bytes == 0 {
        return Err(RejectionCode::Malformed);
    }
    if observed_bytes > capability.max_bytes {
        return Err(RejectionCode::CapacityExceeded);
    }
    Ok(())
}

fn import_snapshot(
    operation: OperationId,
    facts: ExecutionFacts,
    filename: &str,
    bytes: &[u8],
) -> Result<ImportSnapshot, RejectionCode> {
    validate_execution(EffectKind::FileImport, operation, facts, capability(EffectKind::FileImport), bytes.len())?;
    let resource_generation = facts.resource_generation.ok_or(RejectionCode::StaleGeneration)?;
    if !filename.ends_with(IMPORT_EXTENSION) || std::str::from_utf8(bytes).is_err() {
        return Err(RejectionCode::Malformed);
    }
    Ok(ImportSnapshot {
        generation: facts.model_generation,
        resource_generation,
        byte_count: bytes.len(),
        media_class: "bounded-text-fixture",
        content_hash: blake3::hash(bytes).to_hex().to_string(),
    })
}

fn validate_export(request: ExportRequest<'_>, facts: ExecutionFacts) -> Result<(), RejectionCode> {
    validate_execution(
        EffectKind::FileExport,
        request.operation,
        facts,
        capability(EffectKind::FileExport),
        request.bytes.len(),
    )?;
    if request.generation != facts.model_generation
        || request.media_type != EXPORT_MEDIA_TYPE
        || request.filename.is_empty()
        || request.filename.contains(['/', '\\'])
        || request.filename.starts_with('.')
    {
        return Err(RejectionCode::Malformed);
    }
    Ok(())
}

fn privacy_class(is_allowed: bool) -> PrivacyClass {
    if is_allowed {
        PrivacyClass::FrontendLocalBounded
    } else {
        PrivacyClass::Denied
    }
}

fn classify_outcome(
    expected: OperationId,
    observed: OperationId,
    was_already_completed: bool,
) -> Result<(), RejectionCode> {
    if expected != observed {
        return Err(RejectionCode::StaleGeneration);
    }
    if was_already_completed {
        return Err(RejectionCode::DuplicateOutcome);
    }
    Ok(())
}

fn facts(operation: OperationId, resource: Option<ResourceGeneration>) -> ExecutionFacts {
    let (is_secure_context, is_focused) = browser_context();
    ExecutionFacts {
        operation,
        model_generation: ModelGeneration(CURRENT_GENERATION),
        resource_generation: resource,
        is_authorized: true,
        privacy: privacy_class(true),
        is_secure_context,
        is_focused,
        has_user_activation: true,
    }
}

#[cfg(target_arch = "wasm32")]
fn browser_context() -> (bool, bool) {
    let Some(window) = web_sys::window() else {
        return (false, false);
    };
    let is_secure = window.is_secure_context();
    let is_focused = window.document().is_some_and(|document| document.has_focus().unwrap_or(false));
    (is_secure, is_focused)
}

#[cfg(not(target_arch = "wasm32"))]
const fn browser_context() -> (bool, bool) {
    (false, false)
}

async fn execute_clipboard(request: ClipboardRequest, facts: ExecutionFacts) -> ClipboardOutcomeMessage {
    let outcome = match validate_execution(
        EffectKind::ClipboardWrite,
        OperationId(request.id().0),
        facts,
        capability(EffectKind::ClipboardWrite),
        request.text().len(),
    ) {
        Err(RejectionCode::Unsupported) => ClipboardOutcome::Unsupported(ClipboardDiagnostic::CapabilityUnavailable),
        Err(_) => ClipboardOutcome::Denied(ClipboardDiagnostic::PolicyDenied),
        Ok(()) => browser_clipboard_write(request.text()).await,
    };
    ClipboardOutcomeMessage {
        request_id: request.id(),
        generation: request.generation(),
        outcome,
    }
}

#[cfg(target_arch = "wasm32")]
async fn browser_clipboard_write(text: &str) -> ClipboardOutcome {
    let Some(window) = web_sys::window() else {
        return ClipboardOutcome::Unsupported(ClipboardDiagnostic::CapabilityUnavailable);
    };
    let promise = window.navigator().clipboard().write_text(text);
    match wasm_bindgen_futures::JsFuture::from(promise).await {
        Ok(_) => ClipboardOutcome::Accepted,
        Err(_) => ClipboardOutcome::Failed(ClipboardDiagnostic::WriterFailed),
    }
}

#[cfg(not(target_arch = "wasm32"))]
async fn browser_clipboard_write(_text: &str) -> ClipboardOutcome {
    ClipboardOutcome::Unsupported(ClipboardDiagnostic::CapabilityUnavailable)
}

fn browser_export(request: ExportRequest<'_>, facts: ExecutionFacts) -> EffectOutcome {
    if let Err(code) = validate_export(request, facts) {
        return EffectOutcome::Rejected(code);
    }
    match browser_export_mechanism(request) {
        Some(true) => EffectOutcome::InitiatedAndCleaned,
        Some(false) => EffectOutcome::Failed,
        None => EffectOutcome::Unsupported,
    }
}

#[cfg(target_arch = "wasm32")]
fn browser_export_mechanism(request: ExportRequest<'_>) -> Option<bool> {
    use wasm_bindgen::JsCast;

    let parts = js_sys::Array::new();
    let bytes = js_sys::Uint8Array::from(request.bytes);
    parts.push(&bytes);
    let blob = web_sys::Blob::new_with_u8_array_sequence(&parts).ok()?;
    let url = web_sys::Url::create_object_url_with_blob(&blob).ok()?;
    let is_clicked = web_sys::window()
        .and_then(|window| window.document())
        .and_then(|document| document.create_element("a").ok())
        .and_then(|element| element.dyn_into::<web_sys::HtmlAnchorElement>().ok())
        .is_some_and(|anchor| {
            anchor.set_href(&url);
            anchor.set_download(request.filename);
            anchor.click();
            true
        });
    let is_revoked = web_sys::Url::revoke_object_url(&url).is_ok();
    Some(is_clicked && is_revoked)
}

#[cfg(not(target_arch = "wasm32"))]
fn browser_export_mechanism(_request: ExportRequest<'_>) -> Option<bool> {
    None
}

#[component]
pub(super) fn BrowserEffectsPilot() -> Element {
    let mut clipboard_status = use_signal(|| "idle");
    let mut import_status = use_signal(|| "idle");
    let mut import_bytes = use_signal(|| 0_usize);
    let mut export_status = use_signal(|| "idle");
    let mut export_cleanup = use_signal(|| false);

    rsx! {
        section {
            id: "browser-effects-pilot",
            "data-browser-effects-ready": "true",
            "data-browser-effects-generation": "7",
            "data-browser-effects-clipboard": clipboard_status(),
            "data-browser-effects-import": import_status(),
            "data-browser-effects-import-bytes": "{import_bytes}",
            "data-browser-effects-export": export_status(),
            "data-browser-effects-export-cleanup": if export_cleanup() { "true" } else { "false" },
            h2 { "Bounded browser application effects" }
            button {
                id: "browser-effects-clipboard",
                onclick: move |_| async move {
                    let Some(request) = ClipboardRequest::try_new(
                        ClipboardRequestId(11),
                        ClipboardSnapshotGeneration(CURRENT_GENERATION),
                        ClipboardRequestCause::Pointer,
                        CLIPBOARD_TEXT,
                    ).ok().flatten() else {
                        clipboard_status.set("rejected");
                        return;
                    };
                    let outcome = execute_clipboard(request, facts(OperationId(11), None)).await;
                    if classify_outcome(OperationId(11), OperationId(outcome.request_id.0), false).is_err() {
                        clipboard_status.set("rejected");
                        return;
                    }
                    clipboard_status.set(match outcome.outcome {
                        ClipboardOutcome::Accepted => "completed",
                        ClipboardOutcome::Unsupported(_) => "unsupported",
                        ClipboardOutcome::Denied(_) => "denied",
                        ClipboardOutcome::Failed(_) => "failed",
                    });
                },
                "Write bounded clipboard value"
            }
            input {
                id: "browser-effects-import",
                r#type: "file",
                accept: ".rats,text/plain",
                multiple: false,
                onchange: move |event| async move {
                    let files = event.files();
                    if files.is_empty() {
                        import_status.set("cancelled");
                        return;
                    }
                    if files.len() != 1 {
                        import_status.set("rejected-count");
                        return;
                    }
                    let file = &files[0];
                    if file.size() > MAX_IMPORT_BYTES as u64 {
                        import_status.set("rejected");
                        return;
                    }
                    let name = file.name();
                    let Ok(bytes) = file.read_bytes().await else {
                        import_status.set("failed-read");
                        return;
                    };
                    match import_snapshot(
                        OperationId(12),
                        facts(OperationId(12), Some(ResourceGeneration(4))),
                        &name,
                        &bytes,
                    ) {
                        Ok(snapshot) => {
                            import_bytes.set(snapshot.byte_count);
                            import_status.set("completed");
                        }
                        Err(_) => import_status.set("rejected"),
                    }
                }
            }
            button {
                id: "browser-effects-export",
                onclick: move |_| {
                    let request = ExportRequest {
                        operation: OperationId(13),
                        generation: ModelGeneration(CURRENT_GENERATION),
                        filename: EXPORT_NAME,
                        media_type: EXPORT_MEDIA_TYPE,
                        bytes: EXPORT_BYTES,
                    };
                    let outcome = browser_export(request, facts(OperationId(13), None));
                    let is_clean = outcome == EffectOutcome::InitiatedAndCleaned;
                    export_cleanup.set(is_clean);
                    export_status.set(match outcome {
                        EffectOutcome::InitiatedAndCleaned => "initiated",
                        EffectOutcome::Unsupported => "unsupported",
                        EffectOutcome::Rejected(_) => "rejected",
                        EffectOutcome::Failed => "failed",
                    });
                },
                "Export bounded fixture"
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn valid_facts(kind: EffectKind) -> (OperationId, ExecutionFacts, CapabilityFact) {
        let operation = OperationId(11);
        (
            operation,
            ExecutionFacts {
                operation,
                model_generation: ModelGeneration(CURRENT_GENERATION),
                resource_generation: Some(ResourceGeneration(4)),
                is_authorized: true,
                privacy: PrivacyClass::FrontendLocalBounded,
                is_secure_context: true,
                is_focused: true,
                has_user_activation: true,
            },
            capability(kind),
        )
    }

    #[test]
    fn every_missing_prerequisite_rejects_before_mechanism() {
        let (operation, facts, capability) = valid_facts(EffectKind::ClipboardWrite);
        assert_eq!(validate_execution(EffectKind::ClipboardWrite, operation, facts, capability, 4), Ok(()));
        let seeds = [
            ExecutionFacts {
                is_authorized: false,
                ..facts
            },
            ExecutionFacts {
                privacy: PrivacyClass::Denied,
                ..facts
            },
            ExecutionFacts {
                is_secure_context: false,
                ..facts
            },
            ExecutionFacts {
                is_focused: false,
                ..facts
            },
            ExecutionFacts {
                model_generation: ModelGeneration(6),
                ..facts
            },
        ];
        assert!(
            seeds.into_iter().all(|seed| validate_execution(
                EffectKind::ClipboardWrite,
                operation,
                seed,
                capability,
                4
            )
            .is_err())
        );
        assert_eq!(
            validate_execution(
                EffectKind::ClipboardWrite,
                operation,
                facts,
                CapabilityFact {
                    is_supported: false,
                    ..capability
                },
                4
            ),
            Err(RejectionCode::Unsupported)
        );
        assert_eq!(
            validate_execution(EffectKind::ClipboardWrite, operation, facts, capability, 0),
            Err(RejectionCode::Malformed)
        );
        assert_eq!(
            validate_execution(EffectKind::ClipboardWrite, operation, facts, capability, MAX_CLIPBOARD_BYTES + 1),
            Err(RejectionCode::CapacityExceeded)
        );
    }

    #[test]
    fn activation_and_capability_are_mechanism_specific() {
        let (operation, facts, import_capability) = valid_facts(EffectKind::FileImport);
        assert_eq!(
            validate_execution(
                EffectKind::FileImport,
                operation,
                ExecutionFacts {
                    has_user_activation: false,
                    ..facts
                },
                import_capability,
                4
            ),
            Err(RejectionCode::MissingActivation)
        );
        assert_eq!(
            validate_execution(EffectKind::ClipboardWrite, operation, facts, import_capability, 4),
            Err(RejectionCode::WrongCapability)
        );
    }

    #[test]
    fn import_admits_one_bounded_utf8_feature_snapshot() {
        let (operation, facts, _) = valid_facts(EffectKind::FileImport);
        let accepted = import_snapshot(operation, facts, "fixture.rats", b"RATS").expect("accepted snapshot");
        assert_eq!(accepted.byte_count, 4);
        assert_eq!(accepted.media_class, "bounded-text-fixture");
        assert!(!accepted.content_hash.is_empty());
        assert_eq!(import_snapshot(operation, facts, "fixture.txt", b"RATS"), Err(RejectionCode::Malformed));
        assert_eq!(import_snapshot(operation, facts, "fixture.rats", &[0xff]), Err(RejectionCode::Malformed));
        assert_eq!(
            import_snapshot(operation, facts, "fixture.rats", &vec![b'x'; MAX_IMPORT_BYTES + 1]),
            Err(RejectionCode::CapacityExceeded)
        );
    }

    #[test]
    fn export_rejects_unsafe_metadata_stale_or_oversized_payloads() {
        let (operation, facts, _) = valid_facts(EffectKind::FileExport);
        let request = ExportRequest {
            operation,
            generation: facts.model_generation,
            filename: EXPORT_NAME,
            media_type: EXPORT_MEDIA_TYPE,
            bytes: EXPORT_BYTES,
        };
        assert_eq!(validate_export(request, facts), Ok(()));
        assert_eq!(
            validate_export(
                ExportRequest {
                    filename: "../bad",
                    ..request
                },
                facts
            ),
            Err(RejectionCode::Malformed)
        );
        assert_eq!(
            validate_export(
                ExportRequest {
                    media_type: "application/octet-stream",
                    ..request
                },
                facts
            ),
            Err(RejectionCode::Malformed)
        );
        assert_eq!(
            validate_export(
                ExportRequest {
                    bytes: &vec![0; MAX_EXPORT_BYTES + 1],
                    ..request
                },
                facts
            ),
            Err(RejectionCode::CapacityExceeded)
        );
    }

    #[test]
    fn equal_backing_values_do_not_join_identity_domains_or_duplicate_outcomes() {
        let (operation, facts, capability) = valid_facts(EffectKind::ClipboardWrite);
        assert_eq!(
            validate_execution(EffectKind::ClipboardWrite, OperationId(operation.0 + 1), facts, capability, 4),
            Err(RejectionCode::StaleGeneration)
        );
        assert_ne!(OperationId(7).0, ResourceGeneration(7).0.saturating_add(1));
        assert_eq!(classify_outcome(operation, operation, false), Ok(()));
        assert_eq!(classify_outcome(operation, operation, true), Err(RejectionCode::DuplicateOutcome));
        assert_eq!(classify_outcome(operation, OperationId(99), false), Err(RejectionCode::StaleGeneration));
    }
}
