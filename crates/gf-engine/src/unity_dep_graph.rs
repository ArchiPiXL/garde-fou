//! Inter-project Unity UPM / `VRChat` VPM local `file:../...` dependency graph resolver.
//!
//! Detects broken local paths, package name mismatches, cross-package cycles, and cross-package
//! `.meta` GUID collisions (`UNITY-DEP-*`).

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use gf_core::unity_violations::UnityDepViolation;
use gf_core::{Diagnostic, RepoPath, Severity, Span, UastDocument};
use gf_parsers::langs::unity::{parse_unity_manifest_json, parse_unity_meta};

fn push_dep_diag(
    out: &mut Vec<Diagnostic>,
    path: &RepoPath,
    violation: UnityDepViolation,
    msg: &str,
) {
    if let Ok(span) = Span::new(1, 1) {
        out.push(Diagnostic {
            rule_id: String::from("GF081"),
            severity: Severity::Error,
            path: path.clone(),
            span,
            message: format!("[{}] {msg}", violation.code()),
            measured: 1,
            threshold: 0,
            remediation: String::from(violation.remediation()),
        });
    }
}

fn read_pkg_name_and_deps(dir: &Path) -> Option<(String, BTreeMap<String, String>)> {
    let raw = fs::read_to_string(dir.join("package.json")).ok()?;
    let summary = parse_unity_manifest_json(&raw, true)?;
    Some((summary.package_name?, summary.dependencies))
}

fn local_dep_targets(dir: &Path) -> Vec<PathBuf> {
    read_pkg_name_and_deps(dir).map_or_default(|(_, deps)| {
        deps.values()
            .filter_map(|s| s.strip_prefix("file:").map(|rel| dir.join(rel)))
            .collect()
    })
}

fn detect_local_dep_cycle(
    start_dir: &Path,
    visiting: &mut BTreeSet<PathBuf>,
    visited: &mut BTreeSet<PathBuf>,
) -> bool {
    let Ok(canon) = fs::canonicalize(start_dir) else {
        return false;
    };
    if !visiting.insert(canon.clone()) {
        return true;
    }
    if visited.contains(&canon) {
        visiting.remove(&canon);
        return false;
    }
    let has_cycle = local_dep_targets(&canon)
        .iter()
        .any(|next| detect_local_dep_cycle(next, visiting, visited));
    visiting.remove(&canon);
    visited.insert(canon);
    has_cycle
}

fn collect_package_guids(dir: &Path, depth: u8, out: &mut BTreeMap<String, String>) {
    if depth > 6 {
        return;
    }
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let name = entry.file_name();
        let name_str = name.to_string_lossy();
        if name_str.starts_with('.') || name_str.ends_with('~') {
            continue;
        }
        if path.is_dir() {
            collect_package_guids(&path, depth + 1, out);
        } else if name_str.ends_with(".meta")
            && let Ok(raw) = fs::read_to_string(&path)
            && let Some(guid) = parse_unity_meta(&raw).guid
        {
            out.insert(guid, path.display().to_string());
        }
    }
}

#[derive(Clone, Copy)]
struct DepCtx<'a> {
    root: &'a Path,
    doc_path: &'a RepoPath,
}

fn check_local_dep_cycle_for(
    ctx: DepCtx<'_>,
    target_dir: &Path,
    declared_name: &str,
    out: &mut Vec<Diagnostic>,
) {
    let mut visiting = BTreeSet::new();
    let mut visited = BTreeSet::new();
    if let Ok(canon_root) = fs::canonicalize(ctx.root) {
        visiting.insert(canon_root);
    }
    if detect_local_dep_cycle(target_dir, &mut visiting, &mut visited) {
        push_dep_diag(
            out,
            ctx.doc_path,
            UnityDepViolation::VersionDriftOrCycle,
            &format!("cyclic local UPM dependency graph involving `{declared_name}`"),
        );
    }
}

fn validate_local_dep(
    ctx: DepCtx<'_>,
    dep: (&str, &str),
    out: &mut Vec<Diagnostic>,
) -> Option<(String, PathBuf)> {
    let (declared_name, spec) = dep;
    let rel = spec.strip_prefix("file:")?;
    let target_dir = ctx.root.join(ctx.doc_path.as_str()).parent()?.join(rel);
    if !target_dir.is_dir() {
        push_dep_diag(
            out,
            ctx.doc_path,
            UnityDepViolation::BrokenLocalPath,
            &format!("local UPM dependency `{declared_name}` points to missing directory `{spec}`"),
        );
        return None;
    }
    let Some((actual_name, _)) = read_pkg_name_and_deps(&target_dir) else {
        push_dep_diag(
            out,
            ctx.doc_path,
            UnityDepViolation::BrokenLocalPath,
            &format!(
                "local UPM dependency `{declared_name}` at `{spec}` has no valid Unity `package.json`"
            ),
        );
        return None;
    };
    if actual_name != declared_name {
        push_dep_diag(
            out,
            ctx.doc_path,
            UnityDepViolation::BrokenLocalPath,
            &format!(
                "local UPM dependency `{declared_name}` points to package named `{actual_name}`"
            ),
        );
        return None;
    }
    check_local_dep_cycle_for(ctx, &target_dir, declared_name, out);
    Some((String::from(declared_name), target_dir))
}

fn check_cross_package_guids(
    linked_dirs: &[(String, PathBuf)],
    local_guids: &BTreeMap<String, RepoPath>,
    out: &mut Vec<Diagnostic>,
) {
    for (pkg_name, dir) in linked_dirs {
        let mut ext_guids = BTreeMap::new();
        collect_package_guids(dir, 0, &mut ext_guids);
        for (guid, local_path) in local_guids {
            if ext_guids.contains_key(guid) {
                push_dep_diag(
                    out,
                    local_path,
                    UnityDepViolation::CrossPackageGuidCollision,
                    &format!(
                        "local `.meta` GUID `{guid}` collides with linked package `{pkg_name}`"
                    ),
                );
            }
        }
    }
}

/// Validates local `file:../...` UPM/VPM dependencies, inter-package cycles, and GUID collisions.
#[must_use]
pub fn check_interproject_unity_deps(root: &Path, docs: &[UastDocument]) -> Vec<Diagnostic> {
    let mut out = Vec::new();
    let local_guids: BTreeMap<String, RepoPath> = docs
        .iter()
        .filter_map(|d| {
            let g = d.unity.as_ref()?.meta.as_ref()?.guid.as_ref()?;
            Some((g.clone(), d.path.clone()))
        })
        .collect();
    let mut linked_dirs = Vec::new();
    for doc in docs {
        let Some(manifest) = doc.unity.as_ref().and_then(|u| u.manifest.as_ref()) else {
            continue;
        };
        let ctx = DepCtx {
            root,
            doc_path: &doc.path,
        };
        for (name, spec) in &manifest.dependencies {
            if let Some(found) = validate_local_dep(ctx, (name, spec), &mut out) {
                linked_dirs.push(found);
            }
        }
    }
    check_cross_package_guids(&linked_dirs, &local_guids, &mut out);
    out
}
