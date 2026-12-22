use std::fs;
use std::io;
use std::path::Path;

use crate::detection::{DetectedField, DetectedSchema, FieldKind, SchemaColumn};
use crate::editable::{Editor, editor_variable};
use crate::naming::replace_last;
use crate::resource::{ResourceNames, model_parameter};
use crate::rust_source::{
    chain_call, field_identifier, identifiers, string_literal, use_statement,
};

pub const CONTROLLER_STUB: &str = "crud-controller.stub";
pub const FORM_STUB: &str = "crud-form.stub";
pub const TABLE_STUB: &str = "crud-table.stub";
pub const INDEX_PAGE_STUB: &str = "index-page.stub";
pub const SHOW_PAGE_STUB: &str = "show-page.stub";
pub const FORM_PAGE_STUB: &str = "form-page.stub";
pub const POLICIES_MODULE: &str = "crate::policies";

const CUSTOM_STUBS_DIRECTORY: &str = "stubs";

const DEFAULT_STUBS: [(&str, &str); 6] = [
    (
        CONTROLLER_STUB,
        include_str!("../resources/stubs/crud-controller.stub"),
    ),
    (FORM_STUB, include_str!("../resources/stubs/crud-form.stub")),
    (
        TABLE_STUB,
        include_str!("../resources/stubs/crud-table.stub"),
    ),
    (
        INDEX_PAGE_STUB,
        include_str!("../resources/stubs/index-page.stub"),
    ),
    (
        SHOW_PAGE_STUB,
        include_str!("../resources/stubs/show-page.stub"),
    ),
    (
        FORM_PAGE_STUB,
        include_str!("../resources/stubs/form-page.stub"),
    ),
];

const RESERVING_STUBS: [&str; 2] = [CONTROLLER_STUB, TABLE_STUB];

const GENERATED_IDENTIFIERS: [&str; 20] = [
    "Column",
    "Date",
    "DateTime",
    "Decimal",
    "FormDefinition",
    "Map",
    "Option",
    "Page",
    "Redirect",
    "Request",
    "RowLink",
    "String",
    "Table",
    "TableDefinition",
    "Time",
    "Uuid",
    "Value",
    "crud_translation",
    "inertia",
    "props",
];

pub const EDITING_IDENTIFIERS: [&str; 5] = [
    "Arc",
    "Editable",
    "can_update",
    "max_characters",
    "signed_in",
];

const EMPTY_TABLE_COLUMN: (&str, &str) = ("id", "ID");
const EDITING_PLACEHOLDERS: [&str; 4] = ["request", "editors", "authorization", "helpers"];
const USER_MODEL: &str = "User";
const MODELS_MODULE: &str = "crate::models";
const POLICY_SUFFIX: &str = "Policy";
const CAN_UPDATE_CALL: &str = "can_update(signed_in.clone())";
const MAX_LINE_WIDTH: usize = 100;
const SIGNED_IN_BINDING: &str =
    "        let signed_in = request.user::<User>().await?.map(Arc::new);\n";
const EDIT_AUTHORIZATION: &str = "\n\n    async fn authorize_edit(&self, request: &Request, _column: &str) -> bool {\n        request.user::<User>().await.ok().flatten().is_some()\n    }";
const LINE_INDENT: usize = 3;
const PAGES: [(&str, &str); 3] = [
    ("Index", INDEX_PAGE_STUB),
    ("Show", SHOW_PAGE_STUB),
    ("Form", FORM_PAGE_STUB),
];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Stubs {
    stubs: Vec<(String, String)>,
}

impl Default for Stubs {
    fn default() -> Self {
        Self {
            stubs: DEFAULT_STUBS
                .iter()
                .map(|(name, stub)| ((*name).to_owned(), (*stub).to_owned()))
                .collect(),
        }
    }
}

impl Stubs {
    pub fn load(base_path: &Path) -> io::Result<Self> {
        let mut stubs = Self::default();

        for (name, stub) in &mut stubs.stubs {
            let custom = base_path.join(CUSTOM_STUBS_DIRECTORY).join(&*name);

            if custom.exists() {
                *stub = fs::read_to_string(custom)?;
            }
        }

        Ok(stubs)
    }

