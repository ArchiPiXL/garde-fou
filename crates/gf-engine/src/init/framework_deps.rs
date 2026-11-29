//! Framework-to-language and feature implication table for `garde init`.

use std::path::Path;
use std::process::Command;

use gf_core::{FeatureId, FrameworkId, LanguageId, ProjectContext};

use crate::types::EngineError;

#[rustfmt::skip]
const fn implied_ext_lang_and_feat(fw: FrameworkId) -> Option<(LanguageId, Option<FeatureId>)> {
    match fw {
        FrameworkId::Symfony | FrameworkId::Doctrine => Some((LanguageId::Php, None)),
        FrameworkId::Flutter => Some((LanguageId::Dart, Some(FeatureId::Ui))),
        FrameworkId::MinecraftMod | FrameworkId::Kilt => Some((LanguageId::Kotlin, None)),
        FrameworkId::DataPack => Some((LanguageId::McFunction, None)),
        FrameworkId::Unity | FrameworkId::VrChat => Some((LanguageId::CSharp, None)),
        FrameworkId::UnityPackage => Some((LanguageId::ShaderLab, None)),
        _ => None,
    }
}

#[rustfmt::skip]
const fn implied_lang_and_feat(fw: FrameworkId) -> (LanguageId, Option<FeatureId>) {
    if let Some(pair) = implied_ext_lang_and_feat(fw) { return pair; }
    match fw {
        FrameworkId::CargoWorkspace => (LanguageId::Rust, None),
        FrameworkId::FastApi | FrameworkId::Django | FrameworkId::Jupyter => (LanguageId::Python, None),
        FrameworkId::NiceGui => (LanguageId::Python, Some(FeatureId::Ui)),
        FrameworkId::PyTorch | FrameworkId::TensorFlow | FrameworkId::LangChain => (LanguageId::Python, Some(FeatureId::AiMl)),
        FrameworkId::DockerCompose => (LanguageId::Yaml, Some(FeatureId::Docker)),
        FrameworkId::Quarto | FrameworkId::Obsidian => (LanguageId::Markdown, None),
        FrameworkId::PostgreSql | FrameworkId::MariaDb => (LanguageId::Sql, None),
        _ => (LanguageId::TypeScript, None),
    }
}

/// Inserts languages and features implied by declared frameworks into `ctx`.
#[rustfmt::skip]
pub fn apply_framework_implied_deps(ctx: &mut ProjectContext) {
    let snapshot: Vec<FrameworkId> = ctx.frameworks.iter().copied().collect();
    for fw in snapshot {
        let (lang, feat) = implied_lang_and_feat(fw);
        ctx.languages.insert(lang);
        if fw == FrameworkId::Quarto { ctx.languages.insert(LanguageId::Yaml); }
        if fw == FrameworkId::VrChat { ctx.frameworks.insert(FrameworkId::Unity); }
        if let Some(f) = feat { ctx.features.insert(f); }
    }
}

/// Runs `git init -b main` when `run_git_init` is true and `.git` does not yet exist.
pub fn ensure_git_repo(root: &Path, run_git_init: bool) -> Result<bool, EngineError> {
    if !run_git_init || root.join(".git").exists() {
        return Ok(false);
    }
    let out = Command::new("git")
        .args(["init", "-b", "main"])
        .current_dir(root)
        .output()?;
    if !out.status.success() {
        return Err(EngineError::GitCommand(
            String::from_utf8_lossy(&out.stderr).trim().to_string(),
        ));
    }
    Ok(true)
}
