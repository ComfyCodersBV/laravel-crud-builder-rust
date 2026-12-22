use serde_json::{Value, json};
use tranquil_tools_crud_builder::{Crud, ResourceNames, Stubs, translate, translations};

const PHP_CRUD: &str = include_str!("fixtures/php-crud.json");
const CONTROLLER_STUB: &str = include_str!("../resources/stubs/crud-controller.stub");
const PHP_CRUD_FILE_VARIABLE: &str = "PHP_CRUD_FILE";

fn php_fixtures() -> Vec<(String, Value)> {
    let mut fixtures = vec![(
        "tests/fixtures/php-crud.json".to_owned(),
        serde_json::from_str(PHP_CRUD).unwrap(),
    )];

    if let Some(path) = std::env::var_os(PHP_CRUD_FILE_VARIABLE).filter(|path| !path.is_empty()) {
        let contents = std::fs::read_to_string(&path).unwrap_or_else(|error| {
            panic!(
                "{PHP_CRUD_FILE_VARIABLE} {} unreadable: {error}",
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

#[test]
fn the_vue_pages_are_byte_identical_to_php() {
    let stubs = Stubs::default();
    let mut compared = 0;

    for (fixture, php) in php_fixtures() {
        for (name, pages) in php["pages"].as_object().unwrap() {
            let names = ResourceNames::parse(name).unwrap();
            let crud = Crud {
                names: &names,
                model: &names.resource,
                schema: None,
                shared_pages: false,
                destroy: true,
                editable_columns: &[],
                policy_module: "crate::policies",
            };

            for (page, contents) in crud.pages(&stubs) {
                assert_eq!(
                    contents,
                    pages[page].as_str().unwrap(),
                    "{fixture}: {page}.vue of {name}"
                );

                compared += 1;
            }
        }
    }

    assert!(compared >= 3);
}

#[test]
fn the_resource_names_match_php() {
    let mut differences = Vec::new();

    for (fixture, php) in php_fixtures() {
        for (name, expected) in php["naming"].as_object().unwrap() {
            let names = ResourceNames::parse(name).unwrap();
            let actual = json!({
                "resource": names.resource,
                "route_prefix": names.route_prefix,
                "index_page": names.page("Index", false),
                "title": names.title,
                "singular_title": names.singular_title,
            });

            if &actual != expected {
                differences.push(format!("{fixture} {name}: php {expected} != rust {actual}"));
            }
        }
    }

    assert!(
        differences.is_empty(),
        "{} differences with PHP:\n{}",
        differences.len(),
        differences.join("\n")
    );
}

#[test]
fn the_translations_match_php() {
    for (fixture, php) in php_fixtures() {
        for locale in ["en", "nl"] {
            assert_eq!(
                translations(locale),
                php["translations"][locale],
                "{fixture}: {locale}"
            );
        }
    }
}

fn translated_lines_of_the_handlers() -> Vec<(String, String)> {
    let mut handler = String::new();
    let mut lines = Vec::new();

    for line in CONTROLLER_STUB.lines() {
        if let Some(signature) = line.strip_prefix("pub async fn ") {
            handler = signature.split('(').next().unwrap_or_default().to_owned();
        }

        let Some((_, call)) = line.split_once("crud_translation(\"") else {
            continue;
        };

        let key = call.split('"').next().unwrap_or_default().to_owned();

        assert!(
            call.starts_with(&format!("{key}\", \"{{{{ singularTitle }}}}\")")),
            "{handler}: {line}"
        );

        lines.push((handler.clone(), key));
    }

    lines
}

#[test]
fn the_handlers_translate_the_same_lines_as_the_php_controller() {
    let rust_lines = translated_lines_of_the_handlers();
    let mut compared = 0;

    for (fixture, php) in php_fixtures() {
        for (name, locales) in php["messages"].as_object().unwrap() {
            let names = ResourceNames::parse(name).unwrap();

            for (locale, lines) in locales.as_object().unwrap() {
                let php_lines: Vec<(String, String)> = lines
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|line| {
                        (
                            line["handler"].as_str().unwrap().to_owned(),
                            line["key"].as_str().unwrap().to_owned(),
                        )
                    })
                    .collect();

                assert_eq!(rust_lines, php_lines, "{fixture}: {name} {locale}");

                for line in lines.as_array().unwrap() {
                    assert_eq!(
                        translate(locale, line["key"].as_str().unwrap(), &names.singular_title),
                        line["line"].as_str().unwrap(),
                        "{fixture}: {name} {locale}"
                    );

                    compared += 1;
                }
            }
        }
    }

    assert!(compared >= 10);
}
