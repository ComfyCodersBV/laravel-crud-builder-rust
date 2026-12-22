# Inline Editing

`Column::editable` lets the user change a cell in place, like `editable` of `column()` in the PHP package
`laravel-table-builder` 1.23.0. The Vue component posts the row key, the column and the new value to a signed url, and
the endpoint checks the value and stores it. The [spreadsheet layout](layout.md#layout) sends several cells at once, see
[Batches](#batches).

The url is signed for the table definition, so the table needs a `TableDefinition` registered with the
`TableBuilderServiceProvider`, as for [bulk actions](bulk-actions.md). See
[Table definitions](tables.md#table-definitions). Editing is refused until the definition overrides `authorize_edit`,
which returns `false` by default:

```rust
use laravel::db;
use tranquil_tools_table_builder::{Column, Editable, Table, TableDefinition};

impl TableDefinition for ProductsTable {
    type Row = Product;

    const NAME: &'static str = "ProductsTable";

    async fn table(&self, request: &Request) -> laravel::Result<Table<Product>> {
        let signed_in = request.user::<User>().await?;
        let stock_editor = Editable::number()
            .min(0.0)
            .max(1000.0)
            .can(move |product: &Product| {
                signed_in
                    .as_ref()
                    .is_some_and(|user| ProductPolicy::update(user, product))
            });

        Ok(Table::for_query(db::table("products"))
            .name("products")
            .column(Column::new("name").editable(Editable::text().required()))
            .column(Column::new("category").editable(Editable::select([
                ("office", "Office"),
                ("kitchen", "Kitchen"),
            ])))
            .column(Column::new("stock").editable(stock_editor))
            .column(Column::new("active").editable(Editable::toggle())))
    }

    async fn authorize_edit(&self, request: &Request, _column: &str) -> bool {
        request.user::<User>().await.ok().flatten().is_some()
    }

    // from_signed_parameters as in Table definitions
}
```

The provider registers `POST /table/update-cell` and `POST /table/update-cells` in the `web` group. The props send
`inlineEdit` after `reorder`, as `{"url": "…", "batchUrl": "…", "batchLimit": 500}`, or `null` when no column can be
edited.

## Editors

| Editor | Description |
|---|---|
| `Editable::text()` | A text input |
| `Editable::select(options)` | A select with the options as ordered pairs, such as `[("office", "Office")]` |
| `Editable::number()` | A number input |
| `Editable::checkbox()` | A checkbox |
| `Editable::toggle()` | A toggle |

Every editor takes these options:

| Method | Description |
|---|---|
| `placeholder("…")` | The placeholder of the input |
| `required()` | Refuses an empty value |
| `rule(closure)` | An extra check: `Fn(&Value) -> Result<(), String>`, the message of a value it refuses as `Err` |
| `can(closure)` | Whether a row may be edited: `Fn(&Row) -> bool` |
| `save_using(closure)` | Stores the value itself: an async closure that gets the row and the new value |

A number editor also takes `decimals(2)`, `min(0.0)`, `max(1000.0)` and `step(0.5)`.

## Props

- A column sends `editable` after `boolean`: `type`, `options` (a list of `value` and `label`, values as strings),
  `decimals`, `min`, `max`, `step`, `placeholder` and `nullable`, or `null` for a column that cannot be edited.
  `nullable` is `false` for a checkbox, a toggle and a `required()` editor, `true` otherwise.
- Every row the user may edit sends `__editable` after `__key`: a map of column key to the raw value of the cell, for the
  columns `authorize_edit` allows and whose `can` passes for that row. A row without its row key gets no `__editable`.
- A row that already has a `__editable` field makes `render` return `Error::Definition`.
- The translations have `inline_edit.edit` (`Edit :column`), `inline_edit.error`, `inline_edit.forbidden` and
  `inline_edit.not_found` for the Vue component.

## Only query tables

A table built from rows, or rendered with `Table::render` instead of its definition, sends no `__editable` and
`inlineEdit: null`. Both endpoints answer `500` for a table of rows, as PHP throws a `LogicException`.

## Definition errors

`render` returns `Error::Definition` for an editor that cannot work:

- An editable column with a dotted key, such as `supplier.name`, without `save_using`, where PHP's `column()` throws an
  `InvalidArgumentException`.
- A select editor without options.
- A number editor with a minimum above its maximum, or a step of `0` or less.

## Saving

- Without `save_using` the endpoint updates the column through the table's query and the row key, also on a model table.
- With `save_using` the closure gets the row and the new value and stores it, for instance through a model with its
  events.
- The endpoint then reads the row again and answers `{"updated": true, "value": …, "display": …, "editable": …}`: the
  stored value, the cell as the table renders it and whether the row may still be edited.
- A row that left the table's query after the save is answered from the value that was saved.
- Requests that do not expect JSON are redirected back.

## Batches

The spreadsheet layout saves several cells at once through `POST /table/update-cells`, with `changes`, a list of `id`,
`column` and `value`. `inlineEdit` sends its signed url as `batchUrl`.

- The endpoint asks `authorize_edit` once per column and answers `403` or `404` for the whole batch, as for one cell.
- It reads the rows of the batch with one query and checks every value, as under [Validation](#validation).
- One refused cell saves nothing. The answer is `422` with the errors on `changes.{index}.value`. A row that `can`
  refuses gets `inline_edit.forbidden`, and a row outside the query or a key of the wrong type gets
  `inline_edit.not_found`.
- The cells are saved in one transaction, so a `save_using` that fails rolls back the cells saved before it.
- A JSON request gets `{"updated": true, "cells": [...]}`, every cell with its `id`, `column`, `value`, `display` and
  `editable`. Other requests are redirected back.

A batch holds at most 500 changes. `TableBuilderServiceProvider::inline_edit_batch_limit` changes that, where PHP reads
`table-builder.inline_edit.batch_limit`. A larger batch gets `422` on `changes`. `inlineEdit` sends the limit as
`batchLimit`.

```rust
providers.add(TableBuilderServiceProvider::new().inline_edit_batch_limit(100));
```

## Validation

The value is checked against its editor before anything is saved, with `422` on `value` when it does not fit, in the
words Laravel uses:

- A select value must be one of the option keys.
- A number must be numeric, a whole number without `decimals`, with at most `decimals` decimals otherwise, and within
  `min` and `max`.
- A checkbox or toggle value must be `true`, `false`, `0` or `1`.
- A text value must be text.
- An empty value is `null`, or `false` for a checkbox or toggle, unless the editor is `required()`.
- Every `rule` runs after these checks on a value that is not empty, and its message is added to theirs. A checkbox or
  toggle runs no `rule`.

The stored value is the option key with the type of the keys, a whole number, a number rounded to `decimals`, or a
boolean. A boolean is stored as `1` or `0` when the row holds the column as a number, as Laravel binds a boolean as an
integer.

## Security

### Signed urls

Both urls are signed like the reorder url, for the table name and its signed parameters, with the same `signature_ttl`.
A changed, unsigned or expired url gets `403`. `ValidateSignature` checks it.

### Authorization

The endpoint asks `authorize_edit(request, column)` before anything else and answers `403` when it refuses, also for a
url copied from another user's page. A column that is not editable then gets `404`. A row whose `can` refuses gets
`403`.

`authorize_edit` is async and gets the request, so it can check the signed-in user, as in the example above. It is
also asked while the table renders, so a refused column sends no `__editable` cells. A policy per row goes in `can`, as
the `stock` editor of the example does: read the user in `table()`, because `can` is a synchronous closure.

### Which rows

The row is read from the definition's query without the filters of the page, as in PHP. A key outside that query, or a
key that does not have the type of the row key, gets `404`. The update is limited to that query and the row key.

### Validation of the request

`id` is required and must be text or an integer, `column` is required and must be text, and `value` must be present,
also as `null`. Anything else gets `422`.

The batch endpoint takes `changes` as a list of those three fields. A missing or empty list, something that is not a
list, or more changes than the batch limit get `422` on `changes`. A change with a missing or wrong field gets `422` on
that field, such as `changes.0.id`.

### CSRF

The routes are in the `web` group, so a cross-site post without a token gets `419`.
