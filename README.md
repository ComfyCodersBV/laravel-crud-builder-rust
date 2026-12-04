# tranquil-tools-crud-builder

A [Laravel Rust](https://laravel.com/rust/docs) port of [`tranquil-tools/laravel-vue-crud-builder`](https://gitlab.comfycoders.nl/tranquil-tools/laravel-vue-crud-builder). It reads a database table and detects the form fields and table columns that the PHP package's `make:crud` generates, built for [`tranquil-tools-form-builder`](https://gitlab.comfycoders.nl/tranquil-tools/laravel-form-builder-rust) and [`tranquil-tools-table-builder`](https://gitlab.comfycoders.nl/tranquil-tools/laravel-table-builder-rust).

This first release holds the schema detection. The `make:crud` command, the controller and the Vue pages follow.

## Installation

```shell
cargo add tranquil-tools-crud-builder
```

Until `tranquil-tools-form-builder` and `tranquil-tools-table-builder` are on crates.io, this crate depends on them by their `0.1.0` git tag. Publishing this crate to crates.io needs those two published first.

Your application enables the database driver of `laravel-rust`, so no feature is needed there. Only to build the crate on its own, add one: `cargo add tranquil-tools-crud-builder --features sqlite`, or `mysql` or `postgres`.

## Detecting a table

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

- `columns`: every column of the table, with its name, type name and whether it is nullable. `form_columns()` leaves out the columns the form never shows.
- `fields`: the form fields in column order, with their `FieldKind`, label, `required` and, for a relation, the `DetectedRelation`.
- `table_columns`: the table columns in column order, with their label and whether they are sortable.
- `search_columns`: the columns for the global search: `name`, `title`, `email`, `username` and `slug`, in column order.

A table that does not exist detects nothing.

## How a column is detected

The form leaves out `id`, `password`, `remember_token`, `email_verified_at`, `created_at`, `updated_at` and `deleted_at`. The table leaves out `password` and `remember_token`.

A column whose name ends in `_id` with an integer type (`integer`, `int`, `bigint`, `smallint`, `mediumint`, `tinyint`, `int2`, `int4` or `int8`) is a relation: a `Select` labelled with the relation name, such as `Blog Post` for `blog_post_id`. It is `required` unless its column is nullable. A MySQL `year` column is no relation.

PHP looks for the model class `App\Models\BlogPost`. Rust has no classes to look up at run time, so register the related models with `SchemaDetector::model(name, table)`. For a registered model, the label column is the first of `name`, `title`, `label`, `email`, `username` and `slug` on its table, or `id` when it has none or the table cannot be read. An unregistered model has no label column, where PHP writes empty options with a `TODO` comment.

Every other column gets the first field that matches:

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

A `tinyint` is only a boolean when its full column type starts with `tinyint(1)`, as MySQL and SQLite report a `boolean()` column. A `tinyInteger()` column is a `Number`. `SchemaColumn::column_type` holds that full type and `field_type_name()` the type the form checks.

A column that matches none gets no field. A field is `required` unless its column is nullable.

A table column is sortable for the text, integer, decimal, `year`, boolean, `date` and date time types above, by the `type_name` of its column. `time`, the textarea types and unknown types are not sortable.

Labels follow Laravel's `Str::headline()`: `published_at` becomes `Published At`.

## Type names

The type names are those of PHP's `Schema::getColumns()`, so the checks above see the same names as in PHP:

- SQLite: the declared type in lowercase, before its size, such as `varchar` and `tinyint`.
- MySQL and MariaDB: the data type, such as `int`, `bigint` and `varchar`.
- Postgres: the internal type name, such as `int8`, `int4`, `bool`, `varchar`, `bpchar`, `timestamp` and `timestamptz`.

`normalize_type_name` turns the type that Laravel Rust reports, with its size, into that name.

A column type that a database stores as another type is detected as that type, in PHP and here. Postgres stores `tinyText()` as `varchar`, so it is a `Text` there instead of a `Textarea`. SQLite and Postgres store `year()` as an integer, so a `year` column whose name ends in `_id` is a relation there and a `Number` on MySQL.

## Parity with PHP

The tests compare the detection with fixtures dumped from the PHP package 1.8.2, on SQLite, MySQL and Postgres, with 0 differences. `tests/fixtures/schema/generate.php` writes the fixture tables with Laravel's PHP schema builder, and `tests/fixtures/dump-php-schema.php` dumps what PHP detects on them:

```shell
cd /tmp/php-fixture
composer require orchestra/testbench "tranquil-tools/laravel-vue-crud-builder:1.8.2"
php /path/to/this/crate/tests/fixtures/dump-php-schema.php
TEST_DATABASE_URL=mysql://root:secret@127.0.0.1:3306/crud_builder php /path/to/this/crate/tests/fixtures/dump-php-schema.php
```

The script writes `tests/fixtures/php-schema-{driver}.json`. Run the Rust tests on MySQL or Postgres with the same `TEST_DATABASE_URL`. The CI pipeline dumps the fixtures again from PHP on each database and compares those as well.

## License

The MIT License (MIT). Please see [License File](LICENSE.md) for more information.
