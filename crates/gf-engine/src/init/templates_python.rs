//! Modern `uv` + `ruff` + `mypy --strict` + `pytest` Python scaffolding templates.

use gf_core::{FrameworkId, ProjectContext};

fn py_dependencies(ctx: &ProjectContext) -> String {
    let mut deps = Vec::new();
    for (fw, pkg) in [
        (FrameworkId::FastApi, "\"fastapi>=0.115.0\""),
        (FrameworkId::Django, "\"django>=5.2.0\""),
        (FrameworkId::NiceGui, "\"nicegui>=2.10.0\""),
        (FrameworkId::PyTorch, "\"torch>=2.5.0\""),
        (FrameworkId::TensorFlow, "\"keras>=3.8.0\""),
        (FrameworkId::LangChain, "\"langgraph>=0.3.0\""),
    ] {
        if ctx.frameworks.contains(&fw) {
            deps.push(pkg);
        }
    }
    format!("[{}]", deps.join(", "))
}

fn django_mypy_section(pkg_snake: &str, is_dj: bool) -> String {
    if is_dj {
        format!(
            "plugins = [\"mypy_django_plugin.main\"]\n\n\
             [tool.django-stubs]\n\
             django_settings_module = \"{pkg_snake}.settings\"\n"
        )
    } else {
        String::new()
    }
}

fn pyproject_toml(project_kebab: &str, pkg_snake: &str, ctx: &ProjectContext) -> String {
    let deps = py_dependencies(ctx);
    let is_dj = ctx.frameworks.contains(&FrameworkId::Django);
    let dev_deps = if is_dj {
        "[\"django-stubs>=5.1.0\", \"mypy>=1.14.0\", \"pytest>=8.3.0\", \"ruff>=0.9.0\"]"
    } else {
        "[\"mypy>=1.14.0\", \"pytest>=8.3.0\", \"ruff>=0.9.0\"]"
    };
    let ruff_extra = if is_dj { ", \"DJ\"" } else { "" };
    let mypy_plugins = django_mypy_section(pkg_snake, is_dj);
    format!(
        "[project]\nname = \"{project_kebab}\"\nversion = \"0.1.0\"\n\
         requires-python = \">=3.12\"\ndependencies = {deps}\n\n\
         [dependency-groups]\ndev = {dev_deps}\n\n\
         [build-system]\nrequires = [\"hatchling\"]\nbuild-backend = \"hatchling.build\"\n\n\
         [tool.hatch.build.targets.wheel]\npackages = [\"src/{pkg_snake}\"]\n\n\
         [tool.ruff]\nline-length = 100\ntarget-version = \"py312\"\n\n\
         [tool.ruff.lint]\nselect = [\"E\", \"F\", \"I\", \"B\", \"UP\", \"SIM\", \"ANN\", \"S\", \"T20\"{ruff_extra}]\n\n\
         [tool.ruff.lint.per-file-ignores]\n\"tests/**\" = [\"S101\"]\n\n\
         [tool.mypy]\npython_version = \"3.12\"\nmypy_path = \"src\"\nstrict = true\n\
         {mypy_plugins}\n\
         [tool.pytest.ini_options]\ntestpaths = [\"tests\"]\npythonpath = [\"src\"]\n\
         addopts = [\"--strict-markers\", \"--strict-config\"]\n"
    )
}

fn fastapi_main_py(project_kebab: &str, pkg_snake: &str) -> String {
    format!(
        "\"\"\"ASGI entrypoint for `{project_kebab}`.\"\"\"\n\
         \n\
         from {pkg_snake}.core import build_health_status\n\
         \n\
         \n\
         def healthcheck() -> dict[str, str]:\n\
         \x20   return build_health_status(\"{project_kebab}\")\n"
    )
}

fn django_views_py(project_kebab: &str, pkg_snake: &str) -> String {
    format!(
        "\"\"\"Django HTTP view handlers for `{project_kebab}`.\"\"\"\n\
         \n\
         from {pkg_snake}.core import build_health_status\n\
         \n\
         \n\
         def status_view() -> dict[str, str]:\n\
         \x20   return build_health_status(\"{project_kebab}\")\n"
    )
}

