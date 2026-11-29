//! Live Crucible E2E integration suite (`#[ignore = "real-e2e"]`).
//!
//! Exercises real `garde init -y` -> package install -> framework codegen/typegen ->
//! native production build & test -> post-build `garde check --no-cache == 0 violations`
//! across all supported ecosystems.

#[path = "e2e_real_builds/e2e_archetypes_infra_academic.rs"]
mod e2e_archetypes_infra_academic;
#[path = "e2e_real_builds/e2e_compiled_systems.rs"]
mod e2e_compiled_systems;
#[path = "e2e_real_builds/e2e_dart_flutter.rs"]
mod e2e_dart_flutter;
#[path = "e2e_real_builds/e2e_jvm_kotlin_gradle.rs"]
mod e2e_jvm_kotlin_gradle;
#[path = "e2e_real_builds/e2e_php_symfony.rs"]
mod e2e_php_symfony;
#[path = "e2e_real_builds/e2e_python_uv.rs"]
mod e2e_python_uv;
#[path = "e2e_real_builds/e2e_web_edge.rs"]
mod e2e_web_edge;
#[path = "e2e_real_builds/harness.rs"]
mod harness;
#[path = "e2e_real_builds/probe.rs"]
mod probe;

#[test]
fn crucible_workspace_is_isolated_outside_repository() -> Result<(), String> {
    let ws = harness::TempWorkspace::new("entrypoint")?;
    let path = ws.path().to_path_buf();
    assert!(path.is_dir());
    assert!(!path.starts_with(env!("CARGO_MANIFEST_DIR")));
    drop(ws);
    assert!(!path.exists());
    Ok(())
}
