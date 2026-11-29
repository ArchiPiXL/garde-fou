//! Live Crucible E2E — Compiled Systems Languages (Rust, Go, C# / .NET).

use super::harness::{
    E2eResult, ProbeOutcome, TempWorkspace, assert_garde_clean, probe_tools, run_bin, run_garde,
};

#[test]
#[ignore = "real-e2e"]
fn e2e_systems_rust_clippy_and_test() -> E2eResult {
    let ProbeOutcome::Ready(tools) = probe_tools(&["cargo"])? else {
        return Ok(());
    };
    let ws = TempWorkspace::new("sys-rust")?;
    let root = ws.path();

    run_garde(root, &["init", "-y", "--offline", "--lang", "rust"], &tools)?;
    assert_garde_clean(root, "sys-rust:pre-build", &tools)?;

    run_bin(
        &tools,
        "cargo",
        &["clippy", "--all-targets", "--", "-D", "warnings"],
        root,
    )?;
    run_bin(&tools, "cargo", &["test"], root)?;

    run_garde(root, &["sync", "--offline"], &tools)?;
    assert_garde_clean(root, "sys-rust:post-build", &tools)
}

#[test]
#[ignore = "real-e2e"]
fn e2e_systems_go_vet_build_test() -> E2eResult {
    let ProbeOutcome::Ready(tools) = probe_tools(&["go"])? else {
        return Ok(());
    };
    let ws = TempWorkspace::new("sys-go")?;
    let root = ws.path();

    run_garde(root, &["init", "-y", "--offline", "--lang", "go"], &tools)?;
    assert_garde_clean(root, "sys-go:pre-build", &tools)?;

    run_bin(&tools, "go", &["vet", "./..."], root)?;
    run_bin(&tools, "go", &["build", "./..."], root)?;
    run_bin(&tools, "go", &["test", "./..."], root)?;

    run_garde(root, &["sync", "--offline"], &tools)?;
    assert_garde_clean(root, "sys-go:post-build", &tools)
}

#[test]
#[ignore = "real-e2e"]
fn e2e_systems_csharp_dotnet_build_and_test() -> E2eResult {
    let ProbeOutcome::Ready(tools) = probe_tools(&["dotnet"])? else {
        return Ok(());
    };
    let ws = TempWorkspace::new("sys-csharp")?;
    let root = ws.path();

    run_garde(
        root,
        &["init", "-y", "--offline", "--lang", "csharp"],
        &tools,
    )?;
    assert_garde_clean(root, "sys-csharp:pre-build", &tools)?;

    run_bin(&tools, "dotnet", &["build", "--warnaserror"], root)?;
    run_bin(&tools, "dotnet", &["test", "--no-build"], root)?;

    run_garde(root, &["sync", "--offline"], &tools)?;
    assert_garde_clean(root, "sys-csharp:post-build", &tools)
}
