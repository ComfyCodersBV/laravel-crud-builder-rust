# CRUD Builder

CRUD scaffolding for [Laravel Rust](https://laravel.com/rust/docs) + Vue 3 + Inertia.js.

`tranquil-tools-crud-builder` is the Laravel Rust port of the PHP package
[`tranquil-tools/laravel-vue-crud-builder`](https://docs.comfycoders.nl/laravel-vue-crud-builder). Point its `make:crud`
command at a model and it generates the handlers, form, table and Vue pages of a CRUD resource, with the form fields and
table columns detected from the database table of the model, as the PHP package does.

## How it works

The crate builds on two others:

- The [Form Builder](../form-builder/index.md), `tranquil-tools-form-builder`
  ([GitHub](https://github.com/ComfyCodersBV/laravel-form-builder-rust)), the port of
  [laravel-form-builder](https://docs.comfycoders.nl/laravel-vue-form-builder). It renders and validates forms defined
  in a Rust form definition.
- The [Table Builder](../table-builder/index.md), `tranquil-tools-table-builder`
  ([GitHub](https://github.com/ComfyCodersBV/laravel-table-builder-rust)), the port of
  [laravel-table-builder](https://docs.comfycoders.nl/laravel-vue-table-builder). It renders sortable, searchable,
  paginated tables defined in a Rust table definition.

The Vue side is the same as in PHP: the pages use the Vue components of `laravel-vue-form-builder` and
`laravel-vue-table-builder`, installed from GitHub with npm.

`make:crud` writes ordinary Rust and Vue files into your application once. From then on they are your code to change.

## Quick start

```shell
cargo add tranquil-tools-crud-builder tranquil-tools-form-builder tranquil-tools-table-builder
cargo add serde_json --features preserve_order
npm install reka-ui @lucide/vue github:ComfyCodersBV/laravel-vue-form-builder github:ComfyCodersBV/laravel-vue-table-builder
```

Register the commands and the providers (see [Installation](installation.md)), then:

```shell
cargo run -- crud-builder:install
cargo run -- make:crud Article --model=Article --pages --destroy
```

Add the `pub mod` lines and the `resource!` route that `make:crud` prints, build, and open `/articles`.

## What it generates

```txt
src/http/handlers/articles.rs
src/forms/article_form.rs
src/tables/article_table.rs
resources/js/pages/Articles/Index.vue
resources/js/pages/Articles/Show.vue
resources/js/pages/Articles/Form.vue
```

The handlers file holds the seven CRUD handlers and a fill struct with the fields of the form. The handlers validate
with the generated form, as Laravel Rust has no form requests. The Vue pages are byte-identical to those of the PHP
package. See [Scaffolding a Resource](usage.md).

With `--editable` the table columns are editable inline, checked against the policy of the model per row. See
[Editable Columns](editable-columns.md).

## Parity with PHP

The crate detects the same form fields and table columns as the PHP package, on SQLite, MySQL and Postgres. The tests
compare it with fixtures dumped from a released version of the PHP package, with 0 differences. Where Laravel Rust
lacks something PHP uses, the crate works around it, see [Differences with PHP](differences.md).

## Dependencies

- Rust 1.99+
- [Laravel Rust](https://laravel.com/rust/docs) (`laravel-rust` 0.1.5) with a database driver
- The [Form Builder](../form-builder/index.md) and the [Table Builder](../table-builder/index.md)
- `serde_json` with the `preserve_order` feature
- Inertia.js, Vue 3 and Tailwind CSS v4
- `reka-ui` and `@lucide/vue` (npm)
- [`laravel-vue-form-builder`](https://github.com/ComfyCodersBV/laravel-vue-form-builder) and
  [`laravel-vue-table-builder`](https://github.com/ComfyCodersBV/laravel-vue-table-builder) (npm, from GitHub)

The source is on [GitHub](https://github.com/ComfyCodersBV/laravel-crud-builder-rust), the crate on
[crates.io](https://crates.io/crates/tranquil-tools-crud-builder) and its API docs on
[docs.rs](https://docs.rs/tranquil-tools-crud-builder).