    #[must_use]
    pub fn get(&self, name: &str) -> &str {
        self.stubs
            .iter()
            .find(|(stub, _)| stub == name)
            .map_or("", |(_, stub)| stub.as_str())
    }

    #[must_use]
    pub fn identifiers(&self) -> Vec<String> {
        RESERVING_STUBS
            .iter()
            .flat_map(|name| {
                identifiers(&without_string_literals(&without_placeholders(
                    self.get(name),
                )))
            })
            .chain(
                GENERATED_IDENTIFIERS
                    .iter()
                    .map(|identifier| (*identifier).to_owned()),
            )
            .collect()
    }
}

fn without_string_literals(source: &str) -> String {
    source
        .split('"')
        .step_by(2)
        .collect::<Vec<&str>>()
        .join(" ")
}

fn without_placeholders(stub: &str) -> String {
    let mut stripped = String::with_capacity(stub.len());
    let mut rest = stub;

    while let Some(start) = rest.find("{{") {
        stripped.push_str(&rest[..start]);
        stripped.push(' ');

        let Some(end) = rest[start..].find("}}") else {
            return stripped;
        };

        rest = &rest[start + end + 2..];
    }

    stripped.push_str(rest);
    stripped
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Crud<'a> {
    pub names: &'a ResourceNames,
    pub model: &'a str,
    pub schema: Option<&'a DetectedSchema>,
    pub shared_pages: bool,
    pub destroy: bool,
    pub editable_columns: &'a [String],
    pub policy_module: &'a str,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InputField {
    pub column: String,
    pub identifier: String,
    pub rust_type: String,
    pub default: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum InputType {
    Bool,
    Integer,
    Decimal,
    Float,
    Date,
    DateTime,
    Time,
    Uuid,
    Text,
}

impl InputType {
    fn of(field: &DetectedField, column: &SchemaColumn) -> Self {
        let type_name = column.field_type_name();

        match field.kind {
            FieldKind::Select => Self::Integer,
            FieldKind::Toggle => Self::Bool,
            FieldKind::Number => match type_name {
                "decimal" | "numeric" => Self::Decimal,
                "float" | "double" | "float4" | "float8" => Self::Float,
                _ => Self::Integer,
            },
            FieldKind::Date => Self::Date,
            FieldKind::DateTime => Self::DateTime,
            FieldKind::Time => Self::Time,
            FieldKind::Text if type_name == "uuid" => Self::Uuid,
            FieldKind::Color
            | FieldKind::Email
            | FieldKind::Password
            | FieldKind::Text
            | FieldKind::Textarea => Self::Text,
        }
    }

    const fn name(self) -> &'static str {
        match self {
            Self::Bool => "bool",
            Self::Integer => "i64",
            Self::Decimal => "Decimal",
            Self::Float => "f64",
            Self::Date => "Date",
            Self::DateTime => "DateTime",
            Self::Time => "Time",
            Self::Uuid => "Uuid",
            Self::Text => "String",
        }
    }

    const fn import(self) -> Option<&'static str> {
        match self {
            Self::Decimal => Some("laravel::numeric"),
            Self::Date | Self::DateTime | Self::Time => Some("laravel::time::civil"),
            Self::Uuid => Some("laravel::str"),
            Self::Bool | Self::Integer | Self::Float | Self::Text => None,
        }
    }
}

