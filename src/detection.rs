use laravel::db::AnyConnection;

use crate::naming::{headline, replace_last, studly};
use crate::type_name::{column_type, normalize_type_name};

pub const FORM_EXCLUDED_COLUMNS: [&str; 7] = [
    "id",
    "password",
    "remember_token",
    "email_verified_at",
    "created_at",
    "updated_at",
    "deleted_at",
];

pub const TABLE_EXCLUDED_COLUMNS: [&str; 2] = ["password", "remember_token"];

pub const LABEL_COLUMN_CANDIDATES: [&str; 6] =
    ["name", "title", "label", "email", "username", "slug"];

pub const SEARCH_COLUMN_CANDIDATES: [&str; 5] = ["name", "title", "email", "username", "slug"];

const FALLBACK_LABEL_COLUMN: &str = "id";

const INTEGER_TYPES: [&str; 9] = [
    "integer",
    "int",
    "bigint",
    "smallint",
    "mediumint",
    "tinyint",
    "int2",
    "int4",
    "int8",
];

const DECIMAL_TYPES: [&str; 6] = ["decimal", "numeric", "float", "double", "float4", "float8"];

const YEAR_TYPES: [&str; 1] = ["year"];

const BOOLEAN_TYPES: [&str; 2] = ["boolean", "bool"];

const TEXTAREA_TYPES: [&str; 6] = [
    "text",
    "mediumtext",
    "longtext",
    "tinytext",
    "json",
    "jsonb",
];

const TEXT_TYPES: [&str; 6] = ["varchar", "char", "string", "bpchar", "enum", "uuid"];

const DATE_TIME_TYPES: [&str; 3] = ["datetime", "timestamp", "timestamptz"];

const TIME_TYPES: [&str; 2] = ["time", "timetz"];

const BOOLEAN_COLUMN_TYPE: &str = "tinyint(1)";

const BOOLEAN_TYPE_NAME: &str = "boolean";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FieldKind {
    Color,
    Date,
    DateTime,
    Email,
    Number,
    Password,
    Select,
    Text,
    Textarea,
    Time,
    Toggle,
}

impl FieldKind {
    #[must_use]
    pub const fn class_name(self) -> &'static str {
        match self {
            Self::Color => "Color",
            Self::Date => "Date",
            Self::DateTime => "DateTime",
            Self::Email => "Email",
            Self::Number => "Number",
            Self::Password => "Password",
            Self::Select => "Select",
            Self::Text => "Text",
            Self::Textarea => "Textarea",
            Self::Time => "Time",
            Self::Toggle => "Toggle",
        }
    }

    #[must_use]
    pub fn for_column(name: &str, type_name: &str) -> Option<Self> {
        if name.contains("email") {
            return Some(Self::Email);
        }

        if name.contains("password") {
            return Some(Self::Password);
        }

        if name.contains("color") || name.contains("colour") {
            return Some(Self::Color);
        }

        if BOOLEAN_TYPES.contains(&type_name) || name.starts_with("is_") || name.starts_with("has_")
        {
            return Some(Self::Toggle);
        }

        if TEXTAREA_TYPES.contains(&type_name) {
            return Some(Self::Textarea);
        }

        if is_integer_type(type_name)
            || DECIMAL_TYPES.contains(&type_name)
            || YEAR_TYPES.contains(&type_name)
        {
            return Some(Self::Number);
        }

        if type_name == "date" {
            return Some(Self::Date);
        }

        if DATE_TIME_TYPES.contains(&type_name) {
            return Some(Self::DateTime);
        }

        if TIME_TYPES.contains(&type_name) {
            return Some(Self::Time);
        }

        if TEXT_TYPES.contains(&type_name) {
            return Some(Self::Text);
        }

        None
    }
}

#[must_use]
pub fn is_integer_type(type_name: &str) -> bool {
    INTEGER_TYPES.contains(&type_name)
}

#[must_use]
pub fn is_decimal_type(type_name: &str) -> bool {
    DECIMAL_TYPES.contains(&type_name)
}

