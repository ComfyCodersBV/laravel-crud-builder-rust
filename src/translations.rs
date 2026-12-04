use serde_json::{Map, Value};
use tranquil_tools_form_builder::FormSettings;

pub const TRANSLATIONS_PROP: &str = "vue_crud_builder_translations";

const FALLBACK_LOCALE: &str = "en";
const TRANSLATION_NAMESPACE: &str = "vue-crud-builder::crud";
const NAME_PLACEHOLDER: &str = "name";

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

#[must_use]
pub fn translate(locale: &str, key: &str, name: &str) -> String {
    let Some(line) = translations(locale)
        .get(key)
        .and_then(Value::as_str)
        .map(str::to_owned)
    else {
        return format!("{TRANSLATION_NAMESPACE}.{key}");
    };

    line.replace(
        &format!(":{}", NAME_PLACEHOLDER.to_uppercase()),
        &name.to_uppercase(),
    )
    .replace(
        &format!(":{}", upper_first(NAME_PLACEHOLDER)),
        &upper_first(name),
    )
    .replace(&format!(":{NAME_PLACEHOLDER}"), name)
}

pub async fn crud_translation(key: &str, name: &str) -> String {
    translate(FormSettings::current().await.locale(), key, name)
}

fn upper_first(text: &str) -> String {
    let mut characters = text.chars();

    match characters.next() {
        Some(first) => first.to_uppercase().chain(characters).collect(),
        None => String::new(),
    }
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
    use super::{translate, translations};

    #[test]
    fn it_translates_to_dutch_and_falls_back_to_english() {
        assert_eq!(translations("nl")["delete"], "Verwijderen");
        assert_eq!(translations("de")["delete"], "Delete");
        assert_eq!(
            translations("en")["delete_confirm"],
            "Are you sure you want to delete this record?"
        );
    }

    #[test]
    fn it_fills_in_the_name_as_laravel_does() {
        assert_eq!(translate("nl", "created", "Product"), "Product aangemaakt.");
        assert_eq!(translate("en", "edit_title", "Blog Post"), "Edit Blog Post");
        assert_eq!(translate("de", "create_title", "Product"), "Create Product");
        assert_eq!(
            translate("nl", "missing", "Product"),
            "vue-crud-builder::crud.missing"
        );
    }
}
