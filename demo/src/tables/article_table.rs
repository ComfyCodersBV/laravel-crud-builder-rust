use laravel::prelude::*;
use serde_json::{Map, Value};
use tranquil_tools_table_builder::{Column, RowLink, Table, TableDefinition};

use crate::http::handlers::articles;
use crate::models::Article;

pub struct ArticleTable;

impl TableDefinition for ArticleTable {
    type Row = Article;

    const NAME: &'static str = "ArticleTable";

    async fn table(&self, _request: &Request) -> laravel::Result<Table<Article>> {
        Ok(Table::for_model(Article::query())
            .with_global_search(["title", "slug"])
            .column(Column::new("id").label("Id").sortable())
            .column(Column::new("title").label("Title").sortable())
            .column(Column::new("slug").label("Slug").sortable())
            .column(Column::new("body").label("Body"))
            .column(Column::new("is_published").label("Is Published").sortable())
            .column(Column::new("price").label("Price").sortable())
            .column(Column::new("published_at").label("Published At").sortable())
            .column(Column::new("author_id").label("Author Id").sortable())
            .column(Column::new("category_id").label("Category Id").sortable())
            .column(Column::new("editor_id").label("Editor Id").sortable())
            .column(Column::new("type").label("Type").sortable())
            .column(Column::new("published_on").label("Published On").sortable())
            .column(Column::new("starts_at").label("Starts At"))
            .column(Column::new("rating").label("Rating").sortable())
            .column(Column::new("reference").label("Reference").sortable())
            .column(Column::new("created_at").label("Created At").sortable())
            .column(Column::new("updated_at").label("Updated At").sortable())
            .row_link(RowLink::new(|article: &Article| {
                route!(articles::show, article).ok()
            }))
            .paginate(25))
    }

    async fn from_signed_parameters(
        _parameters: Map<String, Value>,
        _request: &Request,
    ) -> laravel::Result<Self> {
        Ok(Self)
    }
}
