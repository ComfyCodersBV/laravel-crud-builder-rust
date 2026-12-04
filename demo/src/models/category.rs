use laravel::model::model;

#[model]
pub struct Category {
    pub id: i64,
    pub title: String,
}
