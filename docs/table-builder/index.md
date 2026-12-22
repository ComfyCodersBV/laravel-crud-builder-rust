# Table Builder

Sortable, searchable and filterable tables for [Laravel Rust](https://laravel.com/rust/docs) + Vue 3 + Inertia.js.

`tranquil-tools-table-builder` is the Laravel Rust port of the core of the PHP package
[`tranquil-tools/laravel-table-builder`](https://docs.comfycoders.nl/laravel-vue-table-builder). Define a table in Rust:
columns, filters, search, sorting and pagination. The crate turns it into the same Inertia props as the PHP package, so
the unchanged Vue renderer [`laravel-vue-table-builder`](https://github.com/ComfyCodersBV/laravel-vue-table-builder)
displays it. These docs describe `tranquil-tools-table-builder` 0.9.0.

## Quick start

```shell
cargo add tranquil-tools-table-builder
npm install reka-ui @lucide/vue github:ComfyCodersBV/laravel-vue-table-builder
```

Register the provider and share the translations (see [Installation](installation.md)), then build a table in a handler:

```rust
use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde::Serialize;
use serde_json::Value;
use tranquil_tools_table_builder::{Alignment, Column, Filter, Table, TableRequest};

#[derive(db::FromRow, Serialize)]
pub struct Product {
    pub id: i64,
    pub name: String,
    pub sku: String,
    pub category: String,
    pub price: f64,
}

pub async fn index(request: Request) -> laravel::Result<Page> {
    let table = Table::for_query(db::table("products"))
        .name("products")
        .with_global_search(["name", "sku"])
        .filter(Filter::select("category", [("office", "Office"), ("kitchen", "Kitchen")]))
        .filter(Filter::text("sku").label("SKU"))
        .column(Column::new("name").label("Name").sortable())
        .column(Column::new("sku").label("SKU").can_be_hidden(false))
        .column(
            Column::new("price")
                .label("Price")
                .sortable()
                .align(Alignment::Right)
                .format(|_, product: &Product| Value::from(format!("€ {:.2}", product.price))),
        )
        .default_sort("name")
        .per_page_options([10, 25, 50])
        .paginate(10)
        .render(&TableRequest::from_request(&request))
        .await?;

    Ok(inertia::render("Products/Index", props! { products => table }))
}
```

And render it in the Vue page:

```vue
<script setup lang="ts">
import TableBuilder from '@table-builder/components/TableBuilder.vue'
import type { TableData } from '@table-builder/types/table-builder'

defineProps<{ products: TableData }>()
</script>

<template>
    <TableBuilder :table="products" />
</template>
```

## What it covers

- Columns with label, sortable, searchable, hideable, alignment, classes, boolean and a format closure
- Select, text, number and callback filters, select and callback filters with several values and presets, pinned filters
  and toggle filters
- Date and date range filters with presets, a display timezone and an end column for overlapping periods
- Global search and per-column search inputs, with a normalizer for the typed value
- Power search: `key:value` tokens in the global search for every filter, with lists, negation, number and date
  conditions and notices for tokens that do not apply
- Default sort, per-page options, length-aware pagination, prefixed query keys and defaults on the provider
- Totals over every page of the filtered query or over the current page
- Row actions with per row visibility, disabled states, confirmations, icons, downloads, new tabs and Inertia visit options
- Bulk actions over selected rows or every row matching the filters, on a signed endpoint
- CSV export of every row matching the filters, search and sort, on a signed endpoint
- Reordering rows by dragging, on a signed endpoint
- Inline editing of cells with text, select, number, checkbox and toggle editors, one cell or a batch at a time, on
  signed endpoints with per column authorization
- Tables built from a model query, with relation columns such as `supplier.name`
- Tables built from rows in memory, as PHP builds a table from a `Collection`
- A list, grid or spreadsheet layout, a sticky first column, density, polling, the empty state, row classes and row and
  cell links
- English translations

## The Vue side

The Vue side is the same as in PHP. Everything the [PHP docs](https://docs.comfycoders.nl/laravel-vue-table-builder)
say about the Vue component, its props, slots, events and styling holds here too. These pages cover the Rust side.

The [CRUD Builder](../crud-builder/index.md) generates a table definition with this crate for every resource. For forms,
see the [Form Builder](../form-builder/index.md).

## Parity with PHP

The tests render every scenario of a fixture through the Laravel Rust router and compare the props with those of the PHP
package `laravel-table-builder` 1.23.0, on SQLite, MySQL and PostgreSQL, with 0 differences. Where the API or
Laravel Rust differs, see [Differences with PHP](differences.md).

## Dependencies

- Rust 1.99+
- [Laravel Rust](https://laravel.com/rust/docs) (`laravel-rust` 0.1.4 or a later 0.1 release) with a database driver
- SQLite, MySQL, MariaDB or PostgreSQL
- Inertia.js, Vue 3 and Tailwind CSS v4
- `reka-ui` and `@lucide/vue` (npm)
- [`laravel-vue-table-builder`](https://github.com/ComfyCodersBV/laravel-vue-table-builder) (npm, from GitHub)

The source is on [GitHub](https://github.com/ComfyCodersBV/laravel-table-builder-rust), the crate on
[crates.io](https://crates.io/crates/tranquil-tools-table-builder) and its API docs on
[docs.rs](https://docs.rs/tranquil-tools-table-builder).