fn base_python_package_files(project_kebab: &str, pkg_snake: &str) -> [(String, String); 3] {
    let init_py = format!(
        "\"\"\"Top-level package for `{pkg_snake}`.\"\"\"\n\
         \n\
         from .core import build_health_status\n\
         \n\
         __all__ = [\"build_health_status\"]\n"
    );
    let core_py = String::from(
        "\"\"\"Pure domain logic.\"\"\"\n\
         \n\
         \n\
         def build_health_status(service_name: str) -> dict[str, str]:\n\
         \x20   clean = service_name.strip() or \"service\"\n\
         \x20   return {\"service\": clean, \"status\": \"ok\"}\n",
    );
    let test_py = format!(
        "\"\"\"Unit tests for `{pkg_snake}`.\"\"\"\n\
         \n\
         from {pkg_snake}.core import build_health_status\n\
         \n\
         \n\
         def test_build_health_status() -> None:\n\
         \x20   payload = build_health_status(\"{project_kebab}\")\n\
         \x20   assert payload == {{\"service\": \"{project_kebab}\", \"status\": \"ok\"}}\n"
    );
    [
        (format!("src/{pkg_snake}/__init__.py"), init_py),
        (format!("src/{pkg_snake}/core.py"), core_py),
        (String::from("tests/test_core.py"), test_py),
    ]
}

fn django_project_files(project_kebab: &str, pkg_snake: &str) -> [(String, String); 4] {
    let manage_py = format!(
        "\"\"\"Django CLI entrypoint for `{project_kebab}`.\"\"\"\n\n\
         import os\n\
         import sys\n\n\
         from django.core.management import execute_from_command_line\n\n\n\
         def main() -> None:\n\
         \x20   os.environ.setdefault(\n\
         \x20       \"DJANGO_SETTINGS_MODULE\",\n\
         \x20       \"{pkg_snake}.settings\",\n\
         \x20   )\n\
         \x20   execute_from_command_line(sys.argv)\n\n\n\
         if __name__ == \"__main__\":\n\
         \x20   main()\n"
    );
    let settings_py = format!(
        "\"\"\"Django settings for `{project_kebab}`.\"\"\"\n\n\
         import os\n\n\
         SECRET_KEY: str = os.environ.get(\"DJANGO_SECRET_KEY\") or \"dev-only-change-in-production\"\n\
         DEBUG: bool = False\n\
         ALLOWED_HOSTS: list[str] = [\"localhost\", \"127.0.0.1\"]\n\
         INSTALLED_APPS: list[str] = [\"django.contrib.contenttypes\", \"django.contrib.auth\"]\n\
         ROOT_URLCONF: str = \"{pkg_snake}.urls\"\n\
         DEFAULT_AUTO_FIELD: str = \"django.db.models.BigAutoField\"\n\
         DATABASES: dict[str, dict[str, str]] = {{\n\
         \x20   \"default\": {{\"ENGINE\": \"django.db.backends.sqlite3\", \"NAME\": \":memory:\"}}\n\
         }}\n"
    );
    let urls_py = String::from(
        "\"\"\"URL routing table.\"\"\"\n\n\
         from django.urls import URLPattern\n\n\
         urlpatterns: list[URLPattern] = []\n",
    );
    [
        (String::from("manage.py"), manage_py),
        (format!("src/{pkg_snake}/settings.py"), settings_py),
        (format!("src/{pkg_snake}/urls.py"), urls_py),
        (
            format!("src/{pkg_snake}/views.py"),
            django_views_py(project_kebab, pkg_snake),
        ),
    ]
}

/// Generates non-destructive Python starter files `(relative_path, contents)`.
pub fn python_files(
    project_kebab: &str,
    pkg_snake: &str,
    ctx: &ProjectContext,
) -> Vec<(String, String)> {
    let mut files = vec![(
        String::from("pyproject.toml"),
        pyproject_toml(project_kebab, pkg_snake, ctx),
    )];
    files.extend(base_python_package_files(project_kebab, pkg_snake));

    if ctx.frameworks.contains(&FrameworkId::FastApi) {
        files.push((
            String::from("app/main.py"),
            fastapi_main_py(project_kebab, pkg_snake),
        ));
    }
    if ctx.frameworks.contains(&FrameworkId::Django) {
        files.extend(django_project_files(project_kebab, pkg_snake));
    }
    if ctx.frameworks.contains(&FrameworkId::NiceGui) {
        files.push((
            String::from("src/main.py"),
            format!(
                "\"\"\"NiceGUI entrypoint for `{project_kebab}`.\"\"\"\n\n\
                 import os\n\n\
                 from {pkg_snake}.core import build_health_status\n\n\n\
                 def render_status() -> dict[str, str]:\n\
                 \x20   secret = os.environ.get(\"NICEGUI_STORAGE_SECRET\", \"\")\n\
                 \x20   payload = build_health_status(secret or \"{project_kebab}\")\n\
                 \x20   return {{\"logo\": \"assets/logo.svg\", **payload}}\n"
            ),
        ));
    }
    files
}
