const MAX_WIDTH: usize = 100;
const CHAIN_WIDTH: usize = 60;
const INDENT: &str = "    ";

const KEYWORDS: [&str; 52] = [
    "abstract", "as", "async", "await", "become", "box", "break", "const", "continue", "crate",
    "do", "dyn", "else", "enum", "extern", "false", "final", "fn", "for", "gen", "if", "impl",
    "in", "let", "loop", "macro", "match", "mod", "move", "mut", "override", "priv", "pub", "ref",
    "return", "self", "Self", "static", "struct", "super", "trait", "true", "try", "type",
    "typeof", "unsafe", "unsized", "use", "virtual", "where", "while", "yield",
];

const UNRAWABLE_KEYWORDS: [&str; 4] = ["crate", "self", "Self", "super"];

#[must_use]
pub fn is_keyword(name: &str) -> bool {
    KEYWORDS.contains(&name)
}

#[must_use]
pub fn is_identifier(name: &str) -> bool {
    name.chars()
        .next()
        .is_some_and(|first| first.is_ascii_alphabetic() || first == '_')
        && name.chars().all(is_identifier_character)
        && name.chars().any(|character| character != '_')
}

#[must_use]
pub fn is_identifier_character(character: char) -> bool {
    character.is_ascii_alphanumeric() || character == '_'
}

#[must_use]
pub fn field_identifier(name: &str) -> Option<String> {
    if !is_identifier(name) || UNRAWABLE_KEYWORDS.contains(&name) {
        return None;
    }

    if is_keyword(name) {
        return Some(format!("r#{name}"));
    }

    Some(name.to_owned())
}

#[must_use]
pub fn string_literal(value: &str) -> String {
    format!("{value:?}")
}

#[must_use]
pub fn identifiers(source: &str) -> Vec<String> {
    source
        .split(|character: char| !is_identifier_character(character))
        .filter(|identifier| !identifier.is_empty())
        .map(str::to_owned)
        .collect()
}

#[must_use]
pub fn use_statement(path: &str, items: &[String]) -> String {
    let mut items = items.to_vec();

    items.sort_by(|left, right| sort_key(left).cmp(&sort_key(right)));
    items.dedup();

    if let [item] = items.as_slice() {
        return format!("use {path}::{item};");
    }

    let single = format!("use {path}::{{{}}};", items.join(", "));

    if single.len() <= MAX_WIDTH {
        return single;
    }

    let mut lines: Vec<String> = Vec::new();
    let mut line = String::new();

    for item in &items {
        let addition = if line.is_empty() {
            format!("{INDENT}{item},")
        } else {
            format!(" {item},")
        };

        if !line.is_empty() && line.len() + addition.len() > MAX_WIDTH {
            lines.push(std::mem::take(&mut line));
            line = format!("{INDENT}{item},");

            continue;
        }

        line.push_str(&addition);
    }

    lines.push(line);

    format!("use {path}::{{\n{}\n}};", lines.join("\n"))
}

fn sort_key(item: &str) -> (bool, &str) {
    (item != "self", item)
}

#[must_use]
pub fn chain_call(indent: usize, method: &str, head: &str, calls: &[String]) -> String {
    let padding = INDENT.repeat(indent);
    let chain = format!("{head}{}", calls.concat());
    let single = format!("{padding}.{method}({chain})");

    if chain.len() <= CHAIN_WIDTH && single.len() <= MAX_WIDTH {
        return single;
    }

    let inner = INDENT.repeat(indent + 1);
    let calls_padding = INDENT.repeat(indent + 2);
    let calls: String = calls
        .iter()
        .map(|call| format!("\n{calls_padding}{call}"))
        .collect();

    format!("{padding}.{method}(\n{inner}{head}{calls},\n{padding})")
}

#[cfg(test)]
mod tests {
    use super::{chain_call, field_identifier, use_statement};

    #[test]
    fn it_writes_use_statements_as_rustfmt_does() {
        assert_eq!(
            use_statement("crate::models", &["Article".to_owned()]),
            "use crate::models::Article;"
        );
        assert_eq!(
            use_statement(
                "laravel::inertia",
                &["props".to_owned(), "Page".to_owned(), "self".to_owned()]
            ),
            "use laravel::inertia::{self, Page, props};"
        );

        let items: Vec<String> = [
            "Color",
            "Date",
            "DateTime",
            "Email",
            "FormConfig",
            "FormDefinition",
            "Number",
            "Select",
            "Submit",
            "Text",
            "Textarea",
            "Toggle",
        ]
        .map(str::to_owned)
        .to_vec();

        assert_eq!(
            use_statement("tranquil_tools_form_builder", &items),
            "use tranquil_tools_form_builder::{\n    Color, Date, DateTime, Email, FormConfig, FormDefinition, Number, Select, Submit, Text,\n    Textarea, Toggle,\n};"
        );
    }

    #[test]
    fn it_breaks_a_long_chain_over_lines() {
        assert_eq!(
            chain_call(
                3,
                "field",
                "Text::make(\"title\")",
                &[".label(\"Title\")".to_owned()]
            ),
            "            .field(Text::make(\"title\").label(\"Title\"))"
        );
        assert_eq!(
            chain_call(
                3,
                "field",
                "DateTime::make(\"published_at\")",
                &[
                    ".label(\"Published At\")".to_owned(),
                    ".required(true)".to_owned()
                ]
            ),
            "            .field(\n                DateTime::make(\"published_at\")\n                    .label(\"Published At\")\n                    .required(true),\n            )"
        );
    }

    #[test]
    fn it_writes_keywords_as_raw_identifiers() {
        assert_eq!(field_identifier("title").as_deref(), Some("title"));
        assert_eq!(field_identifier("type").as_deref(), Some("r#type"));
        assert_eq!(field_identifier("self"), None);
        assert_eq!(field_identifier("first-name"), None);
    }
}