#[must_use]
pub fn is_sortable_type(type_name: &str) -> bool {
    TEXT_TYPES.contains(&type_name)
        || is_integer_type(type_name)
        || DECIMAL_TYPES.contains(&type_name)
        || YEAR_TYPES.contains(&type_name)
        || BOOLEAN_TYPES.contains(&type_name)
        || type_name == "date"
        || DATE_TIME_TYPES.contains(&type_name)
}

#[must_use]
pub fn is_relation_column(name: &str, type_name: &str) -> bool {
    name.ends_with("_id") && is_integer_type(type_name)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SchemaColumn {
    pub name: String,
    pub type_name: String,
    pub column_type: String,
    pub nullable: bool,
    pub auto_increment: bool,
}

impl SchemaColumn {
    #[must_use]
    pub fn field_type_name(&self) -> &str {
        if self.column_type.starts_with(BOOLEAN_COLUMN_TYPE) {
            return BOOLEAN_TYPE_NAME;
        }

        &self.type_name
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DetectedRelation {
    pub model: String,
    pub table: Option<String>,
    pub label_column: Option<String>,
}

impl DetectedRelation {
    #[must_use]
    pub const fn has_model(&self) -> bool {
        self.table.is_some()
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DetectedField {
    pub name: String,
    pub kind: FieldKind,
    pub label: String,
    pub required: bool,
    pub relation: Option<DetectedRelation>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DetectedTableColumn {
    pub name: String,
    pub label: String,
    pub sortable: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DetectedSchema {
    pub table: String,
    pub columns: Vec<SchemaColumn>,
    pub fields: Vec<DetectedField>,
    pub table_columns: Vec<DetectedTableColumn>,
    pub search_columns: Vec<String>,
}

impl DetectedSchema {
    pub fn form_columns(&self) -> impl Iterator<Item = &SchemaColumn> {
        self.columns
            .iter()
            .filter(|column| !FORM_EXCLUDED_COLUMNS.contains(&column.name.as_str()))
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SchemaDetector {
    models: Vec<(String, String)>,
}

impl SchemaDetector {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    #[must_use]
    pub fn model(mut self, name: impl Into<String>, table: impl Into<String>) -> Self {
        let name = name.into();
        let table = table.into();

        self.models.retain(|(existing, _)| *existing != name);
        self.models.push((name, table));

        self
    }

    #[must_use]
    pub fn model_table(&self, name: &str) -> Option<&str> {
        self.models
            .iter()
            .find(|(model, _)| model == name)
            .map(|(_, table)| table.as_str())
    }

    pub async fn columns(
        &self,
        connection: &AnyConnection,
        table: &str,
    ) -> laravel::Result<Vec<SchemaColumn>> {
        let driver = connection.driver();

        Ok(connection
            .schema()
            .columns(table)
            .await?
            .into_iter()
            .map(|column| SchemaColumn {
                type_name: normalize_type_name(driver, &column.type_name),
                column_type: column_type(driver, &column.type_name),
                name: column.name,
                nullable: column.nullable,
                auto_increment: column.auto_increment,
            })
            .collect())
    }

    pub async fn detect(
        &self,
        connection: &AnyConnection,
        table: &str,
    ) -> laravel::Result<DetectedSchema> {
        let columns = self.columns(connection, table).await?;
        let mut fields = Vec::new();

        for column in &columns {
            if FORM_EXCLUDED_COLUMNS.contains(&column.name.as_str()) {
                continue;
            }

            if is_relation_column(&column.name, column.field_type_name()) {
                fields.push(self.relation_field(connection, column).await);

                continue;
            }

            if let Some(field) = plain_field(column) {
                fields.push(field);
            }
        }

        Ok(DetectedSchema {
            table: table.to_owned(),
            table_columns: table_columns(&columns),
            search_columns: search_columns(&columns),
            fields,
            columns,
        })
    }

    async fn relation_field(
        &self,
        connection: &AnyConnection,
        column: &SchemaColumn,
    ) -> DetectedField {
        let model = studly(&replace_last(&column.name, "_id", ""));
        let table = self.model_table(&model).map(str::to_owned);

        let label_column = match &table {
            Some(table) => Some(self.label_column(connection, table).await),
            None => None,
        };

        DetectedField {
            name: column.name.clone(),
            kind: FieldKind::Select,
            label: headline(&model),
            required: !column.nullable,
            relation: Some(DetectedRelation {
                model,
                table,
                label_column,
            }),
        }
    }

    async fn label_column(&self, connection: &AnyConnection, table: &str) -> String {
        let Ok(columns) = self.columns(connection, table).await else {
            return FALLBACK_LABEL_COLUMN.to_owned();
        };

        LABEL_COLUMN_CANDIDATES
            .iter()
            .find(|candidate| columns.iter().any(|column| column.name == **candidate))
            .map_or(FALLBACK_LABEL_COLUMN, |candidate| candidate)
            .to_owned()
    }
}

fn plain_field(column: &SchemaColumn) -> Option<DetectedField> {
    let kind = FieldKind::for_column(&column.name, column.field_type_name())?;

    Some(DetectedField {
        name: column.name.clone(),
        kind,
        label: headline(&column.name),
        required: !column.nullable,
        relation: None,
    })
}

fn table_columns(columns: &[SchemaColumn]) -> Vec<DetectedTableColumn> {
    columns
        .iter()
        .filter(|column| !TABLE_EXCLUDED_COLUMNS.contains(&column.name.as_str()))
        .map(|column| DetectedTableColumn {
            name: column.name.clone(),
            label: headline(&column.name),
            sortable: is_sortable_type(&column.type_name),
        })
        .collect()
}

fn search_columns(columns: &[SchemaColumn]) -> Vec<String> {
    columns
        .iter()
        .filter(|column| !TABLE_EXCLUDED_COLUMNS.contains(&column.name.as_str()))
        .filter(|column| SEARCH_COLUMN_CANDIDATES.contains(&column.name.as_str()))
        .map(|column| column.name.clone())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::{FieldKind, SchemaColumn, is_relation_column};
    use crate::type_name::{column_type, normalize_type_name};
    use laravel::db::Driver;

    #[test]
    fn name_heuristics_win_over_the_column_type() {
        assert_eq!(
            FieldKind::for_column("is_email_public", "integer"),
            Some(FieldKind::Email)
        );
        assert_eq!(
            FieldKind::for_column("api_password", "text"),
            Some(FieldKind::Password)
        );
        assert_eq!(
            FieldKind::for_column("accent_colour", "date"),
            Some(FieldKind::Color)
        );
        assert_eq!(
            FieldKind::for_column("has_comments", "integer"),
            Some(FieldKind::Toggle)
        );
        assert_eq!(
            FieldKind::for_column("is_featured", "varchar"),
            Some(FieldKind::Toggle)
        );
    }

    #[test]
    fn only_a_tinyint_1_column_is_a_boolean() {
        let column = |column_type: &str| SchemaColumn {
            name: "flag".to_owned(),
            type_name: "tinyint".to_owned(),
            column_type: column_type.to_owned(),
            nullable: false,
            auto_increment: false,
        };

        assert_eq!(column("tinyint(1)").field_type_name(), "boolean");
        assert_eq!(column("tinyint(1) unsigned").field_type_name(), "boolean");
        assert_eq!(column("tinyint").field_type_name(), "tinyint");
        assert_eq!(column("tinyint(4)").field_type_name(), "tinyint");
    }

    #[test]
    fn the_column_type_is_read_per_driver_before_the_boolean_check() {
        let column = |driver: Driver, reported: &str| SchemaColumn {
            name: "flag".to_owned(),
            type_name: normalize_type_name(driver, reported),
            column_type: column_type(driver, reported),
            nullable: false,
            auto_increment: false,
        };

        let sqlite = column(Driver::Sqlite, "TINYINT(1)");

        assert_eq!(sqlite.column_type, "tinyint(1)");
        assert_eq!(sqlite.field_type_name(), "boolean");
        assert_eq!(
            column(Driver::MySql, "tinyint(1) unsigned").field_type_name(),
            "boolean"
        );
        assert_eq!(
            column(Driver::MySql, "tinyint(4)").field_type_name(),
            "tinyint"
        );
    }

    #[test]
    fn only_integer_id_columns_are_relations() {
        assert!(is_relation_column("author_id", "bigint"));
        assert!(is_relation_column("author_id", "int"));
        assert!(!is_relation_column("release_year_id", "year"));
        assert!(!is_relation_column("external_id", "varchar"));
        assert!(!is_relation_column("author", "bigint"));
    }
}
