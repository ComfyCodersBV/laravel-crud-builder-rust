# Columns and Search

## Columns

```rust
use serde_json::Value;
use tranquil_tools_table_builder::{Alignment, Breakpoint, Column};

let table = table
    .column(Column::new("name").label("Name").sortable().searchable())
    .column(Column::new("sku").label("SKU").can_be_hidden(false))
    .column(Column::new("active").label("Active").boolean())
    .column(
        Column::new("price")
            .label("Price")
            .sortable()
            .align(Alignment::Right)
            .hide_below(Breakpoint::Md)
            .format(|_, product: &Product| Value::from(format!("€ {:.2}", product.price))),
    );
```

The key is the field of the row. A column with the key of an earlier one replaces it, and moves to the end.

| Method | Description |
|---|---|
| `label("Name")` | The header. Defaults to the key as a headline, such as `Supplier Name` for `supplier.name` |
| `sortable()` | Lets the user sort on the column, see [Sorting](tables.md#sorting) |
| `searchable()` | Adds a search input for the column, see [Per-column search](#per-column-search) |
| `hidden()` | Hides the column until the user shows it |
| `can_be_hidden(false)` | Keeps the column out of the column toggle, always visible |
| `highlight(true)` | Emphasizes the column |
| `class("…")` | Classes of the cells of the column |
| `head_class("…")` | Classes of the header of the column |
| `hide_below(Breakpoint::Md)` | Hides the column below that breakpoint: `Sm`, `Md`, `Lg` or `Xl` |
| `align(Alignment::Right)` | `Left`, `Center` or `Right` |
| `boolean()` | Renders a check or a cross instead of the value |
| `not_clickable()` | A click on the cell does not follow the row link |
| `format(…)` | Formats the value, see below |
| `format_html(…)` | Formats the value as HTML, see below |
| `url(…)` | Links the cell, see [Column links](layout.md#column-links) |
| `export_as(…)`, `export(false)` | The value in the CSV export, see [CSV Export](export.md#columns-and-values) |

The Vue side of these options is the same as in PHP, see the
[PHP docs on columns](https://docs.comfycoders.nl/laravel-vue-table-builder).

## Formatting values

`format` gets the value as JSON and the row, and returns the value to show:

```rust
Column::new("price").format(|_, product: &Product| Value::from(format!("€ {:.2}", product.price)))
```

- Text is escaped, also text without a format. Numbers, booleans and `null` are sent as they are.
- `format_html` returns HTML that is sent as is. Escape what comes from users yourself.
- A float that is a whole number is sent as an integer, such as `13` for `13.0`, as PHP's `json_encode` does.
- The value types come from the row struct. A `bool` field sends `true`, where PHP on SQLite or MySQL sends `1`.
- A `civil::DateTime` field sends `2026-10-10T22:30:00`, where PHP sends `2026-10-10 22:30:00`. Format the column to
  match.

A dotted key, such as `supplier.name`, reads a nested value of the row. See
[Model Tables and Relations](model-tables.md) for relation columns.

## Column visibility

The user shows and hides columns with the column toggle. The choice lives in the `columns` query key, such as
`?columns[]=name&columns[]=price`. Columns that cannot be hidden ignore that key.

- `hidden()` hides a column by default.
- `without_column_toggle()`, or `column_toggle(false)`, hides the toggle.
- The props send `columnToggle: true` only when the toggle is on and a column can be hidden.

## Global search

```rust
let table = table.with_global_search(["name", "sku"]);
```

One search input over several columns. A row matches when one of its columns contains a term. The value lives in the
`global` key of the filters, such as `?filter[global]=chair`.

## Per-column search

`searchable()` on a column adds a search input for that column, labelled like the column. `search_input` adds one with
its own key, label and columns:

```rust
use tranquil_tools_table_builder::SearchInput;

let table = table.search_input(
    SearchInput::new("supplier", ["supplier_name", "supplier_code"])
        .label("Supplier")
        .default_value("Contoso"),
);
```

The value lives in the filters under the key of the input, such as `?filter[supplier]=Contoso`.

## Terms

- The search splits its value into terms on spaces, like PHP's `str_getcsv`. Quoted text is one term:
  `"office chair" red` searches `office chair` and `red`.
- A row matches when one of the columns contains one of the terms.
- `parse_terms(false)` on a `SearchInput` searches the whole value as one term.
- `%`, `_` and `\` match literally.
- Search inputs and filters with a dotted key search a relation, see
  [Model Tables and Relations](model-tables.md#search-and-filters).

## Search placement

`search_placement(SearchPlacement::Above)` puts the global search on its own row above the table, see
[Layout and Appearance](layout.md#density-and-search-placement).