impl Crud<'_> {
    #[must_use]
    pub fn input_fields(&self) -> Vec<InputField> {
        let Some(schema) = self.schema else {
            return Vec::new();
        };

        schema
            .fields
            .iter()
            .filter_map(|field| {
                let column = schema
                    .columns
                    .iter()
                    .find(|column| column.name == field.name)?;
                let identifier = field_identifier(&field.name)?;
                let input_type = InputType::of(field, column);
                let rust_type = if column.nullable {
                    format!("Option<{}>", input_type.name())
                } else {
                    input_type.name().to_owned()
                };

                Some(InputField {
                    column: field.name.clone(),
                    default: input_type == InputType::Bool && !column.nullable,
                    identifier,
                    rust_type,
                })
            })
            .collect()
    }

    #[must_use]
    pub fn skipped_input_columns(&self) -> Vec<String> {
        let Some(schema) = self.schema else {
            return Vec::new();
        };

        schema
            .fields
            .iter()
            .filter(|field| field_identifier(&field.name).is_none())
            .map(|field| field.name.clone())
            .collect()
    }

    fn model_variable(&self) -> String {
        field_identifier(&model_parameter(self.model))
            .unwrap_or_else(|| model_parameter(self.model))
    }

    #[must_use]
    pub fn handlers(&self, stub: &str) -> String {
        let names = self.names;
        let variable = self.model_variable();
        let input_types: Vec<InputType> = self
            .schema
            .map(|schema| {
                schema
                    .fields
                    .iter()
                    .filter(|field| field_identifier(&field.name).is_some())
                    .filter_map(|field| {
                        schema
                            .columns
                            .iter()
                            .find(|column| column.name == field.name)
                            .map(|column| InputType::of(field, column))
                    })
                    .collect()
            })
            .unwrap_or_default();

        let mut external = vec![
            use_statement(
                "laravel::inertia",
                &["self".to_owned(), "Page".to_owned(), "props".to_owned()],
            ),
            "use laravel::prelude::*;".to_owned(),
            "use tranquil_tools_crud_builder::crud_translation;".to_owned(),
            use_statement(
                "tranquil_tools_form_builder",
                &["FormDefinition".to_owned()],
            ),
            use_statement(
                "tranquil_tools_table_builder",
                &["TableDefinition".to_owned()],
            ),
        ];

        for path in ["laravel::numeric", "laravel::str", "laravel::time::civil"] {
            let items: Vec<String> = input_types
                .iter()
                .filter(|input_type| input_type.import() == Some(path))
                .map(|input_type| input_type.name().to_owned())
                .collect();

            if !items.is_empty() {
                external.push(use_statement(path, &items));
            }
        }

        external.sort_by(|left, right| use_path(left).cmp(use_path(right)));

        let internal = [
            use_statement(
                &format!("crate::forms::{}", names.form_module),
                std::slice::from_ref(&names.form_class),
            ),
            use_statement("crate::models", &[self.model.to_owned()]),
            use_statement(
                &format!("crate::tables::{}", names.table_module),
                std::slice::from_ref(&names.table_class),
            ),
        ];

        let input_fields: String = self
            .input_fields()
            .iter()
            .map(|field| {
                let default = if field.default {
                    "    #[serde(default)]\n"
                } else {
                    ""
                };

                format!(
                    "{default}    pub {}: {},\n",
                    field.identifier, field.rust_type
                )
            })
            .collect();

        let destroy_route = if self.destroy {
            format!("\n            \"destroyRoute\" => route!(destroy, &{variable})?,")
        } else {
            String::new()
        };

        replace(
            stub,
            &[
                (
                    "imports",
                    format!("{}\n\n{}", external.join("\n"), internal.join("\n")),
                ),
                ("modelClass", self.model.to_owned()),
                ("modelVariable", variable),
                ("formClass", names.form_class.clone()),
                ("tableClass", names.table_class.clone()),
                ("inputClass", names.input_class.clone()),
                ("inputFields", input_fields),
                ("indexPage", names.page("Index", self.shared_pages)),
                ("showPage", names.page("Show", self.shared_pages)),
                ("formPage", names.page("Form", self.shared_pages)),
                ("title", names.title.clone()),
                ("singularTitle", names.singular_title.clone()),
                ("destroyRoute", destroy_route),
            ],
        )
    }

    #[must_use]
    pub fn form(&self, stub: &str) -> String {
        let fields: &[DetectedField] = self.schema.map_or(&[], |schema| &schema.fields);
        let mut field_classes = vec![
            "FormConfig".to_owned(),
            "FormDefinition".to_owned(),
            "Submit".to_owned(),
        ];
        let mut field_lines = String::new();
        let mut properties = Vec::new();
        let mut loaded = Vec::new();

        for field in fields {
            field_classes.push(field.kind.class_name().to_owned());

            let mut calls = vec![format!(".label({})", string_literal(&field.label))];

            if let Some(relation) = &field.relation {
                let options = options_property(&field.name);

                calls.push(format!(".options(&self.{options})"));
                properties.push(format!("    {options}: Map<String, Value>,\n"));
                loaded.push(match &relation.label_column {
                    Some(label) => format!(
                        "            {options}: crate::models::{}::all()\n                .await?\n                .into_iter()\n                .map(|record| (record.id.to_string(), Value::from(record.{})))\n                .collect(),\n",
                        relation.model,
                        field_identifier(label).unwrap_or_else(|| label.clone()),
                    ),
                    None => format!(
                        "            {options}: Map::new(), // TODO: add {} options\n",
                        relation.model
                    ),
                });
            }

            if field.required {
                calls.push(".required(true)".to_owned());
            }

            field_lines.push('\n');
            field_lines.push_str(&chain_call(
                LINE_INDENT,
                "field",
                &format!(
                    "{}::make({})",
                    field.kind.class_name(),
                    string_literal(&field.name)
                ),
                &calls,
            ));
        }

        let mut imports = Vec::new();

        if !properties.is_empty() {
            imports.push(use_statement(
                "serde_json",
                &["Map".to_owned(), "Value".to_owned()],
            ));
        }

        imports.push(use_statement("tranquil_tools_form_builder", &field_classes));

        let (properties, loaded) = if properties.is_empty() {
            (";".to_owned(), String::new())
        } else {
            (
                format!(" {{\n{}}}", properties.concat()),
                format!(" {{\n{}        }}", loaded.concat()),
            )
        };

        replace(
            stub,
            &[
                ("imports", imports.join("\n")),
                ("class", self.names.form_class.clone()),
                ("properties", properties),
                ("loadedProperties", loaded),
                ("fields", field_lines),
            ],
        )
    }

    #[must_use]
    pub fn table(&self, stub: &str) -> String {
        let names = self.names;
        let mut columns = String::new();
        let editors = self.editors(stub);

        match self.schema {
            Some(schema) => {
                if !schema.search_columns.is_empty() {
                    let search: Vec<String> = schema
                        .search_columns
                        .iter()
                        .map(|column| string_literal(column))
                        .collect();

                    columns.push_str(&format!(
                        "\n            .with_global_search([{}])",
                        search.join(", ")
                    ));
                }

                for column in &schema.table_columns {
                    let editor = editors
                        .iter()
                        .find(|(name, _)| *name == column.name)
                        .map(|(_, editor)| editor);

                    columns.push('\n');
                    columns.push_str(&table_column(
                        &column.name,
                        &column.label,
                        column.sortable,
                        editor,
                    ));
                }
            }
            None => {
                let (name, label) = EMPTY_TABLE_COLUMN;

                columns.push('\n');
                columns.push_str(&table_column(name, label, true, None));
            }
        }

        let editable = !editors.is_empty();
        let mut table_items = vec![
            "Column".to_owned(),
            "RowLink".to_owned(),
            "Table".to_owned(),
            "TableDefinition".to_owned(),
        ];
        let mut models = vec![self.model.to_owned()];
        let mut imports = Vec::new();

        if editable {
            imports.push("use std::sync::Arc;".to_owned());
            imports.push(String::new());
            table_items.push("Editable".to_owned());
            models.push(USER_MODEL.to_owned());
        }

        imports.push("use laravel::prelude::*;".to_owned());
        imports.push(use_statement(
            "serde_json",
            &["Map".to_owned(), "Value".to_owned()],
        ));

        if editors
            .iter()
            .any(|(_, editor)| editor.uses_max_characters())
        {
            imports.push("use tranquil_tools_crud_builder::max_characters;".to_owned());
        }

        imports.push(use_statement("tranquil_tools_table_builder", &table_items));
        imports.push(String::new());
        imports.push(format!(
            "use crate::http::handlers::{};",
            names.handlers_module
        ));

        let policy = format!("{}{POLICY_SUFFIX}", self.model);

        if editable && self.policy_module == MODELS_MODULE {
            models.push(policy.clone());
        }

        imports.push(use_statement(MODELS_MODULE, &models));

        if editable && self.policy_module != MODELS_MODULE {
            imports.push(use_statement(
                self.policy_module,
                std::slice::from_ref(&policy),
            ));
        }

        let (request, bindings, authorization, helpers) = self.editing_parts(&editors, &policy);

        replace(
            stub,
            &[
                ("imports", imports.join("\n")),
                ("class", names.table_class.clone()),
                ("modelClass", self.model.to_owned()),
                ("modelVariable", self.model_variable()),
                ("handlersModule", names.handlers_module.clone()),
                ("columns", columns),
                ("request", request),
                ("editors", bindings),
                ("authorization", authorization),
                ("helpers", helpers),
            ],
        )
    }

    fn editing_parts(
        &self,
        editors: &[(String, Editor)],
        policy: &str,
    ) -> (String, String, String, String) {
        if editors.is_empty() {
            return (
                "_request".to_owned(),
                String::new(),
                String::new(),
                String::new(),
            );
        }

        (
            "request".to_owned(),
            editor_bindings(editors),
            EDIT_AUTHORIZATION.to_owned(),
            can_update_helper(self.model, &self.model_variable(), policy),
        )
    }

    fn editors(&self, stub: &str) -> Vec<(String, Editor)> {
        let Some(schema) = self.schema.filter(|_| supports_editing(stub)) else {
            return Vec::new();
        };

        schema
            .table_columns
            .iter()
            .filter(|column| self.editable_columns.contains(&column.name))
            .filter_map(|table_column| {
                let column = schema
                    .columns
                    .iter()
                    .find(|column| column.name == table_column.name)?;

                Editor::for_column(column, &table_column.label)
                    .map(|editor| (table_column.name.clone(), editor))
            })
            .collect()
    }

    #[must_use]
    pub fn pages(&self, stubs: &Stubs) -> Vec<(&'static str, String)> {
        PAGES
            .iter()
            .map(|(page, stub)| (*page, page_contents(self.names, stubs.get(stub))))
            .collect()
    }
}

