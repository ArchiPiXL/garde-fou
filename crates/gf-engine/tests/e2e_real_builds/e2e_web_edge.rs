//! Live Crucible E2E — Web & Edge Full-Stack (`pnpm`, Panda CSS, M3E, Wrangler,
//! Drizzle, React Router v7, Astro, MERN workspace).

use super::harness::{
    E2eResult, ProbeOutcome, TempWorkspace, assert_garde_clean, probe_tools, run_bin, run_garde,
};

#[test]
#[ignore = "real-e2e"]
fn e2e_web_flagship_react_router_panda_wrangler_drizzle() -> E2eResult {
    let ProbeOutcome::Ready(tools) = probe_tools(&["node", "pnpm"])? else {
        return Ok(());
    };
    let ws = TempWorkspace::new("web-flagship")?;
    let root = ws.path();

    run_garde(
        root,
        &[
            "init",
            "-y",
            "--offline",
            "--archetype",
            "software",
            "--lang",
            "typescript",
            "--lang",
            "sql",
            "--framework",
            "react-router,cloudflare-workers,drizzle",
            "--feature",
            "ui,panda-css,m3e,w3c,tdd",
        ],
        &tools,
    )?;
    assert_garde_clean(root, "web-flagship:pre-install", &tools)?;

    run_bin(&tools, "pnpm", &["install"], root)?;
    run_bin(&tools, "pnpm", &["exec", "panda", "codegen"], root)?;
    run_bin(&tools, "pnpm", &["exec", "wrangler", "types"], root)?;
    run_bin(&tools, "pnpm", &["exec", "react-router", "typegen"], root)?;
    run_bin(&tools, "pnpm", &["exec", "drizzle-kit", "generate"], root)?;
    run_bin(&tools, "pnpm", &["exec", "tsc", "--noEmit"], root)?;
    run_bin(&tools, "pnpm", &["run", "build"], root)?;
    run_bin(&tools, "pnpm", &["exec", "vitest", "run"], root)?;

    run_garde(root, &["sync", "--offline"], &tools)?;
    assert_garde_clean(root, "web-flagship:post-build", &tools)
}

#[test]
#[ignore = "real-e2e"]
fn e2e_web_astro_panda_m3e_w3c_content() -> E2eResult {
    let ProbeOutcome::Ready(tools) = probe_tools(&["node", "pnpm"])? else {
        return Ok(());
    };
    let ws = TempWorkspace::new("web-astro")?;
    let root = ws.path();

    run_garde(
        root,
        &[
            "init",
            "-y",
            "--offline",
            "--lang",
            "typescript",
            "--framework",
            "astro",
            "--feature",
            "ui,panda-css,m3e,w3c,content",
        ],
        &tools,
    )?;
    assert_garde_clean(root, "web-astro:pre-install", &tools)?;

    run_bin(&tools, "pnpm", &["install"], root)?;
    run_bin(&tools, "pnpm", &["exec", "panda", "codegen"], root)?;
    run_bin(&tools, "pnpm", &["exec", "astro", "sync"], root)?;
    run_bin(&tools, "pnpm", &["exec", "astro", "check"], root)?;
    run_bin(&tools, "pnpm", &["exec", "astro", "build"], root)?;

    run_garde(root, &["sync", "--offline"], &tools)?;
    assert_garde_clean(root, "web-astro:post-build", &tools)
}

#[test]
#[ignore = "real-e2e"]
fn e2e_web_mern_typescript_workspace() -> E2eResult {
    let ProbeOutcome::Ready(tools) = probe_tools(&["node", "pnpm"])? else {
        return Ok(());
    };
    let ws = TempWorkspace::new("web-mern")?;
    let root = ws.path();

    run_garde(
        root,
        &["init", "-y", "--offline", "--framework", "mern"],
        &tools,
    )?;
    assert_garde_clean(root, "web-mern:pre-install", &tools)?;

    run_bin(&tools, "pnpm", &["install"], root)?;
    run_bin(&tools, "pnpm", &["-r", "run", "build"], root)?;
    run_bin(&tools, "pnpm", &["-r", "run", "test"], root)?;

    run_garde(root, &["sync", "--offline"], &tools)?;
    assert_garde_clean(root, "web-mern:post-build", &tools)
}
