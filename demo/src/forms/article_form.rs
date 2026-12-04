use serde_json::{Map, Value};
use tranquil_tools_form_builder::{
    Date, DateTime, FormConfig, FormDefinition, Number, Select, Submit, Text, Textarea, Time,
    Toggle,
};

pub struct ArticleForm {
    author_options: Map<String, Value>,
    category_options: Map<String, Value>,
    editor_options: Map<String, Value>,
}

impl ArticleForm {
    pub async fn load() -> laravel::Result<Self> {
        Ok(Self {
            author_options: crate::models::Author::all()
                .await?
                .into_iter()
                .map(|record| (record.id.to_string(), Value::from(record.name)))
                .collect(),
            category_options: crate::models::Category::all()
                .await?
                .into_iter()
                .map(|record| (record.id.to_string(), Value::from(record.title)))
                .collect(),
            editor_options: Map::new(), // TODO: add Editor options
        })
    }
}

impl FormDefinition for ArticleForm {
    fn form(&self) -> FormConfig {
        FormConfig::new()
            .class("space-y-4")
            .field(Text::make("title").label("Title").required(true))
            .field(Text::make("slug").label("Slug"))
            .field(Textarea::make("body").label("Body"))
            .field(
                Toggle::make("is_published")
                    .label("Is Published")
                    .required(true),
            )
            .field(Number::make("price").label("Price").required(true))
            .field(DateTime::make("published_at").label("Published At"))
            .field(
                Select::make("author_id")
                    .label("Author")
                    .options(&self.author_options)
                    .required(true),
            )
            .field(
                Select::make("category_id")
                    .label("Category")
                    .options(&self.category_options),
            )
            .field(
                Select::make("editor_id")
                    .label("Editor")
                    .options(&self.editor_options),
            )
            .field(Text::make("type").label("Type"))
            .field(Date::make("published_on").label("Published On"))
            .field(Time::make("starts_at").label("Starts At"))
            .field(Number::make("rating").label("Rating"))
            .field(Text::make("reference").label("Reference"))
            .field(Submit::make())
    }
}
