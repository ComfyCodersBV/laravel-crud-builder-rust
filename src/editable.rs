use std::sync::LazyLock;

use regex::Regex;

use crate::detection::{
    FORM_EXCLUDED_COLUMNS, FieldKind, SchemaColumn, is_decimal_type, is_relation_column,
};
use crate::naming::headline;
use crate::rust_source::{is_identifier, string_literal};

const DEFAULT_DECIMALS: u32 = 2;
const SKIPPED_TYPES: [&str; 1] = ["uuid"];
const UNSIGNED: &str = "unsigned";
const STATEMENT_INDENT: &str = "        ";
const CONTINUATION_INDENT: &str = "            ";
const MAX_WIDTH: usize = 100;
const SHORT_WIDTH: usize = 60;

static PRECISION: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\((\d+)\s*,\s*(\d+)\)").expect("the precision pattern is valid"));
static LENGTH: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\((\d+)\)").expect("the length pattern is valid"));
static ENUM_TYPE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?is)^enum\((.*)\)$").expect("the enum pattern is valid"));

#[derive(Clone, Debug, PartialEq, Eq)]
enum EditorRoot {
    Plain(&'static str),
    Select(Vec<(String, String)>),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Editor {
    root: EditorRoot,
    calls: Vec<String>,
    boolean: bool,
    max_characters: bool,
}

impl Editor {
    #[must_use]
    pub fn for_column(column: &SchemaColumn, label: &str) -> Option<Self> {
        let type_name = column.field_type_name();

        if column.auto_increment
            || is_relation_column(&column.name, type_name)
            || SKIPPED_TYPES.contains(&type_name)
        {
            return None;
        }

        let kind = FieldKind::for_column(&column.name, type_name)?;
        let required = !column.nullable;

        match kind {
            FieldKind::Toggle => Some(Self {
                root: EditorRoot::Plain("Editable::toggle()"),
                calls: Vec::new(),
                boolean: true,
                max_characters: false,
            }),
            FieldKind::Number => Some(number_editor(type_name, &column.column_type, required)),
            FieldKind::Text | FieldKind::Email | FieldKind::Color => {
                let options = enum_options(&column.column_type);

                if options.is_empty() {
                    return Some(text_editor(&column.column_type, label, required));
                }

                Some(Self {
                    root: EditorRoot::Select(options),
                    calls: required_call(required),
                    boolean: false,
                    max_characters: false,
                })
            }
            _ => None,
        }
    }

    #[must_use]
    pub const fn is_boolean(&self) -> bool {
        self.boolean
    }

    #[must_use]
    pub const fn uses_max_characters(&self) -> bool {
        self.max_characters
    }

    #[must_use]
    pub fn binding(&self, variable: &str, can: &str) -> String {
        let prefix = format!("{STATEMENT_INDENT}let {variable} = ");
        let mut calls = self.calls.clone();

        calls.push(format!(".can({can})"));

        let root = match &self.root {
            EditorRoot::Plain(root) => Some((*root).to_owned()),
            EditorRoot::Select(options) => single_line_select(options, &prefix),
        };

        let Some(root) = root else {
            let EditorRoot::Select(options) = &self.root else {
                return String::new();
            };

            let items: String = options
                .iter()
                .map(|option| format!("{CONTINUATION_INDENT}{},\n", option_tuple(option)))
                .collect();
            let calls: String = calls
                .iter()
                .map(|call| format!("\n{STATEMENT_INDENT}{call}"))
                .collect();

            return format!("{prefix}Editable::select([\n{items}{STATEMENT_INDENT}]){calls};\n");
        };

        let chain = format!("{root}{}", calls.concat());
        let single_call = calls.len() == 1;

        if (single_call || chain.len() <= SHORT_WIDTH) && prefix.len() + chain.len() < MAX_WIDTH {
            return format!("{prefix}{chain};\n");
        }

        if single_call && CONTINUATION_INDENT.len() + chain.len() < MAX_WIDTH {
            return format!("{}\n{CONTINUATION_INDENT}{chain};\n", prefix.trim_end());
        }

        let calls: String = calls
            .iter()
            .map(|call| format!("\n{CONTINUATION_INDENT}{call}"))
            .collect();

        format!("{prefix}{root}{calls};\n")
    }
}

#[must_use]
pub fn is_editable_column(column: &SchemaColumn, key: &str) -> bool {
    !FORM_EXCLUDED_COLUMNS.contains(&column.name.as_str())
        && column.name != key
        && is_identifier(&column.name)
        && Editor::for_column(column, &column.name).is_some()
}

#[must_use]
pub fn editor_variable(column: &str) -> String {
    format!("{column}_editor")
}

fn number_editor(type_name: &str, column_type: &str, required: bool) -> Editor {
    let unsigned = column_type.to_ascii_lowercase().contains(UNSIGNED);
    let mut calls = number_calls(type_name, column_type, unsigned);

    calls.extend(required_call(required));

    Editor {
        root: EditorRoot::Plain("Editable::number()"),
        calls,
        boolean: false,
        max_characters: false,
    }
}

fn number_calls(type_name: &str, column_type: &str, unsigned: bool) -> Vec<String> {
    if is_decimal_type(type_name) {
        return decimal_calls(column_type, unsigned);
    }

    if unsigned {
        return vec![".min(0.0)".to_owned()];
    }

    Vec::new()
}

fn decimal_calls(column_type: &str, unsigned: bool) -> Vec<String> {
    let (decimals, maximum) = decimal_bounds(column_type);
    let mut calls = vec![format!(".decimals({decimals})")];

    if unsigned {
        calls.push(".min(0.0)".to_owned());
    }

    let Some(maximum) = maximum else {
        return calls;
    };

    if !unsigned {
        calls.push(format!(".min(-{maximum})"));
    }

    calls.push(format!(".max({maximum})"));

    calls
}

fn decimal_bounds(column_type: &str) -> (u32, Option<String>) {
    let Some(captures) = PRECISION.captures(column_type) else {
        return (DEFAULT_DECIMALS, None);
    };

    let total: usize = captures[1].parse().unwrap_or_default();
    let decimals: usize = captures[2].parse().unwrap_or_default();
    let whole = nines(total.saturating_sub(decimals));
    let fraction = nines(decimals);

    (
        u32::try_from(decimals).unwrap_or(u32::MAX),
        Some(format!("{whole}.{fraction}")),
    )
}

fn nines(digits: usize) -> String {
    if digits == 0 {
        return "0".to_owned();
    }

    "9".repeat(digits)
}

fn text_editor(column_type: &str, label: &str, required: bool) -> Editor {
    let mut calls = required_call(required);
    let maximum = LENGTH
        .captures(column_type)
        .map(|captures| captures[1].to_owned());

    if let Some(maximum) = &maximum {
        calls.push(format!(
            ".rule(max_characters({}, {maximum}))",
            string_literal(label)
        ));
    }

    Editor {
        root: EditorRoot::Plain("Editable::text()"),
        calls,
        boolean: false,
        max_characters: maximum.is_some(),
    }
}

fn required_call(required: bool) -> Vec<String> {
    if required {
        return vec![".required()".to_owned()];
    }

    Vec::new()
}

fn enum_options(column_type: &str) -> Vec<(String, String)> {
    let Some(captures) = ENUM_TYPE.captures(column_type) else {
        return Vec::new();
    };

    enum_values(&captures[1])
        .into_iter()
        .filter(|value| !value.is_empty())
        .map(|value| {
            let label = headline(&value);

            (value, label)
        })
        .collect()
}

fn enum_values(list: &str) -> Vec<String> {
    let mut values = Vec::new();
    let mut value = String::new();
    let mut quoted = false;
    let mut characters = list.chars().peekable();

    while let Some(character) = characters.next() {
        match character {
            '\'' if quoted && characters.peek() == Some(&'\'') => {
                value.push('\'');
                characters.next();
            }
            '\'' => quoted = !quoted,
            ',' if !quoted => values.push(std::mem::take(&mut value)),
            _ => value.push(character),
        }
    }

    values.push(value);
    values
}

fn option_tuple((value, label): &(String, String)) -> String {
    format!("({}, {})", string_literal(value), string_literal(label))
}

fn single_line_select(options: &[(String, String)], prefix: &str) -> Option<String> {
    let tuples: Vec<String> = options.iter().map(option_tuple).collect();
    let array = format!("[{}]", tuples.join(", "));
    let root = format!("Editable::select({array})");

    (array.len() <= SHORT_WIDTH && prefix.len() + root.len() <= MAX_WIDTH).then_some(root)
}

#[cfg(test)]
mod tests {
    use super::{Editor, is_editable_column};
    use crate::detection::SchemaColumn;

    fn column(name: &str, type_name: &str, column_type: &str, nullable: bool) -> SchemaColumn {
        SchemaColumn {
            name: name.to_owned(),
            type_name: type_name.to_owned(),
            column_type: column_type.to_owned(),
            nullable,
            auto_increment: false,
        }
    }

    fn binding(column: &SchemaColumn) -> Option<String> {
        Editor::for_column(column, "Label")
            .map(|editor| editor.binding("field_editor", "can_update(signed_in.clone())"))
    }

    #[test]
    fn it_writes_the_editor_that_fits_the_column_type() {
        let cases = [
            (
                column("title", "varchar", "varchar(120)", false),
                Some(
                    "        let field_editor = Editable::text()\n            .required()\n            .rule(max_characters(\"Label\", 120))\n            .can(can_update(signed_in.clone()));\n",
                ),
            ),
            (
                column("subtitle", "varchar", "varchar", true),
                Some(
                    "        let field_editor = Editable::text().can(can_update(signed_in.clone()));\n",
                ),
            ),
            (
                column("email", "varchar", "varchar", true),
                Some(
                    "        let field_editor = Editable::text().can(can_update(signed_in.clone()));\n",
                ),
            ),
            (
                column("stock", "int", "int unsigned", true),
                Some(
                    "        let field_editor = Editable::number()\n            .min(0.0)\n            .can(can_update(signed_in.clone()));\n",
                ),
            ),
            (
                column("price", "decimal", "decimal(8,2)", true),
                Some(
                    "        let field_editor = Editable::number()\n            .decimals(2)\n            .min(-999999.99)\n            .max(999999.99)\n            .can(can_update(signed_in.clone()));\n",
                ),
            ),
            (
                column("price", "decimal", "decimal(5,3) unsigned", true),
                Some(
                    "        let field_editor = Editable::number()\n            .decimals(3)\n            .min(0.0)\n            .max(99.999)\n            .can(can_update(signed_in.clone()));\n",
                ),
            ),
            (
                column("units", "decimal", "decimal(6,0)", false),
                Some(
                    "        let field_editor = Editable::number()\n            .decimals(0)\n            .min(-999999.0)\n            .max(999999.0)\n            .required()\n            .can(can_update(signed_in.clone()));\n",
                ),
            ),
            (
                column("rating", "float8", "double precision", true),
                Some(
                    "        let field_editor = Editable::number()\n            .decimals(2)\n            .can(can_update(signed_in.clone()));\n",
                ),
            ),
            (
                column("active", "tinyint", "tinyint(1)", false),
                Some(
                    "        let field_editor = Editable::toggle().can(can_update(signed_in.clone()));\n",
                ),
            ),
            (
                column(
                    "status",
                    "enum",
                    "enum('draft','in_review','it''s done')",
                    false,
                ),
                Some(
                    "        let field_editor = Editable::select([\n            (\"draft\", \"Draft\"),\n            (\"in_review\", \"In Review\"),\n            (\"it's done\", \"It's Done\"),\n        ])\n        .required()\n        .can(can_update(signed_in.clone()));\n",
                ),
            ),
            (
                column("size", "enum", "enum('s','m')", true),
                Some(
                    "        let field_editor =\n            Editable::select([(\"s\", \"S\"), (\"m\", \"M\")]).can(can_update(signed_in.clone()));\n",
                ),
            ),
            (column("body", "text", "text", false), None),
            (column("published_on", "date", "date", false), None),
            (column("reference", "uuid", "uuid", false), None),
            (
                column("author_id", "bigint", "bigint unsigned", false),
                None,
            ),
        ];

        for (column, expected) in cases {
            assert_eq!(
                binding(&column).as_deref(),
                expected,
                "{}",
                column.column_type
            );
        }
    }

    #[test]
    fn auto_increment_columns_stay_read_only() {
        let mut number = column("number", "integer", "integer", false);

        number.auto_increment = true;

        assert_eq!(binding(&number), None);
    }

    #[test]
    fn the_key_timestamps_and_hidden_columns_stay_read_only() {
        for name in [
            "id",
            "created_at",
            "updated_at",
            "deleted_at",
            "remember_token",
        ] {
            assert!(!is_editable_column(
                &column(name, "varchar", "varchar", true),
                "id"
            ));
        }

        assert!(!is_editable_column(
            &column("code", "varchar", "varchar", false),
            "code"
        ));
        assert!(!is_editable_column(
            &column("first-name", "varchar", "varchar", false),
            "id"
        ));
        assert!(is_editable_column(
            &column("code", "varchar", "varchar", false),
            "id"
        ));
    }
}
