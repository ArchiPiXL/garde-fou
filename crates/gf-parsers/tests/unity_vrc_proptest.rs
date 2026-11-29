//! Property-based UTF-8 anti-panic fuzzing for Unity `.meta`, `.asmdef`, VPM manifests,
//! `ShaderLab`/HLSL, Unity C#, `UdonSharp`, and `.gitattributes` LFS parsers.

use gf_core::RepoPath;
use gf_parsers::langs::unity::{
    analyze_shader_source, analyze_udonsharp, analyze_unity_csharp, is_unity_package_json,
    parse_asmdef_json, parse_gitattributes_lfs, parse_unity_manifest_json, parse_unity_meta,
    parse_vpm_manifest_json,
};
use proptest::prelude::*;
use proptest::test_runner::{Config as ProptestConfig, TestRunner};

#[test]
fn unity_vrc_and_shader_parsers_never_panic_on_arbitrary_utf8() -> Result<(), String> {
    let mut runner = TestRunner::new(ProptestConfig {
        cases: 128,
        failure_persistence: None,
        ..ProptestConfig::default()
    });
    let cs_path = RepoPath::new("Assets/Scripts/Fuzz.cs").map_err(|e| e.to_string())?;
    runner
        .run(&".{0,256}", |raw| {
            let meta = parse_unity_meta(&raw);
            if let Some(ref g) = meta.guid {
                prop_assert_eq!(g.len(), 32);
            }
            drop(parse_asmdef_json(&raw));
            drop(parse_unity_manifest_json(&raw, true));
            drop(parse_vpm_manifest_json(&raw));
            let has_brace = raw.contains('{');
            prop_assert!(!is_unity_package_json(&raw) || has_brace);
            drop(parse_gitattributes_lfs(&raw));
            drop(analyze_shader_source(&raw));
            let cs_rep: gf_parsers::langs::unity::unity_csharp::UnityCsharpReport =
                analyze_unity_csharp(&raw);
            drop(cs_rep);
            drop(analyze_udonsharp(&cs_path, &raw));
            Ok(())
        })
        .map_err(|e| e.to_string())
}
