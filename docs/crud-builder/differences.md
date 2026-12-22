# Differences with PHP

`tranquil-tools-crud-builder` detects the same form fields and table columns as the PHP package
[`tranquil-tools/laravel-vue-crud-builder`](https://docs.comfycoders.nl/laravel-vue-crud-builder), and generates the same
Vue pages. The Rust side of the generated code follows Laravel Rust, so it differs where Laravel Rust differs from
Laravel.

## Differences

- Rust has handlers instead of a controller: `src/http/handlers/articles.rs`, with a function per action. There is no
  form request class: the handlers validate with the form.
- The command prints the `pub mod` lines and the `resource!` route to add, where PHP's controller, form and table are
  found by their namespace. PHP prints the route line too.
- Models are found by reading `src/models`, not by `class_exists`. The model prompt asks for a struct name, such as
  `Article`, where PHP asks for a class, such as `App\Models\Article`.
- There is no `namespaces` config: the handlers, forms, tables and models live in fixed modules.
- The options of a relation load in `load()` of the form, not in `form()`.
- The Rust stubs are Rust code, with their own placeholders. The page stubs are the same.
- The table of a resource without columns still paginates the model, where PHP's empty table has no data.
- `--model=` with an empty value skips the schema detection. In PHP an empty answer to the model question does that.
  Laravel Rust gives the default for an empty answer, so in Rust the prompt cannot skip it.
- Without a `pages` or `Pages` directory, the pages go to `resources/js/pages`, as Laravel Rust's Inertia starter has
  it. PHP then looks at the Blade root view and falls back to `Pages`.
- There is no `pages` config either: the page style is asked, or set with `--shared` or `--pages`.
- `crud-builder:install` points the aliases, paths and `@source` lines at `node_modules/@tranquil-tools/…` instead of
  `vendor/tranquil-tools/…`, and its `__dirname` warning suggests a `./node_modules/…` path.
- `crud-builder:install` adds no `@source` line for `laravel-vue-crud-builder`: a Rust application does not install that
  package, it copies the shared pages into its own pages directory, which Tailwind already scans.
- `crud-builder:install` publishes no config, as this crate has none, and warns when a builder package that an alias
  points at is not in `package.json`. PHP gets the builders from Composer, so it has no such check.
- `crud-builder:install` tells you to copy the shared pages where PHP tells you to run
  `vendor:publish --tag=crud-builder-pages`.
- The translated titles and flash messages follow the locale of the form builder, where PHP follows the locale of the
  application, which a middleware can set per request.
- The translations are not shared with Inertia automatically: the application adds the `vue_crud_builder_translations`
  prop to its Inertia middleware.
- `--editable` is the only switch for editable columns: there is no `editable` config, so its `true` and `'ask'` have no
  counterpart. The generated editors differ from PHP where Laravel Rust differs, see
  [Editable Columns](editable-columns.md#differences-with-php).

## Laravel Rust gaps

These parts of PHP's `make:crud` have no Laravel Rust counterpart, so the crate works around them:

- No package discovery: the application registers the commands and the providers itself.
- No run time class lookup: the command reads the models from the source of `src/models`.
- No module discovery: the developer adds the `pub mod` lines.
- No form requests: the handlers validate with the form.
- No async options in the form builder: the form struct carries the options, loaded beforehand.
- A prompt default cannot be cleared: an empty answer gives the default.
- No application locale and no translator: the crate follows the locale of the form builder, one for the whole
  application.
- No `vendor:publish` and no package config: `crud-builder:install` publishes nothing, and the shared Crud pages are
  copied by hand.
- No Composer `vendor/` directory with the Vue sources: the application installs the builders from Git with npm.
- `laravel-rust`'s database needs a driver feature, so this crate builds on its own only with `sqlite`, `mysql` or
  `postgres`.
- No gate that finds a policy by model, and an editor's `can` is synchronous: the editable table calls
  `ArticlePolicy::update` by name in a closure, with the user read before the table is defined.
- The `laravel` facade does not re-export `valid_email`, and `Rule::email()` only runs in async request validation: the
  editor of an email column checks no address format.

## Parity

The tests compare the detection with fixtures dumped from the PHP package, on SQLite, MySQL and Postgres, with 0
differences. They also compare the generated Vue pages byte for byte, the route prefix, page names and titles, the
English and Dutch translations and the patches of `crud-builder:install`. The
[README](https://github.com/ComfyCodersBV/laravel-crud-builder-rust#parity-with-php) explains how to dump the fixtures
again.

The fixtures come from the PHP package 1.9.0, so they do not cover `--editable` of 1.10.0. The tests of this crate check
its editors, read only columns and warnings against the tests of PHP 1.10.0 instead.
