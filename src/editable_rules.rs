use serde_json::Value;

pub fn max_characters(
    label: &str,
    max: usize,
) -> impl Fn(&Value) -> Result<(), String> + Send + Sync + 'static {
    let message = format!("The {label} field must not be greater than {max} characters.");

    move |value: &Value| match value.as_str() {
        Some(text) if text.chars().count() > max => Err(message.clone()),
        _ => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::max_characters;

    #[test]
    fn it_refuses_text_longer_than_the_maximum() {
        let rule = max_characters("Title", 3);

        assert_eq!(rule(&json!("abc")), Ok(()));
        assert_eq!(rule(&json!("äöü")), Ok(()));
        assert_eq!(
            rule(&json!("abcd")),
            Err("The Title field must not be greater than 3 characters.".to_owned())
        );
        assert_eq!(rule(&json!(12345)), Ok(()));
    }
}
