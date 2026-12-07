# CSV Export

`Table::exportable` adds an export button. The Vue component appends the filters, search and sort the user sees to the
export url, and the endpoint streams every matching row as a CSV download.

The export url is signed for the table definition, so the table needs a `TableDefinition` registered with the
`TableBuilderServiceProvider`, as for [bulk actions](bulk-actions.md). See
[Table definitions](tables.md#table-definitions).

```rust
use laravel::db;
use serde_json::Value;
use tranquil_tools_table_builder::{Column, Export, Table, TableDefinition};

impl TableDefinition for ProductsTable {
    type Row = Product;

    const NAME: &'static str = "ProductsTable";

    async fn table(&self, request: &Request) -> laravel::Result<Table<Product>> {
        let user = request.user::<User>().await?;
        let may_export = user.as_ref().is_some_and(ProductPolicy::export);

        Ok(Table::for_query(db::table("products"))
            .name("products")
            .column(Column::new("name").label("Name").sortable())
            .column(
                Column::new("price")
                    .label("Price")
                    .format(|_, product: &Product| Value::from(format!("€ {:.2}", product.price)))
                    .export_as(|_, product: &Product| Value::from(product.price)),
            )
            .column(Column::new("internal_note").export(false))
            .exportable(
                Export::new()
                    .label("Download CSV")
                    .filename("products")
                    .authorize(may_export),
            ))
    }

    // from_signed_parameters as in Table definitions
}
```

The provider registers `GET /table/export` in the `web` group. The props send `export` as
`{"label": "Export", "url": "…"}`, or `null` when the table is not exportable or the export is not authorized.

## Options

| Method | Description |
|---|---|
| `label("Download CSV")` | The label of the button, `Export` by default |
| `filename("products")` | The file name. `.csv` is added when it is missing |
| `column(key)`, `labelled_column(key, label)`, `columns(keys)` | Pick the columns and their order |
| `delimiter(';')` | The field delimiter, `,` by default |
| `decimal_separator(",")` | The decimal separator, `.` by default |
| `url("…")` | Sends your own url instead of the signed one, for an export you serve yourself |
| `authorize(bool)` | Whether the user may export, see [Security](#security) |

Without `filename`, the file is named after the table as a slug with the date, such as `products-2026-10-18.csv`, or
`export-…` for a table without a name. To build the name per request, build it in `table(&request)`.

A table rendered with `Table::render` instead of its `TableDefinition` sends the label with a `null` url, as PHP does for
a table without a table class, so the Vue component shows no button.

## Rows

The rows are the definition's query with the filters, search and sort of the request, without pagination. They are read
with one database cursor and streamed as they come.

On a [table of rows](tables.md#tables-from-rows) the export writes the rows that match the search, in their own order.

The CSV starts with a UTF-8 byte order mark and a header row with the column labels. It is sent as
`text/csv; charset=UTF-8`.

## Columns and values

- Every column is exported, unless `export(false)` leaves it out. The export columns of `Export` pick other columns and
  their order. A key that is not a column exports that field of the row under a headline of its key.
- `export_as` on a column gives it its own export value.
- Without it, a `format` value is exported as is. A `format_html` value is exported as plain text without tags, with
  `&amp;`, `&lt;`, `&gt;`, `&quot;`, `&apos;`, `&nbsp;` and numeric entities decoded.
- A column without either exports the field of the row as it serializes. A `civil::DateTime` field exports
  `2026-10-10T22:30:00`, so use `export_as` or `format` to match PHP's `2026-10-10 22:30:00`.

## Cells

- `null` is empty, `true` and `false` are `Yes` and `No`.
- A float is written as PHP casts it to text, with 14 significant digits.
- A list or object is joined with `, `.
- Text that looks like a decimal, such as `12.50`, gets the decimal separator.
- **Formula injection:** text that starts with `=`, `+`, `-`, `@`, a tab or a carriage return gets a leading `'`, unless
  it is a number such as `-12`. A spreadsheet then does not run it as a formula.

## Separators

The decimal separator is `.` and the delimiter `,`. `decimal_separator(",")` switches the delimiter to `;`, unless
`delimiter` sets one. A field with the delimiter, a quote, a space, a tab or a line break is quoted, and quotes inside
it are doubled.

PHP takes these from its config or the app locale. Rust has neither, so it uses `.` and `,` unless the export sets them,
as PHP does under the `en` locale.

## Security

### Signed urls

The export url is signed with the `APP_KEY` like a bulk action url, and expires after the same `signature_ttl`. The
signature covers the table name and its signed parameters only, because the Vue component adds the filters, search and
sort the user picks. A changed, unsigned or expired url gets `403`.

### Not `ValidateSignature`

That middleware would refuse the added table state. So the endpoint checks the signature itself and ignores every
parameter except `table`, `params` and `expires`, as PHP's `ValidateExportSignature` does. Do not add
`ValidateSignature` when you [register the route yourself](bulk-actions.md#registering-the-routes-yourself).

### The server rebuilds the table

As for bulk actions, the endpoint rebuilds the table from the signed name and parameters for the user who asks. The
table state in the url can only narrow or sort the definition's query, never leave it.

### Authorization

`Export::authorize` takes the outcome of your policy or permission check. An unauthorized export is left out of the
props and refused with `403`, also for a url copied from another user's page. A table without an export gets `404`.
