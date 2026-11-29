//! Pure `#![no_std]` Unity `.asmdef` DAG (`GF071`) and `UNITY-EDITOR-LEAK-IN-RUNTIME` checks.

use alloc::collections::{BTreeMap, BTreeSet};
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use gf_core::unity_violations::UnityViolation;
use gf_core::{Diagnostic, RepoPath, Severity, Span, UastDocument};

use crate::tarjan::find_scc_cycles;

#[derive(Clone, Copy)]
struct AsmDiag<'a> {
    rule_id: &'a str,
    path: &'a RepoPath,
    remediation: &'a str,
}

fn push_asm_diag(out: &mut Vec<Diagnostic>, spec: AsmDiag<'_>, msg: String) {
    if let Ok(span) = Span::new(1, 1) {
        out.push(Diagnostic {
            rule_id: String::from(spec.rule_id),
            severity: Severity::Error,
            path: spec.path.clone(),
            span,
            message: msg,
            measured: 1,
            threshold: 0,
            remediation: String::from(spec.remediation),
        });
    }
}

struct AsmIndex {
    guid_to_asm: BTreeMap<String, String>,
    asm_paths: BTreeMap<String, RepoPath>,
    asm_dirs: Vec<(String, bool)>,
    raw_edges: Vec<(String, Vec<String>)>,
}

fn build_asm_index(docs: &[UastDocument]) -> AsmIndex {
    let mut idx = AsmIndex {
        guid_to_asm: BTreeMap::new(),
        asm_paths: BTreeMap::new(),
        asm_dirs: Vec::new(),
        raw_edges: Vec::new(),
    };
    let meta_guids: BTreeMap<&str, &str> = docs
        .iter()
        .filter_map(|d| {
            Some((
                d.path.as_str(),
                d.unity.as_ref()?.meta.as_ref()?.guid.as_deref()?,
            ))
        })
        .collect();
    for doc in docs {
        let Some(asm) = doc.unity.as_ref().and_then(|u| u.asmdef.as_ref()) else {
            continue;
        };
        if asm.name.is_empty() {
            continue;
        }
        idx.asm_paths.insert(asm.name.clone(), doc.path.clone());
        let is_editor = asm.include_platforms.iter().any(|p| p == "Editor");
        if let Some((dir, _)) = doc.path.as_str().rsplit_once('/') {
            idx.asm_dirs.push((format!("{dir}/"), is_editor));
        }
        let meta_key = format!("{}.meta", doc.path.as_str());
        if let Some(&guid) = meta_guids.get(meta_key.as_str()) {
            idx.guid_to_asm
                .insert(format!("GUID:{guid}"), asm.name.clone());
        }
        idx.raw_edges
            .push((asm.name.clone(), asm.references.clone()));
    }
    idx.asm_dirs.sort_by_key(|a| core::cmp::Reverse(a.0.len()));
    idx
}

fn check_asmdef_cycles(idx: &AsmIndex, out: &mut Vec<Diagnostic>) {
    let mut nodes: Vec<RepoPath> = idx.asm_paths.values().cloned().collect();
    nodes.sort();
    nodes.dedup();
    let pos: BTreeMap<&RepoPath, usize> = nodes.iter().enumerate().map(|(i, p)| (p, i)).collect();
    let mut adj: BTreeMap<usize, BTreeSet<usize>> = BTreeMap::new();
    for (src_name, refs) in &idx.raw_edges {
        let Some(&src) = idx.asm_paths.get(src_name).and_then(|p| pos.get(p)) else {
            continue;
        };
        for r in refs {
            let resolved = idx.guid_to_asm.get(r).unwrap_or(r);
            if let Some(&dst) = idx.asm_paths.get(resolved).and_then(|p| pos.get(p)) {
                adj.entry(src).or_default().insert(dst);
            }
        }
    }
    for cycle in find_scc_cycles(nodes.len(), &adj) {
        if let Some(first) = cycle.first().and_then(|&i| nodes.get(i)) {
            let chain: Vec<&str> = cycle
                .iter()
                .filter_map(|&i| nodes.get(i).map(RepoPath::as_str))
                .collect();
            push_asm_diag(
                out,
                AsmDiag {
                    rule_id: "GF071",
                    path: first,
                    remediation: "Break the circular `.asmdef` reference by extracting shared contracts into a leaf Runtime assembly.",
                },
                format!(
                    "Cyclic Unity `.asmdef` assembly dependency: {}",
                    chain.join(" -> ")
                ),
            );
        }
    }
}

fn check_editor_leaks(
    docs: &[UastDocument],
    asm_dirs: &[(String, bool)],
    out: &mut Vec<Diagnostic>,
) {
    for doc in docs {
        if !doc
            .unity
            .as_ref()
            .is_some_and(|u| u.has_unguarded_unity_editor_using)
        {
            continue;
        }
        let raw = doc.path.as_str();
        let in_ed_dir = raw.contains("/Editor/") || raw.starts_with("Editor/");
        let in_ed_asm = asm_dirs
            .iter()
            .find(|(d, _)| raw.starts_with(d.as_str()))
            .is_some_and(|(_, e)| *e);
        if !in_ed_dir && !in_ed_asm {
            let v = UnityViolation::EditorLeakInRuntime;
            push_asm_diag(
                out,
                AsmDiag {
                    rule_id: "GF080",
                    path: &doc.path,
                    remediation: v.remediation(),
                },
                format!(
                    "[{}] unguarded `using UnityEditor;` inside Runtime script `{raw}`",
                    v.code()
                ),
            );
        }
    }
}

/// Evaluates `.asmdef` dependency cycles and unguarded `using UnityEditor;` Runtime leaks.
pub fn check_asmdef_and_editor_leaks(docs: &[UastDocument], out: &mut Vec<Diagnostic>) {
    let idx = build_asm_index(docs);
    check_asmdef_cycles(&idx, out);
    check_editor_leaks(docs, &idx.asm_dirs, out);
}
