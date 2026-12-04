# Changelog

All notable changes to `tranquil-tools-crud-builder` will be documented in this file.

## 0.1.0 - 2026-12-04
* First release: a Laravel Rust port of the schema detection of `tranquil-tools/laravel-vue-crud-builder`'s `make:crud`.
  It detects the same form fields and table columns as the PHP package 1.8.2, on SQLite, MySQL and Postgres.
* `SchemaDetector::detect` reads a table and returns a `DetectedSchema`: its columns, the form fields, the table columns and the global search columns.
* The form leaves out `id`, `password`, `remember_token`, `email_verified_at`, `created_at`, `updated_at` and `deleted_at`, and the table leaves out `password` and `remember_token`, as PHP does.
* An integer `_id` column becomes a `Select` relation. A related model registered with `SchemaDetector::model` gets its label column: the first of `name`, `title`, `label`, `email`, `username` and `slug` on its table, or `id`.
* Names come before types: a column with `email`, `password`, `color` or `colour` in its name, or starting with `is_` or `has_`, gets that field, as PHP's `fieldClassFor()` does.
* The column type picks a `Toggle`, `Textarea`, `Number`, `Date`, `DateTime` or `Text` field, or no field, and whether the table column is sortable.
* Type names are read as PHP's `Schema::getColumns()` reports them: the declared SQLite type before its size, the MySQL data type and the Postgres internal type name.
* Labels follow Laravel's `Str::headline()` and relation names `Str::studly()`.
* The crate depends on `tranquil-tools-form-builder` and `tranquil-tools-table-builder` by their `0.1.0` git tag until they are on crates.io. Publishing this crate needs those two published first.
* The type mapping follows PHP 1.8.2: the Postgres types `int2`, `int4`, `int8`, `bool`, `numeric`, `float4`, `float8`, `bpchar` and `timestamptz` and MySQL `int` and `year` get their field and are sortable, and an integer `_id` column of any of these databases is a relation.
* A `tinyint` is only a `Toggle` when its column type starts with `tinyint(1)`. `SchemaColumn` holds the full `column_type` next to the `type_name`, and `field_type_name()` returns `boolean` for such a column, as PHP's `ColumnTypeMapper::typeName()` does.
* SQLite `numeric` is a `Number`, `json` and `jsonb` are a `Textarea`, `enum` and `uuid` a sortable `Text`, and `time` and `timetz` the new `FieldKind::Time`, which is not sortable.
* A nullable relation `Select` is not `required` and has no `nullable` flag any more, as in PHP 1.8.2: `DetectedField` drops `nullable`.
* `is_integer_type` tells whether a type name is one of the integer types.
