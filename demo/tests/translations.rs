use app::seeders;
use laravel::testing::prelude::*;
use serde_json::json;
use tranquil_tools_form_builder::FormBuilderServiceProvider;

fn dutch_app() -> Application {
    app::configure()
        .with_providers(|providers| {
            providers.add(FormBuilderServiceProvider::new().locale("nl"));
        })
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs([
            ("DATABASE_URL", "sqlite::memory:"),
            ("INERTIA_SSR", "false"),
            ("SESSION_DRIVER", "memory"),
            ("CACHE_STORE", "memory"),
        ])
        .refresh_database()
        .create()
}

#[laravel::test(app = dutch_app)]
async fn the_handlers_speak_dutch_in_a_dutch_application(app: Application) {
    app.seed(seeders::database).await;

    app.get("/articles/create")
        .await
        .assert_inertia()
        .component("Articles/Form")
        .equals("title", "Article aanmaken")
        .equals("vue_crud_builder_translations.create", "Aanmaken");

    app.get("/articles/1/edit")
        .await
        .assert_inertia()
        .equals("title", "Article bewerken");

    app.post("/articles")
        .json(json!({
            "title": "Hallo",
            "price": "1.00",
            "author_id": 1,
            "is_published": false,
        }))
        .follow_redirects()
        .await
        .assert_inertia()
        .component("Articles/Index")
        .flash("success", "Article aangemaakt.");

    app.patch("/articles/1")
        .json(json!({
            "title": "Hallo wereld",
            "price": "2.00",
            "author_id": 1,
            "is_published": true,
        }))
        .follow_redirects()
        .await
        .assert_inertia()
        .flash("success", "Article bijgewerkt.");

    app.delete("/articles/2")
        .follow_redirects()
        .await
        .assert_inertia()
        .flash("success", "Article verwijderd.");
}
