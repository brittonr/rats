//! Explicit version-one conversions for legacy persisted docking JSON.

use std::collections::HashMap;
use std::collections::HashSet;

use serde::Deserialize;
use serde::Deserializer;
use serde::Serialize;
use serde::Serializer;
use serde::de::Error as _;

use crate::FloatingPanel;
use crate::PanelConfig;
use crate::zones::DockZone;
use ratcore::docking::LegacyZoneName;
use ratcore::docking::PanelId;

fn checked_panel<E: serde::de::Error>(value: String) -> Result<PanelId, E> {
    if value.is_empty() {
        Err(E::custom("empty panel identity in docking v1 payload"))
    } else {
        Ok(PanelId::new(value))
    }
}

fn checked_zone<E: serde::de::Error>(value: String) -> Result<LegacyZoneName, E> {
    if value.is_empty() {
        Err(E::custom("empty legacy zone name in docking v1 payload"))
    } else {
        Ok(LegacyZoneName::new(value))
    }
}

fn validate_zone<E: serde::de::Error>(zone: &DockZone) -> Result<(), E> {
    let unique = zone.panels.iter().collect::<HashSet<_>>();
    if unique.len() != zone.panels.len() {
        return Err(E::custom("duplicate panel identity in docking v1 zone"));
    }
    if let Some(active) = &zone.active_panel
        && !zone.panels.contains(active)
    {
        return Err(E::custom("active panel is not present in docking v1 zone"));
    }
    Ok(())
}

pub(crate) mod panel_id {
    use super::*;

    pub fn serialize<S>(value: &PanelId, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        value.as_str().serialize(serializer)
    }

    pub fn deserialize<'de, D>(deserializer: D) -> Result<PanelId, D::Error>
    where
        D: Deserializer<'de>,
    {
        checked_panel(String::deserialize(deserializer)?)
    }
}

pub(crate) mod optional_panel_id {
    use super::*;

    pub fn serialize<S>(value: &Option<PanelId>, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        value.as_ref().map(PanelId::as_str).serialize(serializer)
    }

    pub fn deserialize<'de, D>(deserializer: D) -> Result<Option<PanelId>, D::Error>
    where
        D: Deserializer<'de>,
    {
        Option::<String>::deserialize(deserializer)?.map(checked_panel).transpose()
    }
}

pub(crate) mod panel_ids {
    use super::*;

    pub fn serialize<S>(value: &[PanelId], serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        value.iter().map(PanelId::as_str).collect::<Vec<_>>().serialize(serializer)
    }

    pub fn deserialize<'de, D>(deserializer: D) -> Result<Vec<PanelId>, D::Error>
    where
        D: Deserializer<'de>,
    {
        StringListDto::deserialize(deserializer)?.0.into_iter().map(checked_panel).collect()
    }

    #[derive(Deserialize)]
    struct StringListDto(Vec<String>);
}

pub(crate) mod legacy_zone_map {
    use super::*;

    pub fn serialize<S>(value: &HashMap<LegacyZoneName, DockZone>, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        value
            .iter()
            .map(|(key, zone)| (key.as_str(), zone))
            .collect::<HashMap<_, _>>()
            .serialize(serializer)
    }

    pub fn deserialize<'de, D>(deserializer: D) -> Result<HashMap<LegacyZoneName, DockZone>, D::Error>
    where
        D: Deserializer<'de>,
    {
        HashMap::<String, DockZone>::deserialize(deserializer)?
            .into_iter()
            .map(|(key, value)| {
                validate_zone(&value)?;
                Ok((checked_zone(key)?, value))
            })
            .collect()
    }
}

pub(crate) mod floating_panel_map {
    use super::*;

    pub fn serialize<S>(value: &HashMap<PanelId, FloatingPanel>, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        value
            .iter()
            .map(|(key, panel)| (key.as_str(), panel))
            .collect::<HashMap<_, _>>()
            .serialize(serializer)
    }

    pub fn deserialize<'de, D>(deserializer: D) -> Result<HashMap<PanelId, FloatingPanel>, D::Error>
    where
        D: Deserializer<'de>,
    {
        HashMap::<String, FloatingPanel>::deserialize(deserializer)?
            .into_iter()
            .map(|(key, value)| {
                let key = checked_panel(key)?;
                if key != value.panel_id {
                    return Err(D::Error::custom("floating panel key does not match its docking v1 identity"));
                }
                Ok((key, value))
            })
            .collect()
    }
}

pub(crate) mod panel_config_map {
    use super::*;

    pub fn serialize<S>(value: &HashMap<PanelId, PanelConfig>, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        value
            .iter()
            .map(|(key, panel)| (key.as_str(), panel))
            .collect::<HashMap<_, _>>()
            .serialize(serializer)
    }

    pub fn deserialize<'de, D>(deserializer: D) -> Result<HashMap<PanelId, PanelConfig>, D::Error>
    where
        D: Deserializer<'de>,
    {
        HashMap::<String, PanelConfig>::deserialize(deserializer)?
            .into_iter()
            .map(|(key, value)| {
                let key = checked_panel(key)?;
                if key != value.id {
                    return Err(D::Error::custom("panel configuration key does not match its docking v1 identity"));
                }
                Ok((key, value))
            })
            .collect()
    }
}
