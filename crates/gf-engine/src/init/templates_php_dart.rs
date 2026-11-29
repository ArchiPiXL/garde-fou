//! Starter project templates for `garde init --lang php` (Symfony/Composer/PHPStan/PHPUnit)
//! and `--lang dart` (Dart 3 & Flutter 3 Material 3 + `gen-l10n`).

use gf_core::{FrameworkId, LanguageId, ProjectContext};

const PHP_PHPSTAN: &str = "parameters:\n  level: 8\n  paths:\n    - src\n    - tests\n";
const PHP_PHPUNIT: &str = "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<phpunit bootstrap=\"vendor/autoload.php\" colors=\"true\">\n  <testsuites>\n    <testsuite name=\"App\">\n      <directory>tests</directory>\n    </testsuite>\n  </testsuites>\n</phpunit>\n";
const PHP_APP: &str = "<?php\n\ndeclare(strict_types=1);\n\nnamespace App;\n\nfinal class MathOps\n{\n    public static function sum(int $a, int $b): int\n    {\n        return $a + $b;\n    }\n}\n";
const PHP_TEST: &str = "<?php\n\ndeclare(strict_types=1);\n\nnamespace App\\Tests;\n\nuse App\\MathOps;\nuse PHPUnit\\Framework\\TestCase;\n\nfinal class MathOpsTest extends TestCase\n{\n    public function testSum(): void\n    {\n        self::assertSame(5, MathOps::sum(2, 3));\n    }\n}\n";

const DART_ANALYSIS: &str = "---\ninclude: package:lints/recommended.yaml\nanalyzer:\n  language:\n    strict-casts: true\n    strict-raw-types: true\n";
const DART_APP: &str = "/// Returns the sum of [a] and [b].\nint sum(int a, int b) => a + b;\n";

fn render_dart_test(pkg_snake: &str) -> String {
    format!(
        "import 'package:{pkg_snake}/app.dart';\nimport 'package:test/test.dart';\n\nvoid main() {{\n  test('sum adds two integers', () {{\n    expect(sum(2, 3), equals(5));\n  }});\n}}\n"
    )
}

fn render_flutter_test(pkg_snake: &str) -> String {
    format!(
        "import 'package:{pkg_snake}/main.dart';\nimport 'package:flutter_test/flutter_test.dart';\n\nvoid main() {{\n  testWidgets('renders Garde-fou shell', (tester) async {{\n    await tester.pumpWidget(const GardeApp());\n    expect(find.text('Garde-fou'), findsOneWidget);\n  }});\n}}\n"
    )
}

const FLUTTER_ANALYSIS: &str = "---\ninclude: package:flutter_lints/flutter.yaml\nanalyzer:\n  language:\n    strict-casts: true\n    strict-raw-types: true\n";
const FLUTTER_L10N: &str = "---\narb-dir: lib/l10n\ntemplate-arb-file: app_en.arb\noutput-localization-file: app_localizations.dart\n";
const FLUTTER_ARB_EN: &str = "{\n  \"@@locale\": \"en\",\n  \"appTitle\": \"Garde-fou App\"\n}\n";
const FLUTTER_THEME: &str = "import 'package:flutter/material.dart';\n\nThemeData buildAppTheme() {\n  return ThemeData(\n    useMaterial3: true,\n    colorScheme: ColorScheme.fromSeed(seedColor: Colors.indigo),\n  );\n}\n";
const FLUTTER_MAIN: &str = "import 'package:flutter/material.dart';\n\nimport 'theme/app_theme.dart';\n\nvoid main() => runApp(const GardeApp());\n\nclass GardeApp extends StatelessWidget {\n  const GardeApp({super.key});\n\n  @override\n  Widget build(BuildContext context) {\n    return MaterialApp(\n      theme: buildAppTheme(),\n      home: const Scaffold(body: Center(child: Text('Garde-fou'))),\n    );\n  }\n}\n";

