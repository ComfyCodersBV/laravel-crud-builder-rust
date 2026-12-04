use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

use laravel::Application;
use laravel::testing::MakesConsoleRequests;
use tranquil_tools_crud_builder::InstallCrudBuilder;

static PROJECTS: AtomicUsize = AtomicUsize::new(0);

const COMMAND: &str = "crud-builder:install";
const VITE_CONFIG: &str = "import vue from '@vitejs/plugin-vue';\nimport { defineConfig } from 'vite';\n\nexport default defineConfig({\n    plugins: [vue()],\n});\n";
const TS_CONFIG: &str = "{\n    \"compilerOptions\": {\n        \"paths\": {\n            \"@/*\": [\"./resources/js/*\"]\n        }\n    }\n}\n";
const APP_CSS: &str = "@import 'tailwindcss';\n\n@source '../views';\n";
const APP_ENTRY: &str = "void createInertiaApp({\n    layout: () => AppLayout,\n});\n";
const SIBLING_VITE_CONFIG: &str = "import path from 'node:path';\nimport { defineConfig } from 'vite';\n\nexport default defineConfig({\n    resolve: {\n        alias: {\n            '@form-builder': path.resolve(import.meta.dirname, '../laravel-vue-form-builder/resources/js'),\n            '@table-builder': path.resolve(import.meta.dirname, '../laravel-vue-table-builder/resources/js'),\n        },\n    },\n});\n";
const BUILDER_PACKAGES_WARNING: &str = "The builder aliases resolve to node_modules, but @tranquil-tools/laravel-vue-form-builder and @tranquil-tools/laravel-vue-table-builder are not in package.json. Run `npm install github:ComfyCodersBV/laravel-vue-form-builder github:ComfyCodersBV/laravel-vue-table-builder`.";
const SHARED_PAGES_HINT: &str = "To use shared Crud/ pages copy resources/js/pages/Crud of tranquil-tools/laravel-vue-crud-builder to resources/js/pages/Crud";

fn project_app() -> Application {
    let path = std::env::temp_dir().join(format!(
        "crud-builder-install-{}-{}",
        std::process::id(),
        PROJECTS.fetch_add(1, Ordering::SeqCst)
    ));
    let _ = fs::remove_dir_all(&path);

    fs::create_dir_all(&path).unwrap();

    Application::configure()
        .for_testing(&path)
        .with_env("APP_URL", "http://localhost")
        .with_commands(|commands, _| {
            commands.add::<InstallCrudBuilder>();
        })
        .create()
}

struct Project {
    path: PathBuf,
}

impl Project {
    fn current() -> Self {
        Self {
            path: laravel::config().app.base_path.clone(),
        }
    }

    fn read(&self, file: &str) -> String {
        fs::read_to_string(self.path.join(file)).unwrap_or_else(|error| panic!("{file}: {error}"))
    }

    fn write(&self, file: &str, contents: &str) -> &Self {
        let path = self.path.join(file);

        fs::create_dir_all(path.parent().unwrap_or(Path::new("."))).unwrap();
        fs::write(path, contents).unwrap();

        self
    }
}

