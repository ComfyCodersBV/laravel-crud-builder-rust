mod common;

use laravel::db;
use serde_json::{Map, Value, json};
use tranquil_tools_crud_builder::{DetectedSchema, FieldKind};

const PHP_SCHEMA_SQLITE: &str = include_str!("fixtures/php-schema-sqlite.json");
const PHP_SCHEMA_MYSQL: &str = include_str!("fixtures/php-schema-mysql.json");
const PHP_SCHEMA_POSTGRES: &str = include_str!("fixtures/php-schema-postgres.json");
const PHP_SCHEMA_FILE_VARIABLE: &str = "PHP_SCHEMA_FILE";

fn php_fixtures(driver: &str) -> Vec<(String, Value)> {
    let committed = match driver {
        "sqlite" => PHP_SCHEMA_SQLITE,
        "postgres" => PHP_SCHEMA_POSTGRES,
        _ => PHP_SCHEMA_MYSQL,
    };

    let mut fixtures = vec![(
        format!("tests/fixtures/php-schema-{driver}.json"),
        serde_json::from_str(committed).unwrap(),
    )];

    if let Some(path) = std::env::var_os(PHP_SCHEMA_FILE_VARIABLE).filter(|path| !path.is_empty()) {
        let contents = std::fs::read_to_string(&path).unwrap_or_else(|error| {
            panic!(
                "{PHP_SCHEMA_FILE_VARIABLE} {} unreadable: {error}",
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

fn differences(path: &str, expected: &Value, actual: &Value, found: &mut Vec<String>) {
    match (expected, actual) {
        (Value::Object(expected), Value::Object(actual)) => {
            for key in expected
                .keys()
                .chain(actual.keys().filter(|key| !expected.contains_key(*key)))
            {
                differences(
                    &format!("{path}.{key}"),
                    expected.get(key).unwrap_or(&Value::Null),
                    actual.get(key).unwrap_or(&Value::Null),
                    found,
                );
            }

            let expected_keys: Vec<&String> = expected.keys().collect();
            let actual_keys: Vec<&String> = actual.keys().collect();

            if expected_keys != actual_keys {
                found.push(format!(
                    "{path}: key order {expected_keys:?} != {actual_keys:?}"
                ));
            }
        }
        (Value::Array(expected), Value::Array(actual)) if expected.len() == actual.len() => {
            for (index, (expected, actual)) in expected.iter().zip(actual).enumerate() {
                differences(&format!("{path}[{index}]"), expected, actual, found);
            }
        }
        (expected, actual) if expected != actual => {
            found.push(format!("{path}: php {expected} != rust {actual}"));
        }
        _ => {}
    }
}

fn dump(schema: &DetectedSchema) -> Value {
    let columns: Vec<Value> = schema
        .columns
        .iter()
        .map(|column| {
            let field = schema
                .fields
                .iter()
                .find(|field| field.name == column.name)
                .map_or(Value::Null, |field| {
                    let mut dumped = Map::new();

                    dumped.insert("kind".into(), json!(field.kind.class_name()));
                    dumped.insert("label".into(), json!(field.label));
                    dumped.insert("required".into(), json!(field.required));
                    dumped.insert("nullable".into(), json!(field.nullable));

                    if field.kind == FieldKind::Select {
                        let relation = field.relation.as_ref().unwrap();

                        dumped.insert("relation".into(), json!(relation.model));
                        dumped.insert("label_column".into(), json!(relation.label_column));
                    }

                    Value::Object(dumped)
                });

            let table_column = schema
                .table_columns
                .iter()
                .find(|table_column| table_column.name == column.name)
                .map_or(Value::Null, |table_column| {
                    json!({
                        "label": table_column.label,
                        "sortable": table_column.sortable,
                    })
                });

            json!({
                "name": column.name,
                "type_name": column.type_name,
                "nullable": column.nullable,
                "field": field,
                "table_column": table_column,
            })
        })
        .collect();

    json!({
        "columns": columns,
        "search_columns": schema.search_columns,
    })
}

#[laravel::test(app = common::app)]
async fn every_fixture_table_matches_the_php_detection() {
    let connection = db::default_connection().unwrap();
    let driver = common::driver_name(connection.driver());

    common::create_fixture_tables(&connection).await;

    let detector = common::detector();
    let mut report = Vec::new();
    let mut compared = 0;

    for (fixture, php) in php_fixtures(driver) {
        let tables = php["tables"].as_object().unwrap();

        assert!(tables.len() >= 2, "{fixture} has too few tables");

        for (table, expected) in tables {
            let detected = detector.detect(&connection, table).await.unwrap();

            assert!(!detected.columns.is_empty(), "{table} has no columns");

            differences(
                &format!("{fixture} {table}"),
                expected,
                &dump(&detected),
                &mut report,
            );

            compared += 1;
        }
    }

    assert!(compared >= 2);
    assert!(
        report.is_empty(),
        "{} differences with PHP:\n{}",
        report.len(),
        report.join("\n")
    );
}

#[laravel::test(app = common::app)]
async fn a_missing_table_detects_nothing() {
    let connection = db::default_connection().unwrap();

    let detected = common::detector()
        .detect(&connection, "missing_table")
        .await
        .unwrap();

    assert!(detected.columns.is_empty());
    assert!(detected.fields.is_empty());
    assert!(detected.table_columns.is_empty());
    assert!(detected.search_columns.is_empty());
}
