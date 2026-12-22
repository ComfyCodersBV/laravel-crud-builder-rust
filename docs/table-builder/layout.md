# Layout and Appearance

```rust
use tranquil_tools_table_builder::{
    Breakpoint, Column, Density, EmptyState, Layout, Method, RowClass, RowLink, SearchPlacement,
};

Table::for_query(db::table("products"))
    .name("products")
    .layout(Layout::Grid)
    .layout_toggle(true)
    .grid_below(Breakpoint::Md)
    .density(Density::Compact)
    .search_placement(SearchPlacement::Above)
    .poll(30)
    .empty_state(
        EmptyState::new()
            .title("No products")
            .filtered_title("No matching products"),
    )
    .row_class(|product: &Product| {
        RowClass::list(["row"])
            .when("opacity-60", product.active == 0)
            .when("text-red-600", product.stock == 0)
    })
    .column(Column::new("category").url(|product: &Product| {
        format!("/products?products_filter[category]={}", product.category)
    }))
    .row_link(
        RowLink::new(|product: &Product| format!("/products/{}/switch", product.id))
            .method(Method::Post),
    )
    .cell_class("py-1")
    .head_class("uppercase")
    .without_column_toggle()
```

How the Vue component renders each of these is the same as in PHP, see the
[PHP docs](https://docs.comfycoders.nl/laravel-vue-table-builder) on the grid layout, the spreadsheet layout, row links,
the empty state and the
Vue component.

## Layout

- `layout(Layout::Grid)`, or `grid()`, renders tiles instead of rows. `Layout::Table` is the default.
- `layout(Layout::Spreadsheet)`, or `spreadsheet()`, renders a grid of cells to edit with the keyboard, like the PHP
  package 1.22.0. It edits the [editable columns](inline-editing.md) and saves several cells at once, see
  [Batches](inline-editing.md#batches).
- `layout_toggle(true)` lets the user switch between the list and the grid. The choice lives in the `layout` query key,
  prefixed like the other keys, such as `products_layout`. A value the toggle does not offer falls back to the
  configured layout, and without the toggle the query key is ignored.
- `layout_toggle_between(layouts)` offers other layouts than the list and the grid, see below.
- `grid_below(Breakpoint::Md)` shows tiles below that breakpoint and the table from it, without a toggle.
  `grid_below(None)` turns it off again.

The props send `layout`, `defaultLayout`, `layoutToggle`, `layouts`, `gridBelow` and `stickyFirstColumn`. `layouts`
holds the offered layouts, or `[]` without the toggle.

The translations have `layout.spreadsheet` and the `spreadsheet` group for the Vue component.

### A toggle with your own layouts

```rust
Table::for_query(db::table("products"))
    .name("products")
    .layout_toggle_between([Layout::Table, Layout::Spreadsheet])
```

- Duplicates are left out.
- The configured layout is always offered, first when the list leaves it out.
- Fewer than two layouts make `render` return `Error::Definition`.

## Sticky first column

`sticky_first_column(true)` keeps the first column in view while the table scrolls sideways.

## Density and search placement

- `density(Density::Compact)` asks for smaller padding. The default is `Density::Normal`.
- `search_placement(SearchPlacement::Above)` puts the global search on its own row. The default is
  `SearchPlacement::Inline`.

`TableBuilderServiceProvider::default_density` and `default_search_placement` set them for every table rendered in the
application. A table's own setting wins. A table rendered without the provider uses `normal` and `inline`.

```rust
providers.add(
    TableBuilderServiceProvider::new()
        .default_density(Density::Compact)
        .default_search_placement(SearchPlacement::Above),
);
```

## Polling

`poll(30)` sends `poll: 30`, so the Vue component reloads the table every 30 seconds. Without it the props have no
`poll` key. An interval of `0` makes `render` return `Error::Definition`.

## Empty state

`EmptyState` sets the texts shown without rows:

| Method | Shown when |
|---|---|
| `title`, `description` | The table has no rows |
| `filtered_title`, `filtered_description` | Filters or a search find nothing |

A text that is not set is sent as `null`. A second `empty_state` replaces the first.

## Row classes

`row_class` gets each row and returns its classes, sent as `__class` on the row:

- A text such as `"muted"` is sent as is.
- `RowClass::list([...])` and `when(class, condition)` send a list of class names, without empty names and false
  conditions.
- A row without classes gets no `__class`.
- A row that already has a `__class` field makes `render` return `Error::Definition`. Rename that column or alias it in
  the query.

PHP's `['font-bold' => $condition]` becomes `RowClass::list([...]).when("font-bold", condition)`.

## Column links

`Column::url` returns the url a cell links to, or `None`:

- The props send `columnLinks`: per row a map of column key to url, with only the columns that link on that row, or
  `[]` when none does.
- An empty url and `"0"` are left out, as in PHP.
- Without any column url, `columnLinks` is `[]`.

## Row links

`row_link(RowLink::new(...))` makes every row clickable. The closure returns the url of a row, as a `String` or an
`Option<String>`. The props send it per row, or `null`, as `rowLinks`.

| Method | Description |
|---|---|
| `modal()` | Opens the url in a modal, see the PHP docs on row links and modals |
| `href()` | Follows the url with a plain browser visit instead of an Inertia visit, for a page that is not an Inertia page |
| `new_tab()` | Opens the url in a new tab |
| `method(Method::Post)` | Visits the url with another method: `Post`, `Put`, `Patch` or `Delete` |

`modal()`, `href()` and `new_tab()` set `rowLinkType` and `rowLinkTarget`, and `method` sets `rowLinkMethod`. A row
link with another method than `Method::Get` that is a modal, an href or opens in a new tab makes `render` return
`Error::Definition`.

`not_clickable()` on a column keeps a click on its cells from following the row link.

## Cell and head classes

`cell_class` and `head_class` send `cellClass` and `headClass`, the classes of every cell and every header. `class` and
`head_class` on a column add classes to one column, see [Columns](columns.md#columns).

## Column toggle

`without_column_toggle()`, or `column_toggle(false)`, hides the column toggle. The props send `columnToggle: true` only
when the toggle is on and a column can be hidden. See [Column visibility](columns.md#column-visibility).
