use laravel::model::{BelongsTo, model};
use laravel::numeric::Decimal;
use laravel::time::Timestamp;
use laravel::time::civil::{Date, DateTime, Time};

use crate::models::{Author, Category};

#[model]
pub struct Article {
    pub id: i64,
    pub title: String,
    pub slug: Option<String>,
    pub body: Option<String>,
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
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,

    #[belongs_to]
    pub author: BelongsTo<Author>,
    #[belongs_to]
    pub category: BelongsTo<Option<Category>>,
}
