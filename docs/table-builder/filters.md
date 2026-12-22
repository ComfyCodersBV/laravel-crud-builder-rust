# Filters

Filters show in the filter dropdown of the table. Their values live in the `filter` query key, such as
`?filter[category]=office`, or `?products_filter[category]=office` for a table named `products`.

```rust
use tranquil_tools_table_builder::Filter;

let table = table
    .filter(Filter::select("category", [("office", "Office"), ("kitchen", "Kitchen")]))
    .filter(Filter::text("sku").label("SKU"))
    .filter(Filter::select("active", [(1, "Active"), (0, "Inactive")]).default_value("1"));
```

A filter with the key of an earlier one replaces it. These options work on every filter:

| Method | Description |
|---|---|
| `label("SKU")` | The label. Defaults to the key as a headline |
| `default_value("1")` | The value when the request has none |
| `without_no_filter_option()` | Leaves out the option that clears a select filter |
| `no_filter_option_label("All")` | The label of that option, `-` by default |
| `multiple(true)` | Lets a select or callback filter take several values, see [Several values](#several-values) |
| `select_presets([...])` | Quick choices of a multiple filter, see [Presets of a multiple filter](#presets-of-a-multiple-filter) |
| `pinned(true)` | Shows the filter in the toolbar, see [Pinned filters](#pinned-filters) |
| `search_key("country")` | The key of the filter in the [power search](power-search.md) |
| `without_search_key()` | Leaves the filter out of the power search |

## Select filter

`Filter::select(key, options)` matches rows whose column equals the chosen option. The options are ordered pairs of a key
and a label.

The type of the option keys sets the type the value is bound with, because PostgreSQL does not compare an integer or
boolean column with a text parameter:

- Use integer keys for an integer column, such as `[(1, "Active"), (0, "Inactive")]`.
- Use `bool` keys for a boolean column.
- Use text keys for a text column. One text key makes the whole filter bind text, so do not mix key types.

A value of the wrong type, such as `active=abc` on an integer filter, matches no rows on every database.

## Text filter

`Filter::text(key)` matches rows whose column contains the value. `%`, `_` and `\` match literally.

## Number filter

`Filter::number(key)` matches rows whose numeric column lies in a range, like `numberFilter()` in the PHP
package 1.23.0.

```rust
let table = table.filter(Filter::number("logins").label("Logins").column("login_count"));
```

- The value is `min..max` with either end optional, such as `products_filter[price]=10..50`, `10..` or `..50`. A single
  number matches exactly.
- A bound is a number as PHP's `is_numeric` reads it, with a dot for decimals.
- A bound that is not a number is ignored, so `abc..50` keeps the rows up to `50` and `abc` adds no condition.
- Every bound binds as a float, also a whole number, so PostgreSQL reads every bound of a query the same way. A whole
  number above 2^53 loses precision.
- `column` filters another column than the key.
- The props send the filter with `type: 'number'`, without options. The Vue component shows two inputs, labelled
  with the translations `filters.min` and `filters.max`.

## Callback filter

`Filter::callback(key, options, closure)` offers options like a select filter, and lets a closure apply the chosen value
to the query:

```rust
use laravel::db::{Builder, col};

let table = table.filter(Filter::callback(
    "stock",
    [("in", "In stock"), ("out", "Sold out")],
    |query: Builder, value: &str| match value {
        "in" => query.filter(col("stock").gt(0)),
        _ => query.filter(col("stock").eq(0)),
    },
));
```

The closure gets the query and the chosen value, and returns the query. It must be `Send + Sync + 'static`.

`validate_using` and `apply_using` change how the filter reads a [power search](power-search.md#callback-hooks) token.

## Several values

`multiple(true)` on a select or callback filter lets the renderer offer several values at once, like `multiple: true` of
`selectFilter()` and `callbackFilter()` in the PHP package. Every filter sends `multiple` in the props, `false` by
default. On text, number and date filters `multiple` does nothing.

```rust
use laravel::db::col;
use tranquil_tools_table_builder::Filter;

let table = table
    .filter(
        Filter::select("status", [("open", "Open"), ("in_progress", "In progress"), ("closed", "Closed")])
            .multiple(true)
            .default_value("open,in_progress"),
    )
    .filter(Filter::multiple_callback(
        "skus",
        [("CH-100", "Chair"), ("DK-200", "Desk")],
        |query, _raw, skus| query.filter(col("sku").is_in(skus.to_vec())),
    ));
```

- The value stays one comma separated string in the query, such as `?filter[status]=open,in_progress`. A default value
  can be comma separated too.
- The values are trimmed and matched case sensitively against the option keys. Unknown and empty values are dropped,
  and a value given twice counts once.
- A select filter applies an `in (...)` condition on the known values, bound with the type of the option keys, also on a
  relation column of a [model table](model-tables.md) such as `supplier.name`. Without any known value left it applies
  nothing.
- `Filter::multiple_callback(key, options, closure)` gets the query, the raw value and the known values as `&[String]`.
  It is not called when no value matches a known option. A `Filter::callback` with `multiple(true)` gets the raw value
  only and is skipped the same way. Without `multiple`, a callback filter is called with every value, as before.
- An option key with a comma can never be chosen, so a multiple filter with one makes `render` return
  `Error::Definition`. A single value filter may have such a key.

### Presets of a multiple filter

`select_presets(presets)` on a multiple select or callback filter offers each preset as a quick choice that sets the
filter to exactly those values, like `presets` of `selectFilter()` in the PHP package.

```rust
let table = table.filter(
    Filter::select("status", [(1, "Open"), (2, "Waiting"), (7, "Review")])
        .multiple(true)
        .select_presets([("Action needed", vec![7, 1]), ("All open", vec![1, 2])]),
);
```

- The props send `presets`, a list of `label` and `values`, with the values as strings like the option keys, in their
  order and without duplicates. A label given twice keeps its first place and its last values.
- A preset needs a label and at least one value, and every value must be one of the option keys. Presets on a filter
  without `multiple(true)` or with any of those mistakes make `render` return `Error::Definition`.
- On text, number, date and toggle filters `select_presets` does nothing. A date range filter keeps its own
  [presets](#presets).

## Pinned filters

`pinned(true)` on any filter except a [toggle filter](#toggle-filter) shows it in the toolbar, next to the search,
instead of in the filter dropdown. The props send `pinned: true` on that filter, and no `pinned` key otherwise.

```rust
let table = table.filter(Filter::text("sku").label("SKU").pinned(true));
```

## Toggle filter

`Filter::toggle(key, options, closure)` is a single choice filter the renderer shows as a segmented control in the
toolbar, like `toggleFilter()` in the PHP package. It works like a [callback filter](#callback-filter) without the option
that clears it: it always has a value.

```rust
use laravel::db::{Builder, col};

let table = table.filter(
    Filter::toggle(
        "scope",
        [("all", "All bookings"), ("without_subscription", "Without subscription")],
        |query: Builder, value: &str| match value {
            "without_subscription" => query.filter(col("subscription_id").is_null()),
            _ => query,
        },
    )
    .default_value("all"),
);
```

- The default value is the first option unless `default_value` names another one. The closure is called with the chosen
  value, also with the default value, so the closure decides what the default does.
- A value in the query that is not one of the options, an empty value or a list falls back to the default value.
- A toggle filter needs at least two options and a default value that is one of them. Otherwise `render` returns
  `Error::Definition`.
- `multiple`, `select_presets` and `pinned` do nothing on a toggle filter: a toggle always sits in the toolbar.
- The props send it like a select filter, without the option that clears it, plus `toggle: true` after `pinned`. Other
  filters send no `toggle` key.
- A toggle filter sends `defaultValue` right after `toggle`: the default option key as a string, such as
  `defaultValue: "all"`. Other filters send no `defaultValue`. Since `tranquil-tools-table-builder` 0.6.1, as in PHP 1.20.1.
  The Vue renderer (`laravel-vue-table-builder` 1.33.1) drops `filter[key]` from the url when the default option is
  picked, so the url stays clean and a refresh lands on the default again.

## Date filter

`Filter::date("released_on")` matches rows on one day. It reads `2026-10-05`.

## Date range filter

```rust
use laravel::time::ToSpan;
use tranquil_tools_table_builder::{DateRangePreset, Filter};

let table = table
    .filter(
        Filter::date_range("released")
            .column("released_on")
            .default_from("2026-01-01"),
    )
    .filter(
        Filter::date_range("period")
            .column("starts_at")
            .end_column("ends_at")
            .timezone("Europe/Amsterdam")
            .presets([
                DateRangePreset::today(),
                DateRangePreset::upcoming(),
                DateRangePreset::past().label("Before now"),
                DateRangePreset::this_week(),
                DateRangePreset::custom("fortnight", |now| {
                    let today = now.start_of_day().ok();
                    let until = today.as_ref().and_then(|today| today.checked_add(2.weeks()).ok());

                    (today, until)
                })
                .label("Next two weeks"),
            ])
            .default_preset("upcoming"),
    );
```

- `Filter::date_range` reads `2026-10-01..2026-10-31`. Either end may be left out: `2026-10-01..` or `..2026-10-31`.
  `..` clears a default.
- A value that is not a real `Y-m-d` date, such as `2026-02-30` or `nonsense`, adds no condition.
- `column` filters another column than the key.
- `default_from`, `default_to` and `default_preset` set the range when the request has none.

`end_column`, `presets`, `week_start`, `default_from`, `default_to` and `default_preset` only change
`Filter::date_range`. On other filters they do nothing, like `column` on a select or text filter and `timezone` on a
filter that is not a date filter.

### Overlapping periods

`end_column` matches records whose period overlaps the range: they start before the range ends and end after it starts,
or have no end.

### Display timezone

`timezone("Europe/Amsterdam")` reads the dates in that timezone and compares the matching moments in UTC. Without a
timezone, end column or preset, the filter compares dates.

- Timezones are IANA names, such as `Europe/Amsterdam`. Offsets such as `+02:00` are not accepted.
- Laravel Rust has no application timezone, so store your date and time columns in UTC.

### Date only columns

`date_only(true)` marks `date` columns, on `Filter::date` and `Filter::date_range`. The filter then compares days in the
display timezone, never moments in UTC, for both `column` and `end_column`.

Both ends of the range, of a preset too, are cut to the start of their day. So `upcoming` counts today's rows and `past`
leaves them out on every database, and a period ending today still overlaps `upcoming`.

PHP finds date only columns by the `date` cast of a model. Rust tables have no casts, so set `date_only(true)` on a
filter over a `date` column. Without it, a preset, timezone or end column compares moments.

### Presets

Presets are offered in the date range dropdown.

| Preset | Range |
|---|---|
| `DateRangePreset::today()` | Today |
| `DateRangePreset::upcoming()` | From now on |
| `DateRangePreset::past()` | Until now |
| `DateRangePreset::this_week()`, `last_week()`, `next_week()` | A week |
| `DateRangePreset::this_month()`, `last_month()`, `next_month()` | A month |
| `DateRangePreset::this_year()` | This year |
| `DateRangePreset::custom(key, closure)` | Your own range |

- `label` gives a preset another label.
- Weeks start on Monday. `.week_start(Weekday::Sunday)`, with `laravel::time::Weekday`, starts them on another day.
- A custom preset gets the current time in the filter's timezone and returns the start and the end of its range, each
  optional.
- A second preset with the same key replaces the first in its place.
- Presets read the time from `laravel::now()`, so a test can move it with `app.travel_to(...)`.

### Definition errors

`render` returns `Error::Definition` for an unknown timezone, a default preset that is not offered, or a custom preset
key that is empty or contains `..`.

### Relation columns

A date filter on a dotted column compares that column as it is, as PHP does. A date filter on a relation column of a
[model table](model-tables.md) is not supported.
