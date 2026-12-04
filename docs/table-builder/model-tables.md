# Model Tables and Relations

`Table::for_model` builds a table from a model query, as PHP's `TableBuilder::for(Product::class)` does. A column, search
input or filter with a dotted key, such as `supplier.name`, reads a column of a related model.

Name each relation you use with `Table::relation`. It takes the name of the relation field and the relation method:

```rust
use laravel::model::{BelongsTo, model};
use serde_json::Value;
use tranquil_tools_table_builder::{Column, Filter, Table};

#[model]
pub struct Supplier {
    pub id: i64,
    pub name: String,
}

#[model]
pub struct Product {
    pub id: i64,
    pub name: String,
    pub supplier_id: Option<i64>,

    #[belongs_to]
    pub supplier: BelongsTo<Option<Supplier>>,
}

pub fn products_table() -> Table<Product> {
    Table::for_model(Product::query())
        .relation("supplier", Product::supplier)
        .name("products")
        .with_global_search(["name", "supplier.name"])
        .filter(Filter::select("supplier.name", [("Contoso", "Contoso"), ("Globex", "Globex")]))
        .column(Column::new("name").label("Name").sortable())
        .column(
            Column::new("supplier.name")
                .label("Supplier")
                .sortable()
                .format(|name, _| match name {
                    Value::Null => Value::from("No supplier"),
                    name => name.clone(),
                }),
        )
}
```

Use the name the relation field serializes under, because the props and the Vue component read the related model from
there. PHP finds the relation by its method name. Rust cannot look a relation up by name, so you name it.

## Rows

- The rows are models, read with the model query's filters and connection. The row key is the model's key.
- A row action or bulk action closure gets the model with its relations loaded.
- The query you pass is read without its own `with`, so relations load only through `Table::relation`.

## Loading

Each relation loads with one query for the rows of the page, as PHP's eager loading does. The export loads them per
1000 rows, and a bulk action per page of 1000 rows.

## Display

- The props send the related model under the relation's name, as PHP's `toArray` does. The Vue component reads
  `supplier.name` from it.
- A missing related model sends `null`.
- A formatted column writes its value into the related model, or into a new object when there is none, as PHP's
  `data_set` does.

## Search and filters

- A dotted search column, select filter or text filter matches the rows whose related model matches, as PHP's
  `whereHas` does.
- Other columns of a model table are qualified with the model's table, as PHP's `qualifyColumn` does.
- A date filter on a relation column is not supported.

## Sorting

A sortable dotted column sorts on the related column, then on the model's key. Rows of one related model keep the same
order on every page and database. A row without a related model sorts where the database puts `null`.

PHP needs `kirschbaum-development/eloquent-power-joins` for this and left joins the related table. Rust needs no extra
package: it sorts on a subquery of the related column, so a row is never repeated. For a many relation, such as
`HasMany`, it sorts on the smallest related value ascending and the largest descending.

## Export

The export writes the related value. For a many relation it writes the values of every related model on their own line,
as PHP does. The export of a model table is sorted on the model's key after the requested sort, as PHP's `lazy` export
is.

## Not supported

- Nested relations, such as `supplier.country.name`.
- Relations to the model's own table, such as `parent.name`.
- A dotted key whose relation is not named with `Table::relation`: `render` returns `Error::Definition`, where PHP throws
  a `RelationNotFoundException`.

## Plain queries

On a `Table::for_query` table, a dotted key is a column of a joined table in search, filters and sorting, as on a PHP
query builder table. Display and export read the key as a nested value. So the row struct needs a nested field, such as
`supplier: Supplier` with a `name`, for `supplier.name` to show.
