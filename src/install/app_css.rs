const SOURCE_DIRECTIVE: &str = "@source";

pub(crate) fn insert_source(content: &str, source: &str) -> String {
    after_last_source_line(content).map_or_else(
        || format!("{content}\n{source}\n"),
        |offset| format!("{}{source}\n{}", &content[..offset], &content[offset..]),
    )
}

fn after_last_source_line(content: &str) -> Option<usize> {
    content
        .match_indices(SOURCE_DIRECTIVE)
        .find_map(|(start, _)| {
            let rest_start = start + SOURCE_DIRECTIVE.len();
            let newline = content[rest_start..].find('\n')?;

            if newline == 0 {
                return None;
            }

            let line_end = rest_start + newline + 1;

            (!content[line_end..].starts_with(SOURCE_DIRECTIVE)).then_some(line_end)
        })
}
