# Editable Columns

`--editable` makes the table columns editable inline, like `make:crud --editable` of the PHP package 1.10.0. Every
suitable column gets the editor of its type, see [Inline Editing](../table-builder/inline-editing.md) of the table
builder:

```shell
cargo run -- make:crud Article --model=Article --pages --destroy --editable
cargo run -- make:crud Article --model=Article --pages --destroy --editable=title,price
```

- `--editable` makes every suitable column editable.
- `--editable=title,price` makes the listed columns editable. A listed column that cannot be edited stays read only with
  the warning `Column [body] cannot be edited inline - it stays read only.`, also a column the table does not have.
- Without `--editable` every column stays read only, and the generated table is the same as before.

The generated code needs `tranquil-tools-table-builder` 0.7.0 or later, the first version with inline editing.

## Editors

| Column | Editor |
|---|---|
| A text column: `varchar`, `char`, `string` or `bpchar`, also one whose name holds `email` or `color` | `Editable::text()`, with `.required()` when the column is not nullable and `.rule(max_characters("Title", 255))` when its type has a length, such as `varchar(255)` |
| A MySQL `enum` | `Editable::select([...])` with the values of the enum, labelled as a headline, such as `("in_review", "In Review")`, with `.required()` when the column is not nullable |
| An integer or `year` column | `Editable::number()`, with `.min(0.0)` when the column is `unsigned` and `.required()` when it is not nullable |
| A `decimal`, `numeric`, `float` or `double` column | `Editable::number().decimals(2)`, with the decimals of its precision, such as `decimal(8,2)`, and the bounds that precision allows, `.min(-999999.99).max(999999.99)`, or `.min(0.0)` and the maximum when it is `unsigned` |
| A boolean: `boolean`, `bool`, `tinyint(1)`, or a name that starts with `is_` or `has_` | `Editable::toggle()`, and the column gets `.boolean()` |

These columns stay read only:

- The key of the model: `id`, or the field marked `#[key]`, by its `#[column("...")]` name when it has one.
- Columns the database fills, `auto_increment` ones.
- `password`, `remember_token`, `email_verified_at`, `created_at`, `updated_at` and `deleted_at`, the columns the form
  leaves out too.
- Relations: an integer column whose name ends in `_id`.
- `uuid`, `text`, `json` and every date and time column.
- A column whose name is no Rust identifier, such as `first-name`.

## The generated table

```rust
use std::sync::Arc;

use laravel::prelude::*;
use serde_json::{Map, Value};
use tranquil_tools_crud_builder::max_characters;
use tranquil_tools_table_builder::{Column, Editable, RowLink, Table, TableDefinition};

use crate::http::handlers::articles;
use crate::models::{Article, User};
use crate::policies::ArticlePolicy;

impl TableDefinition for ArticleTable {
    type Row = Article;

    const NAME: &'static str = "ArticleTable";

    async fn table(&self, request: &Request) -> laravel::Result<Table<Article>> {
        let signed_in = request.user::<User>().await?.map(Arc::new);
        let title_editor = Editable::text()
            .required()
            .rule(max_characters("Title", 255))
            .can(can_update(signed_in.clone()));
        let is_published_editor = Editable::toggle().can(can_update(signed_in.clone()));

        Ok(Table::for_model(Article::query())
            .column(
                Column::new("title")
                    .label("Title")
                    .sortable()
                    .editable(title_editor),
            )
            .column(
                Column::new("is_published")
                    .label("Is Published")
                    .sortable()
                    .boolean()
                    .editable(is_published_editor),
            )
            // the other columns and the row link
            .paginate(25))
    }

    async fn authorize_edit(&self, request: &Request, _column: &str) -> bool {
        request.user::<User>().await.ok().flatten().is_some()
    }

    // from_signed_parameters ...
}

fn can_update(signed_in: Option<Arc<User>>) -> impl Fn(&Article) -> bool + Send + Sync + 'static {
    move |article: &Article| {
        signed_in
            .as_deref()
            .is_some_and(|signed_in| ArticlePolicy::update(signed_in, article))
    }
}
```

