use std::sync::LazyLock;

use regex::bytes::Regex;

static PATHS_BLOCK: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#""paths"[\t\n\x0B\x0C\r ]*:[\t\n\x0B\x0C\r ]*\{"#).unwrap());
static COMPILER_OPTIONS_BLOCK: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#""compilerOptions"[\t\n\x0B\x0C\r ]*:[\t\n\x0B\x0C\r ]*\{"#).unwrap()
});

const DEFAULT_INDENT_UNIT: &str = "    ";
const CRLF: &str = "\r\n";

#[derive(Clone, Copy, PartialEq)]
enum State {
    Code,
    String,
    Escape,
    LineComment,
    BlockOpen,
    BlockComment,
    BlockStar,
}

pub(crate) fn missing_paths(content: &str, paths: &[(String, String)]) -> Vec<(String, String)> {
    let code = String::from_utf8_lossy(&without_comments(content.as_bytes())).into_owned();

    paths
        .iter()
        .filter(|(key, _)| !covers_path(&code, key))
        .cloned()
        .collect()
}

pub(crate) fn add_paths(content: &str, paths: &[(String, String)]) -> Option<String> {
    if !content.contains(CRLF) {
        return add_paths_with_line_feeds(content, paths);
    }

    let updated = add_paths_with_line_feeds(&content.replace(CRLF, "\n"), paths)?;

    Some(updated.replace('\n', CRLF))
}

fn add_paths_with_line_feeds(content: &str, paths: &[(String, String)]) -> Option<String> {
    let content = content.as_bytes();
    let code = without_comments(content);

    if let Some(found) = PATHS_BLOCK.find(&code) {
        return String::from_utf8(inject_into_paths(content, &code, found.end() - 1, paths)?).ok();
    }

    let found = COMPILER_OPTIONS_BLOCK.find(&code)?;

    String::from_utf8(inject_paths_block(content, &code, found.end() - 1, paths)).ok()
}

fn covers_path(code: &str, key: &str) -> bool {
    let first_segment = key
        .trim_start_matches('/')
        .split('/')
        .next()
        .unwrap_or_default();
    let wildcard = format!("{first_segment}/*");

    code.contains(&format!("\"{key}\"")) || code.contains(&format!("\"{wildcard}\""))
}

fn inject_into_paths(
    content: &[u8],
    code: &[u8],
    open: usize,
    paths: &[(String, String)],
) -> Option<Vec<u8>> {
    let close = matching_brace(code, open)?;
    let indent = line_indent(code, open);
    let unit = indent_unit(code);
    let entry_indent = format!("{indent}{unit}");
    let last = last_significant_offset(code, close);

    if last == open {
        let block = format!("{{{}\n{indent}}}", entries(paths, &entry_indent, &unit));

        return Some([&content[..open], block.as_bytes(), &content[close + 1..]].concat());
    }

    let separator = if code[last] == b',' { "" } else { "," };
    let entries = entries(paths, &entry_indent, &unit);

    Some(
        [
            &content[..=last],
            separator.as_bytes(),
            entries.as_bytes(),
            &content[last + 1..],
        ]
        .concat(),
    )
}

fn inject_paths_block(
    content: &[u8],
    code: &[u8],
    open: usize,
    paths: &[(String, String)],
) -> Vec<u8> {
    let unit = indent_unit(code);
    let indent = format!("{}{unit}", line_indent(code, open));
    let block = format!(
        "\n{indent}\"paths\": {{{}\n{indent}}},",
        entries(paths, &format!("{indent}{unit}"), &unit)
    );

    [&content[..=open], block.as_bytes(), &content[open + 1..]].concat()
}

fn entries(paths: &[(String, String)], indent: &str, unit: &str) -> String {
    paths
        .iter()
        .map(|(key, target)| {
            format!("\n{indent}\"{key}\": [\n{indent}{unit}\"{target}\"\n{indent}]")
        })
        .collect::<Vec<_>>()
        .join(",")
}

fn matching_brace(code: &[u8], open: usize) -> Option<usize> {
    let mut depth = 0_i64;
    let mut in_string = false;
    let mut index = open;

    while let Some(&character) = code.get(index) {
        if in_string && character == b'\\' {
            index += 2;

            continue;
        }

        if in_string {
            in_string = character != b'"';
            index += 1;

            continue;
        }

        in_string = character == b'"';
        depth += match character {
            b'{' => 1,
            b'}' => -1,
            _ => 0,
        };

        if depth == 0 {
            return Some(index);
        }

        index += 1;
    }

    None
}

fn last_significant_offset(code: &[u8], before: usize) -> usize {
    let mut index = before.saturating_sub(1);

    while index > 0 && is_space(code[index]) {
        index -= 1;
    }

    index
}

fn line_indent(code: &[u8], offset: usize) -> String {
    let line_start = code[..offset]
        .iter()
        .rposition(|&character| character == b'\n')
        .map_or(0, |newline| newline + 1);

    leading_indent(&code[line_start..])
}

fn leading_indent(line: &[u8]) -> String {
    line.iter()
        .take_while(|&&character| character == b' ' || character == b'\t')
        .map(|&character| character as char)
        .collect()
}

fn indent_unit(code: &[u8]) -> String {
    code.split(|&character| character == b'\n')
        .find_map(|line| {
            let indent = leading_indent(line);
            let next = line.get(indent.len())?;

            (!indent.is_empty() && !is_space(*next)).then_some(indent)
        })
        .unwrap_or_else(|| DEFAULT_INDENT_UNIT.to_owned())
}

fn is_space(character: u8) -> bool {
    matches!(character, b' ' | b'\t' | b'\n' | b'\r' | b'\x0B' | b'\x0C')
}

fn without_comments(content: &[u8]) -> Vec<u8> {
    let mut state = State::Code;

    content
        .iter()
        .enumerate()
        .map(|(index, &character)| {
            let next = content.get(index + 1).copied();
            let (next_state, kept) = match state {
                State::String => (string_state_after(character), character),
                State::Escape => (State::String, character),
                State::LineComment => line_comment_step(character),
                State::BlockOpen => (State::BlockComment, b' '),
                State::BlockComment | State::BlockStar => block_comment_step(state, character),
                State::Code => code_step(character, next),
            };

            state = next_state;

            kept
        })
        .collect()
}

fn string_state_after(character: u8) -> State {
    match character {
        b'"' => State::Code,
        b'\\' => State::Escape,
        _ => State::String,
    }
}

fn line_comment_step(character: u8) -> (State, u8) {
    if character == b'\n' {
        return (State::Code, character);
    }

    (State::LineComment, b' ')
}

fn block_comment_step(state: State, character: u8) -> (State, u8) {
    if state == State::BlockStar && character == b'/' {
        return (State::Code, b' ');
    }

    let next_state = match character {
        b'*' => State::BlockStar,
        _ => State::BlockComment,
    };

    if character == b'\n' {
        return (next_state, character);
    }

    (next_state, b' ')
}

fn code_step(character: u8, next: Option<u8>) -> (State, u8) {
    match (character, next) {
        (b'"', _) => (State::String, character),
        (b'/', Some(b'/')) => (State::LineComment, b' '),
        (b'/', Some(b'*')) => (State::BlockOpen, b' '),
        _ => (State::Code, character),
    }
}
