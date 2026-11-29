//! Live Crucible E2E — Kotlin + Gradle `.kts` (`libs.versions.toml`),
//! Minecraft Kilt/Fabric modding, and 1.21+ `.mcfunction` Data Packs.

use super::harness::{
    E2eResult, ProbeOutcome, TempWorkspace, assert_garde_clean, probe_tools, run_bin, run_garde,
};

#[test]
#[ignore = "real-e2e"]
fn e2e_jvm_kotlin_gradle_kts_check() -> E2eResult {
    let ProbeOutcome::Ready(tools) = probe_tools(&["java", "gradle"])? else {
        return Ok(());
    };
    let ws = TempWorkspace::new("jvm-kotlin")?;
    let root = ws.path();

    run_garde(
        root,
        &["init", "-y", "--offline", "--lang", "kotlin"],
        &tools,
    )?;
    assert_garde_clean(root, "jvm-kotlin:pre-build", &tools)?;

    run_bin(&tools, "gradle", &["check", "--no-daemon"], root)?;

    run_garde(root, &["sync", "--offline"], &tools)?;
    assert_garde_clean(root, "jvm-kotlin:post-build", &tools)
}

#[test]
#[ignore = "real-e2e"]
fn e2e_jvm_minecraft_kilt_and_datapack() -> E2eResult {
    let ProbeOutcome::Ready(tools) = probe_tools(&["java", "gradle"])? else {
        return Ok(());
    };
    let ws_mod = TempWorkspace::new("mc-kilt")?;
    let mod_root = ws_mod.path();
    run_garde(
        mod_root,
        &[
            "init",
            "-y",
            "--offline",
            "--lang",
            "kotlin",
            "--framework",
            "kilt",
            "--feature",
            "i18n",
        ],
        &tools,
    )?;
    assert_garde_clean(mod_root, "mc-kilt:pre-build", &tools)?;
    run_bin(&tools, "gradle", &["help", "--no-daemon"], mod_root)?;
    assert_garde_clean(mod_root, "mc-kilt:post-build", &tools)?;

    let ws_dp = TempWorkspace::new("mc-datapack")?;
    let dp_root = ws_dp.path();
    run_garde(
        dp_root,
        &["init", "-y", "--offline", "--lang", "mcfunction"],
        &tools,
    )?;
    assert_garde_clean(dp_root, "mc-datapack:post-init", &tools)
}
