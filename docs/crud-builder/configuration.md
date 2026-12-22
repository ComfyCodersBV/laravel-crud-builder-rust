# Configuration

The PHP package has a `config/vue-crud-builder.php` with the namespaces of the models, forms, tables and requests, and
the default page style. This crate has no config: Laravel Rust has no package config and no `vendor:publish`.

- The handlers, forms, tables and models live in fixed modules: `src/http/handlers`, `src/forms`, `src/tables` and
  `src/models`.
- The page style is asked by `make:crud`, or set per run with `--pages` or `--shared`, see
  [Vue Pages](vue-pages.md#choosing-the-page-style).
- The pages directory is `resources/js/pages`, or `resources/js/Pages` when the application has that one.
- Editable columns are set per run with `--editable` or `--editable=title,price`, see
  [Editable Columns](editable-columns.md). PHP's `editable` config has no counterpart, so without the option every column
  stays read only, as with PHP's default `false`.

## Locale

Laravel Rust has no application locale and no translator. The crate follows the locale of the form builder, set on its
provider, `en` by default:

```rust
providers.add(FormBuilderServiceProvider::new().locale("nl"));
```

The form builder uses that locale for its own lines too. PHP follows the locale of the application, which a middleware
can set per request. Here it is one locale for the whole application.

## Translations

The crate ships the English and Dutch lines of the PHP package.

| Function | Returns |
|---|---|
| `translations(locale)` | Every line of a locale, to share as the `vue_crud_builder_translations` prop. English for a line or locale it does not have, as Laravel falls back to `en` |
| `translate(locale, key, name)` | One line with its `:name` filled in, as Laravel's `__('vue-crud-builder::crud.created', ['name' => 'Article'])` does, also `:Name` and `:NAME` |
| `crud_translation(key, name)` | `translate` in the locale of the form builder. The generated handlers use it for their titles and flash messages |

A key the crate does not have returns `vue-crud-builder::crud.{key}`, as Laravel returns a missing key. `TRANSLATIONS_PROP`
holds the prop name.

The PHP package lets you publish the translation files to change the wording or add a locale. Here the lines are part of
the crate. To change a title or flash message, change the generated handler.
