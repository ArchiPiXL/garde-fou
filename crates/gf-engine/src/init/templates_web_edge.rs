//! React Router v7, Drizzle, Wrangler, Panda CSS, and TypeScript `package.json` helpers.

use gf_core::{FeatureId, FrameworkId, LanguageId, ProjectContext};

const PANDA_CONFIG_TS: &str = "export default {\n  preflight: true,\n  strictTokens: true,\n  strictPropertyValues: true,\n  include: [\"./src/**/*.{ts,tsx}\"],\n  outdir: \"styled-system\",\n};\n";
const DRIZZLE_CONFIG_TS: &str = "export default {\n  dialect: \"sqlite\",\n  schema: \"./src/index.ts\",\n  out: \"./migrations\",\n};\n";
const MIGRATION_INIT_SQL: &str = "CREATE TABLE IF NOT EXISTS app_items (\n  id INTEGER PRIMARY KEY NOT NULL,\n  title TEXT NOT NULL\n);\n";

const RR_CONFIG_TS: &str = "\
import type { Config } from \"@react-router/dev/config\";

export default {
  ssr: false,
} satisfies Config;
";

const RR_VITE_CONFIG_TS: &str = "\
import { reactRouter } from \"@react-router/dev/vite\";
import { defineConfig } from \"vite\";

export default defineConfig({
  plugins: [reactRouter()],
});
";

const RR_ROUTES_TS: &str = "\
import { type RouteConfig, index } from \"@react-router/dev/routes\";

export default [index(\"routes/home.tsx\")] satisfies RouteConfig;
";

const RR_ROOT_TSX: &str = "\
import type { ReactNode } from \"react\";
import { Links, Meta, Outlet, Scripts, ScrollRestoration } from \"react-router\";

export function Layout({ children }: { readonly children: ReactNode }) {
  return (
    <html lang=\"en\">
      <head>
        <meta charSet=\"utf-8\" />
        <meta name=\"viewport\" content=\"width=device-width, initial-scale=1\" />
        <Meta />
        <Links />
      </head>
      <body>
        {children}
        <ScrollRestoration />
        <Scripts />
      </body>
    </html>
  );
}

export default function App() {
  return <Outlet />;
}

export function ErrorBoundary() {
  return <main />;
}
";

const RR_HOME_TSX: &str = "\
import { HomePage } from \"../../src/App\";

export default function HomeRoute() {
  return <HomePage />;
}
";

/// Builds the `devDependencies` JSON object for a TypeScript/Web `package.json`.
#[must_use]
pub fn dev_dependencies_block(ctx: &ProjectContext, uses_jsx: bool) -> String {
    let mut deps = Vec::new();
    if ctx.frameworks.contains(&FrameworkId::Astro) {
        deps.push("\"@astrojs/check\": \"^0.9.0\"");
    }
    if ctx.frameworks.contains(&FrameworkId::ReactRouter) {
        deps.push("\"@react-router/dev\": \"^7.2.0\"");
    }
    if ctx.frameworks.contains(&FrameworkId::CloudflareWorkers)
        || ctx.frameworks.contains(&FrameworkId::ReactRouter)
    {
        deps.push("\"@types/node\": \"^22.0.0\"");
    }
    if uses_jsx {
        deps.push("\"@types/react\": \"^19.0.0\"");
    }
    if ctx.frameworks.contains(&FrameworkId::ReactRouter) {
        deps.push("\"@types/react-dom\": \"^19.0.0\"");
    }
    if ctx.frameworks.contains(&FrameworkId::Drizzle) {
        deps.push("\"drizzle-kit\": \"^0.31.0\"");
    }
    deps.push("\"typescript\": \"^5.7.0\"");
    if ctx.frameworks.contains(&FrameworkId::ReactRouter) {
        deps.push("\"vite\": \"^6.0.0\"");
    }
    deps.push("\"vitest\": \"^4.0.0\"");
    if ctx.frameworks.contains(&FrameworkId::CloudflareWorkers) {
        deps.push("\"wrangler\": \"^4.0.0\"");
    }
    format!("{{\n    {}\n  }}", deps.join(",\n    "))
}

/// Builds the `scripts` JSON object for a TypeScript/Web `package.json`.
#[must_use]
pub fn scripts_block(ctx: &ProjectContext) -> &'static str {
    if ctx.frameworks.contains(&FrameworkId::ReactRouter) {
        "{\n    \"build\": \"react-router build\",\n    \"typecheck\": \"tsc --noEmit\",\n    \"test\": \"vitest run\"\n  }"
    } else if ctx.frameworks.contains(&FrameworkId::Astro) {
        "{\n    \"build\": \"astro build\",\n    \"typecheck\": \"tsc --noEmit\",\n    \"test\": \"vitest run\"\n  }"
    } else {
        "{\n    \"build\": \"tsc --noEmit\",\n    \"typecheck\": \"tsc --noEmit\",\n    \"test\": \"vitest run\"\n  }"
    }
}

/// Appends Panda, Wrangler, Drizzle, SQL migration, and React Router v7 files.
pub fn append_edge_and_framework_files(
    project_kebab: &str,
    ctx: &ProjectContext,
    files: &mut Vec<(String, String)>,
) {
    if ctx.features.contains(&FeatureId::PandaCss) {
        files.push((
            String::from("panda.config.ts"),
            String::from(PANDA_CONFIG_TS),
        ));
    }
    if ctx.frameworks.contains(&FrameworkId::CloudflareWorkers) {
        files.push((
            String::from("wrangler.toml"),
            format!(
                "name = \"{project_kebab}\"\nmain = \"src/index.ts\"\ncompatibility_date = \"2026-03-01\"\ncompatibility_flags = [\"nodejs_compat\"]\n"
            ),
        ));
    }
    if ctx.frameworks.contains(&FrameworkId::Drizzle) {
        files.push((
            String::from("drizzle.config.ts"),
            String::from(DRIZZLE_CONFIG_TS),
        ));
    }
    if ctx.languages.contains(&LanguageId::Sql) {
        files.push((
            String::from("migrations/0001_init.sql"),
            String::from(MIGRATION_INIT_SQL),
        ));
    }
    if ctx.frameworks.contains(&FrameworkId::ReactRouter) {
        files.extend([
            (
                String::from("react-router.config.ts"),
                String::from(RR_CONFIG_TS),
            ),
            (
                String::from("vite.config.ts"),
                String::from(RR_VITE_CONFIG_TS),
            ),
            (String::from("app/routes.ts"), String::from(RR_ROUTES_TS)),
            (String::from("app/root.tsx"), String::from(RR_ROOT_TSX)),
            (
                String::from("app/routes/home.tsx"),
                String::from(RR_HOME_TSX),
            ),
        ]);
    }
}
