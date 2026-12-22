use laravel::auth::policy;

use crate::models::{Article, User};

pub struct ArticlePolicy;

#[policy]
impl ArticlePolicy {
    pub fn update(user: &User, article: &Article) -> bool {
        user.id == article.author_id
    }
}
