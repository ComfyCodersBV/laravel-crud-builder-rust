# Changelog

All notable changes to `tranquil-tools-crud-builder` will be documented in this file.

## 0.5.0 - 2026-12-22
* `make:crud --editable` makes every suitable table column editable inline, and `--editable=title,price` only the listed ones, as `make:crud --editable` of the PHP package 1.10.0 does. Each column gets the editor of its type: a text with `required` and the length of its type, a select of a MySQL `enum`, a number with the decimals and bounds of its precision, or a toggle. The key of the model, `auto_increment` columns, relations and the columns the form leaves out stay read only, and a listed column that cannot be edited stays read only with a warning. The generated code needs `tranquil-tools-table-builder` 0.7.0.
* The editable table requires a signed-in user in `authorize_edit` and allows a row only when `update` of the model's policy allows it for that user. The command warns when it finds no `User` model or no policy in `src/models` or `src/policies`.
* `max_characters(label, max)` is a rule for a text editor with Laravel's `max` message.
* The table stub has the `{{ request }}`, `{{ editors }}`, `{{ authorization }}` and `{{ helpers }}` placeholders. A table stub copied before keeps every column read only with `--editable`, with a warning. With editable columns, a resource or model named `Arc`, `Editable`, `can_update`, `max_characters` or `signed_in` fails with exit code `1`. `--editable=*` takes `*` as a column name and warns, as PHP does.
* `SchemaColumn` has `auto_increment`, `AppModel` has `key`, the column of the field marked `#[key]` or `id`, and `Crud` has `editable_columns` and `policy_module`. `is_decimal_type` is public.
* The docs describe the editable columns on the new Editable Columns page, with the differences with PHP: there is no `editable` config, an email column gets no email check, the policy is called by name, and a column whose name is no Rust identifier stays read only.
* The table builder docs say that `TableRequest` trims every query value and turns an empty one into `null`, as Laravel's default middleware does, and that the PHP fixture is dumped behind that middleware.
* The table builder docs say that the endpoints read their body through Laravel Rust's own middleware, which keeps the invisible characters PHP's `Str::trim` removes.
* The parity fixtures are dumped from the PHP package 1.10.0, also in CI. The committed fixture files did not change.
* The crate and the demo depend on `tranquil-tools-table-builder` 0.9.0. Only that package moved in the lockfiles.
* The `demo-generated` CI job adds a `User` model and an `ArticlePolicy` from `ci/editable` to the demo, runs `make:crud --editable` and compiles and formats the editable table.
* The Editable Columns docs say that the `User` model must implement `Authenticatable`, with an example of a model user that derives it.

## 0.4.0 - 2026-12-22
* The table builder docs describe `tranquil-tools-table-builder` 0.9.0 on the new Power Search page: `global_search_syntax`, the token syntax, `search_key` and `without_search_key`, the values per filter type, negation with `NULL` rows, ignored tokens and notices, the `validate_using` and `apply_using` hooks of callback filters, the `searchSyntax` prop and the `search_syntax` translations.
* The table builder docs describe `Filter::number` with its range syntax, `column` and the `filters.min` and `filters.max` translations.
* The table builder docs list the differences with PHP for the power search and the Laravel Rust gap that query callbacks cannot be grouped or negated, and compare with the PHP package `laravel-table-builder` 1.23.0.
* The table builder docs say that a number filter binds every bound as a float, and that a checkbox or toggle stores `1` or `0` in a column the row holds as a number, on the Filters, Inline Editing and differences pages.

## 0.3.0 - 2026-12-22
* The table builder docs describe `tranquil-tools-table-builder` 0.8.0: the spreadsheet layout with `spreadsheet()` and `Layout::Spreadsheet`, `layout_toggle_between` and its definition error, `sticky_first_column`, the `layouts` and `stickyFirstColumn` props and the `layout.spreadsheet` and `spreadsheet` translations.
* The table builder docs describe the signed `POST /table/update-cells` endpoint for a batch of cells with its `403`, `404` and `422` answers, `inline_edit_batch_limit`, the `batchUrl` and `batchLimit` of `inlineEdit` and the `nullable` prop of an editor, and name `update_cells` among the routes to register with `without_routes()`.
* The table builder docs list the difference with PHP for `layout_toggle_between` and the batch limit on the provider, and compare with the PHP package `laravel-table-builder` 1.22.0.

