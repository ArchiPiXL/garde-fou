//! Live Crucible E2E — Infra Docker Compose + Shell, Quarto (`.qmd`),
//! and Academic Jupyter (`.ipynb`) / PEP 723 standalone Python scripts.

use std::fs;
use std::path::Path;

use super::harness::{
    E2eResult, ProbeOutcome, TempWorkspace, assert_garde_clean, probe_tools, run_bin, run_garde,
};

fn find_first_file_with_ext(dir: &Path, ext: &str) -> Option<std::path::PathBuf> {
    let entries = fs::read_dir(dir).ok()?;
    for entry in entries.flatten() {
        let p = entry.path();
        if p.is_file() && p.extension().and_then(|s| s.to_str()) == Some(ext) {
            return Some(p);
        }
        if p.is_dir()
            && let Some(found) = find_first_file_with_ext(&p, ext)
        {
            return Some(found);
        }
    }
    None
}

fn verify_infra_shell_and_docker(
    root: &Path,
    tools: &std::collections::BTreeMap<String, std::path::PathBuf>,
) -> E2eResult {
    let env_ex = root.join(".env.example");
    if env_ex.is_file() {
        fs::copy(&env_ex, root.join(".env")).map_err(|e| format!("copy .env: {e}"))?;
    }
    run_bin(tools, "docker", &["compose", "config", "-q"], root)?;
    if root.join("Dockerfile").is_file() {
        run_bin(
            tools,
            "docker",
            &[
                "build",
                "-f",
                "Dockerfile",
                "-t",
                "gf-crucible-infra:test",
                ".",
            ],
            root,
        )?;
    }
    if let Some(sh_file) = find_first_file_with_ext(root, "sh") {
        let rel = sh_file.to_string_lossy().into_owned();
        run_bin(tools, "sh", &["-n", &rel], root)?;
        run_bin(tools, "shellcheck", &[&rel], root)?;
    }
    Ok(())
}

#[test]
#[ignore = "real-e2e"]
fn e2e_infra_docker_compose_and_shell() -> E2eResult {
    let ProbeOutcome::Ready(tools) = probe_tools(&["docker", "sh", "shellcheck"])? else {
        return Ok(());
    };
    let ws = TempWorkspace::new("infra-compose")?;
    let root = ws.path();
    run_garde(
        root,
        &[
            "init",
            "-y",
            "--offline",
            "--archetype",
            "infra",
            "--framework",
            "compose",
            "--lang",
            "yaml",
            "--lang",
            "shell",
            "--feature",
            "docker",
        ],
        &tools,
    )?;
    assert_garde_clean(root, "infra-compose:pre-build", &tools)?;
    verify_infra_shell_and_docker(root, &tools)?;
    assert_garde_clean(root, "infra-compose:post-build", &tools)
}

#[test]
#[ignore = "real-e2e"]
fn e2e_academic_quarto_render() -> E2eResult {
    let ProbeOutcome::Ready(tools) = probe_tools(&["quarto"])? else {
        return Ok(());
    };
    let ws = TempWorkspace::new("acad-quarto")?;
    let root = ws.path();

    run_garde(
        root,
        &["init", "-y", "--offline", "--framework", "quarto"],
        &tools,
    )?;
    assert_garde_clean(root, "acad-quarto:pre-render", &tools)?;

    run_bin(&tools, "quarto", &["render"], root)?;
    assert_garde_clean(root, "acad-quarto:post-render", &tools)
}

#[test]
#[ignore = "real-e2e"]
fn e2e_scripts_pep723_and_jupyter_uv() -> E2eResult {
    let ProbeOutcome::Ready(tools) = probe_tools(&["uv"])? else {
        return Ok(());
    };
    let ws_pep = TempWorkspace::new("scripts-pep723")?;
    let pep_root = ws_pep.path();
    run_garde(
        pep_root,
        &[
            "init",
            "-y",
            "--offline",
            "--archetype",
            "scripts",
            "--lang",
            "python",
        ],
        &tools,
    )?;
    assert_garde_clean(pep_root, "scripts-pep723:pre-run", &tools)?;
    if let Some(py_file) = find_first_file_with_ext(pep_root, "py") {
        let rel = py_file.to_string_lossy().into_owned();
        run_bin(&tools, "uv", &["run", &rel], pep_root)?;
    }
    assert_garde_clean(pep_root, "scripts-pep723:post-run", &tools)?;

    let ws_nb = TempWorkspace::new("acad-jupyter")?;
    let nb_root = ws_nb.path();
    run_garde(
        nb_root,
        &["init", "-y", "--offline", "--framework", "jupyter"],
        &tools,
    )?;
    assert_garde_clean(nb_root, "acad-jupyter:post-init", &tools)
}
