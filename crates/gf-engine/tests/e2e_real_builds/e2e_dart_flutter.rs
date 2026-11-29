//! Live Crucible E2E — Dart 3 & Flutter 3.x (`pub`, `gen-l10n`, `analyze`, `test`).

use super::harness::{
    E2eResult, ProbeOutcome, TempWorkspace, assert_garde_clean, probe_tools, run_bin, run_garde,
};

#[test]
#[ignore = "real-e2e"]
fn e2e_dart_pub_analyze_and_test() -> E2eResult {
    let ProbeOutcome::Ready(tools) = probe_tools(&["dart"])? else {
        return Ok(());
    };
    let ws = TempWorkspace::new("dart-core")?;
    let root = ws.path();

    run_garde(root, &["init", "-y", "--offline", "--lang", "dart"], &tools)?;
    assert_garde_clean(root, "dart-core:pre-install", &tools)?;

    run_bin(&tools, "dart", &["pub", "get"], root)?;
    run_bin(&tools, "dart", &["analyze", "--fatal-infos"], root)?;
    run_bin(&tools, "dart", &["test"], root)?;

    run_garde(root, &["sync", "--offline"], &tools)?;
    assert_garde_clean(root, "dart-core:post-build", &tools)
}

#[test]
#[ignore = "real-e2e"]
fn e2e_flutter_m3_gen_l10n_analyze_and_test() -> E2eResult {
    let ProbeOutcome::Ready(tools) = probe_tools(&["flutter"])? else {
        return Ok(());
    };
    let ws = TempWorkspace::new("flutter-m3")?;
    let root = ws.path();

    run_garde(
        root,
        &[
            "init",
            "-y",
            "--offline",
            "--lang",
            "dart",
            "--framework",
            "flutter",
            "--feature",
            "ui,i18n",
        ],
        &tools,
    )?;
    assert_garde_clean(root, "flutter-m3:pre-install", &tools)?;

    run_bin(&tools, "flutter", &["pub", "get"], root)?;
    run_bin(&tools, "flutter", &["gen-l10n"], root)?;
    run_bin(&tools, "flutter", &["analyze", "--no-fatal-infos"], root)?;
    run_bin(&tools, "flutter", &["test"], root)?;

    run_garde(root, &["sync", "--offline"], &tools)?;
    assert_garde_clean(root, "flutter-m3:post-build", &tools)
}
