# Reordering

`Table::reorderable` lets the user drag rows into a new order. The Vue component posts the key of the dragged row and the
key of the row it was dropped on to a signed url, and the endpoint stores the new positions in a column of the table's
query.

The url is signed for the table definition, so the table needs a `TableDefinition` registered with the
`TableBuilderServiceProvider`, as for [bulk actions](bulk-actions.md). See
[Table definitions](tables.md#table-definitions).

```rust
use laravel::db;
use tranquil_tools_table_builder::{Column, Reorder, Table, TableDefinition};

impl TableDefinition for ProductsTable {
    type Row = Product;

    const NAME: &'static str = "ProductsTable";

    async fn table(&self, request: &Request) -> laravel::Result<Table<Product>> {
        let user = request.user::<User>().await?;
        let may_reorder = user.as_ref().is_some_and(ProductPolicy::reorder);

        Ok(Table::for_query(db::table("products"))
            .name("products")
            .column(Column::new("sort_order").label("Position").sortable())
            .column(Column::new("name").label("Name"))
            .default_sort("sort_order")
            .reorderable(Reorder::new().authorize(may_reorder)))
    }

    // from_signed_parameters as in Table definitions
}
```

The provider registers `POST /table/reorder` in the `web` group. The props send `reorder` as
`{"column": "sort_order", "key": "id", "url": "…"}`, or `null` when the table is not reorderable or reordering is not
authorized.

## Options

| Method | Description |
|---|---|
| `column("position")` | The integer column that stores the positions, `sort_order` by default |
| `url("…")` | Sends your own url instead of the signed one, for an endpoint you serve yourself |
| `authorize(bool)` | Whether the user may reorder, see [Security](#security) |

`key` in the props is the table's `row_key`.

A table rendered with `Table::render` instead of its `TableDefinition` sends a `null` url, as PHP does for a table
without a table class, so the Vue component does not save the new order.

## How the order is stored

- The Vue component only shows the drag handles while the table is sorted on the reorder column or not sorted at all.
  Sort the table on that column by default.
- The endpoint takes `id`, the key of the moved row, and `to`, the key of the row it is dropped on. The moved row takes
  the place of that row.
- Every row of the table's query is numbered `1`, `2`, `3` and on in its new order. Only rows whose position changes are
  written.
- A decimal column, which this crate reads as neither an integer nor a float on MySQL, is written for every row on each
  move.
- The current order is the reorder column ascending, then the orders of the table's query, then the table's default
  sort, then the row key, as in PHP. Rows that share a position, such as new rows that all have `0`, are numbered in
  that order on the first move. Rows without a position come first, and last on PostgreSQL, as an ascending `ORDER BY`
  puts them.
- The endpoint reads the rows in the order of the table's query, its default sort and its row key, and sorts them on the
  reorder column in memory with a stable sort, because Laravel Rust cannot put an order in front of the orders of a
  query.
- The positions are read with `lock_for_update` and written in one transaction on the default connection. A table on
  another connection is still reordered, but its reads and writes do not share the transaction.

## Limits

- The row keys must be integers or text. A key column of another type, such as a PostgreSQL `uuid`, cannot be
  reordered. Cast it in the query or use another row key.
- The positions are written through the table's query and the row key. A query with joins, a limit or a union cannot be
  reordered, and the endpoint answers `500`.
- A table built with [`Table::for_rows`](tables.md#tables-from-rows) is not built from a query, so reordering answers
  `500`, as PHP's `moveRow` does.

## Security

### Signed urls

The reorder url is signed with the `APP_KEY` and expires after the same `signature_ttl` as a bulk action url. The
signature covers the table name and its signed parameters. A changed, unsigned or expired url gets `403`.
`ValidateSignature` checks it, and the endpoint checks it again.

### The server rebuilds the table

The endpoint rebuilds the table from the signed name and parameters for the user who posts. Nothing in the request body
picks the table or the column.

### Authorization

`Reorder::authorize` takes the outcome of your policy or permission check. An unauthorized table sends `reorder: null`
and the endpoint answers `403`, also for a url copied from another user's page. A table without reordering gets `404`.

### CSRF

The route is in the `web` group, so a cross-site post without a token gets `419`.

### Which rows

Both keys must belong to the rows of the definition's query, without the filters of the page, as in PHP. A key outside
that query, such as a row of another category, gets `422` on `id` and nothing changes. Every update is limited to the
definition's query and the row key, so a move can only renumber rows the table can show.

### Validation

`id` and `to` are required and must be text or an integer. Anything else gets `422` with the errors, or a redirect back
with the errors for a browser form. The keys are compared as text with the stored keys, as PHP compares them, so they
never reach the database.

### Responses

- A request that expects JSON gets `{"reordered": true}`.
- Other requests, Inertia visits included, are redirected back.
- A move of a row onto itself answers the same without reading the rows, as in PHP.
