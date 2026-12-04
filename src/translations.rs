use serde_json::{Map, Value};

pub const TRANSLATIONS_PROP: &str = "vue_crud_builder_translations";

const FALLBACK_LOCALE: &str = "en";

const TRANSLATIONS: [(&str, &str); 2] = [
    ("en", include_str!("../resources/lang/en/crud.json")),
    ("nl", include_str!("../resources/lang/nl/crud.json")),
];

#[must_use]
pub fn translations(locale: &str) -> Value {
    let mut translated = lines(FALLBACK_LOCALE);

    translated.extend(lines(locale));

    Value::Object(translated)
}

fn lines(locale: &str) -> Map<String, Value> {
    TRANSLATIONS
        .iter()
        .find(|(known, _)| *known == locale)
        .and_then(|(_, contents)| serde_json::from_str(contents).ok())
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::translations;

    #[test]
    fn it_translates_to_dutch_and_falls_back_to_english() {
        assert_eq!(translations("nl")["delete"], "Verwijderen");
        assert_eq!(translations("de")["delete"], "Delete");
        assert_eq!(
            translations("en")["delete_confirm"],
            "Are you sure you want to delete this record?"
        );
    }
}
