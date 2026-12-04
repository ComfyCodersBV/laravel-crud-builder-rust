use laravel::inertia::{self, Page, props};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::civil::{Date, DateTime, Time};
use tranquil_tools_crud_builder::crud_translation;
use tranquil_tools_form_builder::FormDefinition;
use tranquil_tools_table_builder::TableDefinition;

use crate::forms::article_form::ArticleForm;
use crate::models::Article;
use crate::tables::article_table::ArticleTable;

#[laravel::input(fills = Article)]
pub struct ArticleInput {
    pub title: String,
    pub slug: Option<String>,
    pub body: Option<String>,
    #[serde(default)]
    pub is_published: bool,
    pub price: Decimal,
    pub published_at: Option<DateTime>,
    pub author_id: i64,
    pub category_id: Option<i64>,
    pub editor_id: Option<i64>,
    pub r#type: Option<String>,
    pub published_on: Option<Date>,
    pub starts_at: Option<Time>,
    pub rating: Option<f64>,
    pub reference: Option<String>,
}

pub async fn index(request: Request) -> laravel::Result<Page> {
    let table = ArticleTable.render(&request).await?;

    Ok(inertia::render(
        "Articles/Index",
        props! {
            table => table,
            title => "Articles",
            "createRoute" => route!(create)?,
        },
    ))
}

pub async fn show(article: Article) -> laravel::Result<Page> {
    Ok(inertia::render(
        "Articles/Show",
        props! {
            record => &article,
            title => "Article",
            "editRoute" => route!(edit, &article)?,
            "indexRoute" => route!(index)?,
        },
    ))
}

pub async fn create(request: Request) -> laravel::Result<Page> {
    let form = ArticleForm::load()
        .await?
        .form()
        .id(ArticleForm::id())
        .action(route!(store)?)
        .method("POST")
        .render(&request)
        .await?;

    Ok(inertia::render(
        "Articles/Form",
        props! {
            form => form,
            title => crud_translation("create_title", "Article").await,
        },
    ))
}

pub async fn store(request: Request) -> laravel::Result<Redirect> {
    ArticleForm::load().await?.validate(&request).await?;

    let input: ArticleInput = request.parse()?;

    laravel::model::create!(Article { ..input }).await?;

    let flash_message = crud_translation("created", "Article").await;

    inertia::flash("success", flash_message)?;

    Ok(redirect!(index))
}

pub async fn edit(article: Article, request: Request) -> laravel::Result<Page> {
    let form = ArticleForm::load()
        .await?
        .form()
        .id(ArticleForm::id())
        .fill(&article)
        .action(route!(update, &article)?)
        .method("PATCH")
        .render(&request)
        .await?;

    Ok(inertia::render(
        "Articles/Form",
        props! {
            form => form,
            title => crud_translation("edit_title", "Article").await,
            "destroyRoute" => route!(destroy, &article)?,
        },
    ))
}

pub async fn update(mut article: Article, request: Request) -> laravel::Result<Redirect> {
    ArticleForm::load().await?.validate(&request).await?;

    let input: ArticleInput = request.parse()?;

    laravel::model::update!(article { ..input }).await?;

    let flash_message = crud_translation("updated", "Article").await;

    inertia::flash("success", flash_message)?;

    Ok(redirect!(index))
}

pub async fn destroy(article: Article) -> laravel::Result<Redirect> {
    article.delete().await?;

    let flash_message = crud_translation("deleted", "Article").await;

    inertia::flash("success", flash_message)?;

    Ok(redirect!(index))
}
