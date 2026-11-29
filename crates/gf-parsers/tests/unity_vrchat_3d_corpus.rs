//! Symmetric `(invalid, subtle_valid)` specification corpus for Unity, `VRChat` (VPM/SDK3/`UdonSharp`),
//! `ShaderLab`/HLSL VR, and 3D Asset Packs.

use gf_core::{Config, FrameworkId, ProjectContext, RepoPath};
use gf_parsers::{build_binary_asset_document, parse_source};
use gf_rules::evaluate_workspace_sorted;

fn has_code(doc: &gf_core::UastDocument, code: &str) -> bool {
    doc.lang_rule_findings
        .iter()
        .any(|f| f.violation.code() == code)
}

#[test]
fn unity_upm_package_json_never_triggers_pnpm_only() -> Result<(), Box<dyn std::error::Error>> {
    let path = RepoPath::new("package.json")?;
    let upm = r#"{"name": "com.aptitek.shaders", "version": "1.0.0", "unity": "2022.3"}"#;
    let doc = parse_source(&path, upm)?;
    assert_eq!(doc.tool_config_findings, []);
    assert!(
        doc.unity
            .as_ref()
            .and_then(|u| u.manifest.as_ref())
            .is_some_and(|m| m.is_unity_package_json)
    );
    Ok(())
}

#[test]
fn unity_csharp_rules_catch_antipatterns_and_accept_cached_idioms()
-> Result<(), Box<dyn std::error::Error>> {
    let bad_path = RepoPath::new("Assets/Scripts/BadBehaviour.cs")?;
    let bad_src = r#"using UnityEngine;
public class BadBehaviour : MonoBehaviour {
    GameObject target;
    void FixedUpdate() {}
    void Update() {
        var t = target?.transform;
        var rb = GetComponent<Rigidbody>();
        if (other.tag == "Player") {}
    }
}
"#;
    let bad = parse_source(&bad_path, bad_src)?;
    assert!(has_code(&bad, "UNITY-EMPTY-MESSAGE"));
    assert!(has_code(&bad, "UNITY-NULL-COALESCING-ON-OBJECT"));
    assert!(has_code(&bad, "UNITY-EXPENSIVE-CALL-IN-HOT-LOOP"));
    assert!(has_code(&bad, "UNITY-TAG-STRING-EQUALITY"));

    let good_path = RepoPath::new("Assets/Scripts/GoodBehaviour.cs")?;
    let good_src = r#"using UnityEngine;
public class GoodBehaviour : MonoBehaviour {
    private Rigidbody rb;
    void Awake() { rb = GetComponent<Rigidbody>(); }
    void OnTriggerEnter(Collider other) {
        if (rb != null && other.CompareTag("Player")) { rb.WakeUp(); }
    }
}
"#;
    let good = parse_source(&good_path, good_src)?;
    assert_eq!(good.lang_rule_findings, []);
    Ok(())
}

#[test]
fn vrchat_udonsharp_enforces_filename_sync_mode_and_vm_constraints()
-> Result<(), Box<dyn std::error::Error>> {
    let bad_path = RepoPath::new("Assets/Scripts/ToggleLight.cs")?;
    let bad_src = r"using System.Linq;
using UdonSharp;
public class LightSwitch : UdonSharpBehaviour {
    [UdonSynced] private bool on;
    public void Interact() {
        try { on = !on; } catch {}
    }
}
";
    let bad = parse_source(&bad_path, bad_src)?;
    assert!(has_code(&bad, "UDON-CLASS-FILE-MISMATCH"));
    assert!(has_code(&bad, "UDON-MISSING-SYNC-MODE"));
    assert!(has_code(&bad, "UDON-FORBIDDEN-CSHARP-CONSTRUCT"));
    assert!(has_code(&bad, "UDON-SYNCED-WITHOUT-SERIALIZATION-OR-OWNER"));

    let good_src = r"using UdonSharp;
using VRC.SDKBase;
[UdonBehaviourSyncMode(BehaviourSyncMode.Manual)]
public class ToggleLight : UdonSharpBehaviour {
    [UdonSynced] private bool isOn;
    public override void Interact() {
        if (!Networking.IsOwner(gameObject)) { Networking.SetOwner(Networking.LocalPlayer, gameObject); }
        isOn = !isOn;
        RequestSerialization();
    }
}
";
    let good = parse_source(&bad_path, good_src)?;
    assert_eq!(good.lang_rule_findings, []);
    Ok(())
}

