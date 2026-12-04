mod app_css;
mod command;
mod ts_config;
mod vite_config;

use std::collections::BTreeSet;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use regex::Regex;

pub use command::InstallCrudBuilder;

const VITE_CONFIGS: [&str; 4] = [
    "vite.config.ts",
    "vite.config.js",
    "vite.config.mjs",
    "vite.config.mts",
];
const INERTIA_ENTRIES: [&str; 4] = [
    "resources/js/inertia.ts",
    "resources/js/inertia.js",
    "resources/js/app.ts",
    "resources/js/app.js",
];
const TS_CONFIG: &str = "tsconfig.json";
const APP_CSS: &str = "resources/css/app.css";
const PACKAGE_JSON: &str = "package.json";
const ICON_PACKAGE: &str = "@lucide/vue";
const NODE_MODULES: &str = "./node_modules";
const NPM_SCOPE: &str = "@tranquil-tools";
const GITHUB_ORGANISATION: &str = "ComfyCodersBV";
const FORM_BUILDER: &str = "laravel-vue-form-builder";
const TABLE_BUILDER: &str = "laravel-vue-table-builder";

static INERTIA_LAYOUT: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?-u:\b)layout[\t\n\x0B\x0C\r ]*:|\.layout[\t\n\x0B\x0C\r ]*\??=").unwrap()
});

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NpmPackage {
    pub name: String,
    pub install: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Frontend {
    pub aliases: Vec<(String, String)>,
    pub ts_paths: Vec<(String, String)>,
    pub sources: Vec<(String, String)>,
    pub packages: Vec<NpmPackage>,
    pub package_directory: String,
}

impl Frontend {
    pub fn node_modules() -> Self {
        let directory =
            |package: &str| format!("{NODE_MODULES}/{NPM_SCOPE}/{package}/resources/js");

        Self {
            aliases: vec![
                ("@form-builder".to_owned(), directory(FORM_BUILDER)),
                ("@table-builder".to_owned(), directory(TABLE_BUILDER)),
            ],
            ts_paths: [
                ("@form-builder", FORM_BUILDER, "types"),
                ("@form-builder", FORM_BUILDER, "composables"),
                ("@table-builder", TABLE_BUILDER, "types"),
                ("@table-builder", TABLE_BUILDER, "composables"),
            ]
            .into_iter()
            .map(|(alias, package, folder)| {
                (
                    format!("{alias}/{folder}/*"),
                    format!("{}/{folder}/*", directory(package)),
                )
            })
            .collect(),
            sources: [FORM_BUILDER, TABLE_BUILDER]
                .into_iter()
                .map(|package| {
                    (
                        package.to_owned(),
                        format!(
                            "@source '../../node_modules/{NPM_SCOPE}/{package}/resources/js/**/*.vue';"
                        ),
                    )
                })
                .collect(),
            packages: [FORM_BUILDER, TABLE_BUILDER]
                .into_iter()
                .map(|package| NpmPackage {
                    name: format!("{NPM_SCOPE}/{package}"),
                    install: format!("github:{GITHUB_ORGANISATION}/{package}"),
                })
                .collect(),
            package_directory: NODE_MODULES.to_owned(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MessageLevel {
    Info,
    Warning,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InstallMessage {
    pub level: MessageLevel,
    pub text: String,
}

pub fn install_frontend(base_path: &Path, frontend: &Frontend) -> io::Result<Vec<InstallMessage>> {
    let mut installer = Installer {
        base_path,
        frontend,
        messages: Vec::new(),
    };

    installer.install_aliases()?;
    installer.install_ts_paths()?;
    installer.update_app_css()?;
    installer.report_inertia_layout()?;

    Ok(installer.messages)
}

struct Installer<'a> {
    base_path: &'a Path,
    frontend: &'a Frontend,
    messages: Vec<InstallMessage>,
}

impl Installer<'_> {
    fn install_aliases(&mut self) -> io::Result<()> {
        let Some(path) = self.first_existing(&VITE_CONFIGS) else {
            self.warn(
                "No vite config (vite.config.ts|js|mjs|mts) found - skipping Vite alias setup.",
            );

            return Ok(());
        };

        let content = fs::read_to_string(&path)?;
        let file = file_name(&path);

        self.check_icon_package()?;
        self.warn_about_dirname(&content, &file);

        let missing: Vec<(String, String)> = self
            .frontend
            .aliases
            .iter()
            .filter(|(alias, _)| !vite_config::has_alias(&content, alias))
            .cloned()
            .collect();

        if missing.is_empty() {
            self.info(format!("{file} already has the Vite aliases."));

            return self.check_builder_packages(&content);
        }

        let Some(updated) = vite_config::add_aliases(&content, &missing) else {
            self.warn(format!(
                "Could not auto-inject Vite aliases into {file}. Add them manually (see docs)."
            ));

            return Ok(());
        };

        fs::write(&path, &updated)?;
        self.info(format!("Vite aliases added to {file}: {}.", keys(&missing)));

        self.check_builder_packages(&updated)
    }

    fn install_ts_paths(&mut self) -> io::Result<()> {
        let path = self.base_path.join(TS_CONFIG);

        if !path.exists() {
            return Ok(());
        }

        let content = fs::read_to_string(&path)?;
        let missing = ts_config::missing_paths(&content, &self.frontend.ts_paths);

        if missing.is_empty() {
            self.info("tsconfig.json already has the builder paths.");

            return Ok(());
        }

        let Some(updated) = ts_config::add_paths(&content, &missing) else {
            self.warn(
                "Could not add the builder paths to tsconfig.json. Add them manually (see docs).",
            );

            return Ok(());
        };

        fs::write(&path, updated)?;
        self.info(format!("tsconfig.json paths added: {}.", keys(&missing)));

        Ok(())
    }

    fn update_app_css(&mut self) -> io::Result<()> {
        let path = self.base_path.join(APP_CSS);

        if !path.exists() {
            self.warn("resources/css/app.css not found - skipping @source setup.");

            return Ok(());
        }

        let original = fs::read_to_string(&path)?;
        let mut content = original.clone();

        for (package, source) in &self.frontend.sources {
            if content.contains(package.as_str()) {
                self.info(format!("app.css already has @source for {package}."));

                continue;
            }

            content = app_css::insert_source(&content, source);
        }

        if content == original {
            return Ok(());
        }

        fs::write(&path, content)
    }

    fn report_inertia_layout(&mut self) -> io::Result<()> {
        let Some(path) = self.first_existing(&INERTIA_ENTRIES) else {
            self.warn("Could not find the Inertia entry file. CRUD pages render without a layout until you give them one (see docs).");

            return Ok(());
        };

        let file = file_name(&path);

        if INERTIA_LAYOUT.is_match(&fs::read_to_string(&path)?) {
            self.info(format!(
                "Keeping the layout setup in {file}; CRUD pages get the layout it assigns."
            ));

            return Ok(());
        }

        self.warn(format!(
            "No Inertia layout is configured in {file}. CRUD pages render without one until you add it, e.g. `layout: () => AppLayout` in createInertiaApp (see docs)."
        ));

        Ok(())
    }

    fn check_icon_package(&mut self) -> io::Result<()> {
        if self.npm_dependencies()?.contains(ICON_PACKAGE) {
            return Ok(());
        }

        self.warn(format!(
            "The builders import their icons from {ICON_PACKAGE}, which is not in package.json. Run `npm install {ICON_PACKAGE}`."
        ));

        Ok(())
    }

    fn check_builder_packages(&mut self, vite_config: &str) -> io::Result<()> {
        let dependencies = self.npm_dependencies()?;
        let missing: Vec<&NpmPackage> = self
            .frontend
            .packages
            .iter()
            .filter(|package| {
                vite_config.contains(&format!("node_modules/{}", package.name))
                    && !dependencies.contains(&package.name)
            })
            .collect();

        if missing.is_empty() {
            return Ok(());
        }

        let names: Vec<&str> = missing
            .iter()
            .map(|package| package.name.as_str())
            .collect();
        let installs: Vec<&str> = missing
            .iter()
            .map(|package| package.install.as_str())
            .collect();

        self.warn(format!(
            "The builder aliases resolve to node_modules, but {} not in package.json. Run `npm install {}`.",
            missing_subject(&names),
            installs.join(" ")
        ));

        Ok(())
    }

    fn warn_about_dirname(&mut self, content: &str, file: &str) {
        if !vite_config::resolves_aliases_with_dirname(content) {
            return;
        }

        self.warn(format!(
            "{file} resolves the builder aliases with __dirname, which ES module configs do not define. Switch them to fileURLToPath(new URL('{}/…', import.meta.url)) (see docs).",
            self.frontend.package_directory
        ));
    }

    fn npm_dependencies(&self) -> io::Result<BTreeSet<String>> {
        let path = self.base_path.join(PACKAGE_JSON);

        if !path.exists() {
            return Ok(BTreeSet::new());
        }

        let Ok(manifest) = serde_json::from_str::<serde_json::Value>(&fs::read_to_string(path)?)
        else {
            return Ok(BTreeSet::new());
        };

        Ok(["dependencies", "devDependencies"]
            .into_iter()
            .filter_map(|section| manifest.get(section)?.as_object())
            .flat_map(|dependencies| dependencies.keys().cloned())
            .collect())
    }

    fn first_existing(&self, candidates: &[&str]) -> Option<PathBuf> {
        candidates
            .iter()
            .map(|candidate| self.base_path.join(candidate))
            .find(|path| path.exists())
    }

    fn info(&mut self, text: impl Into<String>) {
        self.messages.push(InstallMessage {
            level: MessageLevel::Info,
            text: text.into(),
        });
    }

    fn warn(&mut self, text: impl Into<String>) {
        self.messages.push(InstallMessage {
            level: MessageLevel::Warning,
            text: text.into(),
        });
    }
}

fn file_name(path: &Path) -> String {
    path.file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default()
}

fn keys(entries: &[(String, String)]) -> String {
    entries
        .iter()
        .map(|(key, _)| key.as_str())
        .collect::<Vec<_>>()
        .join(", ")
}

fn missing_subject(names: &[&str]) -> String {
    if let [name] = names {
        return format!("{name} is");
    }

    format!("{} are", names.join(" and "))
}
