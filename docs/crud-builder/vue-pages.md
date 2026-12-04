# Vue Pages

The Vue pages are the same files the PHP package generates, byte for byte, with the same route prefix, page names and
titles. Everything the [PHP docs on Vue pages](https://docs.comfycoders.nl/laravel-vue-crud-builder) say about the pages
themselves holds here too. This page covers what differs in a Laravel Rust application.

## Per-resource pages (default)

`make:crud` generates `Index.vue`, `Show.vue` and `Form.vue` inside a folder named after the resource:

```txt
resources/js/pages/Articles/Index.vue
resources/js/pages/Articles/Show.vue
resources/js/pages/Articles/Form.vue
```

The pages directory is `resources/js/pages`, or `resources/js/Pages` when the application has that one. Without either,
the pages go to `resources/js/pages`, as Laravel Rust's Inertia starter has it. Existing pages are kept with a warning
unless you pass `--force`.

The pages import `@form-builder` and `@table-builder`, the Vue sources of `laravel-vue-form-builder` and
`laravel-vue-table-builder`. `crud-builder:install` sets those aliases up, see [Installation](installation.md#vite-aliases).
Labels such as the create, edit and back buttons come from the `vue_crud_builder_translations` prop, see
[Sharing the translations](installation.md#sharing-the-translations).

## Shared pages

Instead of generating pages per resource, you can reuse one set of `Crud/*.vue` pages for every resource. This crate
ships no shared pages and Laravel Rust has no `vendor:publish`, so copy `resources/js/pages/Crud` of the PHP package
[`laravel-vue-crud-builder`](https://github.com/ComfyCodersBV/laravel-vue-crud-builder) into your pages directory:

```txt
resources/js/pages/Crud/Index.vue
resources/js/pages/Crud/Show.vue
resources/js/pages/Crud/Form.vue
```

Then generate a resource with `--shared`:

```shell
cargo run -- make:crud Article --shared
```

No pages are generated, and the handlers render `Crud/Index`, `Crud/Show` and `Crud/Form`. The command warns when
`Crud/Index.vue` does not exist yet, and `crud-builder:install` reminds you while it is missing. Run `npm run build`
after copying the pages.

## Choosing the page style

There is no `pages` config. The command asks for the page style, with per-resource pages as the default, unless you pass
`--pages` or `--shared`. `--shared` wins when both are passed. `--no-interaction` takes per-resource pages.

## Delete button on the edit form

With `--destroy`, or when you confirm the question, the `edit` handler passes a `destroyRoute` prop, and `Form.vue`
renders a delete button that asks for confirmation before it deletes:

```rust
Ok(inertia::render(
    "Articles/Form",
    props! {
        form => form,
        title => crud_translation("edit_title", "Article").await,
        "destroyRoute" => route!(destroy, &article)?,
    },
))
```

The button, its confirmation dialog and its `destroyLabel` and `destroyConfirm` props are those of the PHP package.