#[test]
fn meta_bijection_asmdef_cycle_and_editor_leak_workspace_checks()
-> Result<(), Box<dyn std::error::Error>> {
    let mut ctx = ProjectContext::default();
    ctx.frameworks.insert(FrameworkId::Unity);
    let docs = vec![
        parse_source(
            &RepoPath::new("Assets/Scripts/Door.cs")?,
            "using UnityEditor;\npublic class Door {}\n",
        )?,
        parse_source(
            &RepoPath::new("Assets/Ghost.png.meta")?,
            "fileFormatVersion: 2\nguid: 0123456789abcdef0123456789abcdef\n",
        )?,
        parse_source(
            &RepoPath::new("Assets/Documentation~/guide.md")?,
            "# Guide\n",
        )?,
        parse_source(
            &RepoPath::new("Assets/A/A.asmdef")?,
            r#"{"name":"A","rootNamespace":"A","references":["B"]}"#,
        )?,
        parse_source(
            &RepoPath::new("Assets/A/A.asmdef.meta")?,
            "fileFormatVersion: 2\nguid: 0123456789abcdef0123456789abcdef\n",
        )?,
        parse_source(
            &RepoPath::new("Assets/B/B.asmdef")?,
            r#"{"name":"B","rootNamespace":"B","references":["A"]}"#,
        )?,
        parse_source(
            &RepoPath::new("Assets/B/B.asmdef.meta")?,
            "fileFormatVersion: 2\nguid: fedcba9876543210fedcba9876543210\n",
        )?,
    ];
    let diags = evaluate_workspace_sorted(&docs, &ctx, &Config::strict_defaults());
    let msgs: Vec<&str> = diags.iter().map(|d| d.message.as_str()).collect();
    assert!(msgs.iter().any(|m| m.contains("UNITY-MISSING-META")));
    assert!(msgs.iter().any(|m| m.contains("UNITY-ORPHAN-META")));
    assert!(
        msgs.iter()
            .any(|m| m.contains("UNITY-DUPLICATE-OR-INVALID-GUID"))
    );
    assert!(
        msgs.iter()
            .any(|m| m.contains("UNITY-EDITOR-LEAK-IN-RUNTIME"))
    );
    assert!(msgs.iter().any(|m| m.contains("Cyclic Unity `.asmdef`")));
    assert!(!msgs.iter().any(|m| m.contains("Documentation~")));
    Ok(())
}

#[test]
fn shaders_vr_stereo_grabpass_and_3d_lfs_checks() -> Result<(), Box<dyn std::error::Error>> {
    let mut ctx = ProjectContext::default();
    ctx.frameworks.insert(FrameworkId::VrChat);
    let bad_shader = r#"Shader "Bad/Unlit" {
    SubShader {
        GrabPass {}
        Pass {
            CGPROGRAM
            #pragma vertex vert
            #pragma fragment frag
            #pragma multi_compile _ FOO BAR
            #include "./missing.hlsl"
            float4 vert(float4 v : POSITION) : SV_POSITION { return UnityObjectToClipPos(v); }
            ENDCG
        }
    }
}
"#;
    let s_doc = parse_source(&RepoPath::new("Shaders/Bad.shader")?, bad_shader)?;
    assert!(has_code(&s_doc, "SHADER-UNNAMED-GRABPASS-OR-KEYWORD-BLOAT"));

    let backup = build_binary_asset_document(&RepoPath::new("Sources/hero.blend1")?, 128)?;
    assert!(has_code(&backup, "ASSET3D-BACKUP-OR-TEMP-COMMITTED"));
    let blend = build_binary_asset_document(&RepoPath::new("Sources/hero.blend")?, 1024)?;

    let diags = evaluate_workspace_sorted(&[s_doc, blend], &ctx, &Config::strict_defaults());
    let msgs: Vec<&str> = diags.iter().map(|d| d.message.as_str()).collect();
    assert!(msgs.iter().any(|m| m.contains("SHADER-BROKEN-INCLUDE")));
    assert!(
        msgs.iter()
            .any(|m| m.contains("SHADER-VR-MISSING-SINGLE-PASS-INSTANCED"))
    );
    assert!(
        msgs.iter()
            .any(|m| m.contains("ASSET3D-MISSING-GIT-LFS-TRACKING"))
    );
    Ok(())
}
