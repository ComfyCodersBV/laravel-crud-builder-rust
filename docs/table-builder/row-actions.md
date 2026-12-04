# Row Actions

Row actions are buttons on each row, such as Edit and Delete.

```rust
use tranquil_tools_table_builder::{DEFAULT_ROW_ACTION_ICONS, Method, RowAction, Variant};

let table = table
    .default_row_action_icons(DEFAULT_ROW_ACTION_ICONS)
    .row_actions_icon_only(true)
    .row_action(
        RowAction::new("Edit")
            .url_for(|product: &Product| format!("/products/{}/edit", product.id))
            .icon_only(false),
    )
    .row_action(
        RowAction::new("Delete")
            .url_for(|product: &Product| format!("/products/{}", product.id))
            .method(Method::Delete)
            .variant(Variant::Destructive)
            .confirm_for(|product: &Product| format!("Delete {}?", product.name))
            .visible_when(|product: &Product| product.active)
            .disabled_because_of(|product: &Product| {
                (product.stock > 0).then(|| "Still in stock".to_owned())
            }),
    )
    .row_action(
        RowAction::new("Datasheet")
            .url_for(|product: &Product| format!("/products/{}/datasheet", product.id))
            .download_as("datasheet.pdf")
            .icon("file-text"),
    )
    .row_action(
        RowAction::new("Preview")
            .url_for(|product: &Product| format!("/products/{}/preview", product.id))
            .new_tab(),
    )
    .row_action(
        RowAction::new("Restock")
            .url_for(|product: &Product| format!("/products?restock={}", product.id))
            .replace(true)
            .preserve_state(true)
            .preserve_scroll(true)
            .only(["products"]),
    );
```

The props get `rowActions`: one list per row, in the order of `data`, with the actions that are visible for that row.
Without row actions it is an empty list. Every action carries `rowKey`, the same value as the row's `__key`. A row
without a key sends its actions without it.

## Options

| Method | Description |
|---|---|
| `key("…")` | The key, by default the slug of the label, such as `edit`. An action with the key of an earlier one replaces it in its place |
| `url("…")` | One url for every row |
| `url_for(closure)` | A url per row. The closure returns a `String` or an `Option<String>`. An action whose url is `None` or empty is left out for that row |
| `method(Method::Delete)` | `Get` (default), `Post`, `Put`, `Patch` or `Delete` |
| `variant(Variant::Destructive)` | The button style: `Default`, `Success`, `Destructive`, `Outline` (default), `Secondary`, `Ghost` or `Link` |
| `visible(bool)`, `visible_when(closure)` | Hides the action, for every row or per row |
| `disabled(bool)`, `disabled_when(closure)` | Sends the action disabled |
| `disabled_because(reason)`, `disabled_because_of(closure)` | Sends it disabled with a reason the Vue component shows. The closure returns an `Option<String>` |
| `confirm(question)`, `confirm_for(closure)` | Asks a confirmation. A closure that returns `None` or an empty string asks none for that row |
| `icon(name)`, `icon_for(closure)` | Sets an icon |
| `icon_only(bool)` | Shows only the icon of an action that has one |
| `download()`, `download_as(filename)` | Makes the Vue component download the url. Only `Method::Get` can download |
| `new_tab()` | Opens the url in a new tab as a plain link |
| `replace(bool)`, `preserve_state(bool)`, `preserve_scroll(bool)`, `only([...])` | Sets the options of the Inertia visit the Vue component makes, see [Visit options](#visit-options) |

To use a named route, call `laravel::url::route` in `url_for`. It returns an error, which you turn into `None` or handle
yourself.

## Icons

- `row_actions_icon_only(true)` on the table shows only the icon of every action that has one. `icon_only` on an action
  overrides it.
- `default_row_action_icons` gives actions without an icon a default by their key, and the `delete` icon to any action
  with `Method::Delete`.
- `DEFAULT_ROW_ACTION_ICONS` maps `edit` to `pencil` and `delete` to `trash-2`.

These defaults are set per table. PHP sets them once for the application. Build your tables from one function to share
them.

## Downloads and new tabs

- `download` or `download_as(filename)` makes the Vue component download the url. An empty `download_as("")` counts as
  no download.
- `new_tab()` sends `newTab: true`. Other actions leave it out. Only a `Method::Get` action without a download can open in
  a new tab.

## Visit options

`replace`, `preserve_state`, `preserve_scroll` and `only` set the options of the Inertia visit the Vue component makes
for the action. The action carries them under `visit`, only the ones that are set, such as
`{"replace": true, "preserveScroll": false}`. Other actions leave `visit` out, and an empty `only` list counts as not set.

An action that downloads or opens in a new tab makes no Inertia visit, so it cannot take them.

## Confirmations

The Vue component asks the confirmation through its confirm handler. Register your own dialog with
`registerConfirmHandler`, as the [demo](https://github.com/ComfyCodersBV/laravel-table-builder-rust/blob/main/demo/resources/js/components/ConfirmDialog.vue)
does. See the [PHP docs on row actions](https://docs.comfycoders.nl/laravel-vue-table-builder) for the Vue side.

## Definition errors

`render` returns `Error::Definition` for:

- An action without a url.
- A download with another method than `Method::Get`.
- A new tab action with another method than `Method::Get`, or with a download.
- Visit options on an action that downloads or opens in a new tab.

## Security

A row action points at a route of your application. Hiding it is not access control: check the same permission or
policy in the handler of that route.

To hide an action from users without the permission, check the policy before you define the table and capture the result
or the user in `visible_when`:

```rust
let user = request.user::<User>().await?;

let table = table.row_action(
    RowAction::new("Edit")
        .url_for(|product: &Product| format!("/products/{}/edit", product.id))
        .visible_when(move |product: &Product| {
            user.as_ref().is_some_and(|user| ProductPolicy::update(user, product))
        }),
);
```

The closures are synchronous: they get `&T` and return at once. Resolve an async policy check before you define the
table.
