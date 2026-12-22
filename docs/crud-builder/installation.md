# Installation

## Cargo

```shell
cargo add tranquil-tools-crud-builder tranquil-tools-form-builder tranquil-tools-table-builder
cargo add serde_json --features preserve_order
```

The generated code uses the form builder, the table builder and `serde_json`, so the application depends on all of
them. `make:crud --editable` needs `tranquil-tools-table-builder` 0.7.0 or later, see [Editable Columns](editable-columns.md).

Your application enables the database driver of `laravel-rust`, so no feature is needed there. Only to build the crate
on its own, add one: `cargo add tranquil-tools-crud-builder --features sqlite`, or `mysql` or `postgres`.

## Registering the commands and providers

Laravel Rust has no package discovery, so the application registers the commands of this crate, and the providers of
the form and table builder:

```rust
use tranquil_tools_crud_builder::{InstallCrudBuilder, MakeCrud};
use tranquil_tools_form_builder::FormBuilderServiceProvider;
use tranquil_tools_table_builder::TableBuilderServiceProvider;

Application::configure()
    .with_providers(|providers| {
        providers.add(FormBuilderServiceProvider::new());
        providers.add(TableBuilderServiceProvider::new());
    })
    .with_commands(|commands, _| {
        commands.add::<MakeCrud>();
        commands.add::<InstallCrudBuilder>();
    })
```

## Sharing the translations

The Vue pages read their labels from the `vue_crud_builder_translations` prop, and the table from
`vue_table_builder_table_translations`. Share both from your Inertia middleware:

```rust
use laravel::inertia::{self, Props, props};
use laravel::prelude::*;
use tranquil_tools_form_builder::FormSettings;

pub struct HandleInertiaRequests;

impl inertia::Middleware for HandleInertiaRequests {
    async fn share(&self, _request: &Request) -> laravel::Result<Props> {
        let settings = FormSettings::current().await;

        Ok(props! {
            "vue_table_builder_table_translations" => tranquil_tools_table_builder::translations(),
            "vue_crud_builder_translations" => tranquil_tools_crud_builder::translations(settings.locale()),
        })
    }
}
```

The PHP package shares its translations automatically. Laravel Rust has no package discovery, so here you add the prop
yourself. See [Configuration](configuration.md) for the locale.

## npm packages

A Laravel Rust application has no Composer `vendor/` directory, so the Vue sources of the builders come from npm. They
are not on the npm registry: install them from their Git repositories on GitHub. Add `#` and a tag to pin a version,
such as `github:ComfyCodersBV/laravel-vue-form-builder#1.29.4`:

```shell
npm install reka-ui @lucide/vue github:ComfyCodersBV/laravel-vue-form-builder github:ComfyCodersBV/laravel-vue-table-builder
```

npm puts them in `node_modules/@tranquil-tools/laravel-vue-form-builder` and
`node_modules/@tranquil-tools/laravel-vue-table-builder`.

## Installer

```shell
cargo run -- crud-builder:install
```

The installer:

1. Adds the `@form-builder` and `@table-builder` Vite aliases
2. Adds the matching `paths` to `tsconfig.json`, so `vue-tsc` resolves the builder types
3. Adds an `@source` line for each builder to `resources/css/app.css`
4. Warns when `@lucide/vue` is not in `package.json`, and when an alias points into `node_modules` while its package is
   not in `package.json`, with the `npm install` line to run
5. Checks your Inertia entry file for a layout setup and tells you when there is none
6. Tells you how to get the shared `Crud/` pages when `Crud/Index.vue` does not exist

The patches are those of the PHP installer, with the same messages. Only the targets differ: `node_modules/` instead of
`vendor/`. The installer publishes no config, as the crate has none.

Each step only adds what is missing, so a second run changes nothing. An alias, path or `@source` line that is already
there is never changed, so an application that resolves the builders from somewhere else keeps its own. A step whose
file is missing or has a shape the installer does not know is skipped with a warning, such as
`Could not auto-inject Vite aliases into vite.config.ts. Add them manually (see docs).`, and you add the lines below by
hand. A missing `tsconfig.json` is skipped without a message. The command exits with `0`, also after such a warning.
Only a file it cannot read as UTF-8 or cannot write stops it with an error.

`install_frontend(base_path, &Frontend::node_modules())` runs the same steps and returns the messages, for use outside
the command. `Frontend` holds the aliases, paths, `@source` lines and npm packages to check.

## Vite aliases

The installer takes the first of `vite.config.ts`, `vite.config.js`, `vite.config.mjs` and `vite.config.mts` in the
project root. It adds the missing aliases to its `resolve.alias` block, or a new `resolve` block in `defineConfig({`, and
imports `fileURLToPath` from `node:url`:

```ts
import { fileURLToPath } from 'node:url';

export default defineConfig({
    resolve: {
        alias: {
            '@form-builder': fileURLToPath(
                new URL(
                    './node_modules/@tranquil-tools/laravel-vue-form-builder/resources/js',
                    import.meta.url,
                ),
            ),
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

An alias with `path.resolve(__dirname, …)` gets a warning that suggests the `./node_modules/…` form above.

## TypeScript paths

When the project has a `tsconfig.json`, the installer adds the missing entries to `compilerOptions.paths`, with its
comments kept:

```json
"@form-builder/types/*": ["./node_modules/@tranquil-tools/laravel-vue-form-builder/resources/js/types/*"],
"@form-builder/composables/*": ["./node_modules/@tranquil-tools/laravel-vue-form-builder/resources/js/composables/*"],
"@table-builder/types/*": ["./node_modules/@tranquil-tools/laravel-vue-table-builder/resources/js/types/*"],
"@table-builder/composables/*": ["./node_modules/@tranquil-tools/laravel-vue-table-builder/resources/js/composables/*"]
```

A wildcard such as `"@form-builder/*"` counts as present.

## Tailwind sources

The installer adds one `@source` line per builder to `resources/css/app.css`, after the first block of `@source` lines,
or at the end of the file:

```css
@source '../../node_modules/@tranquil-tools/laravel-vue-form-builder/resources/js/**/*.vue';
@source '../../node_modules/@tranquil-tools/laravel-vue-table-builder/resources/js/**/*.vue';
```

There is no line for `laravel-vue-crud-builder`: a Rust application does not install that package. It copies the shared
pages into its own pages directory, which Tailwind already scans.

## Inertia layout

The generated pages render bare content, so they rely on the layout your application assigns. The installer looks for
the first of `resources/js/inertia.ts`, `inertia.js`, `app.ts` and `app.js` and only reports what it finds. It never
changes that file. When there is no layout setup, it warns, and you add one yourself, for example:

```ts
createInertiaApp({
    layout: (name) => (name === 'Welcome' ? null : AppLayout),
    // …
});
```

## Shared pages

This crate ships no shared `Crud/*.vue` pages and has no `vendor:publish`. To use them, copy `resources/js/pages/Crud`
of the PHP package [`laravel-vue-crud-builder`](https://github.com/ComfyCodersBV/laravel-vue-crud-builder) into your
pages directory. The installer reminds you while they are missing. See [Vue Pages](vue-pages.md#shared-pages).

After adding pages, run `npm run build` (or `npm run dev`) to pick up the new Vue files.
