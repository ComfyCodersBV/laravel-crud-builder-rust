use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

use laravel::Application;
use laravel::db::sqlx::AssertSqlSafe;
use laravel::db::{self, AnyConnection};
use laravel::testing::MakesConsoleRequests;
use tranquil_tools_crud_builder::{MakeCrud, ResourceNames, page_contents};

static PROJECTS: AtomicUsize = AtomicUsize::new(0);

const TABLES: &str = r#"
create table "authors" ("id" integer primary key autoincrement not null, "name" varchar not null);
create table "categories" ("id" integer primary key autoincrement not null, "title" varchar not null);
create table "articles" ("id" integer primary key autoincrement not null, "title" varchar not null, "slug" varchar, "body" text, "is_published" tinyint(1) not null, "price" numeric not null, "rating" float, "views" integer not null, "published_on" date, "published_at" datetime, "starts_at" time, "author_id" integer not null, "category_id" integer, "type" varchar not null, "created_at" datetime, "updated_at" datetime)
"#;

const ARTICLE_MODEL: &str =
    "use laravel::model::model;\n\n#[model]\npub struct Article {\n    pub id: i64,\n}\n";
const AUTHOR_MODEL: &str =
    "use laravel::model::model;\n\n#[model]\npub struct Author {\n    pub id: i64,\n}\n";

const INDEX_PAGE: &str = include_str!("../resources/stubs/index-page.stub");
const SHOW_PAGE: &str = include_str!("../resources/stubs/show-page.stub");
const FORM_PAGE: &str = include_str!("../resources/stubs/form-page.stub");

const FULL_COMMAND: &str = "make:crud Article --model=Article --pages --destroy";

fn project_app() -> Application {
    let path = std::env::temp_dir().join(format!(
        "crud-builder-make-crud-{}-{}",
        std::process::id(),
        PROJECTS.fetch_add(1, Ordering::SeqCst)
    ));
    let _ = fs::remove_dir_all(&path);

    fs::create_dir_all(&path).unwrap();

    Application::configure()
        .for_testing(&path)
        .with_env("APP_URL", "http://localhost")
        .with_env("DB_CONNECTION", "testing")
        .with_env("DATABASE_URL", "sqlite::memory:")
        .with_commands(|commands, _| {
            commands.add::<MakeCrud>();
        })
        .create()
}

struct Project {
    path: PathBuf,
}

impl Project {
    fn current() -> Self {
        Self {
            path: laravel::config().app.base_path.clone(),
        }
    }

    async fn with_tables(self) -> Self {
        let connection = db::default_connection().unwrap();

        create_tables(&connection).await;

        self
    }

    fn with_models(self) -> Self {
        self.write("src/models/article.rs", ARTICLE_MODEL);
        self.write("src/models/author.rs", AUTHOR_MODEL);

        self
    }

    fn read(&self, file: &str) -> String {
        fs::read_to_string(self.path.join(file)).unwrap_or_else(|error| panic!("{file}: {error}"))
    }

    fn exists(&self, file: &str) -> bool {
        self.path.join(file).exists()
    }

    fn write(&self, file: &str, contents: &str) {
        let path = self.path.join(file);

        fs::create_dir_all(path.parent().unwrap_or(Path::new("."))).unwrap();
        fs::write(path, contents).unwrap();
    }
}

