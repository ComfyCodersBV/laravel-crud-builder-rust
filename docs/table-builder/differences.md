# Differences with PHP

`tranquil-tools-table-builder` renders the same props as the PHP package
[`tranquil-tools/laravel-table-builder`](https://docs.comfycoders.nl/laravel-vue-table-builder) 1.23.0, so the Vue
component shows the same table. The Rust API follows Rust and Laravel Rust, so it differs where they differ from PHP and
Laravel.

## API differences

### General

- **Named arguments become builders:** `Column::new("price").label("Price").sortable().align(Alignment::Right)`.
- **Free-form strings become enums:** alignment, breakpoints, layouts, densities, search placements, methods and
  variants are enums, so typos fail at compile time where PHP throws an `InvalidArgumentException`.
- **Option lists are ordered pairs,** such as `[("office", "Office")]`, not PHP arrays.
- **Rows are typed:** a table is `Table<T: FromRow + Serialize>`. Format closures get `&T` instead of `mixed`. The JSON
  value types come from the struct, so a `bool` field sends `true` where PHP on SQLite or MySQL sends `1`.
- **Closures must be thread-safe:** they need `Send + Sync + 'static`. Callback and toggle filters are
  `Fn(db::Builder, &str) -> db::Builder`, multiple callback filters `Fn(db::Builder, &str, &[String]) -> db::Builder`
  and `apply_using` is `Fn(db::Builder, &str, bool) -> db::Builder`.
- **The request is explicit:** `render` takes a `TableRequest`, built with `TableRequest::from_request(&request)`,
  instead of reading the global request.
- **The request is trimmed:** `TableRequest` trims every query value and turns an empty one into `null`, as Laravel's
  default `TrimStrings` and `ConvertEmptyStringsToNull` middleware do, and leaves those values out of the urls it
  builds. The table reads the same values as a PHP table behind that middleware.
  The endpoints read their body through Laravel Rust's own `TrimStrings` and `ConvertEmptyStringsToNull`, so a cell, a
  bulk action or a new order follows the middleware of your app. That `TrimStrings` trims whitespace only, where PHP's
  `Str::trim` also trims invisible characters such as a zero width space: a Laravel Rust gap.
- **Definition errors come from `render`:** PHP throws while the table is defined. Rust returns `Error::Definition` from
  `render`, whether a filter value is present or not.
- **Table definitions replace table classes:** a `TableDefinition` with a `NAME` replaces PHP's `AbstractTable`
  subclass, and the provider's registry replaces the class name in the url. Each bulk action in the props carries the
  `NAME` as `tableClass`.
- **App defaults are on the provider:** PHP's static `TableBuilder::defaultDensity()` and `defaultSearchPlacement()`
  become `default_density` and `default_search_placement` on the `TableBuilderServiceProvider`, and
  `table-builder.per_page_options` and `table-builder.default_per_page` become `per_page_options` and
  `default_per_page` on it. A table rendered without the provider uses `normal` and `inline`, the options
  `10, 25, 50, 100` and the page size `25`.
- **Rows in memory come from `Table::for_rows`:** it replaces `TableBuilder::for(collect([...]))`, and does what PHP
  does with a collection, see [Tables from rows](tables.md#tables-from-rows). The rows need `Clone`, and `paginate` on
  such a table returns `Error::Definition` from `render`, where PHP throws a `PaginationException`, and so does
  `Total::using`, which needs a query. Use `Total::using_rows`.
- **Endpoint configuration is on the provider:** `signature_ttl`, `signatures_never_expire` and `without_routes` replace
  `table-builder.routes.signature_ttl` and `table-builder.routes.middleware`, and `inline_edit_batch_limit` replaces
  `table-builder.inline_edit.batch_limit`.
- **`LIKE` escaping uses `\`:** PHP escapes wildcards with `ESCAPE '!'`. This crate uses the `contains` condition of
  `laravel::db`, which escapes with `\`. Both match the same rows.

### Columns and layout

- **Dotted keys always read nested values:** a column, row key or page-only total with a dotted key reads the value
  nested in the row, as PHP's `data_get` does. A serialized row field whose name has a dot cannot be read.
- **Date and time fields serialize with a `T`:** a `civil::DateTime` field sends `2026-10-10T22:30:00`, where PHP sends
  `2026-10-10 22:30:00`. Format the column to match.
- **Row links are a builder:** `RowLink::new(url)` with `modal`, `href`, `new_tab` and `method` replaces
  `rowLink($callback, modal:, href:, newTab:, method:)`, and `.modal()` replaces `rowModal`. The url closure returns a
  `String` or an `Option<String>`, so a row link is a url or `null`, where PHP sends whatever the callback returns.
- **Row classes are typed:** `row_class` returns a text or a `RowClass`. PHP's `['font-bold' => $condition]` becomes
  `RowClass::list([...]).when("font-bold", condition)`.
- **Cell and head classes are split:** `cell_class` and `head_class` replace `class($cell, $head)`.
- **A layout toggle with its own layouts:** `layout_toggle_between(layouts)` replaces PHP's `layoutToggle([...])`,
  because a Rust method takes one type. A layout outside the known ones cannot be written in Rust, so only fewer than
  two layouts is a definition error.
- **The normalized search is its own method:** `with_normalized_global_search(columns, normalize)` replaces
  `withGlobalSearch(columns:, normalize:)`, `SearchInput::normalize` replaces `searchInput(normalize:)` and
  `Column::normalize_search` replaces `column(normalizeSearch:)`. The label of `withGlobalSearch(label:)` becomes
  `global_search_label`. Normalizers are `Fn(&str) -> String` closures, see
  [Normalizing the search value](columns.md#normalizing-the-search-value).
- **The poll interval is checked in `render`:** an interval of `0` returns `Error::Definition` from `render`, where PHP's
  `poll(0)` throws.

### Relations

- **Relations are named:** `Table::relation("supplier", Product::supplier)` names the relation of `supplier.name`, where
  PHP finds it by its method name. A dotted key whose relation is not named returns `Error::Definition` from `render`,
  where PHP throws a `RelationNotFoundException`.
- **Relations load through the table:** the model query passed to `Table::for_model` is read without its own `with`.
  Its filters and connection stay. Nested relations and relations to the model's own table are not supported.
- **Sorting on a relation needs no package:** PHP needs `eloquent-power-joins` and left joins the related table. Rust
  sorts on a subquery, so a row is never repeated. For a many relation it sorts on the smallest related value ascending
  and the largest descending, where PHP repeats the row for every related model. Rows of one related model are sorted
  on the model's key, where PHP leaves their order to the database.

See [Model Tables and Relations](model-tables.md).

### Filters

- **Option keys set the bound type:** a select filter binds the request value with the type of its option keys, because
  PostgreSQL does not compare an integer or boolean column with a text parameter. One text key makes the whole filter
  bind text.
- **A value of the wrong type matches no rows:** `active=abc` on an integer filter finds nothing on every database. PHP
  on MySQL casts `'abc'` to `0` and finds the inactive rows, and PHP on PostgreSQL throws.
- **Presets are values, not strings:** `DateRangePreset::today()` instead of `'today'`, and
  `DateRangePreset::custom(key, closure)` instead of a `key => fn` entry. A second preset with the same key replaces the
  first in its place, as in PHP.
- **Date range defaults are builders:** `default_from`, `default_to` and `default_preset` instead of `defaultFrom:`,
  `defaultTo:` and `defaultPreset:`.
- **No model casts:** PHP treats a column with a `date` or `immutable_date` cast as date only. Rust tables have no casts,
  so a date filter on a `date` column needs `.date_only(true)`.
- **The application timezone is UTC:** a timezone filter compares moments in UTC, where PHP converts them to
  `app.timezone`. Store your date and time columns in UTC.
- **No `display_timezone` config:** set `timezone(...)` on each date filter instead.
- **The week start is set per filter:** PHP takes the first day of the week from the Carbon locale, so with `en_US` its
  weeks start on Sunday. Rust starts on Monday, as PHP with `en`, unless the filter sets `week_start(Weekday::Sunday)`.
- **Timezones are IANA names,** such as `Europe/Amsterdam`. PHP also accepts offsets such as `+02:00`. Dates must have a
  four-digit year.
- **Moments bind as typed date-times:** a preset that does not start at midnight on a `date` column, such as
  `upcoming`, excludes today's rows on every database. PHP on PostgreSQL binds a string that PostgreSQL reads as a date,
  so there it includes them.

### Power search

- **The syntax is a table setting:** `global_search_syntax(true)` replaces `withGlobalSearch(syntax: true)`, like
  `global_search_label`. It stays on when `with_global_search` is called again, where PHP turns it off with a new
  `withGlobalSearch()` without `syntax`.
- **Search keys are builders:** `search_key("country")` and `without_search_key()` replace `searchKey: 'country'` and
  `searchKey: false`. An invalid search key returns `Error::Definition` from `render`, where PHP throws while the table
  is defined.
- **No `parsedSearch()`:** the props carry the notices. The resolved tokens and the free text are not exposed, and the
  parser is not public, where PHP offers `SearchSyntax`, `NumberCondition` and `DateCondition`.
- **Validators return a `Result`:** `validate_using` returns `Ok(())`, `Err(Some(message))` or `Err(None)`, where PHP's
  `validateUsing` returns `true`, a string or `false`. An empty message counts as `Err(None)`, as PHP treats an empty
  string.
- **Callback tokens with several values or a minus use a subquery:** `-scope:archived` and `scope:a,b` on a toggle or
  callback filter match the row key `in (...)`, or `not in`, the table's query narrowed by the callback per value. PHP
  nests the callback in `where` or `whereNot`. A single value without a minus calls the callback on the query itself, as
  PHP does. A callback that adds no condition, such as the `all` option of a toggle, is skipped, as Laravel skips an
  empty nested `where`. The subquery needs the row key and a query that can be a subquery: on MySQL it cannot have a
  `limit`.
- **Number bounds are floats:** a number filter or token binds every bound as a float, also a whole number. Laravel Rust
  reuses a PostgreSQL statement with the parameter types of its first run, so a decimal bound after a whole one on the
  same query would be read as an integer. A whole number above 2^53 loses precision.
- **Date tokens read `today` in UTC** without a `timezone` on the filter, where PHP uses `app.timezone`.

See [Power Search](power-search.md).

### Totals

- **Aggregates are constructors:** `Total::sum("price")`, `Total::average("stock")` and `Total::min("price")` instead of
  `total('price', 'avg')`. An unknown aggregate cannot be written.
- **Callbacks are split:** `Total::using` gets the query and is async. `Total::using_rows` gets `&[T]` and always totals
  the page. PHP passes either one to the same closure, depending on `pageOnly`.
- **Totals have the same JSON types on every database:** this crate sends what PHP sends on SQLite. PHP on MySQL and
  MariaDB sends a sum of integers as a string such as `"204"`, and PHP on MySQL, MariaDB and PostgreSQL sends an average
  of an integer or decimal column as a decimal string such as `"2.3333"`. This crate computes an average as the sum
  divided by the count of non-null values.
- **Decimal columns:** a sum, min or max with a fraction is sent as a decimal string such as `"3.75"`, as PHP does on
  MySQL, MariaDB and PostgreSQL. A whole result, such as `100.00`, is sent as the integer `100`.
- **Min and max of dates** send `2026-10-05` and `2026-10-05 22:30:00` on every database, as PHP on SQLite and MySQL.
  PHP on PostgreSQL adds the offset to a `timestamptz`, such as `+00`.
- **Float sums differ per database:** SQLite adds floats with error compensation, the others do not. PHP has the same
  difference.

### Row actions

- **Options are builders and enums:** `Method::Delete` and `Variant::Destructive` instead of strings. A row action takes
  `url` or `url_for`. PHP's `route:` option becomes `url_for` with `laravel::url::route`.
- **Disabled closures are split:** `disabled_when` returns a `bool` and `disabled_because_of` an optional reason, where
  PHP lets one closure return either.
- **Defaults are per table:** PHP's static `TableBuilder::defaultRowActionsIconOnly()` and `defaultRowActionIcons()`
  become `row_actions_icon_only` and `default_row_action_icons` on each table.
- **Closures are synchronous:** `visible_when` and the other closures get `&T` and return at once. Resolve an async
  policy check before you define the table.

### Bulk actions

- **Authorization is per action and hides the action:** PHP asks `authorizeBulkAction($request, $key)` on the endpoint
  only and still sends the action to the Vue component. Rust takes `BulkAction::authorize(bool)`, leaves an unauthorized
  action out of the props and refuses it with `403`. A request for an action key the table does not have gets `404`
  before any authorization, where PHP authorizes first.
- **Callbacks always get the choice:** `each` gets the row and an `Option<String>`, `before` and `after` a
  `BulkSelection`, with or without choices. They are async and return `laravel::Result<()>`.
- **At most 1000 ids:** a request with more ids gets `422`, as a form with more fields would hit PHP's
  `max_input_vars`. Use `["*"]` with filters for larger selections.
- **Posted row keys are checked against the key type:** for a number key, an id that is not an integer, such as `"abc"`,
  gets `422` on every database, where PHP lets the database compare it. An id that is a list, an object or a boolean
  gets `422`, where PHP flattens it into the query.
- **Signed urls are encoded differently:** PHP sorts `expires` in with the other parameters and encodes a space as
  `%20`. Laravel Rust appends `expires` and encodes a space as `+`. Both validate on either side with the same
  `APP_KEY`.
- **A preset with an icon has its own method:** PHP's `selectionPreset($label, $matches, icon: 'list-checks')` becomes
  `selection_preset_with_icon(label, icon, matches)`, since Rust has no named arguments.

### Export

- **Options come from a builder:** `Export::new()` with `label`, `filename`, `columns`, `delimiter`,
  `decimal_separator` and `url` replaces `exportable(...)`. PHP's filename closure becomes a `filename` you build in
  `table(&request)`. The columns take `export_as` and `export(false)`, as PHP's `exportAs:` and `export: false`.
- **Authorization hides the button:** PHP asks `authorizeExport($request)` on the endpoint only and still sends the
  button. Rust takes `Export::authorize(bool)`, sends `export: null` when it is `false` and refuses the download with
  `403`.
- **A table without an export gets `404` before authorization,** where PHP answers `403` first.
- **No export config or locale:** Rust uses `.` and `,` unless the export sets them, as PHP does under the `en` locale.
- **Values come from the serialized row:** PHP exports what the database returns. PHP writes a `DateTimeInterface` as
  a date, or a date and time. Rust rows have no such type, so use `export_as` or `format` for dates.
- **Simpler HTML to text:** a `format_html` value decodes only the common entities. PHP's `html_entity_decode` knows every
  HTML5 entity, such as `&euro;`. HTML comments and `<?php ?>` blocks are not treated specially as PHP's `strip_tags`
  does.
- **The download name is quoted:** Laravel Rust sends `attachment; filename="products-2026-10-18.csv"`, PHP sends it
  without quotes. Browsers save the same file.

### Reordering

- **Options come from a builder:** `Reorder::new().column(...).url(...)` replaces `reorderable($column, url: ...)`.
- **Authorization hides the drag handles:** PHP asks `authorizeReorder($request)` on the endpoint only and still sends
  the reorder config. Rust takes `Reorder::authorize(bool)`, sends `reorder: null` when it is `false` and refuses the
  move with `403`. A table without reordering gets `404` before any authorization, where PHP authorizes first.
- **The tie breaker is read in memory:** rows that share a position are numbered by the reorder column, then by the
  orders of the table's query, then by the default sort and the key, as in PHP. Rows without a position come first, and
  last on PostgreSQL. Rust cannot put an order in front of the orders of a query, so the endpoint reads the rows in the
  order of the query and sorts them on the reorder column in memory with a stable sort.
- **Row keys are integers or text:** a key column of another type, such as a PostgreSQL `uuid`, cannot be reordered.
- **Updates keep the table's query:** PHP writes the positions with a fresh query on the table. Rust writes them through
  the table's query and the row key, so a query with joins, a limit or a union cannot be reordered.
- **The transaction is on the default connection:** a table on another connection is still reordered, but its reads and
  writes do not share the transaction.

### Inline editing

- **Edit authorization is on the definition:** `TableDefinition::authorize_edit(request, column)` replaces PHP's
  `authorizeEdit(Request $request, string $column)`. It is async and returns `false` by default, as in PHP. Rust also
  asks it while the table renders, so a refused column sends no `__editable` cells.
- **Editors are builders:** `Editable::number().decimals(2).min(0.0).max(10.0).step(0.5)` replaces
  `Editable::number($decimals, $min, $max, $step)`. PHP's `rules()` takes Laravel validation rules, Rust takes
  `required()` and `rule(closure)`, which returns the message of a value it refuses. The editor messages are the English
  Laravel messages with the column label.
- **No model saves:** PHP fills the Eloquent model and saves it, so casts and model events run. Rust updates the column
  through the table's query and the row key, also on a model table. Use `save_using` to save through a model.
- **Booleans follow the stored value:** a checkbox or toggle stores `1` or `0` when the row holds the column as a
  number, as Laravel binds a boolean as an integer, and `true` or `false` when the row holds a `bool`.
- **Row keys of the wrong type answer `404`:** the endpoint reads one row of the table's query to learn whether the row
  key is a number or text. An id such as `"abc"` for a number key gets `404` without a query, where PHP asks the
  database. In a batch such a key gets `422` with `inline_edit.not_found`.
- **A row that left the query after its save:** PHP sets the new value on the row it read and renders that. Rust renders
  the serialized row with the new value, so format closures get the row as it was read before the save.

See [Inline Editing](inline-editing.md).

## Laravel Rust gaps

These parts of PHP have no Laravel Rust counterpart, so the crate works around them:

- **No package discovery:** the application registers the `TableBuilderServiceProvider` and shares the translations
  itself.
- **`database` alone does not compile:** `laravel-rust` only builds with a driver feature, so this crate builds on its
  own only with `sqlite`, `mysql` or `postgres`.
- **No Vue option:** `laravel new --rust` scaffolds React only, so the Vue setup is done by hand.
- **No Composer `vendor/` directory:** the application installs the Vue component from GitHub with npm.
- **No application timezone:** the clock of `laravel::now()` and the `is_today` style conditions use UTC, and there is no
  setting like PHP's `app.timezone`.
- **No class names to rebuild a table from:** PHP puts the table class in the signed url and resolves it from the
  container. Rust has no reflection, so the provider keeps a registry of `TableDefinition` types by `NAME`.
- **`chunk_by_id` only pages by integer keys:** the bulk action endpoint pages through the rows itself, ordered by the
  row key, so text keys such as a SKU or UUID work as in PHP.
- **An order cannot be put in front of a query's orders:** a package cannot add an `order_by` before the ones of a
  `laravel::db::Builder`, so reordering reads the rows in the order of the query and sorts them on the reorder column
  itself.
- **Policies need the user type:** a package cannot call `request.can(...)` for the application's `User`, so bulk
  actions, the export and reordering take the outcome of your policy check as a `bool`. An editor's `can` is a
  synchronous closure, so read the user before the table is defined and check the policy in the closure.
- **A model query cannot be read as rows of another type:** `Table::for_model` turns a `Builder<M>` into a plain query
  with `select_column("<table>.*")`, which drops the relations its `with` would load. The table then loads its named
  relations itself.
- **Relations do not expose their keys:** a table cannot join the related table as PHP's power joins do. Sorting runs a
  subquery on the related table instead.
- **`props!` keys are literal identifiers,** so the `TRANSLATIONS_PROP` constant cannot be used as a prop name.
- **No grouped or negated query callbacks:** a `Builder` cannot be turned into a condition and has no
  `where_not(closure)`, so a negated callback token or one with several values runs as a subquery on the row key. To
  skip a callback that adds nothing, the table compares the debug output of the query before and after it.
- **No generic model save:** a package cannot fill and save the application's model type from a column name, so the
  inline edit endpoint updates the table's query. `save_using` gets the row to save it through a model.

## Parity

The tests render every scenario of a fixture through the Laravel Rust router and compare the props with fixtures dumped
from the PHP package `laravel-table-builder` 1.23.0. The comparison includes object key order and every pagination url,
on SQLite, MySQL and PostgreSQL, with 0 differences. Both sides freeze the clock, so the date presets give the same
ranges.

- The signed urls are the only normalized fields: the test checks that the PHP and the Rust signatures are both valid on
  the Rust endpoints.
- The export of a sorted, filtered table is compared byte for byte with a CSV the PHP package exported.
- The PHP fixture sends every request through Laravel's default `TrimStrings` and `ConvertEmptyStringsToNull`
  middleware, as the request pipeline of a Laravel app does.
- Separate tests cover what the fixture cannot show, such as the security checks of the endpoints.

The [README](https://github.com/ComfyCodersBV/laravel-table-builder-rust#regenerating-the-php-fixture) explains how to
dump the fixtures again.
