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

For a table built from a model, see [Model Tables and Relations](model-tables.md).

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
| `paginate_with_default()` | Length-aware pagination with 25 rows per page |
| `per_page_options([10, 25, 50])` | The choices of the per-page selector, `10`, `25`, `50` and `100` by default |

Without `paginate`, the table shows every row and sends `pagination: null`.

The user picks the page with `?page=2` and the page size with `?perPage=50`. A page size that is not one of the options
falls back to the configured one. The configured page size is added to the options when it is missing.

## Table definitions

A table with [bulk actions](bulk-actions.md), an [export](export.md) or [reordering](reordering.md) is defined by a
type that implements `TableDefinition`, the counterpart of PHP's `AbstractTable`. Their endpoints rebuild the table from
it, so the definition is registered with the `TableBuilderServiceProvider`:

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
