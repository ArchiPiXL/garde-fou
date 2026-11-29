//! Inter-project Unity UPM / `VRChat` VPM Golden Invariants (`--link ../shared-3d-pack`),
//! broken local path detection, cross-package cycles, and cross-package GUID collisions.

use std::collections::BTreeSet;
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use gf_core::{FrameworkId, LanguageId, WorkspaceArchetype};
use gf_engine::init::{InitRequest, run_init};
use gf_engine::{CheckOptions, run_check_with_options};

static SEQ: AtomicU64 = AtomicU64::new(0);

fn temp_ws(tag: &str) -> Result<PathBuf, Box<dyn std::error::Error>> {
    let nanos = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
    let seq = SEQ.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!("gf-unity-vrc-{tag}-{nanos}-{seq}"));
    fs::create_dir_all(&dir)?;
    Ok(dir)
}

fn check_clean(dir: &std::path::Path) -> Result<Vec<String>, Box<dyn std::error::Error>> {
    let opts = CheckOptions {
        no_cache: true,
        ..CheckOptions::default()
    };
    let rep = run_check_with_options(dir, &opts)?;
    Ok(rep
        .diagnostics
        .iter()
        .map(|d| format!("[{}] {}: {}", d.rule_id, d.path, d.message))
        .collect())
}

#[test]
fn linked_3d_upm_pack_and_vrchat_world_both_pass_zero_violations()
-> Result<(), Box<dyn std::error::Error>> {
    let parent = temp_ws("linked-ok")?;
    let pack_dir = parent.join("shared-3d-pack");
    let world_dir = parent.join("vrc-world");

    let mut pack_req = InitRequest::for_path(pack_dir.clone());
    pack_req.archetype = Some(WorkspaceArchetype::Asset3d);
    pack_req.frameworks = BTreeSet::from([FrameworkId::UnityPackage]);
    pack_req.languages = BTreeSet::from([LanguageId::ShaderLab]);
    pack_req.run_git_init = false;
    run_init(&pack_req)?;

    let mut world_req = InitRequest::for_path(world_dir.clone());
    world_req.frameworks = BTreeSet::from([FrameworkId::VrChat]);
    world_req.linked_packages = vec![String::from("../shared-3d-pack")];
    world_req.run_git_init = false;
    run_init(&world_req)?;

    let pack_diags = check_clean(&pack_dir)?;
    assert!(pack_diags.is_empty(), "pack diagnostics: {pack_diags:?}");
    let world_diags = check_clean(&world_dir)?;
    assert!(world_diags.is_empty(), "world diagnostics: {world_diags:?}");

    fs::remove_dir_all(&parent)?;
    Ok(())
}

fn seed_cyclic_packages(parent: &std::path::Path) -> Result<(), Box<dyn std::error::Error>> {
    let (pkg_a, pkg_b) = (parent.join("pkg-a"), parent.join("pkg-b"));
    fs::create_dir_all(&pkg_a)?;
    fs::create_dir_all(&pkg_b)?;
    fs::write(
        pkg_a.join("package.json"),
        r#"{"name":"com.test.a","version":"1.0.0","unity":"2022.3","dependencies":{"com.test.b":"file:../pkg-b"}}"#,
    )?;
    fs::write(
        pkg_b.join("package.json"),
        r#"{"name":"com.test.b","version":"1.0.0","unity":"2022.3","dependencies":{"com.test.a":"file:../pkg-a"}}"#,
    )?;
    fs::write(
        pkg_a.join("Asset.meta"),
        "fileFormatVersion: 2\nguid: 11111111111111111111111111111111\n",
    )?;
    Ok(())
}

#[test]
fn broken_local_path_cycle_and_guid_collision_are_blocked() -> Result<(), Box<dyn std::error::Error>>
{
    let parent = temp_ws("linked-bad")?;
    seed_cyclic_packages(&parent)?;
    let world = parent.join("world");
    let mut req = InitRequest::for_path(world.clone());
    req.frameworks = BTreeSet::from([FrameworkId::VrChat]);
    req.run_git_init = false;
    run_init(&req)?;

    fs::write(
        world.join("Packages/manifest.json"),
        r#"{"dependencies":{"com.test.missing":"file:../../nope","com.test.a":"file:../../pkg-a"}}"#,
    )?;
    fs::write(world.join("Assets/Dup.txt"), "x")?;
    fs::write(
        world.join("Assets/Dup.txt.meta"),
        "fileFormatVersion: 2\nguid: 11111111111111111111111111111111\n",
    )?;

    let diags = check_clean(&world)?;
    for code in [
        "UNITY-DEP-BROKEN-LOCAL-PATH",
        "UNITY-DEP-VERSION-DRIFT-OR-CYCLE",
        "UNITY-DEP-CROSS-PACKAGE-GUID-COLLISION",
    ] {
        assert!(
            diags.iter().any(|d| d.contains(code)),
            "{code} not in {diags:?}"
        );
    }
    fs::remove_dir_all(&parent)?;
    Ok(())
}
