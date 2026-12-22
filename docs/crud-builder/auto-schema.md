# Auto Schema Detection

When `make:crud` gets a model, it reads the database table of that model and turns its columns into form fields, table
columns and global search columns. The detection is the same as in the PHP package, on SQLite, MySQL and Postgres.

## Detecting a table yourself

`SchemaDetector` is what `make:crud` uses, and you can call it directly:

```rust
use laravel::db;
use tranquil_tools_crud_builder::SchemaDetector;

let connection = db::default_connection()?;

let schema = SchemaDetector::new()
    .model("Author", "authors")
    .model("Category", "categories")
    .detect(&connection, "articles")
    .await?;

for field in &schema.fields {
    println!("{} {} {}", field.kind.class_name(), field.name, field.label);
}
```

`DetectedSchema` holds:

- `columns`: every column of the table, with its name, type name, whether it is nullable and whether it is
  `auto_increment`. `form_columns()` leaves out the columns the form never shows.
- `fields`: the form fields in column order, with their `FieldKind`, label, `required` and, for a relation, the
  `DetectedRelation`.
- `table_columns`: the table columns in column order, with their label and whether they are sortable.
- `search_columns`: the columns for the global search: `name`, `title`, `email`, `username` and `slug`, in column order.

A table that does not exist detects nothing.

## Excluded columns

The form leaves out `id`, `password`, `remember_token`, `email_verified_at`, `created_at`, `updated_at` and
`deleted_at`. The table leaves out `password` and `remember_token`.

## Relations

A column whose name ends in `_id` with an integer type (`integer`, `int`, `bigint`, `smallint`, `mediumint`, `tinyint`,
`int2`, `int4` or `int8`) is a relation: a `Select` labelled with the relation name, such as `Blog Post` for
`blog_post_id`. It is `required` unless its column is nullable. A MySQL `year` column is no relation.

PHP looks for the model class `App\Models\BlogPost`. Rust has no classes to look up at run time, so register the related
models with `SchemaDetector::model(name, table)`. `make:crud` does that for every model it finds in `src/models`, see
[Models and relations](usage.md#models-and-relations).

For a registered model, the label column is the first of `name`, `title`, `label`, `email`, `username` and `slug` on its
table, or `id` when it has none or the table cannot be read. An unregistered model has no label column, where PHP writes
empty options with a `TODO` comment.

## Field mapping

Every other column gets the first field that matches. Names come before types:

| Match | Field |
|---|---|
| name contains `email` | `Email` |
| name contains `password` | `Password` |
| name contains `color` or `colour` | `Color` |
| type `boolean` or `bool`, or name starts with `is_` or `has_` | `Toggle` |
| type `text`, `mediumtext`, `longtext`, `tinytext`, `json` or `jsonb` | `Textarea` |
| an integer type, `decimal`, `numeric`, `float`, `double`, `float4`, `float8` or `year` | `Number` |
| type `date` | `Date` |
| type `datetime`, `timestamp` or `timestamptz` | `DateTime` |
| type `time` or `timetz` | `Time` |
| type `varchar`, `char`, `string`, `bpchar`, `enum` or `uuid` | `Text` |

A `tinyint` is only a boolean when its full column type starts with `tinyint(1)`, as MySQL and SQLite report a
`boolean()` column. A `tinyInteger()` column is a `Number`. `SchemaColumn::column_type` holds that full type and
`field_type_name()` the type the form checks.

A column that matches none gets no field. A field is `required` unless its column is nullable.

## Sortable columns

A table column is sortable for the text, integer, decimal, `year`, boolean, `date` and date time types above, by the
`type_name` of its column. `time`, the textarea types and unknown types are not sortable.

## Labels

Labels follow Laravel's `Str::headline()`: `published_at` becomes `Published At`. Relation names follow `Str::studly()`.

## Type names

The type names are those of PHP's `Schema::getColumns()`, so the checks above see the same names as in PHP:

- SQLite: the declared type in lowercase, before its size, such as `varchar` and `tinyint`.
- MySQL and MariaDB: the data type, such as `int`, `bigint` and `varchar`.
- Postgres: the internal type name, such as `int8`, `int4`, `bool`, `varchar`, `bpchar`, `timestamp` and `timestamptz`.

`normalize_type_name` turns the type that Laravel Rust reports, with its size, into that name.

A column type that a database stores as another type is detected as that type, in PHP and here. Postgres stores
`tinyText()` as `varchar`, so it is a `Text` there instead of a `Textarea`. SQLite and Postgres store `year()` as an
integer, so a `year` column whose name ends in `_id` is a relation there and a `Number` on MySQL.
