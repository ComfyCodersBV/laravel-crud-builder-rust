use laravel::Application;
use laravel::db::sqlx::AssertSqlSafe;
use laravel::db::{AnyConnection, Driver};
use tranquil_tools_crud_builder::SchemaDetector;

const DATABASE_URL_VARIABLE: &str = "TEST_DATABASE_URL";

const SQLITE_SCHEMA: &str = include_str!("../fixtures/schema/sqlite.sql");
const MYSQL_SCHEMA: &str = include_str!("../fixtures/schema/mysql.sql");
const POSTGRES_SCHEMA: &str = include_str!("../fixtures/schema/postgres.sql");

fn database_url() -> String {
    std::env::var(DATABASE_URL_VARIABLE)
        .ok()
        .filter(|url| !url.is_empty())
        .unwrap_or_else(|| "sqlite::memory:".to_owned())
}

pub fn app() -> Application {
    Application::configure()
        .for_testing("./")
        .with_env("APP_URL", "http://localhost")
        .with_env("DB_CONNECTION", "testing")
        .with_env("DATABASE_URL", database_url())
        .create()
}

pub fn driver_name(driver: Driver) -> &'static str {
    match driver {
        Driver::Sqlite => "sqlite",
        Driver::Postgres => "postgres",
        _ => "mysql",
    }
}

pub async fn create_fixture_tables(connection: &AnyConnection) {
    let schema = match driver_name(connection.driver()) {
        "sqlite" => SQLITE_SCHEMA,
        "postgres" => POSTGRES_SCHEMA,
        _ => MYSQL_SCHEMA,
    };

    for statement in schema
        .split(";\n")
        .map(str::trim)
        .filter(|statement| !statement.is_empty())
    {
        connection
            .query(AssertSqlSafe(statement.to_owned()))
            .unprepared()
            .await
            .unwrap_or_else(|error| panic!("{statement}: {error}"));
    }
}

pub fn detector() -> SchemaDetector {
    SchemaDetector::new()
        .model("Article", "articles")
        .model("User", "users")
        .model("Author", "authors")
        .model("Category", "categories")
        .model("Tag", "tags")
        .model("Team", "teams")
        .model("Reviewer", "reviewers")
}
