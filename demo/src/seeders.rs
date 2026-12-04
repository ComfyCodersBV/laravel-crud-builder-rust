use laravel::db::{self, seeder};

#[seeder(default)]
pub async fn database() -> laravel::Result<()> {
    for (id, name) in [(1, "Ada Lovelace"), (2, "Grace Hopper")] {
        db::query!("INSERT INTO authors (id, name) VALUES ({id}, {name})")
            .insert()
            .await?;
    }

    for (id, title) in [(1, "News"), (2, "Guides")] {
        db::query!("INSERT INTO categories (id, title) VALUES ({id}, {title})")
            .insert()
            .await?;
    }

    for (title, slug, price, author_id, category_id) in [
        ("Hello world", "hello-world", "9.99", 1, 1),
        ("Writing a compiler", "writing-a-compiler", "24.50", 2, 2),
    ] {
        db::query!(
            "INSERT INTO articles (title, slug, is_published, price, author_id, category_id) VALUES ({title}, {slug}, 1, {price}, {author_id}, {category_id})"
        )
        .insert()
        .await?;
    }

    Ok(())
}
