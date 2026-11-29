//! Unity `.meta` GUID parser, UPM `Packages/manifest.json` & `VRChat` `vpm-manifest.json`
//! parsers, and critical `package.json` UPM/VPM vs Node.js disambiguator.

use std::collections::BTreeMap;

use gf_core::unity_summary::{UnityManifestSummary, UnityMetaEntry};
use serde_json::Value;

/// Returns `true` when `source` is a Unity UPM / `VRChat` VPM `package.json` (never Node.js/pnpm).
#[must_use]
pub fn is_unity_package_json(source: &str) -> bool {
    let Ok(val) = serde_json::from_str::<Value>(source) else {
        return false;
    };
    let Some(obj) = val.as_object() else {
        return false;
    };
    obj.contains_key("unity")
        || obj.contains_key("unityRelease")
        || obj.contains_key("vpmDependencies")
        || obj.contains_key("vrchatVersion")
        || obj.contains_key("hideInEditor")
}

fn is_valid_unity_guid(raw: &str) -> bool {
    raw.len() == 32
        && raw
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

/// Parses a Unity `.meta` YAML file to extract its 32-hex lowercase `guid` and `folderAsset` flag.
#[must_use]
pub fn parse_unity_meta(source: &str) -> UnityMetaEntry {
    let mut entry = UnityMetaEntry::default();
    for line in source.lines() {
        let trimmed = line.trim();
        if let Some(rest) = trimmed.strip_prefix("guid:") {
            let candidate = rest.trim().trim_matches('"').trim_matches('\'');
            if is_valid_unity_guid(candidate) {
                entry.guid = Some(String::from(candidate));
            }
        } else if let Some(rest) = trimmed.strip_prefix("folderAsset:") {
            let val = rest.trim();
            entry.is_folder = val.eq_ignore_ascii_case("yes") || val.eq_ignore_ascii_case("true");
        }
    }
    entry
}

fn extract_str_map(obj: &serde_json::Map<String, Value>, key: &str) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    let Some(map) = obj.get(key).and_then(Value::as_object) else {
        return out;
    };
    for (k, v) in map {
        if let Some(s) = v.as_str() {
            out.insert(k.clone(), String::from(s));
        }
    }
    out
}

/// Parses `Packages/manifest.json` or a Unity UPM/VPM `package.json`.
#[must_use]
pub fn parse_unity_manifest_json(
    source: &str,
    is_package_json: bool,
) -> Option<UnityManifestSummary> {
    let val = serde_json::from_str::<Value>(source).ok()?;
    let obj = val.as_object()?;
    let is_upm = is_package_json && is_unity_package_json(source);
    if is_package_json && !is_upm {
        return None;
    }
    let package_name = obj.get("name").and_then(Value::as_str).map(String::from);
    Some(UnityManifestSummary {
        package_name,
        dependencies: extract_str_map(obj, "dependencies"),
        vpm_dependencies: extract_str_map(obj, "vpmDependencies"),
        vpm_locked: BTreeMap::new(),
        is_unity_package_json: is_upm,
    })
}

fn extract_vpm_version_map(
    obj: &serde_json::Map<String, Value>,
    key: &str,
) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    let Some(map) = obj.get(key).and_then(Value::as_object) else {
        return out;
    };
    for (k, v) in map {
        if let Some(ver) = v.get("version").and_then(Value::as_str) {
            out.insert(k.clone(), String::from(ver));
        }
    }
    out
}

/// Parses `VRChat` `Packages/vpm-manifest.json` (`dependencies` and `locked`).
#[must_use]
pub fn parse_vpm_manifest_json(source: &str) -> Option<UnityManifestSummary> {
    let val = serde_json::from_str::<Value>(source).ok()?;
    let obj = val.as_object()?;
    Some(UnityManifestSummary {
        package_name: None,
        dependencies: BTreeMap::new(),
        vpm_dependencies: extract_vpm_version_map(obj, "dependencies"),
        vpm_locked: extract_vpm_version_map(obj, "locked"),
        is_unity_package_json: false,
    })
}