The editors are built before the table, one `let` per column, so the file stays as `cargo fmt` formats it.

Inline editing posts to a signed endpoint that rebuilds the table from its definition, so register the table with
`TableBuilderServiceProvider::table::<ArticleTable>()`, see
[Table definitions](../table-builder/tables.md#table-definitions).

## Authorization

- `authorize_edit` only requires a signed-in user, as the generated `authorizeEdit()` of PHP does. A guest gets `403`
  from the endpoint and no `__editable` cells.
- Every editor allows a row through `can_update`, which asks the `update` ability of the model's policy for the
  signed-in user, as PHP's `canUpdate()` asks `can('update', $article)`. A row the policy refuses stays read only and its
  edits get `403`. Without a signed-in user no row is editable.
- The policy is `ArticlePolicy`, a Laravel Rust `#[policy]` with `update(user: &User, article: &Article) -> bool`. The
  command imports it from `crate::models` when `src/models` declares it, and from `crate::policies` otherwise. When
  neither `src/models` nor `src/policies` declares it, the command warns: add the policy before you build.
- The signed-in user is `crate::models::User`. The command warns when `src/models` has no `User` model. It must
  implement `Authenticatable`, which `request.user::<User>()` needs, so the table does not compile without it. A model
  user derives it from its id, password and remember token fields:

```rust
use laravel::auth::{Authenticatable, RememberToken};
use laravel::hash::PasswordHash;
use laravel::model::model;

#[model]
#[derive(Authenticatable)]
pub struct User {
    pub id: i64,
    pub email: String,
    #[serde(skip)]
    pub password: Option<PasswordHash>,
    #[serde(skip)]
    pub remember_token: Option<RememberToken>,
}
```

- An editor's `can` is a synchronous closure, so `can_update` calls the policy method directly. A policy method that is
  `async` or returns an `Access` does not fit there: check it in `can_update` yourself, or read what you need before the
  table is defined.

## Text rules

`max_characters(label, max)` is a rule of this crate for a text editor. It refuses a text of more than `max` characters
with Laravel's message, such as `The Title field must not be greater than 255 characters.`, as PHP's `max:255` does. It
counts characters, not bytes.

## The table stub

The table stub has four placeholders for the editable columns: `{{ request }}`, `{{ editors }}`, `{{ authorization }}`
and `{{ helpers }}`, see [Customising Stubs](customising.md). A table stub copied before 0.5.0 does not have them, so the
command keeps every column read only and warns
`The table stub has no {{ request }}, {{ editors }}, {{ authorization }} and {{ helpers }} placeholders - every column stays read only.`
Add them as in the stub of the crate.

## Differences with PHP

- **No `editable` config:** the crate has no config, so `--editable` is the only switch, and the default is read only, as
  PHP's default `false`. PHP's `true` and `'ask'`, which make the columns editable without the option or ask for them,
  have no counterpart.
- **No email check:** PHP adds the `email` rule to a column whose name holds `email`. `valid_email` of `laravel-rust-http`
  is not re-exported by the `laravel` facade, and `Rule::email()` only runs in request validation, which is async, where
  `rule` is a synchronous closure. So the editor only checks `required` and the length. Add a `rule` with your own check
  when the address must be valid.
- **A named policy:** PHP's `can('update', $article)` finds the policy through the gate and refuses the row when there
  is none. Rust calls `ArticlePolicy::update` by name, so the application does not compile until the policy exists.
- **A stub without the placeholders stays read only,** where PHP adds the authorization methods before the closing brace
  of a published stub.
- **A column whose name is no Rust identifier stays read only,** because its editor is a `let` binding named after it.
- **The model key comes from the source:** the command reads `#[key]` from the model, where PHP asks the model for
  `getKeyName()`.