## 0.2.0 - 2026-12-22
* The table builder docs describe `tranquil-tools-table-builder` 0.7.0 on the new Inline Editing page: `Column::editable` with the text, select, number, checkbox and toggle editors, `required`, `rule`, `can` and `save_using`, `TableDefinition::authorize_edit`, which refuses by default, the `POST /table/update-cell` endpoint with its validation, responses and security, and the `editable`, `__editable` and `inlineEdit` props.
* The table builder docs list the differences with PHP for inline editing and the Laravel Rust gap that a package cannot save the application's model, and name `update_cell` among the routes to register with `without_routes()`.
* The table builder docs compare with the PHP package `laravel-table-builder` 1.21.0.

## 0.1.14 - 2026-12-15
* The crate depends on `tranquil-tools-table-builder` 0.6.1 and `tranquil-tools-form-builder` 0.5.0, where it resolved only to table builder 0.2.x and form builder 0.4.x before, so an application can use multiple select filters, select presets, pinned filters and toggle filters with a default value. The generated code and the demo compile against them unchanged.
* The table builder docs describe `tranquil-tools-table-builder` 0.6.1: a toggle filter sends `defaultValue` after `toggle`, and the Vue renderer leaves `filter[key]` out of the url when the default option is picked. They compare with the PHP package `laravel-table-builder` 1.20.1.
* The CI fixtures run on Laravel 13.47.0 with Testbench 11.4.0 and Testbench Core 11.7.0, as Laravel 13.45.0 is blocked by composer security advisories.

## 0.1.13 - 2026-12-08
* The table builder docs describe `tranquil-tools-table-builder` 0.5.0: `multiple(true)` lets a select or callback filter take several values as one comma separated string, `Filter::multiple_callback` gets the known values as a list and is not called without one, values are matched case sensitively against the option keys, and an option key with a comma on a multiple filter is a definition error.
* The table builder docs compare with the PHP package `laravel-table-builder` 1.17.0.

## 0.1.12 - 2026-12-07
* The table builder docs describe `tranquil-tools-table-builder` 0.4.0: `Table::for_rows` builds a table from rows in memory, the reorder tie breaker follows the orders of the table's query, `with_normalized_global_search`, `SearchInput::normalize` and `Column::normalize_search` normalize the typed search value, `global_search_label` sets the label of the global search, a search value of `0` is ignored, `paginate(0)` uses the default page size, and the provider sets `per_page_options` and `default_per_page`.
* The form builder docs describe `tranquil-tools-form-builder` 0.5.0: the `size`, `url`, `regex` and `not_regex` rules with their PCRE translation and its differences, `charset` read through the same translation, and zones before a time read as `strtotime` reads them, including the abbreviations PHP knows.
* The form builder docs no longer list `regex`, `url` and `size` as not ported.

## 0.1.11 - 2026-12-07
* The crate depends on `tranquil-tools-form-builder` 0.4.1 and `tranquil-tools-table-builder` 0.2.1, where it resolved only to 0.1.x before. The generated code and the demo compile against them unchanged.

## 0.1.10 - 2026-12-07
* The form builder docs describe `tranquil-tools-form-builder` 0.4.0: the `date` rule accepts a time and a zone after the date, `after` and `after_or_equal` compare date times, and `in` on a field with an `array` rule checks every entry.
* The form builder docs describe that `required_if` and `required_unless` are ported with Laravel's messages, and no longer list them as not ported.
* The form builder docs describe `charset()` on text, email and password fields with the `Charset` rule, including how the `regex` crate differs from PCRE, and no longer list `charset` as not ported.
* The form builder docs describe how Laravel Rust's `SpoofMethods` reads `_method` instead of saying it does not, and which requests of the renderer still arrive as a `POST`.
* The form builder docs describe that `UsesForm` changes of PHP 1.30.0 and 1.31.0 need no port, because `validate(&request)` already prepares the input and returns the normalized values.
* The form builder parity fixtures come from PHP 1.31.0.

