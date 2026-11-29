//! Pure `#![no_std]` Unity UPM & `VRChat` VPM manifest integrity checks (`UNITY-DEP-VERSION-DRIFT-OR-CYCLE`).

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use gf_core::unity_summary::UnityManifestSummary;
use gf_core::unity_violations::UnityDepViolation;
use gf_core::{Diagnostic, RepoPath, Severity, Span};

fn push_manifest_diag(out: &mut Vec<Diagnostic>, path: &RepoPath, msg: String, remediation: &str) {
    if let Ok(span) = Span::new(1, 1) {
        out.push(Diagnostic {
            rule_id: String::from("GF081"),
            severity: Severity::Error,
            path: path.clone(),
            span,
            message: msg,
            measured: 1,
            threshold: 0,
            remediation: String::from(remediation),
        });
    }
}

fn check_vpm_drift(path: &RepoPath, manifest: &UnityManifestSummary, out: &mut Vec<Diagnostic>) {
    if !path.file_name().eq_ignore_ascii_case("vpm-manifest.json") {
        return;
    }
    let v = UnityDepViolation::VersionDriftOrCycle;
    for pkg in manifest.vpm_dependencies.keys() {
        if !manifest.vpm_locked.contains_key(pkg) {
            push_manifest_diag(
                out,
                path,
                format!(
                    "[{}] VPM dependency `{pkg}` is missing from `locked` in `vpm-manifest.json`",
                    v.code()
                ),
                v.remediation(),
            );
        }
    }
}

fn check_git_upm_pins(path: &RepoPath, manifest: &UnityManifestSummary, out: &mut Vec<Diagnostic>) {
    let v = UnityDepViolation::VersionDriftOrCycle;
    for (pkg, spec) in &manifest.dependencies {
        let is_git = spec.starts_with("https://")
            || spec.starts_with("http://")
            || spec.starts_with("git+")
            || spec
                .rsplit_once('.')
                .is_some_and(|(_, ext)| ext.eq_ignore_ascii_case("git"));
        if is_git && !spec.contains('#') {
            push_manifest_diag(
                out,
                path,
                format!(
                    "[{}] UPM Git dependency `{pkg}` (`{spec}`) is not pinned to a `#tag` or `#commit`",
                    v.code()
                ),
                v.remediation(),
            );
        }
    }
}

/// Checks `vpm-manifest.json` `dependencies` vs `locked` drift and unpinned Git UPM URLs.
pub fn check_manifest_drift_and_pins(
    path: &RepoPath,
    manifest: &UnityManifestSummary,
    out: &mut Vec<Diagnostic>,
) {
    check_vpm_drift(path, manifest, out);
    check_git_upm_pins(path, manifest, out);
}
