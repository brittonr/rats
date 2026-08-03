use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

const CURRENT_VERSION: u64 = 2;
const MAX_WORKSPACES: usize = 16;
const MAX_TEXT_BYTES: usize = 128;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ThemeChoice {
    System,
    Light,
    Dark,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DurableWorkspace {
    pub durable_id: String,
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ExternalPreference {
    pub stable_external_ref: String,
    pub wrap_lines: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DurableSnapshotV2 {
    pub version: u64,
    pub theme: ThemeChoice,
    pub reduced_motion: bool,
    pub workspaces: Vec<DurableWorkspace>,
    pub external_preference: Option<ExternalPreference>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
struct DurableSnapshotV1 {
    version: u64,
    theme: String,
    workspace_names: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LiveApplicationState {
    pub session_id: String,
    pub theme: ThemeChoice,
    pub reduced_motion: bool,
    pub workspaces: Vec<LiveWorkspace>,
    pub external_preference: Option<ExternalPreference>,
    pub focused_part: Option<String>,
    pub renderer_cache_entries: u64,
    pub diagnostic_count: u64,
    pub process_handle_present: bool,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LiveWorkspace {
    pub durable_id: String,
    pub live_id: String,
    pub name: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PersistenceCode {
    Corrupt,
    FutureVersion,
    MissingMigration,
    InvalidVersion,
    DuplicateId,
    InvalidIdentity,
    InvalidText,
    TooManyItems,
    StaleExternalReference,
    ExternalAuthority,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PersistenceDiagnostic {
    pub code: PersistenceCode,
    pub subject: &'static str,
}

pub fn encode_live(state: &LiveApplicationState) -> Result<String, PersistenceDiagnostic> {
    let snapshot = DurableSnapshotV2 {
        version: CURRENT_VERSION,
        theme: state.theme,
        reduced_motion: state.reduced_motion,
        workspaces: state
            .workspaces
            .iter()
            .map(|workspace| DurableWorkspace {
                durable_id: workspace.durable_id.clone(),
                name: workspace.name.clone(),
            })
            .collect(),
        external_preference: state.external_preference.clone(),
    };
    let admitted_external_ref = snapshot
        .external_preference
        .as_ref()
        .map(|preference| preference.stable_external_ref.as_str());
    validate_v2(&snapshot, admitted_external_ref)?;
    serde_json::to_string(&snapshot).map_err(|_| diagnostic(PersistenceCode::Corrupt, "snapshot"))
}

pub fn decode_to_live(
    raw: &str,
    session_id: &str,
    current_external_ref: Option<&str>,
    allow_v1: bool,
) -> Result<LiveApplicationState, PersistenceDiagnostic> {
    let value: serde_json::Value =
        serde_json::from_str(raw).map_err(|_| diagnostic(PersistenceCode::Corrupt, "snapshot"))?;
    let version = value
        .get("version")
        .and_then(serde_json::Value::as_u64)
        .ok_or_else(|| diagnostic(PersistenceCode::InvalidVersion, "version"))?;
    let snapshot = match version {
        CURRENT_VERSION => serde_json::from_value(value)
            .map_err(|_| diagnostic(PersistenceCode::Corrupt, "snapshot"))?,
        1 if allow_v1 => migrate_v1(
            serde_json::from_value(value)
                .map_err(|_| diagnostic(PersistenceCode::Corrupt, "snapshot"))?,
        )?,
        1 => return Err(diagnostic(PersistenceCode::MissingMigration, "version")),
        future if future > CURRENT_VERSION => {
            return Err(diagnostic(PersistenceCode::FutureVersion, "version"));
        }
        _ => return Err(diagnostic(PersistenceCode::InvalidVersion, "version")),
    };
    validate_v2(&snapshot, current_external_ref)?;
    let workspaces = snapshot
        .workspaces
        .into_iter()
        .enumerate()
        .map(|(index, workspace)| LiveWorkspace {
            durable_id: workspace.durable_id,
            live_id: format!("{session_id}.workspace.{index}"),
            name: workspace.name,
        })
        .collect();
    Ok(LiveApplicationState {
        session_id: session_id.to_string(),
        theme: snapshot.theme,
        reduced_motion: snapshot.reduced_motion,
        workspaces,
        external_preference: snapshot.external_preference,
        focused_part: None,
        renderer_cache_entries: 0,
        diagnostic_count: 0,
        process_handle_present: false,
    })
}

fn migrate_v1(v1: DurableSnapshotV1) -> Result<DurableSnapshotV2, PersistenceDiagnostic> {
    if v1.version != 1 {
        return Err(diagnostic(PersistenceCode::InvalidVersion, "version"));
    }
    let theme = match v1.theme.as_str() {
        "system" => ThemeChoice::System,
        "light" => ThemeChoice::Light,
        "dark" => ThemeChoice::Dark,
        _ => return Err(diagnostic(PersistenceCode::InvalidText, "theme")),
    };
    let workspaces = v1
        .workspace_names
        .into_iter()
        .enumerate()
        .map(|(index, name)| DurableWorkspace {
            durable_id: format!("workspace.{index}"),
            name,
        })
        .collect();
    Ok(DurableSnapshotV2 {
        version: CURRENT_VERSION,
        theme,
        reduced_motion: false,
        workspaces,
        external_preference: None,
    })
}

fn validate_v2(
    snapshot: &DurableSnapshotV2,
    current_external_ref: Option<&str>,
) -> Result<(), PersistenceDiagnostic> {
    if snapshot.version != CURRENT_VERSION {
        return Err(diagnostic(PersistenceCode::InvalidVersion, "version"));
    }
    if snapshot.workspaces.len() > MAX_WORKSPACES {
        return Err(diagnostic(PersistenceCode::TooManyItems, "workspaces"));
    }
    let mut ids = BTreeSet::new();
    for workspace in &snapshot.workspaces {
        validate_identity(&workspace.durable_id, "workspace-id")?;
        validate_text(&workspace.name, "workspace-name")?;
        if !ids.insert(&workspace.durable_id) {
            return Err(diagnostic(PersistenceCode::DuplicateId, "workspace-id"));
        }
    }
    if let Some(preference) = &snapshot.external_preference {
        validate_identity(&preference.stable_external_ref, "external-ref")?;
        if current_external_ref != Some(preference.stable_external_ref.as_str()) {
            return Err(diagnostic(
                PersistenceCode::StaleExternalReference,
                "external-ref",
            ));
        }
    }
    Ok(())
}
fn validate_identity(value: &str, subject: &'static str) -> Result<(), PersistenceDiagnostic> {
    let valid = !value.is_empty()
        && value.len() <= MAX_TEXT_BYTES
        && value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'-' | b'_'));
    if valid {
        Ok(())
    } else {
        Err(diagnostic(PersistenceCode::InvalidIdentity, subject))
    }
}
fn validate_text(value: &str, subject: &'static str) -> Result<(), PersistenceDiagnostic> {
    if value.is_empty() || value.len() > MAX_TEXT_BYTES || value.chars().any(char::is_control) {
        Err(diagnostic(PersistenceCode::InvalidText, subject))
    } else {
        Ok(())
    }
}
const fn diagnostic(code: PersistenceCode, subject: &'static str) -> PersistenceDiagnostic {
    PersistenceDiagnostic { code, subject }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExternalCanonicalSnapshot {
    pub resource_id: String,
    pub revision: u64,
    pub process_id: Option<u32>,
    pub authorization: bool,
}
pub fn reject_external_snapshot(_: &ExternalCanonicalSnapshot) -> PersistenceDiagnostic {
    diagnostic(
        PersistenceCode::ExternalAuthority,
        "external-canonical-snapshot",
    )
}
