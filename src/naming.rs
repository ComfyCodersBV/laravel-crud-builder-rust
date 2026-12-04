pub(crate) fn headline(value: &str) -> String {
    let parts: Vec<&str> = words(value).collect();

    let titled: Vec<String> = if parts.len() > 1 {
        parts.into_iter().map(title).collect()
    } else {
        upper_case_split(&parts.join("_"))
            .into_iter()
            .map(title)
            .collect()
    };

    titled
        .join("_")
        .replace(['-', ' '], "_")
        .split('_')
        .filter(|word| !word.is_empty() && *word != "0")
        .collect::<Vec<_>>()
        .join(" ")
}

pub(crate) fn studly(value: &str) -> String {
    words(&value.replace(['-', '_'], " "))
        .map(upper_case_first)
        .collect()
}

pub(crate) fn replace_last(subject: &str, search: &str, replace: &str) -> String {
    if search.is_empty() {
        return subject.to_owned();
    }

    let Some(position) = subject.rfind(search) else {
        return subject.to_owned();
    };

    format!(
        "{}{replace}{}",
        &subject[..position],
        &subject[position + search.len()..]
    )
}

fn words(value: &str) -> impl Iterator<Item = &str> {
    value
        .split(char::is_whitespace)
        .filter(|word| !word.is_empty())
}

fn upper_case_first(word: &str) -> String {
    let mut characters = word.chars();

    characters
        .next()
        .map_or_else(String::new, |first| title_case(first) + characters.as_str())
}

fn upper_case_split(value: &str) -> Vec<&str> {
    let mut parts = Vec::new();
    let mut start = 0;

    for (index, character) in value.char_indices() {
        if index > start && is_upper_case_letter(character) {
            parts.push(&value[start..index]);
            start = index;
        }
    }

    if start < value.len() {
        parts.push(&value[start..]);
    }

    parts
}

fn title(value: &str) -> String {
    let mut titled = String::with_capacity(value.len());
    let mut in_word = false;

    for character in value.chars() {
        if in_word {
            titled.extend(character.to_lowercase());
        } else {
            titled.push_str(&title_case(character));
        }

        in_word = is_cased(character) || (in_word && is_case_ignorable(character));
    }

    titled
}

fn title_case(character: char) -> String {
    match character {
        'Ǆ' | 'ǅ' | 'ǆ' => "ǅ".to_owned(),
        'Ǉ' | 'ǈ' | 'ǉ' => "ǈ".to_owned(),
        'Ǌ' | 'ǋ' | 'ǌ' => "ǋ".to_owned(),
        'Ǳ' | 'ǲ' | 'ǳ' => "ǲ".to_owned(),
        'ß' => "Ss".to_owned(),
        'ﬀ' => "Ff".to_owned(),
        'ﬁ' => "Fi".to_owned(),
        'ﬂ' => "Fl".to_owned(),
        'ﬃ' => "Ffi".to_owned(),
        'ﬄ' => "Ffl".to_owned(),
        'ﬅ' | 'ﬆ' => "St".to_owned(),
        _ => character.to_uppercase().collect(),
    }
}

fn is_cased(character: char) -> bool {
    character.is_lowercase()
        || character.is_uppercase()
        || matches!(character, 'ǅ' | 'ǈ' | 'ǋ' | 'ǲ')
}

fn is_case_ignorable(character: char) -> bool {
    matches!(
        character,
        '\'' | '.'
            | ':'
            | '^'
            | '`'
            | '\u{00A8}'
            | '\u{00AD}'
            | '\u{00AF}'
            | '\u{00B4}'
            | '\u{00B7}'
            | '\u{00B8}'
            | '\u{2018}'
            | '\u{2019}'
            | '\u{2024}'
            | '\u{2027}'
            | '\u{02B0}'..='\u{036F}'
    )
}

fn is_upper_case_letter(character: char) -> bool {
    character.is_uppercase()
        && !matches!(
            character,
            '\u{2160}'..='\u{216F}' | '\u{24B6}'..='\u{24CF}' | '\u{1F130}'..='\u{1F189}'
        )
}

#[cfg(test)]
mod tests {
    use super::{headline, replace_last, studly};
    use serde_json::Value;

    const PHP_SCHEMA: &str = include_str!("../tests/fixtures/php-schema-sqlite.json");

    fn php_results(helper: &str) -> Vec<(String, String)> {
        let fixture: Value = serde_json::from_str(PHP_SCHEMA).unwrap();
        let results = fixture[helper].as_object().unwrap();

        assert!(!results.is_empty(), "the {helper} fixture is empty");

        results
            .iter()
            .map(|(value, result)| (value.clone(), result.as_str().unwrap().to_owned()))
            .collect()
    }

    #[test]
    fn it_headlines_like_laravels_str_headline() {
        for (value, expected) in php_results("headline") {
            assert_eq!(headline(&value), expected, "headline of {value:?}");
        }
    }

    #[test]
    fn it_studly_cases_like_laravels_str_studly() {
        for (value, expected) in php_results("studly") {
            assert_eq!(studly(&value), expected, "studly of {value:?}");
        }
    }

    #[test]
    fn it_replaces_the_last_occurrence_like_laravels_str_replace_last() {
        assert_eq!(replace_last("author_id", "_id", ""), "author");
        assert_eq!(replace_last("id_card_id", "_id", ""), "id_card");
        assert_eq!(replace_last("name", "_id", ""), "name");
        assert_eq!(replace_last("name", "", "x"), "name");
    }
}