#[must_use]
pub fn page_contents(names: &ResourceNames, stub: &str) -> String {
    stub.replace("{{ resource }}", &names.page_directory)
        .replace("{{ routePrefix }}", &names.route_prefix)
}

#[must_use]
pub fn supports_editing(stub: &str) -> bool {
    EDITING_PLACEHOLDERS
        .iter()
        .all(|placeholder| stub.contains(&format!("{{{{ {placeholder} }}}}")))
}

fn editor_bindings(editors: &[(String, Editor)]) -> String {
    let bindings: String = editors
        .iter()
        .map(|(column, editor)| editor.binding(&editor_variable(column), CAN_UPDATE_CALL))
        .collect();

    format!("{SIGNED_IN_BINDING}{bindings}\n")
}

fn can_update_helper(model: &str, variable: &str, policy: &str) -> String {
    let signature = can_update_signature(model);

    format!(
        "\n\n{signature}\n    move |{variable}: &{model}| {{\n        signed_in\n            .as_deref()\n            .is_some_and(|signed_in| {policy}::update(signed_in, {variable}))\n    }}\n}}"
    )
}

fn can_update_signature(model: &str) -> String {
    let signature = format!(
        "fn can_update(signed_in: Option<Arc<User>>) -> impl Fn(&{model}) -> bool + Send + Sync + 'static {{"
    );

    if signature.len() <= MAX_LINE_WIDTH {
        return signature;
    }

    format!(
        "fn can_update(\n    signed_in: Option<Arc<User>>,\n) -> impl Fn(&{model}) -> bool + Send + Sync + 'static {{"
    )
}

fn table_column(name: &str, label: &str, sortable: bool, editor: Option<&Editor>) -> String {
    let mut calls = vec![format!(".label({})", string_literal(label))];

    if sortable {
        calls.push(".sortable()".to_owned());
    }

    if let Some(editor) = editor {
        if editor.is_boolean() {
            calls.push(".boolean()".to_owned());
        }

        calls.push(format!(".editable({})", editor_variable(name)));
    }

    chain_call(
        LINE_INDENT,
        "column",
        &format!("Column::new({})", string_literal(name)),
        &calls,
    )
}

fn options_property(column: &str) -> String {
    let relation: String = replace_last(column, "_id", "")
        .chars()
        .map(|character| {
            if character.is_ascii_alphanumeric() {
                character.to_ascii_lowercase()
            } else {
                '_'
            }
        })
        .collect();

    format!("{relation}_options")
}

fn use_path(statement: &str) -> &str {
    statement.trim_start_matches("use ").trim_end_matches(';')
}

fn replace(stub: &str, replacements: &[(&str, String)]) -> String {
    replacements
        .iter()
        .fold(stub.to_owned(), |contents, (placeholder, value)| {
            contents.replace(&format!("{{{{ {placeholder} }}}}"), value)
        })
}
