//! Isolated RAII `TempWorkspace`, binary prober (`GARDE_E2E_REQUIRE_ALL=1`), and `garde` binary locator.

use std::collections::BTreeMap;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};
use std::{env, fs};

static WS_SEQ: AtomicU64 = AtomicU64::new(0);
static GARDE_BIN: OnceLock<PathBuf> = OnceLock::new();

/// RAII temporary workspace isolated outside the repository.
pub struct TempWorkspace(PathBuf);

impl TempWorkspace {
    pub fn new(tag: &str) -> Result<Self, String> {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(|e| e.to_string())?
            .as_nanos();
        let seq = WS_SEQ.fetch_add(1, Ordering::Relaxed);
        let root = env::temp_dir().join(format!("gf-crucible-{tag}-{nanos}-{seq}"));
        fs::create_dir_all(&root)
            .map_err(|e| format!("create temp ws `{}`: {e}", root.display()))?;
        Ok(Self(root))
    }

    pub fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for TempWorkspace {
    fn drop(&mut self) {
        drop(fs::remove_dir_all(&self.0));
    }
}

/// Result of probing required external toolchains.
pub enum ProbeOutcome {
    Ready(BTreeMap<String, PathBuf>),
    Skipped,
}

fn find_in_path(bin: &str) -> Option<PathBuf> {
    let paths = env::var_os("PATH")?;
    for dir in env::split_paths(&paths) {
        if dir.to_string_lossy().contains("mise/shims") {
            continue;
        }
        let cand = dir.join(bin);
        if cand.is_file() {
            return Some(cand);
        }
    }
    None
}

fn find_via_mise(bin: &str) -> Option<PathBuf> {
    let out = Command::new("mise").args(["which", bin]).output().ok()?;
    if !out.status.success() {
        return None;
    }
    let raw = String::from_utf8_lossy(&out.stdout).trim().to_owned();
    let path = PathBuf::from(raw);
    path.is_file().then_some(path)
}

/// Probes every required binary via `PATH` and `mise which`.
/// Fails immediately when `GARDE_E2E_REQUIRE_ALL=1`; otherwise logs a clean `SKIP`.
pub fn probe_tools(required: &[&str]) -> Result<ProbeOutcome, String> {
    let strict = env::var("GARDE_E2E_REQUIRE_ALL").as_deref() == Ok("1");
    let mut found = BTreeMap::new();
    let mut missing = Vec::new();
    for &bin in required {
        if let Some(p) = find_in_path(bin).or_else(|| find_via_mise(bin)) {
            found.insert(String::from(bin), p);
        } else {
            missing.push(bin);
        }
    }
    if missing.is_empty() {
        return Ok(ProbeOutcome::Ready(found));
    }
    let joined = missing.join(", ");
    if strict {
        return Err(format!(
            "GARDE_E2E_REQUIRE_ALL=1: missing tool(s): {joined}"
        ));
    }
    let msg = format!("[SKIP real-e2e] missing toolchain(s): {joined}\n");
    if env::var("GARDE_E2E_QUIET").is_err() {
        drop(std::io::stderr().write_all(msg.as_bytes()));
    }
    Ok(ProbeOutcome::Skipped)
}

fn build_garde_binary() -> Result<PathBuf, String> {
    if let Some(p) = env::var_os("GARDE_E2E_BIN")
        .map(PathBuf::from)
        .filter(|p| p.is_file())
    {
        return Ok(p);
    }
    let ws_root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(Path::parent)
        .ok_or_else(|| String::from("cannot resolve workspace root"))?;
    let bin_name = if cfg!(windows) { "garde.exe" } else { "garde" };
    let target_bin = ws_root.join("target").join("debug").join(bin_name);
    if !target_bin.is_file() {
        let st = Command::new("cargo")
            .args(["build", "-p", "gf-cli", "--bin", "garde"])
            .current_dir(ws_root)
            .status()
            .map_err(|e| format!("cargo build garde failed: {e}"))?;
        if !st.success() {
            return Err(format!("cargo build garde exited with {st}"));
        }
    }
    Ok(target_bin)
}

pub fn garde_bin() -> Result<&'static Path, String> {
    if let Some(p) = GARDE_BIN.get() {
        return Ok(p.as_path());
    }
    drop(GARDE_BIN.set(build_garde_binary()?));
    GARDE_BIN
        .get()
        .map(PathBuf::as_path)
        .ok_or_else(|| String::from("GARDE_BIN init race"))
}

#[test]
fn probe_tools_skips_nonexistent_binary_when_soft() -> Result<(), String> {
    if env::var("GARDE_E2E_REQUIRE_ALL").as_deref() == Ok("1") {
        return Ok(());
    }
    let outcome = probe_tools(&["garde-fou-nonexistent-bin-99999"])?;
    assert!(matches!(outcome, ProbeOutcome::Skipped));
    Ok(())
}
