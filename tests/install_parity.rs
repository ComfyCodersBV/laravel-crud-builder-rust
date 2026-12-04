use std::fs;
use std::path::PathBuf;

use serde_json::{Map, Value, json};
use tranquil_tools_crud_builder::{Frontend, MessageLevel, install_frontend};

const PHP_INSTALL: &str = include_str!("fixtures/php-install.json");
const CASES: &str = include_str!("fixtures/install-cases.json");
const PHP_INSTALL_FILE_VARIABLE: &str = "PHP_INSTALL_FILE";

fn php_fixtures() -> Vec<(String, Value)> {
    let mut fixtures = vec![(
        "tests/fixtures/php-install.json".to_owned(),
        serde_json::from_str(PHP_INSTALL).unwrap(),
    )];

    if let Some(path) = std::env::var_os(PHP_INSTALL_FILE_VARIABLE).filter(|path| !path.is_empty())
    {
        let contents = fs::read_to_string(&path).unwrap_or_else(|error| {
            panic!(
                "{PHP_INSTALL_FILE_VARIABLE} {} unreadable: {error}",
                path.display()
            )
        });

        fixtures.push((
            path.to_string_lossy().into_owned(),
            serde_json::from_str(&contents).unwrap(),
        ));
    }

    fixtures
}

fn pairs(object: &Value) -> Vec<(String, String)> {
    object
        .as_object()
        .unwrap()
        .iter()
        .map(|(key, value)| (key.clone(), value.as_str().unwrap().to_owned()))
        .collect()
}

fn php_frontend(php: &Value) -> Frontend {
    Frontend {
        aliases: pairs(&php["aliases"]),
        ts_paths: pairs(&php["ts_paths"]),
        sources: php["vendor_sources"]
            .as_array()
            .unwrap()
            .iter()
            .map(|package| {
                let package = package.as_str().unwrap();

                (
                    package.to_owned(),
                    format!(
                        "@source '../../vendor/tranquil-tools/{package}/resources/js/**/*.vue';"
                    ),
                )
            })
            .collect(),
        packages: Vec::new(),
        package_directory: "./vendor".to_owned(),
    }
}

struct Sandbox {
    path: PathBuf,
}

impl Sandbox {
    fn new(name: &str) -> Self {
        let path = std::env::temp_dir().join(format!(
            "crud-builder-install-parity-{}-{name}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&path);

        fs::create_dir_all(&path).unwrap();

        Self { path }
    }

    fn write(&self, files: &Map<String, Value>) {
        for (file, contents) in files {
            let path = self.path.join(file);

            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, contents.as_str().unwrap()).unwrap();
        }
    }

    fn read(&self, files: &Map<String, Value>) -> Value {
        files
            .keys()
            .map(|file| {
                (
                    file.clone(),
                    Value::String(fs::read_to_string(self.path.join(file)).unwrap()),
                )
            })
            .collect::<Map<String, Value>>()
            .into()
    }
}

impl Drop for Sandbox {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

#[test]
fn the_installer_patches_and_reports_like_php() {
    let cases: Map<String, Value> = serde_json::from_str(CASES).unwrap();
    let mut differences = Vec::new();
    let mut compared = 0;

    for (fixture, php) in php_fixtures() {
        let frontend = php_frontend(&php);

        for (name, files) in &cases {
            let files = files.as_object().unwrap();
            let expected = &php["cases"][name];
            let sandbox = Sandbox::new(name);

            sandbox.write(files);

            let messages: Vec<Value> = install_frontend(&sandbox.path, &frontend)
                .unwrap()
                .into_iter()
                .map(|message| {
                    let level = match message.level {
                        MessageLevel::Info => "info",
                        MessageLevel::Warning => "warning",
                    };

                    json!({"level": level, "text": message.text})
                })
                .collect();

            if Value::Array(messages.clone()) != expected["messages"] {
                differences.push(format!(
                    "{fixture} {name} messages:\nphp  {}\nrust {}",
                    expected["messages"],
                    Value::Array(messages)
                ));
            }

            let actual = sandbox.read(files);

            if actual != expected["files"] {
                differences.push(format!(
                    "{fixture} {name} files:\nphp  {}\nrust {actual}",
                    expected["files"]
                ));
            }

            compared += 1;
        }
    }

    assert!(compared >= 40);
    assert!(
        differences.is_empty(),
        "{} differences with PHP:\n{}",
        differences.len(),
        differences.join("\n")
    );
}
