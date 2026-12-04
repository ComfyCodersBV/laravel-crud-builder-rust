use laravel::model::model;

#[model]
pub struct Author {
    pub id: i64,
    pub name: String,
}
