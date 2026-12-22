# Installation

## Cargo

```shell
cargo add tranquil-tools-table-builder
```

Your application enables the database driver of `laravel-rust`, so no feature is needed there. Only to build the crate
on its own, add one: `cargo add tranquil-tools-table-builder --features sqlite`, or `mysql` or `postgres`.

The crate supports `laravel-rust` 0.1.4 and later 0.1 releases. It runs on SQLite, MySQL, MariaDB and PostgreSQL.

## Registering the provider

Laravel Rust has no package discovery, so the application registers the `TableBuilderServiceProvider` itself:

```rust
use tranquil_tools_table_builder::TableBuilderServiceProvider;

Application::configure()
    .with_providers(|providers| {
        providers.add(TableBuilderServiceProvider::new());
    })
```

A table rendered with `Table::render` works without the provider. You need it for:

- [Bulk actions](bulk-actions.md), [CSV export](export.md), [reordering](reordering.md) and
  [inline editing](inline-editing.md). The provider registers their endpoints and keeps the registry of table
  definitions they rebuild a table from. Register each definition with `.table::<ProductsTable>()`, see
  [Table definitions](tables.md#table-definitions).
- Application defaults for the density, the search placement and the pagination, see
  [Layout and Appearance](layout.md#density-and-search-placement) and [Pagination](tables.md#pagination).

The provider has these options:

| Method | Description |
|---|---|
| `table::<D>()` | Registers a `TableDefinition`. The provider fails to boot when two definitions share a `NAME` |
| `signature_ttl(Duration)` | How long a signed url stays valid, 720 minutes by default |
| `signatures_never_expire()` | Signs urls without an expiry |
| `per_page_options([5, 10, 25])` | The per-page options of every table that sets none, `10, 25, 50, 100` by default |
| `default_per_page(n)` | The page size of `paginate_with_default()` for every table, `25` by default |
| `default_density(Density)` | The density of every table that does not set its own |
| `default_search_placement(SearchPlacement)` | The search placement of every table that does not set its own |
| `inline_edit_batch_limit(n)` | The most changes one batch of [inline edits](inline-editing.md#batches) holds, `500` by default, at least `1` |
| `without_routes()` | Leaves the routes of the endpoints to you, see [Registering the routes yourself](bulk-actions.md#registering-the-routes-yourself) |

## Sharing the translations

The Vue component reads its labels, such as the pagination texts, from the `vue_table_builder_table_translations`
prop. Share `translations()` from your Inertia middleware:

```rust
use laravel::inertia::{self, Props, props};
use laravel::prelude::*;
use tranquil_tools_table_builder::translations;

pub struct HandleInertiaRequests;

impl inertia::Middleware for HandleInertiaRequests {
    async fn share(&self, _request: &Request) -> laravel::Result<Props> {
        Ok(props! {
            "vue_table_builder_table_translations" => translations(),
        })
    }
}
```

The crate ships the English translations. The PHP package shares them automatically. Laravel Rust has no package
discovery, so here you add the prop yourself. The crate exports the key as `TRANSLATIONS_PROP`, but `props!` only takes
literal keys, so write it out.

## npm packages

A Laravel Rust application has no Composer `vendor/` directory, so the Vue component comes from npm. It is not on the
npm registry: install it from its Git repository on GitHub. Add `#` and a tag to pin a version, such as
`github:ComfyCodersBV/laravel-vue-table-builder#1.27.0`:

```shell
npm install reka-ui @lucide/vue github:ComfyCodersBV/laravel-vue-table-builder
```

npm puts it in `node_modules/@tranquil-tools/laravel-vue-table-builder`.

## Vite alias

Point an `@table-builder` alias at the Vue sources in `vite.config.ts`:

```ts
import { fileURLToPath } from 'node:url';

export default defineConfig({
    resolve: {
        alias: {
            '@table-builder': fileURLToPath(
                new URL(
                    './node_modules/@tranquil-tools/laravel-vue-table-builder/resources/js',
                    import.meta.url,
                ),
            ),
        },
    },
});
```

For `vue-tsc`, add the matching paths to `compilerOptions.paths` in `tsconfig.json`:

```json
"@table-builder/types/*": ["./node_modules/@tranquil-tools/laravel-vue-table-builder/resources/js/types/*"],
"@table-builder/composables/*": ["./node_modules/@tranquil-tools/laravel-vue-table-builder/resources/js/composables/*"]
```

## Tailwind sources

The classes of the component live in its `.vue` files. Let Tailwind scan them in `resources/css/app.css`:

```css
@source '../../node_modules/@tranquil-tools/laravel-vue-table-builder/resources/js/**/*.vue';
```

With the [CRUD Builder](../crud-builder/index.md), `crud-builder:install` adds the alias, the paths and the `@source`
line for you, see [its installation](../crud-builder/installation.md#installer).

## Vue page

Pass the rendered table to the page and render it with the `TableBuilder` component:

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

The component is the same as in PHP. See the
[PHP docs on the Vue component](https://docs.comfycoders.nl/laravel-vue-table-builder) for its props, slots, events,
confirm dialog and styling.
