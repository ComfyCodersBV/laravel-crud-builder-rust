use std::sync::LazyLock;

use regex::Regex;

static ALIAS_BLOCK: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?-u:\b)resolve:[\t\n\x0B\x0C\r ]*\{[\t\n\x0B\x0C\r ]*\n([ \t]*)alias:[\t\n\x0B\x0C\r ]*\{",
    )
    .unwrap()
});
static RESOLVE_BLOCK: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?-u:\b)resolve:[\t\n\x0B\x0C\r ]*\{").unwrap());
static URL_IMPORT: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r#"import[\t\n\x0B\x0C\r ]*\{([^}]*)\}[\t\n\x0B\x0C\r ]*from[\t\n\x0B\x0C\r ]*(?:'((?:node:)?url)'|"((?:node:)?url)");?"#,
    )
    .unwrap()
});
static FILE_URL_TO_PATH: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?-u:\b)fileURLToPath(?-u:\b)").unwrap());
static IMPORT_STATEMENT: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?m)^import(?-u:\b)(?s:.)*?['"][^'"\n]+['"];?[ \t]*\n"#).unwrap()
});
static DIRNAME_ALIAS: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r#"@(?:form|table)-builder['"][\t\n\x0B\x0C\r ]*:[\t\n\x0B\x0C\r ]*path\.resolve\([\t\n\x0B\x0C\r ]*__dirname"#,
    )
    .unwrap()
});

const DEFINE_CONFIG: &str = "defineConfig({";
const CRLF: &str = "\r\n";
const FILE_URL_IMPORT: &str = "import { fileURLToPath } from 'node:url';";

pub(crate) fn has_alias(content: &str, alias: &str) -> bool {
    content.contains(&format!("'{alias}'")) || content.contains(&format!("\"{alias}\""))
}

pub(crate) fn resolves_aliases_with_dirname(content: &str) -> bool {
    DIRNAME_ALIAS.is_match(content)
}

pub(crate) fn add_aliases(content: &str, aliases: &[(String, String)]) -> Option<String> {
    if !content.contains(CRLF) {
        return add_aliases_with_line_feeds(content, aliases);
    }

    let updated = add_aliases_with_line_feeds(&content.replace(CRLF, "\n"), aliases)?;

    Some(updated.replace('\n', CRLF))
}

fn add_aliases_with_line_feeds(content: &str, aliases: &[(String, String)]) -> Option<String> {
    let updated = inject_into_alias_block(content, aliases).or_else(|| {
        if RESOLVE_BLOCK.is_match(content) {
            return None;
        }

        inject_resolve_into_define_config(content, aliases)
    })?;

    if !points_into_project(aliases) {
        return Some(updated);
    }

    Some(ensure_file_url_import(&updated))
}

fn inject_into_alias_block(content: &str, aliases: &[(String, String)]) -> Option<String> {
    let captures = ALIAS_BLOCK.captures(content)?;
    let block = captures.get(0)?;
    let indent = format!("{}    ", &captures[1]);

    Some(format!(
        "{}{}{}",
        &content[..block.end()],
        alias_lines(aliases, &indent),
        &content[block.end()..]
    ))
}

fn inject_resolve_into_define_config(
    content: &str,
    aliases: &[(String, String)],
) -> Option<String> {
    let start = content.find(DEFINE_CONFIG)?;
    let end = start + DEFINE_CONFIG.len();
    let resolve_block = format!(
        "resolve: {{\n        alias: {{{}\n        }},\n    }},",
        alias_lines(aliases, "            ")
    );

    Some(format!(
        "{}{DEFINE_CONFIG}\n    {resolve_block}{}",
        &content[..start],
        &content[end..]
    ))
}

fn alias_lines(aliases: &[(String, String)], indent: &str) -> String {
    aliases
        .iter()
        .map(|(alias, target)| format!("\n{indent}'{alias}': {},", alias_target(target, indent)))
        .collect()
}

fn alias_target(target: &str, indent: &str) -> String {
    if !target.starts_with("./") {
        return format!("'{target}'");
    }

    let inner = format!("{indent}    ");

    format!(
        "fileURLToPath(\n{inner}new URL(\n{inner}    '{target}',\n{inner}    import.meta.url,\n{inner}),\n{indent})"
    )
}

fn points_into_project(aliases: &[(String, String)]) -> bool {
    aliases.iter().any(|(_, target)| target.starts_with("./"))
}

fn ensure_file_url_import(content: &str) -> String {
    let Some(captures) = URL_IMPORT.captures(content) else {
        return insert_after_last_import(content, FILE_URL_IMPORT);
    };

    if FILE_URL_TO_PATH.is_match(&captures[1]) {
        return content.to_owned();
    }

    let (quote, module) = match captures.get(2) {
        Some(module) => ('\'', module.as_str()),
        None => ('"', captures.get(3).map_or("", |module| module.as_str())),
    };
    let names = captures[1].trim_matches(php_trimmed);

    content.replace(
        &captures[0],
        &format!("import {{ fileURLToPath, {names} }} from {quote}{module}{quote};"),
    )
}

fn insert_after_last_import(content: &str, import: &str) -> String {
    let Some(last) = IMPORT_STATEMENT.find_iter(content).last() else {
        return format!("{import}\n{content}");
    };

    format!(
        "{}{import}\n{}",
        &content[..last.end()],
        &content[last.end()..]
    )
}

fn php_trimmed(character: char) -> bool {
    matches!(character, ' ' | '\t' | '\n' | '\r' | '\0' | '\x0B')
}
