# tranquil-tools-crud-builder

A [Laravel Rust](https://laravel.com/rust/docs) port of [`tranquil-tools/laravel-vue-crud-builder`](https://github.com/ComfyCodersBV/laravel-vue-crud-builder). Its `make:crud` command generates the handlers, form, table and Vue pages of a CRUD resource, as the PHP package's `make:crud` does, built on [`tranquil-tools-form-builder`](https://github.com/ComfyCodersBV/laravel-form-builder-rust) and [`tranquil-tools-table-builder`](https://github.com/ComfyCodersBV/laravel-table-builder-rust). It reads the database table of the model and detects the form fields and table columns as PHP does.

Its `crud-builder:install` command sets up the Vue side of the application, as the PHP package's `crud-builder:install` does.

The documentation is on [docs.comfycoders.nl](https://docs.comfycoders.nl/laravel-crud-builder-rust/v1/crud-builder/index), together with that of the form and table builder. Its sources are in [`docs/`](docs/index.md).

## Installation

```shell
cargo add tranquil-tools-crud-builder tranquil-tools-form-builder tranquil-tools-table-builder
cargo add serde_json --features preserve_order
```

The generated code uses the form builder, the table builder and `serde_json`, so the application depends on all of them. This crate needs `tranquil-tools-form-builder` 0.5.0 and `tranquil-tools-table-builder` 0.9.0 or newer.

Your application enables the database driver of `laravel-rust`, so no feature is needed there. Only to build the crate on its own, add one: `cargo add tranquil-tools-crud-builder --features sqlite`, or `mysql` or `postgres`.

Laravel Rust has no package discovery, so the application registers the command, and the providers of the form and table builder:

```rust
use tranquil_tools_crud_builder::{InstallCrudBuilder, MakeCrud};
use tranquil_tools_form_builder::FormBuilderServiceProvider;
use tranquil_tools_table_builder::TableBuilderServiceProvider;

Application::configure()
    .with_providers(|providers| {
        providers.add(FormBuilderServiceProvider::new());
        providers.add(TableBuilderServiceProvider::new());
    })
    .with_commands(|commands, _| {
        commands.add::<MakeCrud>();
        commands.add::<InstallCrudBuilder>();
    })
```

The Vue pages read their labels from the `vue_crud_builder_translations` prop, and the table from `vue_table_builder_table_translations`. Share both from your Inertia middleware:

```rust
use laravel::inertia::{self, Props, props};
use laravel::prelude::*;
use tranquil_tools_form_builder::FormSettings;

pub struct HandleInertiaRequests;

impl inertia::Middleware for HandleInertiaRequests {
    async fn share(&self, _request: &Request) -> laravel::Result<Props> {
        let settings = FormSettings::current().await;

        Ok(props! {
            "vue_table_builder_table_translations" => tranquil_tools_table_builder::translations(),
            "vue_crud_builder_translations" => tranquil_tools_crud_builder::translations(settings.locale()),
        })
    }
}
```

`translations(locale)` returns the English or Dutch lines of the PHP package, and English for a line or locale it does not have, as Laravel falls back to `en`. `TRANSLATIONS_PROP` holds the prop name.

Laravel Rust has no application locale or translator. The locale is the one of the form builder, set with `FormBuilderServiceProvider::new().locale("nl")`, `en` by default, as the form builder uses it for its own lines. `translate(locale, key, name)` returns a line with its `:name` filled in, as Laravel's `__('vue-crud-builder::crud.created', ['name' => 'Article'])` does, also `:Name` and `:NAME`. `crud_translation(key, name)` does the same in the locale of the form builder. A key the crate does not have returns `vue-crud-builder::crud.{key}`, as Laravel returns a missing key.

The pages import `@form-builder` and `@table-builder`, the Vue sources of `laravel-vue-form-builder` and `laravel-vue-table-builder`. `crud-builder:install` sets those up.

## Installing the Vue side

A Laravel Rust application has no Composer `vendor/` directory, so the Vue sources of the builders come from npm. They are not on the npm registry: install them from their Git repositories on GitHub. Add `#` and a tag to pin a version, such as `github:ComfyCodersBV/laravel-vue-form-builder#1.29.4`:

```shell
npm install reka-ui @lucide/vue github:ComfyCodersBV/laravel-vue-form-builder github:ComfyCodersBV/laravel-vue-table-builder
cargo run -- crud-builder:install
```

npm puts them in `node_modules/@tranquil-tools/laravel-vue-form-builder` and `node_modules/@tranquil-tools/laravel-vue-table-builder`. The installer:

1. Adds the `@form-builder` and `@table-builder` aliases to the Vite config, resolved with `fileURLToPath(new URL('./node_modules/@tranquil-tools/…/resources/js', import.meta.url))`
2. Adds the matching `paths` to `tsconfig.json`, such as `"@form-builder/types/*": ["./node_modules/@tranquil-tools/laravel-vue-form-builder/resources/js/types/*"]`
3. Adds an `@source` line for each builder to `resources/css/app.css`, such as `@source '../../node_modules/@tranquil-tools/laravel-vue-form-builder/resources/js/**/*.vue';`
4. Warns when `@lucide/vue` is not in `package.json`, and when an alias points into `node_modules` while its package is not in `package.json`, with the `npm install` line to run
5. Checks the Inertia entry file for a layout setup and tells you when there is none
6. Tells you how to get the shared `Crud/` pages when `Crud/Index.vue` does not exist

The patches are those of PHP, with the same messages: the first of `vite.config.ts`, `vite.config.js`, `vite.config.mjs` and `vite.config.mts` gets the missing aliases in its `resolve.alias` block, or a new `resolve` block in `defineConfig({`, and `fileURLToPath` is imported from `node:url`. A `tsconfig.json` gets the missing entries in `compilerOptions.paths`, with its comments kept, and a wildcard such as `"@form-builder/*"` counts as present. An `@source` line goes after the first block of `@source` lines, or at the end of the file. The Inertia entry file is the first of `resources/js/inertia.ts`, `inertia.js`, `app.ts` and `app.js`, and is never changed.

Each step only adds what is missing, so a second run changes nothing. An alias, path or `@source` that is already there is never changed, so an application that resolves the builders from somewhere else, such as the sibling checkouts of the demo, keeps its own. A step whose file is missing or has a shape the installer does not know is skipped with a warning, such as `Could not auto-inject Vite aliases into vite.config.ts. Add them manually (see docs).`, and you add the lines above by hand. A missing `tsconfig.json` is skipped without a message. The command exits with `0`, also after such a warning. Only a file it cannot read as UTF-8 or cannot write stops it with an error.

`install_frontend(base_path, &Frontend::node_modules())` runs the same steps and returns the messages, for use outside the command. `Frontend` holds the aliases, paths, `@source` lines and npm packages to check.

## Generating a CRUD resource

```shell
cargo run -- make:crud Article
```

The command asks for the model, pre-filled with the resource name, for the Vue page style and whether the edit form gets a delete button. `--model`, `--shared` or `--pages`, and `--destroy` skip those questions, so this runs without any:

```shell
cargo run -- make:crud Article --model=Article --pages --destroy
```

| Option | Description |
|---|---|
| `--model=Article`, `-m` | The model, a struct in `src/models`. Skips the model question. An empty `--model=` skips the schema detection and generates an empty form and table |
| `--shared` | Use the shared `Crud/*.vue` pages |
| `--pages` | Generate the Vue pages of this resource |
| `--destroy` | Add a delete button to the edit form, without asking |
| `--editable`, `--editable=title,price` | Make every suitable table column, or the listed ones, editable inline, see [Editable columns](#editable-columns) |
| `--force`, `-f` | Overwrite existing files |

`--shared` wins over `--pages`. Without both, the command asks, with per-resource pages as the default. Run with `--no-interaction` to take every default: the resource name as the model, per-resource pages and a delete button.

### What gets generated

| File | Description |
|---|---|
| `src/http/handlers/articles.rs` | The `index`, `show`, `create`, `store`, `edit`, `update` and `destroy` handlers, and the `ArticleInput` fill struct |
| `src/forms/article_form.rs` | `ArticleForm`, a form definition with the detected fields |
| `src/tables/article_table.rs` | `ArticleTable`, a table definition with the detected columns |
| `resources/js/pages/Articles/Index.vue` | The index page |
| `resources/js/pages/Articles/Show.vue` | The detail page |
| `resources/js/pages/Articles/Form.vue` | The create and edit page |

The Vue pages are the same files PHP 1.10.0 generates, byte for byte. With the shared style no pages are generated, and the handlers render `Crud/Index`, `Crud/Show` and `Crud/Form`. The command warns when `Crud/Index.vue` does not exist yet. This crate ships no shared pages: copy `resources/js/pages/Crud` of the PHP package `tranquil-tools/laravel-vue-crud-builder` into your pages directory. `crud-builder:install` reminds you while they are missing. The pages directory is `resources/js/pages`, or `resources/js/Pages` when the application has that one.

Laravel Rust has no module discovery, so the command prints what to register by hand:

```text
Add `pub mod articles;` to src/http/handlers/mod.rs.
Add `pub mod article_form;` to src/forms/mod.rs.
Add `pub mod article_table;` to src/tables/mod.rs.

Add to src/routes/web.rs:
    use laravel::routing::resource;
    use crate::http::handlers::articles;
    resource!(articles);
```

A line for a module that its parent already declares is left out. The parent is `src/forms.rs` when the application has that file, and `src/forms/mod.rs` otherwise, and the same for the handlers and the tables. Declare `forms`, `tables` and `http::handlers` themselves in `src/lib.rs` and `src/http/mod.rs` once.

`resource!(articles)` registers the seven routes on `/articles` and `/articles/{article}`. The handlers take the model by route model binding, which finds it by the parameter named after the model. When the model differs from the resource, such as `make:crud Post --model=Article`, the command prints `resource!(posts).parameters([("posts", "article")])` so the parameter matches.

### Existing files

When the handlers file exists, the command fails with exit code `1` and generates nothing, as PHP does when the controller exists. An existing form, table or Vue page is kept with a warning, and the rest is generated. `--force` overwrites them all. The new handlers call `ArticleForm::load()` and render `ArticleTable` as a unit struct, so a kept form or table that was not generated by this command may need those before the handlers compile.

### The handlers

```rust
#[laravel::input(fills = Article)]
pub struct ArticleInput {
    pub title: String,
    pub body: Option<String>,
    #[serde(default)]
    pub is_published: bool,
    pub author_id: i64,
}

pub async fn store(request: Request) -> laravel::Result<Redirect> {
    ArticleForm::load().await?.validate(&request).await?;

    let input: ArticleInput = request.parse()?;

    laravel::model::create!(Article { ..input }).await?;

    let flash_message = crud_translation("created", "Article").await;

    inertia::flash("success", flash_message)?;

    Ok(redirect!(index))
}

// index, show, create, edit, update and destroy ...
```

Laravel Rust has no form requests. `store` and `update` validate the request with the generated form, so the rules of the form are the only rules, as the PHP form request does with the form's `rules()`. Then they read the input into `ArticleInput`, a fill struct with the fields of the form, and write it with `create!` and `update!`. The compiler checks each field against the model: a field the model does not have, or a type that cannot fill its column, does not compile. A column the model has but the fill struct leaves out is not checked: `create!` leaves it to its default, so a `NOT NULL` column without a default fails when the record is written. The fill struct also lists the only columns a request may write, as PHP's `$request->validated()` does.

The field types follow the field:

| Field | Type |
|---|---|
| `Select` of a relation | `i64` |
| `Toggle` | `bool`, with `#[serde(default)]` |
| `Number` | `Decimal` for `decimal` and `numeric`, `f64` for `float`, `double`, `float4` and `float8`, otherwise `i64` |
| `Date`, `DateTime`, `Time` | `civil::Date`, `civil::DateTime`, `civil::Time` |
| `Text` of a `uuid` column | `Uuid` |
| `Text`, `Textarea`, `Email`, `Password`, `Color` | `String` |

A nullable column wraps its type in `Option`. A column named after a Rust keyword, such as `type`, becomes a raw identifier, `r#type`. A column whose name is no Rust identifier is left out of the fill struct with a warning: add it by hand. When your model uses another type, such as `Timestamp` for a `timestamp` column or `i32` for an `integer`, change the field of the fill struct to match. SQLite reports a `uuid()` column as `varchar`, as it does to PHP, so there the field is a `String`.

The other handlers do what the PHP controller does: `index` renders the table with the create url, `show` the record with the edit and index urls, `create` and `edit` render the form with the `store` and `update` url, `edit` with the `destroyRoute` of the delete button, and `destroy` deletes the record. `store`, `update` and `destroy` redirect to the index with a `success` flash message, through `inertia::flash`.

As in PHP 1.10.0, the create and edit titles and the `created`, `updated` and `deleted` flash messages are the `create_title`, `edit_title`, `created`, `updated` and `deleted` lines of the crate, through `crud_translation`, with the singular title as `:name`. A Dutch application gets `Article aanmaken` and `Article aangemaakt.`. The index and show titles are the resource name and are not translated, as in PHP. Handlers generated before, and handlers from a `crud-controller.stub` published before, keep their English strings: copy the `crud_translation` lines from the stub of the crate.

### The form

```rust
pub struct ArticleForm {
    author_options: Map<String, Value>,
    category_options: Map<String, Value>,
}

impl ArticleForm {
    pub async fn load() -> laravel::Result<Self> {
        Ok(Self {
            author_options: crate::models::Author::all()
                .await?
                .into_iter()
                .map(|record| (record.id.to_string(), Value::from(record.name)))
                .collect(),
            category_options: Map::new(), // TODO: add Category options
        })
    }
}

impl FormDefinition for ArticleForm {
    fn form(&self) -> FormConfig {
        FormConfig::new()
            .class("space-y-4")
            .field(Text::make("title").label("Title").required(true))
            .field(
                Select::make("author_id")
                    .label("Author")
                    .options(&self.author_options)
                    .required(true),
            )
            .field(Submit::make())
    }
}
```

The fields are those of [How a column is detected](#how-a-column-is-detected). `form()` of a form definition cannot query the database, so the options of a relation load in `ArticleForm::load()`, which the handlers call. The options of a model found in `src/models` are its records, keyed by `id`, labelled by its label column. A relation without a model gets empty options and the same `TODO` as in PHP. Without relations the form is a unit struct and `load()` returns it.

### The table

```rust
impl TableDefinition for ArticleTable {
    type Row = Article;

    const NAME: &'static str = "ArticleTable";

    async fn table(&self, _request: &Request) -> laravel::Result<Table<Article>> {
        Ok(Table::for_model(Article::query())
            .with_global_search(["title", "slug"])
            .column(Column::new("id").label("Id").sortable())
            .column(Column::new("title").label("Title").sortable())
            .row_link(RowLink::new(|article: &Article| {
                route!(articles::show, article).ok()
            }))
            .paginate(25))
    }

    // from_signed_parameters ...
}
```

The row link opens the record, as the `rowLink` of the PHP controller does. It is set in the table definition, so the table keeps rendering through `TableDefinition::render`, which signs the urls of bulk actions and exports you add later. Register the table with `TableBuilderServiceProvider::table::<ArticleTable>()` once it has those.

### Editable columns

`--editable` makes the table columns editable inline, like `make:crud --editable` of the PHP package 1.10.0. `--editable` alone takes every suitable column, `--editable=title,price` only the listed ones. A listed column that cannot be edited stays read only with the warning `Column [body] cannot be edited inline - it stays read only.` Without the option every column stays read only and the table is the same as before. The generated code needs `tranquil-tools-table-builder` 0.7.0 or later.

| Column | Editor |
|---|---|
| Text (`varchar`, `char`, `string`, `bpchar`) | `Editable::text()`, `.required()` when not nullable, `.rule(max_characters("Title", 255))` for a length |
| MySQL `enum` | `Editable::select([...])` with the values, labelled as a headline |
| Integer, `year` | `Editable::number()`, `.min(0.0)` when `unsigned` |
| `decimal`, `numeric`, `float`, `double` | `Editable::number().decimals(2)`, the decimals and bounds of its precision |
| Boolean | `Editable::toggle()`, and the column gets `.boolean()` |

The key of the model (`id` or its `#[key]` field), `auto_increment` columns, the columns the form leaves out, relations, `uuid`, `text`, `json`, dates and times stay read only.

```rust
async fn table(&self, request: &Request) -> laravel::Result<Table<Article>> {
    let signed_in = request.user::<User>().await?.map(Arc::new);
    let title_editor = Editable::text()
        .required()
        .rule(max_characters("Title", 255))
        .can(can_update(signed_in.clone()));
    // the table, with .editable(title_editor) on the title column
}

async fn authorize_edit(&self, request: &Request, _column: &str) -> bool {
    request.user::<User>().await.ok().flatten().is_some()
}
```

`authorize_edit` requires a signed-in user, as PHP's `authorizeEdit()` does. `can_update`, generated below the table, allows a row when `ArticlePolicy::update(user, article)` returns `true`, as PHP's `can('update', $article)`. The policy is imported from `crate::models` when `src/models` declares it, and from `crate::policies` otherwise. The command warns when it finds neither, or no `User` model. Its `update` must be a synchronous `fn` that returns `bool`, because an editor's `can` is a synchronous closure. `max_characters` is a rule of this crate with Laravel's message, such as `The Title field must not be greater than 255 characters.` Register the table with `TableBuilderServiceProvider::table::<ArticleTable>()`, as the edit endpoint rebuilds it from its definition. See the [docs](docs/crud-builder/editable-columns.md) for the full mapping and the differences with PHP.

### Models and relations

PHP checks whether a model class exists with `class_exists`. Rust cannot look a type up at run time, so the command reads the source of `src/models`, every `.rs` file in it and `src/models.rs`, and takes each struct with a `#[model]` attribute. Its table is the `table` option of the attribute, or the plural snake case name, as `#[model]` names it. The model of `--model` must be one of them for the schema detection, and every other one is a model a relation can find, as `App\Models\Author` is for `author_id` in PHP. A model the command cannot find, such as one declared by a macro, gets the empty form and table, or the `TODO` options. Its handlers still use `crate::models::Article`, so add the model before you build. The generated code names each model `crate::models::Article`, also one found in a file deeper in `src/models`, so `src/models/mod.rs` or `src/models.rs` must export it, for example with `pub use article::Article;`.

### Customising the stubs

Each stub is read from `stubs/<name>` in the application first, and falls back to the stub of the crate, as PHP does:

| Stub | Placeholders |
|---|---|
| `crud-controller.stub` | `{{ imports }}`, `{{ modelClass }}`, `{{ modelVariable }}`, `{{ formClass }}`, `{{ tableClass }}`, `{{ inputClass }}`, `{{ inputFields }}`, `{{ indexPage }}`, `{{ showPage }}`, `{{ formPage }}`, `{{ title }}`, `{{ singularTitle }}`, `{{ destroyRoute }}` |
| `crud-form.stub` | `{{ imports }}`, `{{ class }}`, `{{ properties }}`, `{{ loadedProperties }}`, `{{ fields }}` |
| `crud-table.stub` | `{{ imports }}`, `{{ class }}`, `{{ modelClass }}`, `{{ modelVariable }}`, `{{ handlersModule }}`, `{{ columns }}`, `{{ request }}`, `{{ editors }}`, `{{ authorization }}`, `{{ helpers }}` |
| `index-page.stub`, `show-page.stub`, `form-page.stub` | `{{ resource }}`, `{{ routePrefix }}` |

The Rust stubs hold Rust code, so a PHP stub cannot be reused for them. The page stubs are those of PHP, and a page stub published by the PHP package works as it is. Copy the stubs from `resources/stubs` of this crate to start from.

A resource or model name that is no Rust identifier, whose module is a Rust keyword, such as `Type`, or that appears in the handlers or table stub, such as `Table` or `Request`, fails with exit code `1`, because the generated code would not compile. The same holds for a model whose variable clashes with a name in those stubs, such as `Input`, `Inertia` or `Create`. Names that only the form uses, such as `Email` or `Text`, are allowed: the form names each model by its full path.

The editable code of `--editable` names `Arc`, `Editable`, `can_update`, `max_characters` and `signed_in`, so `--editable` fails with exit code `1` for a resource or model with one of those names. A table stub copied before 0.5.0 has no `{{ request }}`, `{{ editors }}`, `{{ authorization }}` and `{{ helpers }}`: `--editable` then keeps every column read only and warns. Without `--editable` they are left empty, and `{{ request }}` is `_request`.

The generated files are formatted as `cargo fmt` formats them, except a form or input struct without fields, which `cargo fmt` puts on one line.

## Detecting a table

```rust
use laravel::db;
use tranquil_tools_crud_builder::SchemaDetector;

let connection = db::default_connection()?;

let schema = SchemaDetector::new()
    .model("Author", "authors")
    .model("Category", "categories")
    .detect(&connection, "articles")
    .await?;

for field in &schema.fields {
    println!("{} {} {}", field.kind.class_name(), field.name, field.label);
}
```

`DetectedSchema` holds:

- `columns`: every column of the table, with its name, type name, whether it is nullable and whether it is `auto_increment`. `form_columns()` leaves out the columns the form never shows.
- `fields`: the form fields in column order, with their `FieldKind`, label, `required` and, for a relation, the `DetectedRelation`.
- `table_columns`: the table columns in column order, with their label and whether they are sortable.
- `search_columns`: the columns for the global search: `name`, `title`, `email`, `username` and `slug`, in column order.

A table that does not exist detects nothing.

## How a column is detected

The form leaves out `id`, `password`, `remember_token`, `email_verified_at`, `created_at`, `updated_at` and `deleted_at`. The table leaves out `password` and `remember_token`.

A column whose name ends in `_id` with an integer type (`integer`, `int`, `bigint`, `smallint`, `mediumint`, `tinyint`, `int2`, `int4` or `int8`) is a relation: a `Select` labelled with the relation name, such as `Blog Post` for `blog_post_id`. It is `required` unless its column is nullable. A MySQL `year` column is no relation.

PHP looks for the model class `App\Models\BlogPost`. Rust has no classes to look up at run time, so register the related models with `SchemaDetector::model(name, table)`. For a registered model, the label column is the first of `name`, `title`, `label`, `email`, `username` and `slug` on its table, or `id` when it has none or the table cannot be read. An unregistered model has no label column, where PHP writes empty options with a `TODO` comment.

Every other column gets the first field that matches:

| Match | Field |
|---|---|
| name contains `email` | `Email` |
| name contains `password` | `Password` |
| name contains `color` or `colour` | `Color` |
| type `boolean` or `bool`, or name starts with `is_` or `has_` | `Toggle` |
| type `text`, `mediumtext`, `longtext`, `tinytext`, `json` or `jsonb` | `Textarea` |
| an integer type, `decimal`, `numeric`, `float`, `double`, `float4`, `float8` or `year` | `Number` |
| type `date` | `Date` |
| type `datetime`, `timestamp` or `timestamptz` | `DateTime` |
| type `time` or `timetz` | `Time` |
| type `varchar`, `char`, `string`, `bpchar`, `enum` or `uuid` | `Text` |

A `tinyint` is only a boolean when its full column type starts with `tinyint(1)`, as MySQL and SQLite report a `boolean()` column. A `tinyInteger()` column is a `Number`. `SchemaColumn::column_type` holds that full type and `field_type_name()` the type the form checks.

A column that matches none gets no field. A field is `required` unless its column is nullable.

A table column is sortable for the text, integer, decimal, `year`, boolean, `date` and date time types above, by the `type_name` of its column. `time`, the textarea types and unknown types are not sortable.

Labels follow Laravel's `Str::headline()`: `published_at` becomes `Published At`.

## Type names

The type names are those of PHP's `Schema::getColumns()`, so the checks above see the same names as in PHP:

- SQLite: the declared type in lowercase, before its size, such as `varchar` and `tinyint`.
- MySQL and MariaDB: the data type, such as `int`, `bigint` and `varchar`.
- Postgres: the internal type name, such as `int8`, `int4`, `bool`, `varchar`, `bpchar`, `timestamp` and `timestamptz`.

`normalize_type_name` turns the type that Laravel Rust reports, with its size, into that name.

A column type that a database stores as another type is detected as that type, in PHP and here. Postgres stores `tinyText()` as `varchar`, so it is a `Text` there instead of a `Textarea`. SQLite and Postgres store `year()` as an integer, so a `year` column whose name ends in `_id` is a relation there and a `Number` on MySQL.

## Parity with PHP

The tests compare the detection with fixtures dumped from the PHP package 1.10.0, on SQLite, MySQL and Postgres, with 0 differences. `tests/fixtures/schema/generate.php` writes the fixture tables with Laravel's PHP schema builder, and `tests/fixtures/dump-php-schema.php` dumps what PHP detects on them:

```shell
cd /tmp/php-fixture
composer require orchestra/testbench "tranquil-tools/laravel-vue-crud-builder:1.10.0"
php /path/to/this/crate/tests/fixtures/dump-php-schema.php
TEST_DATABASE_URL=mysql://root:secret@127.0.0.1:3306/crud_builder php /path/to/this/crate/tests/fixtures/dump-php-schema.php
```

The script writes `tests/fixtures/php-schema-{driver}.json`. Run the Rust tests on MySQL or Postgres with the same `TEST_DATABASE_URL`. The CI pipeline dumps the fixtures again from PHP on each database and compares those as well.

`tests/fixtures/dump-php-crud.php` dumps what PHP 1.10.0 generates for the resources in `tests/fixtures/resources.json`: the Vue pages, the route prefix, page names and titles, the English and Dutch translations, and per handler the translated title or flash message of the controller in English and Dutch. The tests check that the handlers translate the same keys as the PHP controller, and that each line is the same. The tests compare them with the Rust output, byte for byte for the pages, with 0 differences:

```shell
php /path/to/this/crate/tests/fixtures/dump-php-crud.php
```

The CI pipeline dumps it again from PHP and compares that as well. Its `demo-generated` job runs `make:crud` and `crud-builder:install` in the demo app, fails when the result differs from the committed files, compiles it and runs its tests. It then adds the `User` model and the `ArticlePolicy` of `ci/editable` to the demo, runs `make:crud --editable` and compiles the editable table.

`tests/fixtures/dump-php-install.php` runs the Vite, `tsconfig.json`, `app.css` and Inertia layout steps of PHP's `crud-builder:install` on each project of `tests/fixtures/install-cases.json`: configs that are already patched, have no `resolve` or `paths` block, use `__dirname`, tabs, CRLF line endings, comments or escaped quotes and backslashes in strings, or cannot be patched. It writes the patched files and the messages to `tests/fixtures/php-install.json`. The tests run the Rust steps with the `vendor/` targets of PHP on the same projects and compare both, with 0 differences. The patchers live in `tranquil-tools/laravel-vue-form-builder`, so the fixture pins that package as well:

```shell
composer require "tranquil-tools/laravel-vue-crud-builder:1.10.0" "tranquil-tools/laravel-vue-form-builder:1.29.4"
php /path/to/this/crate/tests/fixtures/dump-php-install.php
```

## Differences with PHP

- Rust has handlers instead of a controller: `src/http/handlers/articles.rs`, with a function per action. There is no form request class: the handlers validate with the form.
- The command prints the `pub mod` lines and the `resource!` route to add, where PHP's controller, form and table are found by their namespace. PHP prints the route line too.
- Models are found by reading `src/models`, not by `class_exists`. The model prompt asks for a struct name, such as `Article`, where PHP asks for a class, such as `App\Models\Article`.
- There is no `namespaces` config: the handlers, forms, tables and models live in the fixed modules above.
- The options of a relation load in `load()` of the form, not in `form()`.
- The Rust stubs are Rust code, with their own placeholders. The page stubs are the same.
- The table of a resource without columns still paginates the model, where PHP's empty table has no data.
- `--model=` with an empty value skips the schema detection. In PHP an empty answer to the model question does that. Laravel Rust gives the default for an empty answer, so in Rust the prompt cannot skip it.
- Without a `pages` or `Pages` directory, the pages go to `resources/js/pages`, as Laravel Rust's Inertia starter has it. PHP then looks at the Blade root view and falls back to `Pages`.
- There is no `pages` config either: the page style is asked, or set with `--shared` or `--pages`.
- `crud-builder:install` points the aliases, paths and `@source` lines at `node_modules/@tranquil-tools/…` instead of `vendor/tranquil-tools/…`, and its `__dirname` warning suggests a `./node_modules/…` path.
- `crud-builder:install` adds no `@source` line for `laravel-vue-crud-builder`: a Rust application does not install that package, it copies the shared pages into its own pages directory, which Tailwind already scans.
- `crud-builder:install` publishes no config, as this crate has none, and warns when a builder package that an alias points at is not in `package.json`. PHP gets the builders from Composer, so it has no such check.
- `crud-builder:install` tells you to copy the shared pages where PHP tells you to run `vendor:publish --tag=crud-builder-pages`.
- The translated titles and flash messages follow the locale of the form builder, where PHP follows the locale of the application, which a middleware can set per request. Laravel Rust has neither an application locale nor a translator.
- `--editable` is the only switch for editable columns: there is no `editable` config, so its `true` and `'ask'` have no counterpart. The editor of an email column checks no address format, `ArticlePolicy` must exist before the application compiles, a table stub without the edit placeholders keeps every column read only, and a column whose name is no Rust identifier stays read only. See [Editable columns](#editable-columns).

## Laravel Rust gaps

These parts of PHP's `make:crud` have no Laravel Rust counterpart, so the crate works around them:

- No run time class lookup: the command reads the models from the source of `src/models`.
- No module discovery: the developer adds the `pub mod` lines.
- No form requests: the handlers validate with the form.
- No async options in the form builder: the form struct carries the options, loaded beforehand.
- A prompt default cannot be cleared: an empty answer gives the default.
- No `vendor:publish` and no package config: `crud-builder:install` publishes nothing, and the shared Crud pages are copied by hand.
- No Composer `vendor/` directory with the Vue sources: the application installs the builders from Git with npm.
- `laravel-rust`'s database needs a driver feature, so this crate builds on its own only with `sqlite`, `mysql` or `postgres`.
- No gate that finds a policy by model, and an editor's `can` is synchronous: the editable table calls `ArticlePolicy::update` by name in a closure, with the user read before the table is defined.
- The `laravel` facade does not re-export `valid_email`, and `Rule::email()` only runs in async request validation: the editor of an email column checks no address format.

## Demo

`demo/` is a Laravel Rust app with an `Article` resource that `make:crud` generated, with an author and an optional category as relations:

```shell
cd demo
cp .env.example .env
mkdir -p storage/app
npm ci
npm run build
cargo run -- key:generate
cargo run -- migrate --seed
cargo run -- serve
```

The Vue pages import the Vue sources of `laravel-vue-form-builder` and `laravel-vue-table-builder`. `vite.config.ts` looks for them next to this repository, in `../laravel-vue-form-builder` and `../laravel-vue-table-builder`, or in the directories of `VUE_FORM_BUILDER_PATH` and `VUE_TABLE_BUILDER_PATH`. The `@source` lines of `resources/css/app.css` use the sibling directories only. Its `Article` model has columns of each field type, a keyword column `type` and a relation without a model, `editor_id`, so the CI build compiles each kind of generated code.

The demo registers `crud-builder:install` too. Its aliases and `@source` lines point at the sibling checkouts, so the command keeps them and changes no file: CI runs it and checks that. It only reports that the demo has no Inertia layout and uses no shared pages.

`demo/tests/translations.rs` runs the generated handlers with the Dutch locale and checks their titles and flash messages. Run it with `cargo test` in `demo/`.

Open <http://127.0.0.1:8124/articles>. To generate the resource again, run `cargo run -- make:crud Article --model=Article --pages --destroy --force`.

## License

The MIT License (MIT). Please see [License File](LICENSE.md) for more information.
