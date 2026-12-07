# Totals

Totals add a footer row with sums, averages or your own values.

```rust
use laravel::db::{Builder, col};
use serde_json::Value;
use tranquil_tools_table_builder::Total;

let table = table
    .total(Total::sum("price").format(|price| {
        let amount = price
            .as_f64()
            .or_else(|| price.as_str().and_then(|text| text.parse().ok()))
            .unwrap_or_default();

        Value::from(format!("€ {amount:.2}"))
    }))
    .total(Total::count("name").format_html(|count| format!("<em>{count} products</em>")))
    .total(Total::average("stock"))
    .total(Total::max("released_on"))
    .total(Total::sum("page_stock").column("stock").page_only())
    .total(Total::using("active", |query: Builder| async move {
        query.filter(col("active").eq(1)).count().await
    }))
    .total(Total::using_rows("skus", |rows: &[Product]| {
        rows.iter().map(|product| product.sku.as_str()).collect::<Vec<_>>().join(", ")
    }))
    .totals_label("Total");
```

The props get `totals`: `{ "label": ..., "values": { key: value } }`, or `null` without a total. The Vue component shows
each value under the column with the same key.

## Aggregates

| Total | Value |
|---|---|
| `Total::sum(key)` | The sum, `0` for no rows |
| `Total::count(key)` | The number of rows. It ignores the column |
| `Total::average(key)` | The average, `null` for no rows |
| `Total::min(key)` | The smallest value, `null` for no rows |
| `Total::max(key)` | The largest value, `null` for no rows |

- They run on the filtered and searched query without its order and pagination, so they cover every page.
- `column("stock")` totals another column than the key.
- `page_only()` totals the rows of the current page instead.
- An average over the filtered query runs two queries: a sum and a count of the non-null values.
- A page-only average of whole numbers that divides evenly is a whole number, as PHP's `/` gives.
- A total with the key of an earlier one replaces it in its place.
- On a [table of rows](tables.md#tables-from-rows) the aggregates add up every row that matches the search. There is no
  query, so `Total::using` makes `render` return `Error::Definition`. Use `Total::using_rows`.

## Your own totals

- `Total::using(key, closure)` gets the filtered query without its order and returns a future of a
  `laravel::Result`.
- `Total::using_rows(key, closure)` gets the rows of the current page, as `&[T]`, and returns the value at once.

## Formatting

- `format` gets the value as JSON: a number, text, or `null` for an average, min or max of no rows. It returns the value
  to show, and text is escaped.
- `format_html` returns HTML that is sent as is.
- Text totals without a format are escaped too.

## Value types

Totals have the same JSON types on every database:

- A sum, min or max of integers is an integer, of floats a float. An average is a float.
- A decimal column gives a decimal string, such as `"3.75"`, for a sum, min or max with a fraction. A whole result, such
  as `100.00`, is sent as the integer `100`. On SQLite a decimal column holds floats, so a float is sent there.
- Min and max work on number, text, date, date-time, time and PostgreSQL `timestamptz` columns. Dates send `2026-10-05`
  and date-times `2026-10-05 22:30:00`. A `timestamptz` is sent in UTC. Fractions of a second are kept, such as
  `22:30:00.5`.
- Page-only totals read the serialized row, so a `civil::DateTime` field gives `2026-10-05T22:30:00` there.
- SQLite adds floats with error compensation, MySQL, MariaDB and PostgreSQL do not. A sum of a `double` column can
  differ in the last digit between them. Format money totals to two decimals, or use a decimal column.

PHP sends some of these differently per database, see [Differences with PHP](differences.md#totals).

## Definition errors

`render` returns `Error::Definition` for:

- `Total::using(...).page_only()`
- A page-only sum or average over a value that is not a number. Text that only starts with a number, such as `12abc`,
  is not a number.
- A min or max over a column of another type than those above. The error names the total, the column and the SQL type.
  PostgreSQL has no min or max of a boolean, so there the database returns the error.