fn render_composer_json(project_name: &str) -> String {
    format!(
        "{{\n  \"name\": \"example/{project_name}\",\n  \"description\": \"Garde-fou PHP application\",\n  \"type\": \"project\",\n  \"license\": \"MIT\",\n  \"require\": {{\n    \"php\": \">=8.3\"\n  }},\n  \"require-dev\": {{\n    \"phpstan/phpstan\": \"^2.0\",\n    \"phpunit/phpunit\": \"^11.0\"\n  }},\n  \"autoload\": {{\n    \"psr-4\": {{\n      \"App\\\\\": \"src/\"\n    }}\n  }},\n  \"autoload-dev\": {{\n    \"psr-4\": {{\n      \"App\\\\Tests\\\\\": \"tests/\"\n    }}\n  }}\n}}\n"
    )
}

fn render_dart_pubspec(pkg_snake: &str) -> String {
    format!(
        "---\nname: {pkg_snake}\ndescription: Garde-fou Dart package\nversion: 0.1.0\nenvironment:\n  sdk: '>=3.0.0 <4.0.0'\ndev_dependencies:\n  lints: ^5.0.0\n  test: ^1.25.0\n"
    )
}

fn render_flutter_pubspec(pkg_snake: &str) -> String {
    format!(
        "---\nname: {pkg_snake}\ndescription: Garde-fou Flutter application\npublish_to: none\nversion: 0.1.0\nenvironment:\n  sdk: '>=3.0.0 <4.0.0'\ndependencies:\n  flutter:\n    sdk: flutter\n  flutter_localizations:\n    sdk: flutter\ndev_dependencies:\n  flutter_lints: ^5.0.0\n  flutter_test:\n    sdk: flutter\nflutter:\n  generate: true\n  uses-material-design: true\n"
    )
}

fn push_php_templates(project_name: &str, files: &mut Vec<(String, String)>) {
    files.extend([
        (
            String::from("composer.json"),
            render_composer_json(project_name),
        ),
        (String::from("phpstan.neon"), String::from(PHP_PHPSTAN)),
        (String::from("phpunit.xml.dist"), String::from(PHP_PHPUNIT)),
        (String::from("src/MathOps.php"), String::from(PHP_APP)),
        (
            String::from("tests/MathOpsTest.php"),
            String::from(PHP_TEST),
        ),
    ]);
}

fn push_dart_templates(pkg_snake: &str, is_flutter: bool, files: &mut Vec<(String, String)>) {
    if is_flutter {
        files.extend([
            (
                String::from("pubspec.yaml"),
                render_flutter_pubspec(pkg_snake),
            ),
            (
                String::from("analysis_options.yaml"),
                String::from(FLUTTER_ANALYSIS),
            ),
            (String::from("l10n.yaml"), String::from(FLUTTER_L10N)),
            (
                String::from("lib/l10n/app_en.arb"),
                String::from(FLUTTER_ARB_EN),
            ),
            (
                String::from("lib/theme/app_theme.dart"),
                String::from(FLUTTER_THEME),
            ),
            (String::from("lib/main.dart"), String::from(FLUTTER_MAIN)),
            (
                String::from("test/widget_test.dart"),
                render_flutter_test(pkg_snake),
            ),
        ]);
    } else {
        files.extend([
            (String::from("pubspec.yaml"), render_dart_pubspec(pkg_snake)),
            (
                String::from("analysis_options.yaml"),
                String::from(DART_ANALYSIS),
            ),
            (String::from("lib/app.dart"), String::from(DART_APP)),
            (
                String::from("test/app_test.dart"),
                render_dart_test(pkg_snake),
            ),
        ]);
    }
}

/// Appends PHP (Composer/PHPStan/PHPUnit) and Dart/Flutter starter files when active in `ctx`.
pub fn push_php_and_dart_templates(
    project_name: &str,
    pkg_snake: &str,
    ctx: &ProjectContext,
    files: &mut Vec<(String, String)>,
) {
    if ctx.languages.contains(&LanguageId::Php) {
        push_php_templates(project_name, files);
    }
    if ctx.languages.contains(&LanguageId::Dart) {
        push_dart_templates(
            pkg_snake,
            ctx.frameworks.contains(&FrameworkId::Flutter),
            files,
        );
    }
}
