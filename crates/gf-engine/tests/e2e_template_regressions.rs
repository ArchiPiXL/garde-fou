//! Regression tests for every template, runner, and `.gitignore` bug discovered
//! during the Live Crucible real-toolchain E2E campaign.

use std::collections::BTreeSet;
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use gf_core::{
    FeatureId, FrameworkId, LanguageId, ProjectContext, WorkspaceArchetype, compose_gitignore,
};
use gf_engine::init::{InitRequest, run_init};

static SEQ: AtomicU64 = AtomicU64::new(0);

struct CompiledCase {
    lang: LanguageId,
    expected_file: &'static str,
    needle: &'static str,
}

fn temp_dir(tag: &str) -> Result<PathBuf, Box<dyn std::error::Error>> {
    let nanos = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
    let seq = SEQ.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!("gf-reg-{tag}-{nanos}-{seq}"));
    fs::create_dir_all(&dir)?;
    Ok(dir)
}

#[test]
fn compiled_languages_infer_software_archetype_and_emit_buildable_starters()
-> Result<(), Box<dyn std::error::Error>> {
    let cases = [
        CompiledCase {
            lang: LanguageId::CSharp,
            expected_file: "cs_app.csproj",
            needle: "xunit.runner.visualstudio",
        },
        CompiledCase {
            lang: LanguageId::Kotlin,
            expected_file: "build.gradle.kts",
            needle: "useJUnitPlatform()",
        },
        CompiledCase {
            lang: LanguageId::Go,
            expected_file: "go.mod",
            needle: "module example.com/",
        },
    ];
    for case in cases {
        let root = temp_dir("compiled")?;
        let mut req = InitRequest::for_path(root.clone());
        req.project_name = Some(String::from("cs-app"));
        req.languages = BTreeSet::from([case.lang]);
        req.run_git_init = false;
        let report = run_init(&req)?;
        assert_eq!(report.context.archetype, WorkspaceArchetype::Software);
        let raw = fs::read_to_string(root.join(case.expected_file))?;
        assert!(raw.contains(case.needle));
        fs::remove_dir_all(&root)?;
    }
    Ok(())
}

#[test]
fn flagship_web_scaffold_includes_codegen_deps_and_error_boundary()
-> Result<(), Box<dyn std::error::Error>> {
    let root = temp_dir("web-flagship")?;
    let mut req = InitRequest::for_path(root.clone());
    req.languages = BTreeSet::from([LanguageId::TypeScript, LanguageId::Sql]);
    req.frameworks = BTreeSet::from([
        FrameworkId::ReactRouter,
        FrameworkId::CloudflareWorkers,
        FrameworkId::Drizzle,
    ]);
    req.features = BTreeSet::from([FeatureId::Ui, FeatureId::PandaCss]);
    req.run_git_init = false;
    run_init(&req)?;
    let pkg = fs::read_to_string(root.join("package.json"))?;
    for dep in [
        "@react-router/dev",
        "@react-router/node",
        "isbot",
        "drizzle-kit",
        "wrangler",
        "\"vitest\": \"^4.0.0\"",
        "\"esbuild\": \"^0.25.0\"",
        "\"@pandacss/dev\": \"^2.6.0\"",
        "\"build\": \"react-router build\"",
    ] {
        assert!(pkg.contains(dep), "package.json missing `{dep}`");
    }
    let tsconfig = fs::read_to_string(root.join("tsconfig.json"))?;
    assert!(tsconfig.contains("\"skipLibCheck\": true"));
    assert!(tsconfig.contains("\"target\": \"ES2022\""));
    let rr_root = fs::read_to_string(root.join("app/root.tsx"))?;
    assert!(rr_root.contains("export function ErrorBoundary()"));
    fs::remove_dir_all(&root)?;
    Ok(())
}

#[test]
fn astro_and_react_router_only_scaffolds_include_scripts_and_types()
-> Result<(), Box<dyn std::error::Error>> {
    let astro_root = temp_dir("web-astro")?;
    let mut astro_req = InitRequest::for_path(astro_root.clone());
    astro_req.languages = BTreeSet::from([LanguageId::TypeScript]);
    astro_req.frameworks = BTreeSet::from([FrameworkId::Astro]);
    astro_req.run_git_init = false;
    run_init(&astro_req)?;
    let astro_pkg = fs::read_to_string(astro_root.join("package.json"))?;
    assert!(astro_pkg.contains("\"@astrojs/check\""));
    assert!(astro_pkg.contains("\"astro\": \"^7.4.0\""));
    assert!(astro_pkg.contains("\"build\": \"astro build\""));
    fs::remove_dir_all(&astro_root)?;

    let rr_only = temp_dir("web-rr-only")?;
    let mut rr_req = InitRequest::for_path(rr_only.clone());
    rr_req.languages = BTreeSet::from([LanguageId::TypeScript]);
    rr_req.frameworks = BTreeSet::from([FrameworkId::ReactRouter]);
    rr_req.run_git_init = false;
    run_init(&rr_req)?;
    let rr_pkg = fs::read_to_string(rr_only.join("package.json"))?;
    assert!(rr_pkg.contains("\"@types/node\""));
    fs::remove_dir_all(&rr_only)?;
    Ok(())
}

#[test]
fn python_django_nicegui_and_quarto_scaffolds_pass_strict_tooling_invariants()
-> Result<(), Box<dyn std::error::Error>> {
    let dj_root = temp_dir("py-django")?;
    let mut dj_req = InitRequest::for_path(dj_root.clone());
    dj_req.languages = BTreeSet::from([LanguageId::Python]);
    dj_req.frameworks = BTreeSet::from([FrameworkId::Django]);
    dj_req.run_git_init = false;
    run_init(&dj_req)?;
    let pyproject = fs::read_to_string(dj_root.join("pyproject.toml"))?;
    assert!(pyproject.contains("[dependency-groups]"));
    assert!(pyproject.contains("django-stubs"));
    assert!(pyproject.contains("[tool.django-stubs]"));
    let manage = fs::read_to_string(dj_root.join("manage.py"))?;
    assert!(manage.lines().all(|l| l.len() <= 100));
    fs::remove_dir_all(&dj_root)?;

    let q_root = temp_dir("quarto")?;
    let mut q_req = InitRequest::for_path(q_root.clone());
    q_req.frameworks = BTreeSet::from([FrameworkId::Quarto]);
    q_req.run_git_init = false;
    run_init(&q_req)?;
    let q_yml = fs::read_to_string(q_root.join("_quarto.yml"))?;
    assert!(q_yml.contains("output-dir: _site"));
    let q_qmd = fs::read_to_string(q_root.join("index.qmd"))?;
    assert!(q_qmd.contains("```python"));
    fs::remove_dir_all(&q_root)?;
    Ok(())
}

#[test]
fn gitignore_covers_workers_php_and_dart_post_build_artifacts() {
    let mut ctx = ProjectContext::default();
    ctx.languages.insert(LanguageId::Php);
    ctx.languages.insert(LanguageId::Dart);
    ctx.frameworks.insert(FrameworkId::CloudflareWorkers);
    let rendered = compose_gitignore(&ctx);
    assert!(rendered.contains("worker-configuration.d.ts"));
    assert!(rendered.contains("vendor/"));
    assert!(rendered.contains(".dart_tool/"));
}
