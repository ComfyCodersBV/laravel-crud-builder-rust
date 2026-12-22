# Defining Tables

## Building and rendering a table

`Table::for_query` builds a table on a `laravel::db` query. Its rows are a struct that implements `FromRow` and
`Serialize`, so a table is a `Table<T>`:

```rust
use laravel::db;
use tranquil_tools_table_builder::{Column, Table, TableRequest};

let table = Table::for_query(db::table("products"))
    .name("products")
    .column(Column::new("name").label("Name").sortable())
    .default_sort("name")
    .paginate(10)
    .render(&TableRequest::from_request(&request))
    .await?;
```

`render` takes a `TableRequest` and returns the props as a `serde_json::Value`, ready for `inertia::render`.
`TableRequest::from_request(&request)` reads the url and the query string of the current request.
`TableRequest::from_url` and `TableRequest::new(url, query_string)` build one by hand, for example in a test.

A row must serialize to an object. The crate adds the row key to each row as `__key`.

For a table built from a model, see [Model Tables and Relations](model-tables.md). For rows you already have in memory,
see [Tables from rows](#tables-from-rows).

## Errors

`render` returns a `tranquil_tools_table_builder::Error`:

- `Error::Definition` for a table that is defined wrong, such as a poll interval of `0`, an unknown timezone or a row
  action without a url. The pages of each feature list these cases.
- `Error::Database` when a query fails.
- `Error::Serialization` when a row does not serialize to an object.

PHP throws while the table is defined. Rust returns the error from `render`, whether a filter value is present or not.

## Name and query keys

`name` names the table. The name prefixes the query keys, so two tables can share a page:

| Table | Sort key | Filter key | Page key |
|---|---|---|---|
| Without a name | `sort` | `filter` | `page` |
| `.name("products")` | `products_sort` | `products_filter` | `products_page` |

The same holds for `perPage`, `columns` and `layout`. The props send all keys under `queryKeys`, so the Vue component
uses the same ones.

- `query_prefix("shop")` sets another prefix than the name, such as `shop_sort`.
- `filter_query_key("f")` replaces the whole filter key, prefix included.
- `query_key("sort")` returns the key the table uses.

## Row key

`row_key` names the field that identifies a row, `id` by default. Row actions, bulk actions and reordering send it.
A dotted key, such as `product.id`, reads a nested value.

## Sorting

Mark a column `sortable()`. The user sorts with `?sort=price`, or `?sort=-price` for descending.

```rust
let table = table
    .column(Column::new("price").sortable())
    .default_sort("name");
```

- `default_sort("name")` sorts ascending, `default_sort("-name")` or `default_sort_desc("name")` descending.
- A sort request only sorts on columns marked `sortable()`. A request for any other column falls back to the default
  sort, and the props mark that default column as `sorted`.
- Sorting on a relation column is covered in [Model Tables and Relations](model-tables.md#sorting).

## Pagination

| Method | Description |
|---|---|
| `paginate(10)` | Length-aware pagination with 10 rows per page |
| `paginate(0)` | The default page size, as PHP's `paginate(0)` does, instead of pages of 0 rows |
| `paginate_with_default()` | Length-aware pagination with the default page size, 25 rows per page |
| `per_page_options([10, 25, 50])` | The choices of the per-page selector, `10`, `25`, `50` and `100` by default |

Without `paginate`, the table shows every row and sends `pagination: null`.

`TableBuilderServiceProvider::default_per_page(n)` changes the page size of `paginate_with_default()` for every table,
and `TableBuilderServiceProvider::per_page_options([...])` changes the choices of every table that sets none. See
[Installation](installation.md#registering-the-provider). A table's own `per_page_options` replaces the provider's, and
`paginate(n)` ignores the default page size.

The user picks the page with `?page=2` and the page size with `?perPage=50`. A page size that is not one of the options
falls back to the configured one. The configured page size is added to the options when it is missing, and the options
are sorted.

## Tables from rows

`Table::for_rows` builds a table from rows you already have, as PHP's `TableBuilder::for(collect([...]))` does. The rows
need `Clone`. A `serde_json::Value` row works like a PHP array:

```rust
use serde_json::{Value, json};
use tranquil_tools_table_builder::{Column, EmptyState, Table, TableRequest, Total};

let contacts: Vec<Value> = vec![
    json!({ "id": 1, "name": "Jane Doe", "email": "jane@example.com", "calls": 12 }),
    json!({ "id": 2, "name": "Jan de Vries", "email": "jan@example.com", "calls": 3 }),
];

let props = Table::for_rows(contacts)
    .name("contacts")
    .with_global_search(["name", "email"])
    .column(Column::new("name").label("Name"))
    .column(Column::new("email").label("E-mail"))
    .total(Total::sum("calls"))
    .empty_state(EmptyState::new().title("No contacts"))
    .render(&TableRequest::from_request(&request))
    .await?;
```

It does what PHP does with a collection, no more:

- Search inputs keep the rows where one of their columns contains the value, ignoring ASCII case. They compare the raw
  value, before escaping, as text: a number as PHP writes it, `true` as `1`, `null` and `false` as empty text. The value
  is not split into terms, and a value of `0` is ignored, as PHP skips a falsy value. A normalizer runs on the value
  before it is compared, see [Normalizing the search value](columns.md#normalizing-the-search-value).
- Filters and sorting are not applied. The props still send the requested filter values and mark the sorted column, as
  PHP does.
- The rows are not paginated: `pagination` is `null` and `paginate` makes `render` return `Error::Definition`, where PHP
  throws a `PaginationException`.
- [Totals](totals.md) add up every row that matches the search. `Total::using` needs a query, so it makes `render`
  return `Error::Definition`. Use `Total::using_rows`.
- The row key is `id` unless `row_key` sets another one.
- The [export](export.md) writes the rows that match the search, in their own order.
- A [bulk action](bulk-actions.md) runs none of its callbacks and answers as if it was performed, as PHP's
  `performBulkAction` returns for a table that is not built from a query.
- [Reordering](reordering.md) answers `500`, as PHP's `moveRow` throws for a table that is not built from a query.

## Table definitions

A table with [bulk actions](bulk-actions.md), an [export](export.md), [reordering](reordering.md) or
[inline editing](inline-editing.md) is defined by a type that implements `TableDefinition`, the counterpart of PHP's
`AbstractTable`. Their endpoints rebuild the table from it, so the definition is registered with the
`TableBuilderServiceProvider`:

```rust
use laravel::http::Request;
use serde_json::{Map, Value};
use tranquil_tools_table_builder::{Table, TableDefinition};

pub struct ProductsTable;

impl TableDefinition for ProductsTable {
    type Row = Product;

    const NAME: &'static str = "ProductsTable";

    async fn table(&self, request: &Request) -> laravel::Result<Table<Product>> {
        Ok(products_table())
    }

    async fn from_signed_parameters(
        _parameters: Map<String, Value>,
        _request: &Request,
    ) -> laravel::Result<Self> {
        Ok(Self)
    }
}

pub async fn index(request: Request) -> laravel::Result<Page> {
    let table = ProductsTable.render(&request).await?;

    Ok(inertia::render("Products/Index", props! { products => table }))
}
```

```rust
// src/app.rs
use tranquil_tools_table_builder::TableBuilderServiceProvider;

Application::configure()
    .with_providers(|providers| {
        providers.add(TableBuilderServiceProvider::new().table::<ProductsTable>());
    })
```

- `NAME` identifies the definition in the signed urls. Each bulk action in the props carries it as `tableClass`. Give
  each definition its own `NAME`: the provider fails to boot when two share one.
- `table(&request)` builds the table for the user who asks. Decide there what that user may do, see the authorization
  of each feature.
- `TableDefinition::render(&request)` renders the table with its signed urls. A table with bulk actions that is rendered
  with `Table::render` instead returns `Error::Definition`.

### Signed parameters

A definition that needs data, such as the category a page shows, returns it from `signed_parameters` and reads it back
in `from_signed_parameters`. The parameters are part of the signed url, so a user cannot swap them:

```rust
pub struct CategoryProductsTable {
    category: String,
}

impl TableDefinition for CategoryProductsTable {
    type Row = Product;

    const NAME: &'static str = "CategoryProductsTable";

    async fn table(&self, _request: &Request) -> laravel::Result<Table<Product>> {
        Ok(Table::for_query(db::table("products").filter(col("category").eq(self.category.clone())))
            .name("products"))
    }

    fn signed_parameters(&self) -> Map<String, Value> {
        let mut parameters = Map::new();
        parameters.insert("category".to_owned(), Value::from(self.category.as_str()));
        parameters
    }

    async fn from_signed_parameters(
        parameters: Map<String, Value>,
        _request: &Request,
    ) -> laravel::Result<Self> {
        let category = parameters
            .get("category")
            .and_then(Value::as_str)
            .ok_or_else(|| laravel::abort(404))?;

        Ok(Self {
            category: category.to_owned(),
        })
    }
}
```
