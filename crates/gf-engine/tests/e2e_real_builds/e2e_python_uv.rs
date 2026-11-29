//! Live Crucible E2E — Python under exclusive `uv` (Django 5.2+, `NiceGUI`, `PyTorch` CPU + `LangGraph`).

use std::fs;

use super::harness::{
    E2eResult, ProbeOutcome, TempWorkspace, assert_garde_clean, probe_tools, run_bin, run_garde,
};

#[test]
#[ignore = "real-e2e"]
fn e2e_python_django_uv_sync_check_mypy_ruff_pytest() -> E2eResult {
    let ProbeOutcome::Ready(tools) = probe_tools(&["uv"])? else {
        return Ok(());
    };
    let ws = TempWorkspace::new("py-django")?;
    let root = ws.path();

    run_garde(
        root,
        &[
            "init",
            "-y",
            "--offline",
            "--lang",
            "python",
            "--framework",
            "django",
        ],
        &tools,
    )?;
    assert_garde_clean(root, "py-django:pre-install", &tools)?;

    run_bin(&tools, "uv", &["sync"], root)?;
    run_bin(&tools, "uv", &["run", "python", "manage.py", "check"], root)?;
    run_bin(&tools, "uv", &["run", "mypy", "."], root)?;
    run_bin(&tools, "uv", &["run", "ruff", "check", "."], root)?;
    run_bin(&tools, "uv", &["run", "pytest"], root)?;

    run_garde(root, &["sync", "--offline"], &tools)?;
    assert_garde_clean(root, "py-django:post-build", &tools)
}

#[test]
#[ignore = "real-e2e"]
fn e2e_python_nicegui_and_ai_cpu_stack() -> E2eResult {
    let ProbeOutcome::Ready(tools) = probe_tools(&["uv"])? else {
        return Ok(());
    };
    let ws = TempWorkspace::new("py-ai")?;
    let root = ws.path();

    run_garde(
        root,
        &[
            "init",
            "-y",
            "--offline",
            "--lang",
            "python",
            "--framework",
            "nicegui,pytorch,langgraph",
        ],
        &tools,
    )?;
    assert_garde_clean(root, "py-ai:pre-install", &tools)?;

    let pyproj_path = root.join("pyproject.toml");
    let mut pyproj = fs::read_to_string(&pyproj_path).map_err(|e| e.to_string())?;
    if !pyproj.contains("pytorch-cpu") {
        pyproj.push_str(
            "\n[[tool.uv.index]]\nname = \"pytorch-cpu\"\nurl = \"https://download.pytorch.org/whl/cpu\"\nexplicit = true\n\n[tool.uv.sources]\ntorch = { index = \"pytorch-cpu\" }\n",
        );
        fs::write(&pyproj_path, pyproj).map_err(|e| e.to_string())?;
    }

    run_bin(&tools, "uv", &["sync"], root)?;
    run_bin(&tools, "uv", &["run", "mypy", "."], root)?;
    run_bin(&tools, "uv", &["run", "pytest"], root)?;

    run_garde(root, &["sync", "--offline"], &tools)?;
    assert_garde_clean(root, "py-ai:post-build", &tools)
}