## 0.1.9 - 2026-12-07
* The form builder docs describe `tranquil-tools-form-builder` 0.3.1: a marked date or the end of a marked range whose `Y-m-d` part is not a real day, such as `2026-02-30`, is a definition error, also with a time after it.
* The form builder docs describe that `SafeHref::is_safe_file_url()` in `tranquil-tools-form-builder` 0.3.1 only allows a `data:` url of a raster image, `png`, `jpeg`, `gif`, `webp`, `avif`, `bmp` or `x-icon`, and refuses every other `data:` url, such as `data:image/svg+xml`.
* The form builder docs describe that PHP 1.29.0 can sanitise wysiwyg html when it is turned on, and that the crate does not, so the html stays as posted.
* The form builder parity fixtures come from PHP 1.28.2.

## 0.1.8 - 2026-12-07
* The table builder docs describe `tranquil-tools-table-builder` 0.3.0: `button(true)` shows a bulk action as a button on the bulk actions bar, and `selection_preset(label, matches)` adds a button that selects the matching rows of the current page.
* The table builder docs describe the icons of 0.3.0: `icon(name)` on a bulk action and `selection_preset_with_icon(label, icon, matches)` on the table, resolved by the Vue component like a row action icon.
* The table builder docs describe `selection_noun(singular, plural)`, the noun the bulk actions bar counts the selection with.
* The table builder parity fixture comes from PHP 1.16.0.

## 0.1.6 - 2026-12-07
* The form builder docs describe `tranquil-tools-form-builder` 0.3.0: `Select::unique_in_repeater` hides the options another row of the same repeater already chose in that field. It adds no rule, `distinct` stays the server check.
* The form builder parity fixtures come from PHP 1.28.0.

## 0.1.5 - 2026-12-07
* The form builder docs describe `tranquil-tools-form-builder` 0.2.1: each `exclude_unless` rule appears once, also when a field repeats the condition of its section, step or repeater, `enable_time(false)` removes an earlier `enable_time(true)`, and a translatable locale without a known name is named by its code in upper case, such as `XX_YY`.
* The form builder parity fixtures come from PHP 1.27.3.

## 0.1.4 - 2026-12-05
* The form builder docs describe `tranquil-tools-form-builder` 0.1.4 and 0.2.0: a wysiwyg field without `options` sends the provider's options of its own editor, and `min_date_from` and `max_date_from` take a date field's first or last date from another field, also checked on the server with `validate_bounds`.
* The form builder parity fixtures come from PHP 1.27.0.

## 0.1.3 - 2026-12-04
* The form builder docs describe `tranquil-tools-form-builder` 0.1.2 and 0.1.3: `DateBounds` fails an unreadable date and compares a bound with a time in the field's timezone, a repeated `Time::min` or `max` replaces its rule, select rows get their value from `option_value`, `value` or their key in a map, a keyed row in `option_groups` and `options_for` sends its key as value, a radio keeps `value(false)` and a falsy `disabled`, and money bounds convert with the final currency and decimals, round inwards and check every amount the `integer` rule accepts.
* The difference "Bounds in the browser timezone" is gone from the form builder differences page: PHP 1.26.8 compares those bounds in the application timezone too.

## 0.1.2 - 2026-12-04
* A `docs/` folder for docs.comfycoders.nl: one "Laravel Rust" docs project with an introduction to the three crates and a section per crate: the table builder in `docs/table-builder/`, the form builder in `docs/form-builder/` and the CRUD builder in `docs/crud-builder/`. Each section covers installation, usage per feature and the differences with PHP and the Laravel Rust gaps.
* The README links to the docs on docs.comfycoders.nl. The crate leaves `docs/` out, so its content does not change.

