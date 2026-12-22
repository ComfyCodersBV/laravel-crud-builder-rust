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
| `normalize_search(closure)` | Transforms the typed search value of the column, see [Normalizing](#normalizing-the-search-value) |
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
| `editable(Editable::text())` | Lets the user change the cell in place, see [Inline Editing](inline-editing.md) |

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

`global_search_label("Find a product")` sets the label of the global search, before or after the search is added. The
label is `Search...` by default, and an empty label or `0` falls back to it, as PHP's `?:` does.

`global_search_syntax(true)` also reads `key:value` tokens in this input, see [Power Search](power-search.md).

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
- A value of `0` is ignored, for the global search and for every column search, as PHP skips a falsy value. The props
  still send `0` as the value.
- Search inputs and filters with a dotted key search a relation, see
  [Model Tables and Relations](model-tables.md#search-and-filters).

## Normalizing the search value

A normalizer transforms the typed value before the search is applied, such as removing the dashes of a phone number:

```rust
use laravel::str::Str;
use tranquil_tools_table_builder::{Column, SearchInput};

let table = table
    .with_normalized_global_search(["name", "email"], |term: &str| term.squish())
    .column(
        Column::new("phone")
            .label("Phone")
            .searchable()
            .normalize_search(|term: &str| {
                term.chars()
                    .filter(|character| character.is_ascii_digit() || *character == '+')
                    .collect()
            }),
    )
    .search_input(
        SearchInput::new("city", ["city"]).normalize(|term: &str| term.trim().to_owned()),
    );
```

| Method | Description |
|---|---|
| `with_normalized_global_search(columns, normalize)` | The global search with one normalizer for all its columns |
| `Column::normalize_search(normalize)` | The normalizer of the column's search input. It does nothing without `searchable()` |
| `SearchInput::normalize(normalize)` | The normalizer of any search input |

- A normalizer is an `Fn(&str) -> String` closure. It gets the whole typed value, before it is split into
  [terms](#terms), on query tables and on [tables of rows](tables.md#tables-from-rows).
- A search whose normalized value is empty, or holds only the characters PHP's `trim` removes, is skipped.
- A value of `0` is skipped before it is normalized, so a value that normalizes to `0`, such as `0-`, is still applied.
- The props send the value as typed.

## Search placement

`search_placement(SearchPlacement::Above)` puts the global search on its own row above the table, see
[Layout and Appearance](layout.md#density-and-search-placement).
