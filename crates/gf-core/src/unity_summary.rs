//! Pure `#![no_std]` cached UAST summaries for Unity `.meta`, `.asmdef`, UPM/VPM manifests,
//! `ShaderLab`/HLSL includes, and `.gitattributes` LFS tracking.

use alloc::collections::{BTreeMap, BTreeSet};
use alloc::string::String;
use alloc::vec::Vec;
use serde::{Deserialize, Serialize};

/// Parsed `.meta` file GUID metadata.
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct UnityMetaEntry {
    /// Extracted 32-hex lowercase GUID when valid (`None` if missing or malformed).
    pub guid: Option<String>,
    /// `true` when `folderAsset: yes` is present in the `.meta` file.
    pub is_folder: bool,
}

/// Parsed `.asmdef` assembly definition summary for `GF071` cycle detection & hygiene.
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct UnityAsmdefSummary {
    /// Assembly `"name"` field.
    pub name: String,
    /// Optional `"rootNamespace"` field.
    pub root_namespace: Option<String>,
    /// Referenced assemblies (`"MyStudio.Core"` or `"GUID:<32hex>"`).
    pub references: Vec<String>,
    /// `"includePlatforms"` entries (e.g. `["Editor"]`).
    pub include_platforms: Vec<String>,
}

/// Stereo Single-Pass Instanced (SPS-I) vertex shader classification for VR shaders.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub enum ShaderStereoState {
    /// File does not declare a `#pragma vertex` pass (e.g. pure `.cginc`/`.hlsl` helper).
    #[default]
    NoVertexPragma,
    /// File declares `#pragma vertex` and delegates vertex implementation to an `#include`.
    DelegatedToInclude,
    /// File defines an inline vertex shader with SPS-I stereo macros.
    InlineStereoReady,
    /// File defines an inline vertex shader without SPS-I stereo macros.
    InlineMissingStereo,
}

/// Parsed `ShaderLab` / HLSL / CGINC include & VR stereo metadata.
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct ShaderFileSummary {
    /// `(line, include_path)` pairs extracted from `#include "..."`.
    pub includes: Vec<(u32, String)>,
    /// Stereo SPS-I state of this shader file.
    pub stereo_state: ShaderStereoState,
    /// `true` when this include/shader file provides SPS-I stereo macros (`UNITY_VERTEX_OUTPUT_STEREO`).
    pub provides_stereo_macros: bool,
}

/// Parsed Unity UPM `Packages/manifest.json`, `VRChat` `Packages/vpm-manifest.json`, or package `package.json`.
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct UnityManifestSummary {
    /// Package `"name"` when this file is a UPM/VPM `package.json`.
    pub package_name: Option<String>,
    /// `"dependencies"` map (`package_id -> version_or_file_spec`).
    pub dependencies: BTreeMap<String, String>,
    /// `"vpmDependencies"` map (`package_id -> semver_range`).
    pub vpm_dependencies: BTreeMap<String, String>,
    /// `"locked"` map in `vpm-manifest.json` (`package_id -> locked_version`).
    pub vpm_locked: BTreeMap<String, String>,
    /// `true` when this `package.json` is confirmed as a Unity UPM/VPM manifest (never Node.js).
    pub is_unity_package_json: bool,
}

/// Aggregated Unity / `VRChat` / `ShaderLab` / 3D per-file summary stored in `UastDocument`.
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct UnityDocumentSummary {
    /// Present when this file is a Unity `.meta` file.
    pub meta: Option<UnityMetaEntry>,
    /// Present when this file is a Unity `.asmdef` file.
    pub asmdef: Option<UnityAsmdefSummary>,
    /// Present when this file is a `.shader`, `.hlsl`, `.cginc`, or `.compute` file.
    pub shader: Option<ShaderFileSummary>,
    /// Present when this file is a UPM/VPM `manifest.json`, `vpm-manifest.json`, or Unity `package.json`.
    pub manifest: Option<UnityManifestSummary>,
    /// Extensions tracked via `filter=lfs` in `.gitattributes` (lowercase without leading dot).
    pub lfs_tracked_exts: BTreeSet<String>,
    /// `true` when a C# file has an unguarded `using UnityEditor;` outside `#if UNITY_EDITOR`.
    pub has_unguarded_unity_editor_using: bool,
    /// `true` when a C# file defines a `MonoBehaviour`, `ScriptableObject`, or `UdonSharpBehaviour`.
    pub is_unity_behaviour_script: bool,
}