## 0.1.1 - 2026-12-04
* Depends on `tranquil-tools-form-builder` and `tranquil-tools-table-builder` 0.1.1 from crates.io instead of the private Git repositories, so the crate can be published on crates.io.
* `tranquil-tools-table-builder` is a dev-dependency now: only the tests use it. The application that runs `make:crud` already depends on it for the generated tables.
* The crate metadata and the README link to the public GitHub repositories instead of the private GitLab ones.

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
* The `make:crud` command generates the handlers, form, table and Vue pages of a resource, with the `--model`, `--shared`, `--pages`, `--destroy` and `--force` options and the model, page style and delete button questions of PHP.
* The handlers in `src/http/handlers/{resource}.rs` validate `store` and `update` with the generated form, then fill the model from an input struct with the fields of the form, checked by the compiler.
* The generated form loads the options of each relation whose model is in `src/models`, and writes the `TODO` of PHP for the others. The generated table searches, sorts, paginates and links each row to its record.
* The Vue pages are byte-identical to those of PHP 1.8.2, and so are the route prefix, page names and titles.
* The command reads the models from `src/models`, where PHP uses `class_exists`, and prints the `pub mod` lines and the `resource!` route to add.
* Each stub can be overridden in `stubs/` of the application, with the file names of PHP.
* `translations(locale)` returns the English and Dutch lines of the CRUD pages, to share as the `vue_crud_builder_translations` prop.
* The application needs `tranquil-tools-form-builder`, `tranquil-tools-table-builder` and `serde_json` for the generated code. This crate now depends on `serde_json` too.
* A demo app in `demo/` with a generated `Article` resource, on port 8124. CI generates it again and compiles it.
* The generated handlers translate their create and edit titles and their `created`, `updated` and `deleted` flash messages, as PHP crud-builder 1.9.0 does, so a Dutch application gets `Article aanmaken` and `Article aangemaakt.`. They follow the locale of the form builder, as Laravel Rust has no application locale.
* `translate(locale, key, name)` fills in `:name` as Laravel's `__()` does, and `crud_translation(key, name)` translates in the locale of the form builder.
* The `crud-builder:install` command sets up the Vue side, as PHP crud-builder 1.9.0's installer does: the `@form-builder` and `@table-builder` Vite aliases, the matching `tsconfig.json` paths, the Tailwind `@source` lines in `resources/css/app.css`, the `@lucide/vue` check and the Inertia layout report. It only adds what is missing, keeps aliases that point elsewhere, and warns and skips a file it cannot patch.
* The aliases, paths and `@source` lines point at `node_modules/@tranquil-tools/laravel-vue-form-builder` and `laravel-vue-table-builder`, installed from Git with npm, as a Laravel Rust application has no `vendor/`. The command warns with the `npm install` line when such a package is not in `package.json`.
* The command publishes no config, as the crate has none, adds no `@source` for `laravel-vue-crud-builder` and tells you to copy the shared `Crud/` pages while they are missing.
* `install_frontend` runs the same steps for a `Frontend` of aliases, paths, sources and packages, and returns the messages.
* The patched files and messages match PHP 1.9.0 on 52 projects dumped by `tests/fixtures/dump-php-install.php`, also in CI. The crate depends on `regex` for this.
* The demo registers `crud-builder:install`, and CI checks that it changes no file there.
* The installer follows the fixes of `tranquil-tools/laravel-vue-form-builder` 1.29.4, and the fixture is dumped from that version. A `tsconfig.json` string that ends in an escaped backslash, such as `"./js\\"`, no longer makes the `paths` block look unclosed.
* A block comment that opens with `/*/` stays open until its `*/`, so `/*/ "paths": {} */` no longer gets the paths inside the comment.
* A Vite config or `tsconfig.json` with CRLF line endings keeps them: the new lines, and the `fileURLToPath` import, get CRLF endings too.
