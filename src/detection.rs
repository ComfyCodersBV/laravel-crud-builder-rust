use laravel::db::AnyConnection;

use crate::naming::{headline, replace_last, studly};
use crate::type_name::normalize_type_name;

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

const RELATION_TYPES: [&str; 4] = ["integer", "bigint", "smallint", "mediumint"];

const TOGGLE_TYPES: [&str; 2] = ["boolean", "tinyint"];

const TEXTAREA_TYPES: [&str; 4] = ["text", "mediumtext", "longtext", "tinytext"];

const NUMBER_TYPES: [&str; 7] = [
    "integer",
    "bigint",
    "smallint",
    "mediumint",
    "decimal",
    "float",
    "double",
];

const DATE_TIME_TYPES: [&str; 2] = ["datetime", "timestamp"];

const TEXT_TYPES: [&str; 3] = ["varchar", "char", "string"];

const SORTABLE_TYPES: [&str; 15] = [
    "varchar",
    "char",
    "string",
    "integer",
    "bigint",
    "smallint",
    "mediumint",
    "decimal",
    "float",
    "double",
    "date",
    "datetime",
    "timestamp",
    "boolean",
    "tinyint",
];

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

        if TOGGLE_TYPES.contains(&type_name) || name.starts_with("is_") || name.starts_with("has_")
        {
            return Some(Self::Toggle);
        }

        if TEXTAREA_TYPES.contains(&type_name) {
            return Some(Self::Textarea);
        }

        if NUMBER_TYPES.contains(&type_name) {
            return Some(Self::Number);
        }

        if type_name == "date" {
            return Some(Self::Date);
        }

        if DATE_TIME_TYPES.contains(&type_name) {
            return Some(Self::DateTime);
        }

        if TEXT_TYPES.contains(&type_name) {
            return Some(Self::Text);
        }

        None
    }
}

#[must_use]
pub fn is_sortable_type(type_name: &str) -> bool {
    SORTABLE_TYPES.contains(&type_name)
}

#[must_use]
pub fn is_relation_column(name: &str, type_name: &str) -> bool {
    name.ends_with("_id") && RELATION_TYPES.contains(&type_name)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SchemaColumn {
    pub name: String,
    pub type_name: String,
    pub nullable: bool,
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
    pub nullable: bool,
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
                name: column.name,
                nullable: column.nullable,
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

            if is_relation_column(&column.name, &column.type_name) {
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
            nullable: column.nullable,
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
    let kind = FieldKind::for_column(&column.name, &column.type_name)?;

    Some(DetectedField {
        name: column.name.clone(),
        kind,
        label: headline(&column.name),
        required: !column.nullable,
        nullable: false,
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
    use super::{FieldKind, is_relation_column, is_sortable_type};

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
    fn each_type_maps_to_its_field_kind() {
        let cases = [
            ("boolean", Some(FieldKind::Toggle)),
            ("tinyint", Some(FieldKind::Toggle)),
            ("mediumtext", Some(FieldKind::Textarea)),
            ("double", Some(FieldKind::Number)),
            ("date", Some(FieldKind::Date)),
            ("timestamp", Some(FieldKind::DateTime)),
            ("char", Some(FieldKind::Text)),
            ("json", None),
            ("time", None),
        ];

        for (type_name, expected) in cases {
            assert_eq!(
                FieldKind::for_column("value", type_name),
                expected,
                "{type_name}"
            );
        }
    }

    #[test]
    fn only_integer_id_columns_are_relations() {
        assert!(is_relation_column("author_id", "bigint"));
        assert!(!is_relation_column("author_id", "int"));
        assert!(!is_relation_column("external_id", "varchar"));
        assert!(!is_relation_column("author", "bigint"));
    }

    #[test]
    fn text_and_unknown_types_are_not_sortable() {
        assert!(is_sortable_type("tinyint"));
        assert!(!is_sortable_type("text"));
        assert!(!is_sortable_type("int8"));
    }
}