impl Drop for Project {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

const FILES: [&str; 5] = [
    "package.json",
    "vite.config.ts",
    "tsconfig.json",
    "resources/css/app.css",
    "resources/js/app.ts",
];

#[laravel::test(app = project_app)]
async fn it_points_a_fresh_app_at_node_modules_and_changes_nothing_on_a_second_run(
    app: Application,
) {
    let project = Project::current();

    project
        .write(
            "package.json",
            r#"{"dependencies": {"@lucide/vue": "^1.0"}}"#,
        )
        .write("vite.config.ts", VITE_CONFIG)
        .write("tsconfig.json", TS_CONFIG)
        .write("resources/css/app.css", APP_CSS)
        .write("resources/js/app.ts", APP_ENTRY);

    app.command(COMMAND)
        .await
        .assert_successful()
        .assert_error_output_contains("Vite aliases added to vite.config.ts: @form-builder, @table-builder.")
        .assert_error_output_contains(BUILDER_PACKAGES_WARNING)
        .assert_error_output_contains("tsconfig.json paths added: @form-builder/types/*, @form-builder/composables/*, @table-builder/types/*, @table-builder/composables/*.")
        .assert_error_output_contains("Keeping the layout setup in app.ts; CRUD pages get the layout it assigns.")
        .assert_error_output_contains("CRUD Builder installed successfully.")
        .assert_error_output_contains(SHARED_PAGES_HINT);

    assert!(project.read("vite.config.ts").contains(
        "            '@form-builder': fileURLToPath(\n                new URL(\n                    './node_modules/@tranquil-tools/laravel-vue-form-builder/resources/js',\n                    import.meta.url,\n                ),\n            ),\n"
    ));
    assert!(project.read("tsconfig.json").contains(
        "\"@table-builder/composables/*\": [\n                \"./node_modules/@tranquil-tools/laravel-vue-table-builder/resources/js/composables/*\"\n            ]"
    ));
    assert_eq!(
        project.read("resources/css/app.css"),
        "@import 'tailwindcss';\n\n@source '../views';\n@source '../../node_modules/@tranquil-tools/laravel-vue-form-builder/resources/js/**/*.vue';\n@source '../../node_modules/@tranquil-tools/laravel-vue-table-builder/resources/js/**/*.vue';\n"
    );

    let after_first_run: Vec<String> = FILES.iter().map(|file| project.read(file)).collect();

    app.command(COMMAND)
        .await
        .assert_successful()
        .assert_error_output_contains("vite.config.ts already has the Vite aliases.")
        .assert_error_output_contains("tsconfig.json already has the builder paths.")
        .assert_error_output_contains("app.css already has @source for laravel-vue-table-builder.")
        .assert_error_output_contains(BUILDER_PACKAGES_WARNING);

    for (file, contents) in FILES.iter().zip(after_first_run) {
        assert_eq!(project.read(file), contents, "{file}");
    }
}

#[laravel::test(app = project_app)]
async fn it_succeeds_with_a_warning_for_each_file_it_cannot_find_or_patch(app: Application) {
    app.command(COMMAND)
        .await
        .assert_successful()
        .assert_error_output_contains(
            "No vite config (vite.config.ts|js|mjs|mts) found - skipping Vite alias setup.",
        )
        .assert_error_output_contains("resources/css/app.css not found - skipping @source setup.")
        .assert_error_output_contains("Could not find the Inertia entry file.")
        .assert_error_output_missing("tsconfig.json")
        .assert_error_output_missing("npm install")
        .assert_error_output_contains("CRUD Builder installed successfully.");

    let project = Project::current();

    project
        .write("vite.config.ts", "export default {\n    plugins: [],\n};\n")
        .write("tsconfig.json", "{\n    \"include\": []\n}\n");

    app.command(COMMAND)
        .await
        .assert_successful()
        .assert_error_output_contains(
            "Could not auto-inject Vite aliases into vite.config.ts. Add them manually (see docs).",
        )
        .assert_error_output_contains(
            "Could not add the builder paths to tsconfig.json. Add them manually (see docs).",
        )
        .assert_error_output_missing("The builder aliases resolve to node_modules");

    assert_eq!(
        project.read("vite.config.ts"),
        "export default {\n    plugins: [],\n};\n"
    );
    assert_eq!(project.read("tsconfig.json"), "{\n    \"include\": []\n}\n");
}

#[laravel::test(app = project_app)]
async fn it_keeps_aliases_to_sibling_checkouts_and_asks_for_no_npm_package(app: Application) {
    let project = Project::current();

    project
        .write(
            "package.json",
            r#"{"devDependencies": {"@lucide/vue": "^1.0"}}"#,
        )
        .write("vite.config.ts", SIBLING_VITE_CONFIG)
        .write("resources/js/Pages/Crud/Index.vue", "<template />\n");

    app.command(COMMAND)
        .await
        .assert_successful()
        .assert_error_output_contains("vite.config.ts already has the Vite aliases.")
        .assert_error_output_missing("npm install")
        .assert_error_output_missing("__dirname")
        .assert_error_output_missing("To use shared Crud/ pages");

    assert_eq!(project.read("vite.config.ts"), SIBLING_VITE_CONFIG);
}

#[laravel::test(app = project_app)]
async fn it_asks_only_for_the_builder_packages_that_are_not_installed(app: Application) {
    let project = Project::current();

    project
        .write(
            "package.json",
            r#"{"dependencies": {"@lucide/vue": "^1.0", "@tranquil-tools/laravel-vue-form-builder": "github:ComfyCodersBV/laravel-vue-form-builder"}}"#,
        )
        .write("vite.config.ts", VITE_CONFIG);

    app.command(COMMAND)
        .await
        .assert_successful()
        .assert_error_output_contains("The builder aliases resolve to node_modules, but @tranquil-tools/laravel-vue-table-builder is not in package.json. Run `npm install github:ComfyCodersBV/laravel-vue-table-builder`.")
        .assert_error_output_missing("npm install github:ComfyCodersBV/laravel-vue-form-builder");
}
