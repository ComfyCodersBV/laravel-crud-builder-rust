# Bulk Actions

Bulk actions run on the rows the user selects, or on every row matching the filters. The Vue component posts the
selection to a signed endpoint, which rebuilds the table on the server and runs the action.

A table with bulk actions is defined by a `TableDefinition` and registered with the `TableBuilderServiceProvider`, see
[Table definitions](tables.md#table-definitions).

```rust
use laravel::db::{self, col};
use laravel::http::Request;
use serde_json::{Map, Value};
use tranquil_tools_table_builder::{BulkAction, Table, TableDefinition};

pub struct ProductsTable;

impl TableDefinition for ProductsTable {
    type Row = Product;

    const NAME: &'static str = "ProductsTable";

    async fn table(&self, request: &Request) -> laravel::Result<Table<Product>> {
        let user = request.user::<User>().await?;
        let may_delete = user.as_ref().is_some_and(ProductPolicy::delete_any);

        Ok(products_table()
            .bulk_action(
                BulkAction::new("Delete selected")
                    .each(|product: Product, _choice| async move {
                        db::table("products").filter(col("id").eq(product.id)).delete().await?;

                        Ok(())
                    })
                    .confirm()
                    .confirm_text("This cannot be undone.")
                    .authorize(may_delete),
            )
            .bulk_action(
                BulkAction::new("Move to category")
                    .each(|product: Product, choice| async move {
                        db::table("products")
                            .filter(col("id").eq(product.id))
                            .update(db::values! { category: choice.unwrap_or_default() })
                            .await?;

                        Ok(())
                    })
                    .choices([("office", "Office"), ("kitchen", "Kitchen")])
                    .choices_label("Category"),
            ))
    }

    async fn from_signed_parameters(
        _parameters: Map<String, Value>,
        _request: &Request,
    ) -> laravel::Result<Self> {
        Ok(Self)
    }
}
```

```rust
// src/app.rs
providers.add(TableBuilderServiceProvider::new().table::<ProductsTable>());
```

Render the table with `ProductsTable.render(&request)`. Every bulk action in the props carries a signed url to
`POST /table/bulk-action`, which the provider registers in the `web` group.

## Callbacks

- `each` runs for every selected row, in pages of 1000 ordered by the row key. It gets the row and the `choice`, an
  `Option<String>`.
- `before` and `after` run once around it. They get a `BulkSelection` with the posted `ids` and the `choice`.
- A callback is async and returns `laravel::Result<()>`. An error stops the action with that error. Rows handled before
  the error stay handled: wrap the work in a transaction yourself when it has to be all or nothing.

The Vue component posts `ids`: the selected row keys, or `["*"]` for every row matching the filters. With `["*"]` it may
also post `state`, the query string of the table as the user sees it now.

## Options

| Method | Description |
|---|---|
| `confirm()` | Asks the default question of the Vue component first |
| `confirm_with(question)` | Asks your own question |
| `confirm_text`, `confirm_button`, `cancel_button` | Fill the confirmation dialog |
| `choices([...])` | Lets the user pick a value in a dialog first. The value reaches the callbacks as `choice` |
| `choices_label("Category")` | The label of that choice |
| `authorize(bool)` | Whether the user may run the action, see [Authorization](#authorization) |
| `require_password()`, `require_password_field(name)` | Only send `requirePassword` to the Vue component, see below |
| `button(true)` | Shows the action as a button on the bulk actions bar instead of in its menu. Every action sends `button`, `false` by default |
| `icon("archive")` | The icon of the action, on its button and in the menu. The Vue component resolves the name like a row action icon. Every action sends `icon`, `null` by default |

`bulk_actions_always_visible(true)` on the table keeps the bulk actions bar visible without a selection.

`selection_noun(singular, plural)` on the table names the selected rows, such as `.selection_noun("product", "products")`,
so the Vue component counts "1 product selected". The props send `selectionNoun`, `null` without one, and the count
then reads "1 selected".

The Vue component shows the buttons disabled until a row is selected. Below the `md` breakpoint and on a touch screen
they fold back into the menu.

## Selection presets

`selection_preset(label, matches)` on the table adds a button to the bulk actions bar that selects the rows of the
current page `matches` returns `true` for:

```rust
products_table()
    .bulk_action(BulkAction::new("Deactivate").each(deactivate).button(true))
    .selection_preset("Select sold out", |product: &Product| product.stock == 0)
    .bulk_actions_always_visible(true)
```

- The props send `selectionPresets`, a list of `key` and `label`, and every matching row carries `__selectionPresets`,
  the keys of the presets it matches. A row that matches none has no `__selectionPresets`.
- A click replaces the selection with the matching rows of the current page, never rows on other pages. A preset that
  matches no row on the page is disabled.
- The presets sit on the bulk actions bar, so they need a bulk action. Combine them with
  `bulk_actions_always_visible(true)` to reach them with nothing selected.
- A row that already has a `__selectionPresets` field makes `render` return `Error::Definition`, like `__class` for
  `row_class`.
- `selection_preset_with_icon(label, icon, matches)` adds a preset with an icon, such as
  `.selection_preset_with_icon("Select sold out", "list-checks", |product: &Product| product.stock == 0)`. Every preset
  sends `icon`, `null` for one added with `selection_preset`.

`require_password()` is not a security check, as in PHP. Neither package checks a password on the endpoint, and the Vue
component does not ask for one yet.

On a [table of rows](tables.md#tables-from-rows) a bulk action runs none of its callbacks and answers as if it was
performed, as PHP's `performBulkAction` returns for a table that is not built from a query.

## Signatures and routes

- `TableBuilderServiceProvider::new().signature_ttl(Duration)` changes how long a url stays valid, 720 minutes by
  default.
- `signatures_never_expire()` signs urls without an expiry.
- `render` returns `Error::Definition` for a table with bulk actions that is not rendered through
  `TableDefinition::render`, or whose definition is not registered with the provider.

### Registering the routes yourself

`without_routes()` leaves the routes to you, for example to add your own middleware. Then register:

- `tranquil_tools_table_builder::bulk_action` as a `POST` route in the `web` group with `ValidateSignature`.
- `tranquil_tools_table_builder::reorder` as a `POST` route in the `web` group with `ValidateSignature`.
- `tranquil_tools_table_builder::update_cell` as a `POST` route in the `web` group with `ValidateSignature`.
- `tranquil_tools_table_builder::update_cells` as a `POST` route in the `web` group with `ValidateSignature`.
- `tranquil_tools_table_builder::export` as a `GET` route in the `web` group, without `ValidateSignature`. See
  [Export security](export.md#security).

The provider uses the paths `/table/bulk-action`, `/table/reorder`, `/table/update-cell`, `/table/update-cells` and
`/table/export`.

## Security

### Signed urls

The url of each bulk action is signed with the `APP_KEY` and expires after 720 minutes. The signature covers the table
name, its signed parameters, the action key and the query of the page, so its filters, search and sort. A changed,
unsigned or expired url gets `403`. `ValidateSignature` checks it, and the endpoint checks it again, so a route
registered without the middleware stays protected.

### The server rebuilds the table

The endpoint finds the definition by the signed name, calls `from_signed_parameters` with the signed parameters and
`table` with the request. Nothing in the request body picks the table, the action or its parameters.

### Authorization

Decide in `table(&request)` whether the user may run an action, with your policy or permission, and pass the result to
`BulkAction::authorize`. An action that is not authorized is left out of the props and the endpoint answers `403`.

Hiding it is not the check: the endpoint rebuilds the table for the user who posts, so a url copied from another user's
page is refused too. Gate on a permission or policy, never on a role name.

Laravel Rust gives a package no way to call `request.can(...)` for the application's `User`, so the action takes the
outcome of your check as a `bool`.

### CSRF

The route is in the `web` group, so `PreventRequestForgery` refuses a cross-site post without a token with `419`. The
Vue component sends the `X-XSRF-TOKEN` header.

### Which rows

- Posted ids only select rows of the definition's own query: `row key IN (ids)` is added to that query, so ids outside
  it are left alone.
- Posted ids are not narrowed by the filters of the page, as in PHP.
- With `["*"]` the action runs on every row of that query that matches the filters and search of the signed page, or of
  the posted `state` when there is one.
- Only a list holds `*`. A map such as `{"a": "*"}` or `ids[a]=*` is a list of ids, as PHP's strict `=== ['*']` treats
  it.

### `before` and `after` get the ids as posted

Only `each` is limited to the definition's query. Check the ids yourself before you use them in `before` or `after`, as
in PHP.

### The posted state is not signed

As in PHP, the posted `state` replaces the sort and filter keys of the signed page query, and only those. A user can
choose other filters but never leave the definition's query. Put every restriction a user must not lift in the query of
`table`, or in `authorize`.

### Validation

- `ids` must be a non-empty list of at most 1000 row keys. Use `["*"]` with filters for larger selections.
- `state` must be text, and `choice` one of the offered values.
- For a number row key, an id must be an integer, as a JSON number or as text such as `"12"`. For a text key, a number
  is matched as text. An id that is a list, an object or a boolean is refused.

Anything else gets `422` with the errors, or a redirect back with the errors for a browser form.

### Responses

- A request that expects JSON gets `{"performed": true}`.
- Other requests, Inertia visits included, are redirected back.
- An unknown table, undecodable parameters or an unknown action get `404`.

The [PHP docs on security](https://docs.comfycoders.nl/laravel-vue-table-builder) describe the same model for PHP.
