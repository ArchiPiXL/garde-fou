//! Hermetic real-toolchain command runner and shared `/tmp/gf-e2e-caches/` manager.

use std::collections::BTreeMap;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitStatus, Stdio};
use std::time::{Duration, Instant};
use std::{env, fs, thread};

pub use super::probe::{ProbeOutcome, TempWorkspace, garde_bin, probe_tools};

pub type E2eResult = Result<(), String>;

#[rustfmt::skip]
const NON_INTERACTIVE_ENV: &[(&str, &str)] = &[
    ("CI", "true"), ("COREPACK_ENABLE_DOWNLOAD_PROMPT", "0"),
    ("PNPM_CONFIG_CONFIRM_MODULES_PURGE", "false"), ("COMPOSER_NO_INTERACTION", "1"),
    ("DOTNET_CLI_TELEMETRY_OPTOUT", "1"), ("DOTNET_NOLOGO", "1"),
    ("NEXT_TELEMETRY_DISABLED", "1"), ("ASTRO_TELEMETRY_DISABLED", "1"),
    ("GRADLE_OPTS", "-Dorg.gradle.daemon=false"),
];

#[rustfmt::skip]
const SHARED_CACHE_ENVS: &[(&str, &str)] = &[
    ("PNPM_STORE_DIR", "pnpm-store"), ("UV_CACHE_DIR", "uv"),
    ("COMPOSER_CACHE_DIR", "composer"), ("GRADLE_USER_HOME", "gradle"),
    ("GOMODCACHE", "gomod"), ("GOCACHE", "gobuild"),
    ("NUGET_PACKAGES", "nuget"), ("PUB_CACHE", "pub"),
];

fn ensure_cache_envs(cmd: &mut Command) -> Result<(), String> {
    let base = env::temp_dir().join("gf-e2e-caches");
    for &(var, sub) in SHARED_CACHE_ENVS {
        let dir = base.join(sub);
        fs::create_dir_all(&dir)
            .map_err(|e| format!("create cache dir `{}`: {e}", dir.display()))?;
        cmd.env(var, &dir);
    }
    for &(k, v) in NON_INTERACTIVE_ENV {
        cmd.env(k, v);
    }
    Ok(())
}

fn build_augmented_path(tools: &BTreeMap<String, PathBuf>) -> Option<std::ffi::OsString> {
    let mut dirs: Vec<PathBuf> = tools
        .values()
        .filter_map(|p| p.parent().map(Path::to_path_buf))
        .collect();
    if let Some(existing) = env::var_os("PATH") {
        dirs.extend(env::split_paths(&existing));
    }
    env::join_paths(dirs).ok()
}

fn drain_pipe(mut pipe: Option<impl Read + Send + 'static>) -> thread::JoinHandle<String> {
    thread::spawn(move || {
        let mut buf = String::new();
        if let Some(ref mut r) = pipe
            && r.read_to_string(&mut buf).is_err()
        {
            buf.push_str("<pipe read error>");
        }
        buf
    })
}

fn wait_with_timeout(
    child: &mut std::process::Child,
    bin: &Path,
    args: &[&str],
    cwd: &Path,
) -> Result<ExitStatus, String> {
    let deadline = Instant::now() + Duration::from_secs(180);
    loop {
        match child.try_wait() {
            Ok(Some(st)) => return Ok(st),
            Ok(None) if Instant::now() >= deadline => {
                drop(child.kill());
                drop(child.wait());
                return Err(format!(
                    "TIMEOUT (180s): `{} {}` in `{}`",
                    bin.display(),
                    args.join(" "),
                    cwd.display()
                ));
            }
            Ok(None) => thread::sleep(Duration::from_millis(50)),
            Err(e) => return Err(format!("wait failed: {e}")),
        }
    }
}

/// Executes an external binary with timeout, shared caches, and full diagnostic capture.
pub fn run_tool(
    bin: &Path,
    args: &[&str],
    cwd: &Path,
    tools: &BTreeMap<String, PathBuf>,
) -> Result<String, String> {
    let mut cmd = Command::new(bin);
    cmd.args(args)
        .current_dir(cwd)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    ensure_cache_envs(&mut cmd)?;
    if let Some(path_val) = build_augmented_path(tools) {
        cmd.env("PATH", path_val);
    }
    let mut child = cmd.spawn().map_err(|e| {
        format!(
            "spawn `{} {}` in `{}`: {e}",
            bin.display(),
            args.join(" "),
            cwd.display()
        )
    })?;
    let (out_h, err_h) = (
        drain_pipe(child.stdout.take()),
        drain_pipe(child.stderr.take()),
    );
    let status = wait_with_timeout(&mut child, bin, args, cwd)?;
    let stdout = out_h.join().unwrap_or_default();
    let stderr = err_h.join().unwrap_or_default();
    if !status.success() {
        return Err(format!(
            "CMD FAILED ({status}): `{} {}`\ncwd: {}\n--- STDOUT ---\n{stdout}\n--- STDERR ---\n{stderr}",
            bin.display(),
            args.join(" "),
            cwd.display()
        ));
    }
    Ok(stdout)
}

pub fn run_bin(
    tools: &BTreeMap<String, PathBuf>,
    name: &str,
    args: &[&str],
    cwd: &Path,
) -> Result<String, String> {
    let bin = tools
        .get(name)
        .ok_or_else(|| format!("binary `{name}` was not probed"))?;
    run_tool(bin, args, cwd, tools)
}

pub fn run_garde(
    cwd: &Path,
    args: &[&str],
    tools: &BTreeMap<String, PathBuf>,
) -> Result<String, String> {
    run_tool(garde_bin()?, args, cwd, tools)
}

pub fn assert_garde_clean(cwd: &Path, stage: &str, tools: &BTreeMap<String, PathBuf>) -> E2eResult {
    run_garde(cwd, &["check", "--no-cache", "--format", "agent"], tools)
        .map(|_| ())
        .map_err(|e| format!("[{stage}] garde check --no-cache failed:\n{e}"))
}

#[test]
fn run_bin_rejects_unprobed_binary() {
    let empty = BTreeMap::new();
    let res = run_bin(&empty, "missing-tool", &[], Path::new("."));
    assert!(res.is_err());
}
