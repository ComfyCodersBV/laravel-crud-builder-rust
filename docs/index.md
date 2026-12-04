# Laravel Rust

Form, table and CRUD builders for [Laravel Rust](https://laravel.com/rust/docs) applications with Vue 3 and Inertia.js.
They are the Laravel Rust ports of the TranquilTools PHP packages, and render with the same Vue components.

## The crates

| Crate | Port of | What it does |
|---|---|---|
| [Form Builder](form-builder/index.md), `tranquil-tools-form-builder` | [laravel-form-builder](https://docs.comfycoders.nl/laravel-vue-form-builder) | Defines forms in Rust, validates them with the rules of their fields and renders them with the Vue form builder |
| [Table Builder](table-builder/index.md), `tranquil-tools-table-builder` | [laravel-table-builder](https://docs.comfycoders.nl/laravel-vue-table-builder) | Defines sortable, searchable, paginated tables in Rust and renders them with the Vue table builder |
| [CRUD Builder](crud-builder/index.md), `tranquil-tools-crud-builder` | [laravel-vue-crud-builder](https://docs.comfycoders.nl/laravel-vue-crud-builder) | Generates the handlers, form, table and Vue pages of a CRUD resource from a database table |

## How they fit together

- The form builder and the table builder stand on their own. Use either one for a single form or table.
- The CRUD builder builds on both: `make:crud` writes a form definition and a table definition, and handlers that use
  them. An application that uses the CRUD builder depends on all three crates.
- The Vue side comes from the Vue packages of the PHP builders,
  [`laravel-vue-form-builder`](https://github.com/ComfyCodersBV/laravel-vue-form-builder) and
  [`laravel-vue-table-builder`](https://github.com/ComfyCodersBV/laravel-vue-table-builder). A Laravel Rust application
  has no Composer `vendor/` directory, so it installs them from GitHub with npm.

## Parity with PHP

Each crate is tested against fixtures dumped from a released version of its PHP package, with 0 differences. Where
Laravel Rust lacks something the PHP package uses, the crate works around it and its docs list the difference.

## Source

| Crate | GitHub | crates.io | API docs |
|---|---|---|---|
| Form builder | [laravel-form-builder-rust](https://github.com/ComfyCodersBV/laravel-form-builder-rust) | [crates.io](https://crates.io/crates/tranquil-tools-form-builder) | [docs.rs](https://docs.rs/tranquil-tools-form-builder) |
| Table builder | [laravel-table-builder-rust](https://github.com/ComfyCodersBV/laravel-table-builder-rust) | [crates.io](https://crates.io/crates/tranquil-tools-table-builder) | [docs.rs](https://docs.rs/tranquil-tools-table-builder) |
| CRUD builder | [laravel-crud-builder-rust](https://github.com/ComfyCodersBV/laravel-crud-builder-rust) | [crates.io](https://crates.io/crates/tranquil-tools-crud-builder) | [docs.rs](https://docs.rs/tranquil-tools-crud-builder) |

Start with the [Form Builder](form-builder/index.md) or the [Table Builder](table-builder/index.md) for a single form or table, and with the [CRUD Builder](crud-builder/index.md) for full CRUD resources.
