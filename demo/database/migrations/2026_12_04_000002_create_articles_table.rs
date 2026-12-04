use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("articles", |table| {
            table.id();
            table.string("title");
            table.string("slug").nullable();
            table.text("body").nullable();
            table.boolean("is_published");
            table.decimal("price", 8, 2);
            table.date_time("published_at").nullable();
            table.foreign_id("author_id");
            table.foreign_id("category_id").nullable();
            table.integer("editor_id").nullable();
            table.string("type").nullable();
            table.date("published_on").nullable();
            table.time("starts_at").nullable();
            table.double("rating").nullable();
            table.uuid("reference").nullable();
            table.timestamps();
        })
        .await
}