impl Drop for Project {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

async fn create_tables(connection: &AnyConnection) {
    for statement in TABLES
        .split(";\n")
        .map(str::trim)
        .filter(|statement| !statement.is_empty())
    {
        connection
            .query(AssertSqlSafe(statement.to_owned()))
            .unprepared()
            .await
            .unwrap_or_else(|error| panic!("{statement}: {error}"));
    }
}

#[laravel::test(app = project_app)]
async fn it_generates_a_crud_resource_from_the_schema(app: Application) {
    let project = Project::current().with_models().with_tables().await;

    app.command(FULL_COMMAND)
        .await
        .assert_successful()
        .assert_error_output_contains("Detected 13 column(s) on [articles]:")
        .assert_output_contains("    - is_published (tinyint)\n")
        .assert_output_contains("    - slug (varchar, nullable)\n")
        .assert_error_output_contains(
            "Handlers [src/http/handlers/articles.rs] created successfully.",
        )
        .assert_error_output_contains("Form [src/forms/article_form.rs] created successfully.")
        .assert_error_output_contains("Table [src/tables/article_table.rs] created successfully.")
        .assert_error_output_contains(
            "Vue page [resources/js/pages/Articles/Index.vue] created successfully.",
        )
        .assert_output_contains("Add `pub mod articles;` to src/http/handlers/mod.rs.")
        .assert_output_contains("Add `pub mod article_form;` to src/forms/mod.rs.")
        .assert_output_contains("Add `pub mod article_table;` to src/tables/mod.rs.")
        .assert_error_output_contains("Add to src/routes/web.rs:")
        .assert_output_contains("    use crate::http::handlers::articles;")
        .assert_output_contains("    resource!(articles);");

    let handlers = project.read("src/http/handlers/articles.rs");

    for expected in [
        "use laravel::inertia::{self, Page, props};\nuse laravel::numeric::Decimal;\nuse laravel::prelude::*;\nuse laravel::time::civil::{Date, DateTime, Time};\nuse tranquil_tools_crud_builder::crud_translation;\nuse tranquil_tools_form_builder::FormDefinition;\nuse tranquil_tools_table_builder::TableDefinition;\n\nuse crate::forms::article_form::ArticleForm;\nuse crate::models::Article;\nuse crate::tables::article_table::ArticleTable;\n",
        "#[laravel::input(fills = Article)]\npub struct ArticleInput {\n    pub title: String,\n    pub slug: Option<String>,\n    pub body: Option<String>,\n    #[serde(default)]\n    pub is_published: bool,\n    pub price: Decimal,\n    pub rating: Option<f64>,\n    pub views: i64,\n    pub published_on: Option<Date>,\n    pub published_at: Option<DateTime>,\n    pub starts_at: Option<Time>,\n    pub author_id: i64,\n    pub category_id: Option<i64>,\n    pub r#type: String,\n}\n",
        "        \"Articles/Index\",",
        "            title => \"Articles\",",
        "            title => crud_translation(\"create_title\", \"Article\").await,",
        "            title => crud_translation(\"edit_title\", \"Article\").await,\n            \"destroyRoute\"",
        "pub async fn edit(article: Article, request: Request) -> laravel::Result<Page> {",
        "            \"destroyRoute\" => route!(destroy, &article)?,",
        "    laravel::model::create!(Article { ..input }).await?;",
        "    laravel::model::update!(article { ..input }).await?;",
        "    let flash_message = crud_translation(\"deleted\", \"Article\").await;\n\n    inertia::flash(\"success\", flash_message)?;",
    ] {
        assert!(
            handlers.contains(expected),
            "{expected}\nnot in\n{handlers}"
        );
    }

    let form = project.read("src/forms/article_form.rs");

    for expected in [
        "use serde_json::{Map, Value};\nuse tranquil_tools_form_builder::{\n    Date, DateTime, FormConfig, FormDefinition, Number, Select, Submit, Text, Textarea, Time,\n    Toggle,\n};\n",
        "pub struct ArticleForm {\n    author_options: Map<String, Value>,\n    category_options: Map<String, Value>,\n}\n",
        "            author_options: crate::models::Author::all()\n                .await?\n                .into_iter()\n                .map(|record| (record.id.to_string(), Value::from(record.name)))\n                .collect(),\n            category_options: Map::new(), // TODO: add Category options\n",
        "            .field(Text::make(\"title\").label(\"Title\").required(true))\n",
        "            .field(Textarea::make(\"body\").label(\"Body\"))\n",
        "            .field(\n                Toggle::make(\"is_published\")\n                    .label(\"Is Published\")\n                    .required(true),\n            )\n",
        "            .field(\n                Select::make(\"author_id\")\n                    .label(\"Author\")\n                    .options(&self.author_options)\n                    .required(true),\n            )\n",
        "            .field(Submit::make())\n",
    ] {
        assert!(form.contains(expected), "{expected}\nnot in\n{form}");
    }

    let table = project.read("src/tables/article_table.rs");

    for expected in [
        "use crate::http::handlers::articles;\nuse crate::models::Article;\n",
        "        Ok(Table::for_model(Article::query())\n            .with_global_search([\"title\", \"slug\"])\n            .column(Column::new(\"id\").label(\"Id\").sortable())\n",
        "            .column(Column::new(\"body\").label(\"Body\"))\n",
        "            .row_link(RowLink::new(|article: &Article| {\n                route!(articles::show, article).ok()\n            }))\n            .paginate(25))\n",
        "    const NAME: &'static str = \"ArticleTable\";",
    ] {
        assert!(table.contains(expected), "{expected}\nnot in\n{table}");
    }

    let names = ResourceNames::parse("Article").unwrap();

    assert_eq!(
        project.read("resources/js/pages/Articles/Index.vue"),
        page_contents(&names, INDEX_PAGE)
    );
    assert_eq!(
        project.read("resources/js/pages/Articles/Show.vue"),
        page_contents(&names, SHOW_PAGE)
    );
    assert_eq!(
        project.read("resources/js/pages/Articles/Form.vue"),
        page_contents(&names, FORM_PAGE)
    );
}

#[laravel::test(app = project_app)]
async fn it_generates_an_empty_form_and_table_without_the_model(app: Application) {
    let project = Project::current().with_tables().await;

    app.command(FULL_COMMAND)
        .await
        .assert_successful()
        .assert_error_output_contains(
            "Model [Article] not found in src/models - generating empty Form/Table.",
        );

    let form = project.read("src/forms/article_form.rs");

    assert!(form.contains("pub struct ArticleForm;"));
    assert!(form.contains("        Ok(Self)\n"));
    assert!(!form.contains("::make(\"title\")"));

    let table = project.read("src/tables/article_table.rs");

    assert!(table.contains(
        "        Ok(Table::for_model(Article::query())\n            .column(Column::new(\"id\").label(\"ID\").sortable())\n            .row_link("
    ));
    assert!(
        project
            .read("src/http/handlers/articles.rs")
            .contains("pub struct ArticleInput {\n}")
    );
}

#[laravel::test(app = project_app)]
async fn it_skips_detection_for_an_empty_model(app: Application) {
    let project = Project::current().with_models().with_tables().await;

    app.command("make:crud Article --model= --pages --destroy")
        .await
        .assert_successful()
        .assert_error_output_missing("Detected");

    assert!(
        project
            .read("src/forms/article_form.rs")
            .contains("pub struct ArticleForm;")
    );
}

#[laravel::test(app = project_app)]
async fn it_warns_when_the_table_has_no_columns(app: Application) {
    let project = Project::current().with_models();

    app.command(FULL_COMMAND)
        .await
        .assert_successful()
        .assert_error_output_contains("No columns detected on [articles].");

    let table = project.read("src/tables/article_table.rs");

    assert!(
        table.contains("        Ok(Table::for_model(Article::query())\n            .row_link(")
    );
}

#[laravel::test(app = project_app)]
async fn it_fails_when_the_handlers_exist_and_overwrites_them_with_force(app: Application) {
    let project = Project::current().with_models().with_tables().await;

    project.write("src/http/handlers/articles.rs", "mine");

    app.command(FULL_COMMAND)
        .await
        .assert_exit_code(1)
        .assert_error_output_contains("Handlers [src/http/handlers/articles.rs] already exist.")
        .assert_error_output_contains(
            "Could not create the handlers - nothing else was generated.",
        );

    assert_eq!(project.read("src/http/handlers/articles.rs"), "mine");
    assert!(!project.exists("src/forms/article_form.rs"));
    assert!(!project.exists("resources/js/pages/Articles/Index.vue"));

    app.command(&format!("{FULL_COMMAND} --force"))
        .await
        .assert_successful();

    assert!(
        project
            .read("src/http/handlers/articles.rs")
            .contains("pub async fn index(")
    );
}

#[laravel::test(app = project_app)]
async fn it_keeps_an_existing_form_table_and_pages_unless_forced(app: Application) {
    let project = Project::current().with_models().with_tables().await;

    project.write("src/forms/article_form.rs", "form");
    project.write("src/tables/article_table.rs", "table");
    project.write("resources/js/pages/Articles/Show.vue", "show");

    app.command(FULL_COMMAND)
        .await
        .assert_successful()
        .assert_error_output_contains("Form already exists: [src/forms/article_form.rs]")
        .assert_error_output_contains("Table already exists: [src/tables/article_table.rs]")
        .assert_error_output_contains(
            "Vue page already exists: resources/js/pages/Articles/Show.vue",
        );

    assert_eq!(project.read("src/forms/article_form.rs"), "form");
    assert_eq!(project.read("src/tables/article_table.rs"), "table");
    assert_eq!(project.read("resources/js/pages/Articles/Show.vue"), "show");
    assert!(project.exists("resources/js/pages/Articles/Index.vue"));
}

#[laravel::test(app = project_app)]
async fn it_refuses_names_that_would_not_compile(app: Application) {
    let project = Project::current();

    for name in ["blog.post", "Type", "Self", "Mod", "Admin/Article"] {
        app.command(&format!("make:crud {name} --pages --destroy"))
            .await
            .assert_exit_code(1)
            .assert_error_output_contains("is not a valid resource name");
    }

    for model in [
        "Table",
        "Request",
        "Input",
        "Inertia",
        "Option",
        "FormDefinition",
        "FlashMessage",
        "type",
        "Article-Model",
        "ArticleForm",
    ] {
        app.command(&format!(
            "make:crud Article --model={model} --pages --destroy"
        ))
        .await
        .assert_exit_code(1)
        .assert_error_output_contains("is not a valid model name");
    }

    assert!(!project.exists("src"));
    assert!(!project.exists("resources"));
}

#[laravel::test(app = project_app)]
async fn it_accepts_names_that_only_the_form_or_a_text_uses(app: Application) {
    let project = Project::current();

    for (name, model) in [("Email", "Email"), ("Create", "Article")] {
        app.command(&format!(
            "make:crud {name} --model={model} --pages --destroy"
        ))
        .await
        .assert_exit_code(0);
    }

    app.command("make:crud Article --model=Create --pages --destroy")
        .await
        .assert_exit_code(1)
        .assert_error_output_contains("is not a valid model name");

    assert!(project.exists("src/http/handlers/emails.rs"));
    assert!(project.exists("src/http/handlers/creates.rs"));
}

#[laravel::test(app = project_app)]
async fn it_uses_the_shared_pages(app: Application) {
    let project = Project::current().with_models().with_tables().await;

    app.command("make:crud Article --model=Article --shared --destroy")
        .await
        .assert_successful()
        .assert_error_output_contains(
            "Using shared Crud/ Vue pages, but [resources/js/pages/Crud/Index.vue] does not exist yet.",
        );

    assert!(!project.exists("resources/js/pages/Articles"));
    assert!(
        project
            .read("src/http/handlers/articles.rs")
            .contains("        \"Crud/Index\",")
    );

    project.write(
        "resources/js/pages/Crud/Index.vue",
        "<template><div /></template>",
    );

    app.command("make:crud Article --model=Article --shared --destroy --force")
        .await
        .assert_successful()
        .assert_error_output_missing("does not exist yet");
}

#[laravel::test(app = project_app)]
async fn it_asks_for_the_model_the_page_style_and_the_delete_button(app: Application) {
    let project = Project::current().with_models().with_tables().await;

    app.command("make:crud Article")
        .expects_question("Model", "Article")
        .expects_choice("Which Vue page style?", "per-resource")
        .expects_confirmation("Add a delete button to the edit form?", false)
        .await
        .assert_successful()
        .assert_error_output_contains("Detected 13 column(s) on [articles]:");

    assert!(
        !project
            .read("src/http/handlers/articles.rs")
            .contains("destroyRoute")
    );
    assert!(project.exists("resources/js/pages/Articles/Form.vue"));
}

#[laravel::test(app = project_app)]
async fn it_writes_into_the_capitalised_pages_directory_when_the_app_uses_it(app: Application) {
    let project = Project::current().with_models().with_tables().await;

    fs::create_dir_all(project.path.join("resources/js/Pages")).unwrap();

    app.command(FULL_COMMAND).await.assert_successful();

    assert!(project.exists("resources/js/Pages/Articles/Index.vue"));
    assert!(!project.exists("resources/js/pages"));
}

#[laravel::test(app = project_app)]
async fn it_names_the_route_parameter_when_the_model_differs_from_the_resource(app: Application) {
    let project = Project::current().with_models().with_tables().await;

    project.write("src/forms.rs", "pub mod post_form;\n");

    app.command("make:crud Post --model=Article --pages --destroy")
        .await
        .assert_successful()
        .assert_output_contains("    resource!(posts).parameters([(\"posts\", \"article\")]);")
        .assert_output_missing("pub mod post_form;");

    let handlers = project.read("src/http/handlers/posts.rs");

    assert!(handlers.contains("#[laravel::input(fills = Article)]\npub struct PostInput {"));
    assert!(handlers.contains("pub async fn show(article: Article) -> laravel::Result<Page> {"));
    assert!(handlers.contains("        \"Posts/Show\","));
}

#[laravel::test(app = project_app)]
async fn it_uses_the_stubs_of_the_application(app: Application) {
    let project = Project::current().with_models().with_tables().await;

    project.write("stubs/crud-form.stub", "struct {{ class }};{{ fields }}\n");
    project.write(
        "stubs/index-page.stub",
        "<!-- {{ resource }} {{ routePrefix }} -->\n",
    );

    app.command(FULL_COMMAND).await.assert_successful();

    assert!(
        project
            .read("src/forms/article_form.rs")
            .starts_with("struct ArticleForm;\n            .field(Text::make(\"title\")")
    );
    assert_eq!(
        project.read("resources/js/pages/Articles/Index.vue"),
        "<!-- Articles articles -->\n"
    );
    assert_eq!(
        project.read("resources/js/pages/Articles/Show.vue"),
        SHOW_PAGE
    );
}

const ARTICLE_POLICY: &str = "use laravel::auth::policy;\n\nuse crate::models::{Article, User};\n\npub struct ArticlePolicy;\n\n#[policy]\nimpl ArticlePolicy {\n    pub fn update(user: &User, article: &Article) -> bool {\n        user.id == article.id\n    }\n}\n";
const USER_MODEL: &str =
    "use laravel::model::model;\n\n#[model]\npub struct User {\n    pub id: i64,\n}\n";

fn editable_count(table: &str) -> usize {
    table.matches(".editable(").count()
}

#[laravel::test(app = project_app)]
async fn it_makes_the_chosen_columns_editable_inline(app: Application) {
    let project = Project::current().with_models().with_tables().await;

    project.write("src/models/user.rs", USER_MODEL);
    project.write("src/policies/article.rs", ARTICLE_POLICY);

    app.command(&format!("{FULL_COMMAND} --editable=title,is_published"))
        .await
        .assert_successful()
        .assert_error_output_missing("cannot be edited inline")
        .assert_error_output_missing("not found");

    let table = project.read("src/tables/article_table.rs");

    for expected in [
        "use std::sync::Arc;\n\nuse laravel::prelude::*;\nuse serde_json::{Map, Value};\nuse tranquil_tools_table_builder::{Column, Editable, RowLink, Table, TableDefinition};\n\nuse crate::http::handlers::articles;\nuse crate::models::{Article, User};\nuse crate::policies::ArticlePolicy;\n",
        "    async fn table(&self, request: &Request) -> laravel::Result<Table<Article>> {\n        let signed_in = request.user::<User>().await?.map(Arc::new);\n        let title_editor = Editable::text()\n            .required()\n            .can(can_update(signed_in.clone()));\n        let is_published_editor = Editable::toggle().can(can_update(signed_in.clone()));\n\n        Ok(Table::for_model(Article::query())\n",
        "            .column(\n                Column::new(\"title\")\n                    .label(\"Title\")\n                    .sortable()\n                    .editable(title_editor),\n            )\n",
        "            .column(\n                Column::new(\"is_published\")\n                    .label(\"Is Published\")\n                    .sortable()\n                    .boolean()\n                    .editable(is_published_editor),\n            )\n",
        "            .column(Column::new(\"views\").label(\"Views\").sortable())\n",
        "    }\n\n    async fn authorize_edit(&self, request: &Request, _column: &str) -> bool {\n        request.user::<User>().await.ok().flatten().is_some()\n    }\n\n    async fn from_signed_parameters(",
        "}\n\nfn can_update(signed_in: Option<Arc<User>>) -> impl Fn(&Article) -> bool + Send + Sync + 'static {\n    move |article: &Article| {\n        signed_in\n            .as_deref()\n            .is_some_and(|signed_in| ArticlePolicy::update(signed_in, article))\n    }\n}\n",
    ] {
        assert!(table.contains(expected), "{expected}\nnot in\n{table}");
    }

    assert_eq!(editable_count(&table), 2);
}

#[laravel::test(app = project_app)]
async fn it_makes_every_suitable_column_editable_with_a_bare_editable(app: Application) {
    let project = Project::current().with_models().with_tables().await;

    project.write("src/models/user.rs", USER_MODEL);
    project.write(
        "src/models/article.rs",
        &format!("{ARTICLE_MODEL}\npub struct ArticlePolicy;\n"),
    );

    app.command(&format!("{FULL_COMMAND} --editable"))
        .await
        .assert_successful()
        .assert_error_output_missing("not found");

    let table = project.read("src/tables/article_table.rs");

    assert_eq!(editable_count(&table), 7);

    for expected in [
        "use crate::models::{Article, ArticlePolicy, User};\n\n",
        "        let price_editor = Editable::number()\n            .decimals(2)\n            .required()\n            .can(can_update(signed_in.clone()));\n",
        "        let rating_editor = Editable::number()\n            .decimals(2)\n            .can(can_update(signed_in.clone()));\n",
        "        let views_editor = Editable::number()\n            .required()\n            .can(can_update(signed_in.clone()));\n",
        "        let slug_editor = Editable::text().can(can_update(signed_in.clone()));\n",
        "            .column(Column::new(\"body\").label(\"Body\"))\n",
        "            .column(Column::new(\"author_id\").label(\"Author Id\").sortable())\n",
        "            .column(Column::new(\"id\").label(\"Id\").sortable())\n",
        "            .column(Column::new(\"published_on\").label(\"Published On\").sortable())\n",
    ] {
        assert!(table.contains(expected), "{expected}\nnot in\n{table}");
    }
}

#[laravel::test(app = project_app)]
async fn it_warns_about_requested_columns_that_cannot_be_edited_inline(app: Application) {
    let project = Project::current().with_models().with_tables().await;

    app.command(&format!(
        "{FULL_COMMAND} --editable=title,body,missing,id,created_at"
    ))
    .await
    .assert_successful()
    .assert_error_output_contains("Column [body] cannot be edited inline - it stays read only.")
    .assert_error_output_contains("Column [missing] cannot be edited inline")
    .assert_error_output_contains("Column [id] cannot be edited inline")
    .assert_error_output_contains("Column [created_at] cannot be edited inline")
    .assert_error_output_contains("Model [User] not found in src/models")
    .assert_error_output_contains("Policy [ArticlePolicy] not found in src/models or src/policies");

    assert_eq!(
        editable_count(&project.read("src/tables/article_table.rs")),
        1
    );
}

#[laravel::test(app = project_app)]
async fn it_keeps_every_column_read_only_without_editable(app: Application) {
    let project = Project::current().with_models().with_tables().await;

    app.command(FULL_COMMAND).await.assert_successful();

    let table = project.read("src/tables/article_table.rs");

    assert!(!table.contains("Editable"));
    assert!(!table.contains("authorize_edit"));
    assert!(table.contains("    async fn table(&self, _request: &Request)"));
    assert!(table.ends_with("        Ok(Self)\n    }\n}\n"));
}

#[laravel::test(app = project_app)]
async fn it_keeps_columns_read_only_with_a_table_stub_without_the_edit_placeholders(
    app: Application,
) {
    let project = Project::current().with_models().with_tables().await;

    project.write(
        "stubs/crud-table.stub",
        "{{ imports }}\nstruct {{ class }};{{ columns }}\n",
    );

    app.command(&format!("{FULL_COMMAND} --editable"))
        .await
        .assert_successful()
        .assert_error_output_contains("The table stub has no {{ request }}");

    assert_eq!(
        editable_count(&project.read("src/tables/article_table.rs")),
        0
    );
}

#[laravel::test(app = project_app)]
async fn it_takes_an_editable_star_as_a_column_name(app: Application) {
    let project = Project::current().with_models().with_tables().await;

    app.command(&format!("{FULL_COMMAND} --editable=*"))
        .await
        .assert_successful()
        .assert_error_output_contains("Column [*] cannot be edited inline - it stays read only.");

    assert_eq!(
        editable_count(&project.read("src/tables/article_table.rs")),
        0
    );
}

#[laravel::test(app = project_app)]
async fn it_reserves_the_names_of_the_editable_table_only_for_editable_columns(app: Application) {
    let project = Project::current().with_models().with_tables().await;

    app.command("make:crud Arc --model=Article --pages --destroy")
        .await
        .assert_exit_code(0);

    app.command("make:crud Editable --model=Article --pages --destroy --editable")
        .await
        .assert_exit_code(1)
        .assert_error_output_contains("is a name the editable table uses");

    assert!(project.exists("src/http/handlers/arcs.rs"));
    assert!(!project.exists("src/http/handlers/editables.rs"));
}
