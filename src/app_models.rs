use std::fs;
use std::path::Path;

use crate::resource::model_table;
use crate::rust_source::{is_identifier, is_identifier_character};

const MODELS_DIRECTORY: &str = "src/models";
const MODELS_FILE: &str = "src/models.rs";
const MODEL_ATTRIBUTE: &str = "model";
const STRUCT_KEYWORD: &str = "struct";
const TABLE_OPTION: &str = "table";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AppModel {
    pub name: String,
    pub table: String,
}

#[must_use]
pub fn app_models(base_path: &Path) -> Vec<AppModel> {
    let mut sources = Vec::new();

    collect_sources(&base_path.join(MODELS_DIRECTORY), &mut sources);

    if let Ok(source) = fs::read_to_string(base_path.join(MODELS_FILE)) {
        sources.push(source);
    }

    sources
        .iter()
        .flat_map(|source| models_in(source))
        .collect()
}

fn collect_sources(directory: &Path, sources: &mut Vec<String>) {
    let Ok(entries) = fs::read_dir(directory) else {
        return;
    };

    let mut paths: Vec<_> = entries.flatten().map(|entry| entry.path()).collect();

    paths.sort();

    for path in paths {
        if path.is_dir() {
            collect_sources(&path, sources);

            continue;
        }

        if path.extension().is_some_and(|extension| extension == "rs")
            && let Ok(source) = fs::read_to_string(&path)
        {
            sources.push(source);
        }
    }
}

#[must_use]
pub fn models_in(source: &str) -> Vec<AppModel> {
    let source = without_line_comments(source);
    let mut models = Vec::new();
    let mut rest = source.as_str();

    while let Some(start) = rest.find("#[") {
        let attribute_start = &rest[start + 2..];
        let Some(length) = attribute_length(attribute_start) else {
            break;
        };
        let attribute = &attribute_start[..length];

        rest = &attribute_start[length + 1..];

        if !is_model_attribute(attribute) {
            continue;
        }

        let Some(name) = struct_name(rest) else {
            continue;
        };

        let table = table_option(attribute).unwrap_or_else(|| model_table(&name));

        models.push(AppModel { name, table });
    }

    models
}

fn attribute_length(attribute: &str) -> Option<usize> {
    let mut depth = 0usize;
    let mut in_string = false;
    let mut escaped = false;

    for (index, character) in attribute.char_indices() {
        if in_string {
            match character {
                _ if escaped => escaped = false,
                '\\' => escaped = true,
                '"' => in_string = false,
                _ => {}
            }

            continue;
        }

        match character {
            '"' => in_string = true,
            '[' | '(' => depth += 1,
            ')' => depth = depth.saturating_sub(1),
            ']' if depth == 0 => return Some(index),
            ']' => depth -= 1,
            _ => {}
        }
    }

    None
}

fn is_model_attribute(attribute: &str) -> bool {
    let path = attribute
        .split(|character: char| character == '(' || character.is_whitespace())
        .next()
        .unwrap_or_default();

    path == MODEL_ATTRIBUTE || path.ends_with(&format!("::{MODEL_ATTRIBUTE}"))
}

fn without_line_comments(source: &str) -> String {
    source
        .lines()
        .map(|line| {
            let mut in_string = false;
            let mut previous = None;

            for (index, character) in line.char_indices() {
                if character == '"' && previous != Some('\\') {
                    in_string = !in_string;
                }

                if !in_string && character == '/' && previous == Some('/') {
                    return &line[..index - 1];
                }

                previous = Some(character);
            }

            line
        })
        .collect::<Vec<&str>>()
        .join("\n")
}

fn struct_name(source: &str) -> Option<String> {
    let item = source.split(['{', ';']).next().unwrap_or_default();
    let mut words = item
        .split(|character: char| !is_identifier_character(character))
        .filter(|word| !word.is_empty());

    words.find(|word| *word == STRUCT_KEYWORD)?;

    words
        .next()
        .filter(|name| is_identifier(name))
        .map(str::to_owned)
}

fn table_option(attribute: &str) -> Option<String> {
    let options = attribute.split_once('(')?.1;
    let position = options
        .match_indices(TABLE_OPTION)
        .map(|(position, _)| position)
        .find(|position| {
            let before = options[..*position].chars().next_back();
            let after = options[position + TABLE_OPTION.len()..].trim_start();

            before.is_none_or(|character| !is_identifier_character(character))
                && after.starts_with('=')
        })?;
    let value = options[position + TABLE_OPTION.len()..]
        .trim_start()
        .strip_prefix('=')?
        .trim_start()
        .strip_prefix('"')?;

    value.split_once('"').map(|(table, _)| table.to_owned())
}

#[cfg(test)]
mod tests {
    use super::{AppModel, models_in};

    #[test]
    fn it_finds_the_models_of_a_source_file() {
        let source = r#"
use laravel::model::{BelongsTo, model};

/// A post on the blog.
#[model]
#[derive(Default)]
pub struct BlogPost {
    pub id: i64,
    #[belongs_to]
    pub user: BelongsTo<User>,
}

#[model(table = "people", route_key = "slug")]
pub struct Person {
    pub id: i64,
}

#[laravel::model::model(connection = "other", table= "crew")]
pub(crate) struct Member {
    pub id: i64,
}

// #[model]
// pub struct Commented;

#[model]
pub enum NotAStruct {
    First,
}

#[derive(Debug)]
pub struct NotAModel;

#[model_hooks]
pub struct NotAModelEither;
"#;

        assert_eq!(
            models_in(source),
            [
                AppModel {
                    name: "BlogPost".to_owned(),
                    table: "blog_posts".to_owned()
                },
                AppModel {
                    name: "Person".to_owned(),
                    table: "people".to_owned()
                },
                AppModel {
                    name: "Member".to_owned(),
                    table: "crew".to_owned()
                },
            ]
        );
    }
}
